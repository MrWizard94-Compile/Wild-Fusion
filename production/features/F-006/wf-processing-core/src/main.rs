use serde::Serialize;
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;
use wf_architecture_contracts::CanonicalHasher;
use wf_industry_core::{EventKind, EventScheduler, ScheduledEvent};
use wf_persistence_core::GENESIS_PREV_HASH;
use wf_power_core::{allocate_component, PowerGraph, PowerNode, PowerNodeKind, SheddingPolicy};
use wf_processing_core::{
    append_smelter_wal_frame, observed_seven_states_complete, replay_smelter_wal,
    CompletionOutcome, ExtractorUnit, MachineOperationalState, OreDepositSource, SmelterUnit,
    SmelterWalFrame, SmelterWalOp, EXTRACTOR_CYCLE_MS, EXTRACTOR_KW, SMELTER_COAL_COST,
    SMELTER_CYCLE_MS, SMELTER_INGOT_OUTPUT, SMELTER_KW, SMELTER_ORE_COST,
};

#[derive(Serialize)]
struct F006ScenarioReport {
    schema_version: &'static str,
    work_package: &'static str,
    extractor_kw_fixture: u64,
    extractor_cycle_ms_fixture: u64,
    smelter_kw_fixture: u64,
    smelter_cycle_ms_fixture: u64,
    ineligible_wood_deposit_rejected: bool,
    extractor_unpowered_and_underpowered_zero_output: bool,
    extractor_active_disabled_and_faulted_zero_debit: bool,
    extractor_exact_2999_plus_1ms_rate_boundary: bool,
    extractor_powered_2kw_rate_exact: bool,
    extractor_output_blocked_zero_debit: bool,
    extractor_depletion_halts_exact: bool,
    extractor_conserved: bool,
    smelter_no_input_disabled_faulted_verified: bool,
    smelter_pre_output_cancel_refund_verified: bool,
    smelter_scheduler_20000ms_exact: bool,
    smelter_iron_exact_4_ingots: bool,
    smelter_copper_exact_4_ingots: bool,
    smelter_duplicate_reserve_idempotent: bool,
    smelter_stale_rev_discarded: bool,
    smelter_replay_completion_blocked: bool,
    smelter_refund_after_output_forbidden: bool,
    smelter_refund_while_output_blocked_forbidden: bool,
    smelter_output_blocked_then_flushed: bool,
    smelter_conserved: bool,
    wal_integrity_negative_controls_verified: bool,
    all_seven_machine_states_verified: bool,
    observed_states: Vec<MachineOperationalState>,
    processing_sha256: String,
}

#[derive(Serialize)]
struct CrashRecoveryReport {
    boundary: String,
    frames_replayed: usize,
    torn_tail_discarded: usize,
    ore_in_buf: u64,
    ore_reserved: u64,
    coal_in_buf: u64,
    coal_reserved: u64,
    ingots_in_output: u64,
    completed_batches: u64,
    uncommitted_op_rejected: Option<bool>,
    replay_duplicate_blocked: Option<bool>,
    refund_after_output_forbidden: Option<bool>,
    conserved_exact: bool,
    smelter_sha256: String,
}

fn parse_arg(args: &[String], prefix: &str) -> Option<String> {
    args.iter().find_map(|a| a.strip_prefix(prefix).map(|s| s.to_string()))
}

fn verify_wal_integrity_controls() -> bool {
    let dir = env::temp_dir().join(format!("wf-f006-wal-neg-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp wal neg dir");
    let snap = dir.join("sm.snap.json");
    let wal = dir.join("sm.wal");

    let mut sm = SmelterUnit::new("sm.neg.01", "recipe.iron_ingot", 16, 16).unwrap();
    sm.load_input("resource.iron_ore", 4).unwrap();
    sm.load_input("resource.coal", 1).unwrap();
    fs::write(&snap, serde_json::to_vec(&sm).unwrap()).unwrap();

    let f1 = SmelterWalFrame::build(
        1,
        GENESIS_PREV_HASH,
        SmelterWalOp::ReserveBatch {
            op_id: "op-neg-1".into(),
            recipe_id: "recipe.iron_ingot".into(),
            now_ms: 0,
        },
    );

    // 1. Corrupt newline-terminated final frame MUST fail closed with CORRUPT_WAL_FRAME
    fs::write(&wal, format!("{}\n{{\"broken_final\":true}}\n", serde_json::to_string(&f1).unwrap())).unwrap();
    let ok_frame = replay_smelter_wal(&snap, &wal).err().map(|e| e.code == "CORRUPT_WAL_FRAME").unwrap_or(false);

    // 2. Tampered hash -> CORRUPT_WAL_HASH
    let mut f_bad = f1.clone();
    f_bad.op = SmelterWalOp::ReserveBatch { op_id: "op-forged".into(), recipe_id: "recipe.iron_ingot".into(), now_ms: 0 };
    fs::write(&wal, format!("{}\n", serde_json::to_string(&f_bad).unwrap())).unwrap();
    let ok_hash = replay_smelter_wal(&snap, &wal).err().map(|e| e.code == "CORRUPT_WAL_HASH").unwrap_or(false);

    // 3. Broken prev_hash chain -> CORRUPT_WAL_CHAIN
    let f_chain = SmelterWalFrame::build(
        1,
        "deadbeef",
        SmelterWalOp::ReserveBatch { op_id: "op-neg-1".into(), recipe_id: "recipe.iron_ingot".into(), now_ms: 0 },
    );
    fs::write(&wal, format!("{}\n", serde_json::to_string(&f_chain).unwrap())).unwrap();
    let ok_chain = replay_smelter_wal(&snap, &wal).err().map(|e| e.code == "CORRUPT_WAL_CHAIN").unwrap_or(false);

    // 4. Recipe mismatch in WAL -> RECIPE_MISMATCH_IN_WAL
    let f_rec = SmelterWalFrame::build(
        1,
        GENESIS_PREV_HASH,
        SmelterWalOp::ReserveBatch { op_id: "op-neg-1".into(), recipe_id: "recipe.copper_ingot".into(), now_ms: 0 },
    );
    fs::write(&wal, format!("{}\n", serde_json::to_string(&f_rec).unwrap())).unwrap();
    let ok_rec = replay_smelter_wal(&snap, &wal).err().map(|e| e.code == "RECIPE_MISMATCH_IN_WAL").unwrap_or(false);

    let _ = fs::remove_dir_all(&dir);
    ok_frame && ok_hash && ok_chain && ok_rec
}

fn run_scenario() {
    let mut seen_states: BTreeSet<MachineOperationalState> = BTreeSet::new();

    // 1. M6-008: Extractor powered via real IF-04 PowerGraph (10 kW generator -> 2 kW extractor)
    let wood_dep = OreDepositSource::new("dep.wood.01", "resource.wood", 10);
    let ineligible_wood_deposit_rejected =
        ExtractorUnit::attach("ext.wood", &wood_dep, 4).is_err();

    let mut iron_dep = OreDepositSource::new("dep.iron.01", "resource.iron_ore", 6);
    let mut wrong_dep = OreDepositSource::new("dep.iron.wrong", "resource.iron_ore", 6);
    let mut ext = ExtractorUnit::attach("ext.iron.01", &iron_dep, 4).unwrap();
    seen_states.insert(ext.state); // Idle

    // Build real IF-04 graph with generator disconnected first (0 kW -> NoPower)
    let mut g = PowerGraph::new();
    g.add_node(PowerNode { id: "gen.01".into(), spec: PowerNodeKind::Generator { capacity_kw: 10 } }).unwrap();
    g.add_node(PowerNode { id: "ext.iron.01".into(), spec: PowerNodeKind::Consumer { demand_kw: EXTRACTOR_KW, priority_tier: 1 } }).unwrap();
    let comps_off = g.ensure_components().unwrap().to_vec();
    let ext_comp_off = comps_off.iter().find(|c| c.contains(&"ext.iron.01".to_string())).unwrap();
    let alloc_off = allocate_component(&g, ext_comp_off, SheddingPolicy::Priority);
    let sup_off = alloc_off.consumers.iter().find(|c| c.node_id == "ext.iron.01").unwrap().supplied_kw;
    assert_eq!(sup_off, 0);

    let out_0kw = ext.step_ms(&mut iron_dep, sup_off, 9_000).unwrap();
    seen_states.insert(ext.state); // NoPower
    // Also verify underpowered 1 kW (< 2 kW required) produces 0 output & 0 debit
    let out_1kw = ext.step_ms(&mut iron_dep, 1, 9_000).unwrap();
    let extractor_unpowered_and_underpowered_zero_output = out_0kw == 0
        && out_1kw == 0
        && ext.state == MachineOperationalState::NoPower
        && iron_dep.remaining_units == 6;

    // Connect generator -> 2 kW supplied
    g.add_edge("gen.01", "ext.iron.01").unwrap();
    let comps_on = g.ensure_components().unwrap().to_vec();
    let alloc_on = allocate_component(&g, &comps_on[0], SheddingPolicy::Priority);
    let sup_on = alloc_on.consumers.iter().find(|c| c.node_id == "ext.iron.01").unwrap().supplied_kw;
    assert_eq!(sup_on, EXTRACTOR_KW);

    // Non-vacuous Disabled & real DEPOSIT_BINDING_MISMATCH Faulted on ACTIVE powered non-empty deposit!
    ext.set_disabled(true);
    let out_disabled = ext.step_ms(&mut iron_dep, sup_on, 9_000).unwrap();
    seen_states.insert(ext.state); // Disabled
    let dis_ok = out_disabled == 0 && ext.state == MachineOperationalState::Disabled && iron_dep.remaining_units == 6;

    let mismatch_err = ext.step_ms(&mut wrong_dep, sup_on, 3_000).err().map(|e| e.code == "DEPOSIT_BINDING_MISMATCH").unwrap_or(false);
    seen_states.insert(ext.state); // Faulted
    // Confirm Faulted takes precedence over Disabled and produces zero output/debit on bound deposit
    ext.set_disabled(true);
    let fault_precedence_ok = ext.state == MachineOperationalState::Faulted;
    let out_faulted = ext.step_ms(&mut iron_dep, sup_on, 9_000).unwrap();
    let extractor_active_disabled_and_faulted_zero_debit =
        dis_ok && mismatch_err && fault_precedence_ok && out_faulted == 0 && iron_dep.remaining_units == 6;
    ext.inject_fault(None);
    ext.set_disabled(false);

    // Exact 3000 ms/unit rate boundary: 2_999 ms -> 0 ore (Running), +1 ms -> 1 ore!
    let out_2999 = ext.step_ms(&mut iron_dep, sup_on, 2_999).unwrap();
    seen_states.insert(ext.state); // Running
    let out_plus1 = ext.step_ms(&mut iron_dep, sup_on, 1).unwrap();
    let extractor_exact_2999_plus_1ms_rate_boundary = out_2999 == 0 && out_plus1 == 1 && iron_dep.remaining_units == 5;

    // Run 9s more (3 cycles -> fills buffer cap 4 -> OutputBlocked!)
    let out_9s = ext.step_ms(&mut iron_dep, sup_on, 9_000).unwrap();
    seen_states.insert(ext.state); // OutputBlocked
    let extractor_powered_2kw_rate_exact = out_plus1 == 1 && out_9s == 3 && iron_dep.remaining_units == 2;

    // Run another 9s while OutputBlocked -> strictly 0 output, 0 deposit debit!
    let out_blocked = ext.step_ms(&mut iron_dep, sup_on, 9_000).unwrap();
    let extractor_output_blocked_zero_debit = out_blocked == 0
        && ext.state == MachineOperationalState::OutputBlocked
        && iron_dep.remaining_units == 2;

    // Withdraw 4 ore, run 9s -> extracts final 2 units and halts cleanly on depletion (NoInput!)
    ext.withdraw_output(4).unwrap();
    let out_final = ext.step_ms(&mut iron_dep, sup_on, 9_000).unwrap();
    seen_states.insert(ext.state); // NoInput
    let extractor_depletion_halts_exact = out_final == 2
        && ext.state == MachineOperationalState::NoInput
        && iron_dep.remaining_units == 0;
    let extractor_conserved = ext.conserved_against(&iron_dep);

    // 2. M6-009: Fuel-fired Smelter (4 ore + 1 coal -> 4 ingots, 20_000 ms, 0 kW)
    let mut sm_iron = SmelterUnit::new("smelter.iron.01", "recipe.iron_ingot", 32, 4).unwrap();
    let sm_no_input_ok = sm_iron.operational_state() == MachineOperationalState::NoInput;
    sm_iron.load_input("resource.iron_ore", 8).unwrap();
    sm_iron.load_input("resource.coal", 2).unwrap();
    let mut sched = EventScheduler::new();

    // Exercise Smelter Disabled & Faulted refusals
    sm_iron.disabled = true;
    let sm_dis_ok = sm_iron.operational_state() == MachineOperationalState::Disabled
        && sm_iron.reserve_batch(&mut sched, "op-dis", 0).err().map(|e| e.code == "MACHINE_DISABLED").unwrap_or(false);
    sm_iron.disabled = false;
    sm_iron.fault_reason = Some("SMELTER_FAULT".to_string());
    let sm_flt_ok = sm_iron.operational_state() == MachineOperationalState::Faulted
        && sm_iron.reserve_batch(&mut sched, "op-flt", 0).err().map(|e| e.code == "MACHINE_FAULTED").unwrap_or(false);
    sm_iron.fault_reason = None;
    let smelter_no_input_disabled_faulted_verified = sm_no_input_ok && sm_dis_ok && sm_flt_ok;

    // Legitimate pre-output cancel_and_refund restores 4 ore + 1 coal and discards stale completion
    let ev_cancel = sm_iron.reserve_batch(&mut sched, "op-cancel-0", 0).unwrap().unwrap();
    let cancel_ok = sm_iron.cancel_and_refund("op-cancel-0").unwrap()
        && *sm_iron.inner.input_buf.get("resource.iron_ore").unwrap() == 8
        && *sm_iron.inner.input_buf.get("resource.coal").unwrap() == 2
        && sm_iron.complete_batch(&ev_cancel).unwrap() == CompletionOutcome::StaleDiscarded;
    let _ = sched.pop_ready(SMELTER_CYCLE_MS);
    let smelter_pre_output_cancel_refund_verified = cancel_ok;

    // Real 20_000 ms EventScheduler verification: not ready at 19_999 ms, ready at exact 20_000 ms!
    let ev1 = sm_iron.reserve_batch(&mut sched, "op-iron-1", 0).unwrap().unwrap();
    seen_states.insert(sm_iron.operational_state()); // Running
    let smelter_duplicate_reserve_idempotent =
        sm_iron.reserve_batch(&mut sched, "op-iron-1", 0).unwrap().is_none()
            && *sm_iron.inner.input_buf.get("resource.iron_ore").unwrap() == 4
            && *sm_iron.inner.input_buf.get("resource.coal").unwrap() == 1;

    let early_none = sched.pop_ready(SMELTER_CYCLE_MS - 1).is_none();
    let popped_ev1 = sched.pop_ready(SMELTER_CYCLE_MS);
    let smelter_scheduler_20000ms_exact = ev1.tick_ms == SMELTER_CYCLE_MS && early_none && popped_ev1.as_ref() == Some(&ev1);
    let fired_ev1 = popped_ev1.expect("ev1 must fire at 20_000 ms");

    let mut stale_ev = fired_ev1.clone();
    stale_ev.event_rev = fired_ev1.event_rev + 7;
    let smelter_stale_rev_discarded =
        sm_iron.complete_batch(&stale_ev).unwrap() == CompletionOutcome::StaleDiscarded;

    let c1 = sm_iron.complete_batch(&fired_ev1).unwrap();
    let smelter_iron_exact_4_ingots = c1 == CompletionOutcome::Committed
        && *sm_iron.inner.output_buf.get("material.iron_ingot").unwrap() == SMELTER_INGOT_OUTPUT;

    // Replay completion event -> DuplicateBlocked (zero duplicate ingots!)
    let smelter_replay_completion_blocked =
        sm_iron.complete_batch(&fired_ev1).unwrap() == CompletionOutcome::DuplicateBlocked
            && *sm_iron.inner.output_buf.get("material.iron_ingot").unwrap() == SMELTER_INGOT_OUTPUT;

    // Refund-after-output forbidden!
    let smelter_refund_after_output_forbidden = sm_iron
        .cancel_and_refund("op-iron-1")
        .err()
        .map(|e| e.code == "REFUND_AFTER_OUTPUT_FORBIDDEN")
        .unwrap_or(false);

    // Second batch hits full output cap (max_output=4, already holds 4) -> OutputBlocked, refund forbidden, then flushes cleanly!
    let ev2 = sm_iron.reserve_batch(&mut sched, "op-iron-2", SMELTER_CYCLE_MS).unwrap().unwrap();
    let fired_ev2 = sched.pop_ready(SMELTER_CYCLE_MS * 2).expect("ev2 at 40_000 ms");
    assert_eq!(fired_ev2, ev2);
    let c2_blk = sm_iron.complete_batch(&fired_ev2).unwrap();
    assert_eq!(sm_iron.operational_state(), MachineOperationalState::OutputBlocked);
    let smelter_refund_while_output_blocked_forbidden = sm_iron
        .cancel_and_refund("op-iron-2")
        .err()
        .map(|e| e.code == "REFUND_AFTER_OUTPUT_FORBIDDEN")
        .unwrap_or(false);
    sm_iron.withdraw_output("material.iron_ingot", 4).unwrap();
    let flushed = sm_iron.flush_blocked_output().unwrap();
    let smelter_output_blocked_then_flushed = c2_blk == CompletionOutcome::OutputBlocked
        && flushed
        && *sm_iron.inner.output_buf.get("material.iron_ingot").unwrap() == 4
        && sm_iron.completed_batches == 2;
    let smelter_conserved = sm_iron.invariant_conserved(8, 2);

    // Copper smelting fixture parity check (4 copper_ore + 1 coal -> 4 copper_ingot, 20s)
    let mut sm_cu = SmelterUnit::new("smelter.copper.01", "recipe.copper_ingot", 16, 8).unwrap();
    sm_cu.load_input("resource.copper_ore", SMELTER_ORE_COST).unwrap();
    sm_cu.load_input("resource.coal", SMELTER_COAL_COST).unwrap();
    let ev_cu = sm_cu.reserve_batch(&mut sched, "op-cu-1", 0).unwrap().unwrap();
    let fired_cu = sched.pop_ready(SMELTER_CYCLE_MS).expect("copper ev at 20_000 ms");
    assert_eq!(fired_cu, ev_cu);
    let c_cu = sm_cu.complete_batch(&fired_cu).unwrap();
    let smelter_copper_exact_4_ingots = c_cu == CompletionOutcome::Committed
        && *sm_cu.inner.output_buf.get("material.copper_ingot").unwrap() == SMELTER_INGOT_OUTPUT
        && sm_cu.invariant_conserved(SMELTER_ORE_COST, SMELTER_COAL_COST);

    let wal_integrity_negative_controls_verified = verify_wal_integrity_controls();
    let all_seven_machine_states_verified = observed_seven_states_complete(&seen_states);

    let mut h = CanonicalHasher::new("wf-f006-processing/1.1");
    h.write_u64(ext.extracted_total);
    h.write_u64(ext.withdrawn_total);
    h.write_u64(iron_dep.remaining_units);
    h.write_str(&sm_iron.canonical_sha256());
    h.write_str(&sm_cu.canonical_sha256());
    let processing_sha256 = h.finalize_hex();

    let report = F006ScenarioReport {
        schema_version: "1.0",
        work_package: "WP-F-006",
        extractor_kw_fixture: EXTRACTOR_KW,
        extractor_cycle_ms_fixture: EXTRACTOR_CYCLE_MS,
        smelter_kw_fixture: SMELTER_KW,
        smelter_cycle_ms_fixture: SMELTER_CYCLE_MS,
        ineligible_wood_deposit_rejected,
        extractor_unpowered_and_underpowered_zero_output,
        extractor_active_disabled_and_faulted_zero_debit,
        extractor_exact_2999_plus_1ms_rate_boundary,
        extractor_powered_2kw_rate_exact,
        extractor_output_blocked_zero_debit,
        extractor_depletion_halts_exact,
        extractor_conserved,
        smelter_no_input_disabled_faulted_verified,
        smelter_pre_output_cancel_refund_verified,
        smelter_scheduler_20000ms_exact,
        smelter_iron_exact_4_ingots,
        smelter_copper_exact_4_ingots,
        smelter_duplicate_reserve_idempotent,
        smelter_stale_rev_discarded,
        smelter_replay_completion_blocked,
        smelter_refund_after_output_forbidden,
        smelter_refund_while_output_blocked_forbidden,
        smelter_output_blocked_then_flushed,
        smelter_conserved,
        wal_integrity_negative_controls_verified,
        all_seven_machine_states_verified,
        observed_states: seen_states.into_iter().collect(),
        processing_sha256,
    };
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}

fn run_crash_step(dir: PathBuf, boundary: &str) {
    fs::create_dir_all(&dir).expect("create crash dir");
    let snap_path = dir.join("smelter.snap.json");
    let wal_path = dir.join("smelter.wal");

    let mut sm = SmelterUnit::new("smelter.crash.01", "recipe.iron_ingot", 32, 16).unwrap();
    sm.load_input("resource.iron_ore", 4).unwrap();
    sm.load_input("resource.coal", 1).unwrap();
    let snap_bytes = serde_json::to_vec_pretty(&sm).unwrap();
    fs::write(&snap_path, &snap_bytes).expect("write snapshot");

    let mut sched = EventScheduler::new();
    match boundary {
        "pre_reserve" => {
            // Crash BEFORE any WAL reserve frame commits (writes an unterminated partial line without '\n')
            let mut f = fs::File::create(&wal_path).expect("create wal");
            let _ = f.write_all(b"{\"seq\":1,\"prev_hash\":\"partial_torn_tail_before_commit");
            let _ = f.sync_all();
        }
        "post_debit_pre_output" => {
            // WAL commits ReserveBatch (4 ore + 1 coal debited/reserved), process SIGKILL'd BEFORE CompleteBatch!
            let _ = sm.reserve_batch(&mut sched, "op-crash-1", 0).unwrap().unwrap();
            let f1 = SmelterWalFrame::build(
                1,
                GENESIS_PREV_HASH,
                SmelterWalOp::ReserveBatch {
                    op_id: "op-crash-1".to_string(),
                    recipe_id: "recipe.iron_ingot".to_string(),
                    now_ms: 0,
                },
            );
            append_smelter_wal_frame(&wal_path, &f1).unwrap();
        }
        "post_output_pre_ack" => {
            // WAL commits BOTH ReserveBatch and CompleteBatch (4 ingots committed), process SIGKILL'd BEFORE client ACK!
            let ev = sm.reserve_batch(&mut sched, "op-crash-1", 0).unwrap().unwrap();
            let f1 = SmelterWalFrame::build(
                1,
                GENESIS_PREV_HASH,
                SmelterWalOp::ReserveBatch {
                    op_id: "op-crash-1".to_string(),
                    recipe_id: "recipe.iron_ingot".to_string(),
                    now_ms: 0,
                },
            );
            append_smelter_wal_frame(&wal_path, &f1).unwrap();
            let _ = sm.complete_batch(&ev).unwrap();
            let f2 = SmelterWalFrame::build(
                2,
                &f1.frame_hash,
                SmelterWalOp::CompleteBatch {
                    op_id: "op-crash-1".to_string(),
                    event_rev: ev.event_rev,
                    finish_ms: ev.tick_ms,
                },
            );
            append_smelter_wal_frame(&wal_path, &f2).unwrap();
        }
        other => panic!("unknown boundary: {}", other),
    }

    println!(
        "{{\"event\":\"ready_for_sigkill\",\"pid\":{},\"boundary\":\"{}\"}}",
        std::process::id(),
        boundary
    );
    let _ = std::io::stdout().flush();
    thread::sleep(Duration::from_secs(30));
}

fn run_recover(dir: PathBuf, boundary: &str) {
    let snap_path = dir.join("smelter.snap.json");
    let wal_path = dir.join("smelter.wal");
    let (mut sm, mut sched, frames_replayed, torn_tail_discarded) =
        replay_smelter_wal(&snap_path, &wal_path).expect("wal replay");

    let (uncommitted_op_rejected, replay_duplicate_blocked, refund_after_output_forbidden) = match boundary {
        "pre_reserve" => {
            // Uncommitted torn tail discarded: verify 0 frames replayed, uncommitted op_id is absent,
            // stale completion is discarded, and cancel_and_refund returns UNKNOWN_OP_ID (no hardcoded booleans!).
            assert_eq!(frames_replayed, 0);
            assert!(torn_tail_discarded > 0);
            let unknown_refund = sm
                .cancel_and_refund("op-crash-1")
                .err()
                .map(|e| e.code == "UNKNOWN_OP_ID")
                .unwrap_or(false);
            let stale_ev = ScheduledEvent {
                tick_ms: SMELTER_CYCLE_MS,
                seq: 1,
                machine_id: sm.inner.machine_id.clone(),
                op_id: "op-crash-1".to_string(),
                event_rev: 1,
                kind: EventKind::JobComplete,
            };
            let stale_discarded = sm.complete_batch(&stale_ev).unwrap() == CompletionOutcome::StaleDiscarded;
            (Some(unknown_refund && stale_discarded), None, None)
        }
        "post_debit_pre_output" => {
            assert!(sm.reserve_batch(&mut sched, "op-crash-1", 0).unwrap().is_none());
            let rec = sm.op_journal.get("op-crash-1").cloned().expect("recovered reserved batch");
            let ev = ScheduledEvent {
                tick_ms: rec.finish_ms,
                seq: 1,
                machine_id: sm.inner.machine_id.clone(),
                op_id: rec.op_id.clone(),
                event_rev: rec.event_rev,
                kind: EventKind::JobComplete,
            };
            assert_eq!(sm.complete_batch(&ev).unwrap(), CompletionOutcome::Committed);
            let dup = sm.complete_batch(&ev).unwrap() == CompletionOutcome::DuplicateBlocked;
            let no_ref = sm
                .cancel_and_refund("op-crash-1")
                .err()
                .map(|e| e.code == "REFUND_AFTER_OUTPUT_FORBIDDEN")
                .unwrap_or(false);
            (None, Some(dup), Some(no_ref))
        }
        "post_output_pre_ack" => {
            assert!(sm.reserve_batch(&mut sched, "op-crash-1", 0).unwrap().is_none());
            let rec = sm.op_journal.get("op-crash-1").cloned().expect("recovered completed batch");
            let ev = ScheduledEvent {
                tick_ms: rec.finish_ms,
                seq: 2,
                machine_id: sm.inner.machine_id.clone(),
                op_id: rec.op_id.clone(),
                event_rev: rec.event_rev,
                kind: EventKind::JobComplete,
            };
            let dup = sm.complete_batch(&ev).unwrap() == CompletionOutcome::DuplicateBlocked;
            let no_ref = sm
                .cancel_and_refund("op-crash-1")
                .err()
                .map(|e| e.code == "REFUND_AFTER_OUTPUT_FORBIDDEN")
                .unwrap_or(false);
            (None, Some(dup), Some(no_ref))
        }
        other => panic!("unknown boundary: {}", other),
    };

    let report = CrashRecoveryReport {
        boundary: boundary.to_string(),
        frames_replayed,
        torn_tail_discarded,
        ore_in_buf: *sm.inner.input_buf.get("resource.iron_ore").unwrap_or(&0),
        ore_reserved: *sm.inner.reserved_inputs.get("resource.iron_ore").unwrap_or(&0),
        coal_in_buf: *sm.inner.input_buf.get("resource.coal").unwrap_or(&0),
        coal_reserved: *sm.inner.reserved_inputs.get("resource.coal").unwrap_or(&0),
        ingots_in_output: *sm.inner.output_buf.get("material.iron_ingot").unwrap_or(&0),
        completed_batches: sm.completed_batches,
        uncommitted_op_rejected,
        replay_duplicate_blocked,
        refund_after_output_forbidden,
        conserved_exact: sm.invariant_conserved(4, 1),
        smelter_sha256: sm.canonical_sha256(),
    };
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mode = parse_arg(&args, "--mode=").unwrap_or_else(|| "scenario".to_string());
    match mode.as_str() {
        "scenario" => run_scenario(),
        "crash-step" => {
            let dir = PathBuf::from(parse_arg(&args, "--dir=").expect("--dir required"));
            let boundary = parse_arg(&args, "--boundary=").expect("--boundary required");
            run_crash_step(dir, &boundary);
        }
        "recover" => {
            let dir = PathBuf::from(parse_arg(&args, "--dir=").expect("--dir required"));
            let boundary = parse_arg(&args, "--boundary=").expect("--boundary required");
            run_recover(dir, &boundary);
        }
        other => panic!("unknown --mode={}", other),
    }
}
