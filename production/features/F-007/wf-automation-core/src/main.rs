use serde::Serialize;
use std::collections::BTreeMap;
use wf_automation_core::{
    m6_automation_recipes, AutomationEventLogEntry, AutomationWorld, MachineState,
    BACKPRESSURE_RULE, BELT_REMOVAL_RULE,
};

#[derive(Serialize)]
struct M6010Report {
    belt_items_per_sec: u64,
    belt_power_kw: u64,
    belt_timing_boundary_verified: bool,
    same_tick_escrow_pacing_enforced: bool,
    backpressure_release_clamped: bool,
    backpressure_rule: &'static str,
    belt_removal_rule: &'static str,
    wrong_direction_rejected: bool,
    boundary_items_delivered_to_dst: u64,
    settled_boundary_tx_count: usize,
    upstream_full_belt_rejected_zero_debit: bool,
    escrow_settled_after_dest_drain: bool,
    backpressure_events: u64,
    in_transit_before_removal: u64,
    active_escrow_before_removal: usize,
    recovered_to_owner_inventory: u64,
    idempotent_removal_no_double_return: bool,
    visual_projection_mutation_zero_effect: bool,
    visual_as_authority_rejected: bool,
    conserved_after_m6_010: bool,
    m6_010_sha256: String,
}

#[derive(Serialize)]
struct M6011Report {
    assembler_demand_kw: u64,
    allocated_kw_when_powered: u64,
    unpowered_start_rejected: bool,
    mid_run_outage_zero_progress_ms: u64,
    mechanical_parts_exact_6000ms: bool,
    blocked_output_zero_progress_ms: u64,
    blocked_output_start_rejected: bool,
    unblocked_emitted_once: bool,
    basic_circuit_exact_8000ms: bool,
    paid_conveyor_segment_crafted: bool,
    paid_expansion_belt_operational: bool,
    expansion_belt_delivered_items: u64,
    paid_circuit_expansion_unlocked: bool,
    snapshot_roundtrip_bit_exact: bool,
    snapshot_tamper_rejected: bool,
    snapshot_key_identity_mismatch_rejected: bool,
    conserved_final: bool,
    recipe_completions: BTreeMap<String, u64>,
    event_log_count: usize,
    event_log_sample: Vec<AutomationEventLogEntry>,
    m6_011_sha256: String,
}

#[derive(Serialize)]
struct AutomationVerificationReport {
    schema_version: &'static str,
    work_package: &'static str,
    recipes_verified: usize,
    m6_010: M6010Report,
    m6_011: M6011Report,
    automation_sha256: String,
}

fn main() {
    let recipes = m6_automation_recipes();
    assert_eq!(recipes.len(), 3);

    // === M6-010: Directed conveyor (strict 2 items/s = 500 ms/cell & 500 ms/item), backpressure release
    //             clamping, same-tick escrow pacing, 20-digit FIFO tx IDs, removal, visuals != authority ===
    let mut w10 = AutomationWorld::seeded_m6_factory();
    let belt_items_per_sec = w10.belts["belt.cross.01"].lane.throughput_items_per_sec;
    let belt_power_kw = w10.belts["belt.cross.01"].lane.power_demand_kw;
    let wrong_direction_rejected = w10
        .push_onto_belt("m610-wrong-dir", "belt.cross.01", "storage.dst.01", "material.iron_ingot", 1)
        .err()
        .map(|e| e.code == "WRONG_BELT_DIRECTION")
        .unwrap_or(false);

    for i in 0..4u64 {
        assert!(!w10.push_onto_belt(&format!("m610-fill-{}", i), "belt.cross.01", "storage.src.01", "material.iron_ingot", 1).unwrap());
    }
    w10.advance_time(999);
    let t999 = w10.storage_item_qty("storage.dst.01", "material.iron_ingot") == 0;
    w10.advance_time(1);
    let t1000 = w10.storage_item_qty("storage.dst.01", "material.iron_ingot") == 1;
    w10.advance_time(499);
    let t1499 = w10.storage_item_qty("storage.dst.01", "material.iron_ingot") == 1;
    w10.advance_time(1);
    let t1500 = w10.storage_item_qty("storage.dst.01", "material.iron_ingot") == 2;
    w10.advance_time(1_000);
    let belt_timing_boundary_verified = t999 && t1000 && t1499 && t1500;
    let boundary_items_delivered_to_dst = w10.storage_item_qty("storage.dst.01", "material.iron_ingot");

    // Fill belt to full capacity (6/6) while dst is full (4/4), verify upstream push rejection with zero debit!
    for i in 0..6u64 {
        assert!(!w10.push_onto_belt(&format!("m610-bp-{}", i), "belt.cross.01", "storage.src.01", "material.iron_ingot", 1).unwrap());
    }
    let src_before_bp = w10.storage_item_qty("storage.src.01", "material.iron_ingot");
    let upstream_full_belt_rejected_zero_debit = w10
        .push_onto_belt("m610-bp-over", "belt.cross.01", "storage.src.01", "material.iron_ingot", 1)
        .err()
        .map(|e| e.code == "BELT_BUFFER_FULL")
        .unwrap_or(false)
        && w10.storage_item_qty("storage.src.01", "material.iron_ingot") == src_before_bp;

    // Advance past travel time so slots are backpressured at head -> next_depart_tick_ms clamps to now_ms
    w10.advance_time(4_000);
    let drain_tx1 = w10.stage_boundary_escrow_from_belt("belt.cross.01").unwrap();
    let same_tick_escrow_pacing_enforced = w10
        .stage_boundary_escrow_from_belt("belt.cross.01")
        .err()
        .map(|e| e.code == "BELT_SLOT_NOT_READY")
        .unwrap_or(false);
    w10.advance_time(500);
    let drain_tx2 = w10.stage_boundary_escrow_from_belt("belt.cross.01").unwrap();
    w10.advance_time(500);
    let held_while_full = w10.boundary_escrows.contains_key(&drain_tx1) && w10.boundary_escrows.contains_key(&drain_tx2);

    // Drain 2 slots -> only drain_tx1 settles immediately (backpressure release clamped!); drain_tx2 waits 500 ms!
    w10.withdraw_storage_to_player("storage.dst.01", "player_alpha", "material.iron_ingot", 2).unwrap();
    w10.step_belts();
    let only_first_settled = !w10.boundary_escrows.contains_key(&drain_tx1)
        && w10.boundary_escrows.contains_key(&drain_tx2);
    w10.advance_time(499);
    let second_still_paced = w10.boundary_escrows.contains_key(&drain_tx2);
    w10.advance_time(1);
    let backpressure_release_clamped = only_first_settled && second_still_paced && !w10.boundary_escrows.contains_key(&drain_tx2);
    let escrow_settled_after_dest_drain = held_while_full
        && w10.settled_boundary_txs.contains(&drain_tx1)
        && w10.settled_boundary_txs.contains(&drain_tx2)
        && w10.storage_item_qty("storage.dst.01", "material.iron_ingot") == 4;
    let settled_boundary_tx_count = w10.settled_boundary_txs.len();

    // Stage 1 remaining active escrow while dst is full again (3 in-transit + 1 escrow = 4 on belt.cross.01)
    w10.advance_time(500);
    let _esc_tx = w10.stage_boundary_escrow_from_belt("belt.cross.01").unwrap();
    w10.advance_time(2_000);
    let backpressure_events = w10.belts["belt.cross.01"].backpressure_events;
    let in_transit_before_removal = w10.belts["belt.cross.01"].lane.in_flight_count();
    let active_escrow_before_removal = w10.boundary_escrows.len();

    // Visual projection forgery has ZERO effect on authoritative state
    let pre_vis_sha = w10.canonical_sha256();
    let mut vis = w10.project_belt_visuals();
    vis.visual_items.clear();
    vis.authoritative = true;
    let visual_as_authority_rejected = w10
        .reject_visual_projection_as_authority(&vis)
        .err()
        .map(|e| e.code == "VISUAL_PROJECTION_NOT_AUTHORITY")
        .unwrap_or(false);
    let visual_projection_mutation_zero_effect =
        w10.canonical_sha256() == pre_vis_sha
            && w10.belts["belt.cross.01"].lane.in_flight_count() == in_transit_before_removal;

    let rem1 = w10.remove_belt("m610-rem-1", "belt.cross.01", "player_alpha").unwrap();
    let recovered_to_owner_inventory: u64 = rem1.recovered_items.values().copied().sum();
    let owner_total_after_rem1 = w10.player_item_qty("player_alpha", "material.iron_ingot");
    let rem2 = w10.remove_belt("m610-rem-1", "belt.cross.01", "player_alpha").unwrap();
    let idempotent_removal_no_double_return = !rem1.replayed_idempotent
        && rem2.replayed_idempotent
        && w10.player_item_qty("player_alpha", "material.iron_ingot") == owner_total_after_rem1;
    let conserved_after_m6_010 = w10.verify_conservation();
    let m6_010_sha256 = w10.canonical_sha256();

    // === M6-011: Electric assembler 4 kW (6s mechanical_parts, 8s basic_circuit), NoPower & OutputBlocked, paid expansion ===
    let mut w11 = AutomationWorld::seeded_m6_factory();
    let assembler_demand_kw = w11.assemblers["assembler.01"].demand_kw;
    w11.push_onto_belt("m611-feed-ing", "belt.to_asm.01", "storage.src.01", "material.iron_ingot", 5).unwrap();
    w11.push_onto_belt("m611-feed-w1", "belt.to_asm.01", "storage.src.01", "component.wire", 1).unwrap();
    w11.advance_time(3_500);
    w11.push_onto_belt("m611-feed-w2", "belt.to_asm.01", "storage.src.01", "component.wire", 1).unwrap();
    w11.advance_time(1_500);

    w11.set_power_state(false, true);
    let unpowered_start_rejected = w11
        .start_assembler_job("assembler.01", "op-mp-1", "recipe.mechanical_parts")
        .err()
        .map(|e| e.code == "STARVED_POWER_OFF")
        .unwrap_or(false);

    w11.set_power_state(true, true);
    let allocated_kw_when_powered = w11.assemblers["assembler.01"].allocated_kw;
    w11.start_assembler_job("assembler.01", "op-mp-1", "recipe.mechanical_parts").unwrap();
    w11.advance_time(2_000);
    w11.set_power_state(true, false);
    w11.advance_time(10_000);
    let mid_run_outage_zero_progress_ms = w11.assemblers["assembler.01"].zero_progress_unpowered_ms;
    assert_eq!(w11.assemblers["assembler.01"].progress_ms, 2_000);

    w11.set_power_state(true, true);
    w11.advance_time(3_999);
    let not_early = w11.assemblers["assembler.01"].inner.output_buf.is_empty();
    w11.advance_time(1);
    let mechanical_parts_exact_6000ms =
        not_early && w11.assemblers["assembler.01"].inner.output_buf.get("component.mechanical_parts").copied() == Some(1);

    w11.start_assembler_job("assembler.01", "op-mp-2", "recipe.mechanical_parts").unwrap();
    w11.advance_time(6_000);
    assert!(matches!(w11.assemblers["assembler.01"].inner.state, MachineState::BlockedOutput { .. }));
    w11.advance_time(15_000);
    let blocked_output_zero_progress_ms = w11.assemblers["assembler.01"].zero_progress_blocked_ms;
    let blocked_output_start_rejected = w11
        .start_assembler_job("assembler.01", "op-circ-blocked", "recipe.basic_circuit")
        .err()
        .map(|e| e.code == "OUTPUT_BLOCKED")
        .unwrap_or(false);

    let unblocked = w11
        .withdraw_assembler_output_to_player("assembler.01", "player_alpha", "component.mechanical_parts", 1)
        .unwrap();
    w11.withdraw_assembler_output_to_player("assembler.01", "player_alpha", "component.mechanical_parts", 1).unwrap();
    let unblocked_emitted_once = unblocked
        && matches!(w11.assemblers["assembler.01"].inner.state, MachineState::Idle)
        && w11.player_item_qty("player_alpha", "component.mechanical_parts") == 2;

    w11.start_assembler_job("assembler.01", "op-circ-1", "recipe.basic_circuit").unwrap();
    w11.advance_time(7_999);
    let circ_not_early = w11.assemblers["assembler.01"].inner.output_buf.is_empty();
    w11.advance_time(1);
    let basic_circuit_exact_8000ms =
        circ_not_early && w11.assemblers["assembler.01"].inner.output_buf.get("component.basic_circuit").copied() == Some(1);
    w11.withdraw_assembler_output_to_player("assembler.01", "player_alpha", "component.basic_circuit", 1).unwrap();

    w11.withdraw_storage_to_player("storage.src.01", "player_alpha", "material.iron_ingot", 1).unwrap();
    let paid_conveyor_segment_crafted =
        !w11.craft_conveyor_segments("m611-craft-seg", "player_alpha").unwrap()
            && w11.player_item_qty("player_alpha", "component.conveyor_segment") == 2;
    let paid_expansion_belt_operational = !w11
        .place_expansion_belt(
            "m611-place-exp",
            "player_alpha",
            "belt.expansion.02",
            "storage.src.01",
            "storage.exp.01",
            "reg:0_0",
            "reg:0_0",
            2,
            4,
        )
        .unwrap();
    w11.push_onto_belt("m611-exp-flow", "belt.expansion.02", "storage.src.01", "material.iron_ingot", 2).unwrap();
    w11.advance_time(2_000);
    let expansion_belt_delivered_items = w11.storage_item_qty("storage.exp.01", "material.iron_ingot");
    let paid_circuit_expansion_unlocked =
        !w11.unlock_circuit_expansion("m611-unlock-circ", "player_alpha", "expansion.automated_routing_tier1").unwrap()
            && w11.unlocked_expansions.contains("expansion.automated_routing_tier1");

    let snap = w11.export_verified_snapshot();
    let reloaded = AutomationWorld::verify_and_load_snapshot(&snap).unwrap();
    let snapshot_roundtrip_bit_exact = w11.canonical_sha256() == reloaded.canonical_sha256();

    let mut bad_snap = snap.clone();
    bad_snap.world.breaker_closed = !bad_snap.world.breaker_closed;
    let snapshot_tamper_rejected = AutomationWorld::verify_and_load_snapshot(&bad_snap)
        .err()
        .map(|e| e.code == "SNAPSHOT_DIGEST_MISMATCH")
        .unwrap_or(false);

    let mut bad_key = w11.clone();
    bad_key.storages.get_mut("storage.src.01").unwrap().storage_id = "forged.id".to_string();
    let bad_key_snap = bad_key.export_verified_snapshot();
    let snapshot_key_identity_mismatch_rejected = AutomationWorld::verify_and_load_snapshot(&bad_key_snap)
        .err()
        .map(|e| e.code == "CORRUPT_KEY_IDENTITY")
        .unwrap_or(false);

    let conserved_final = w11.verify_conservation();
    let m6_011_sha256 = w11.canonical_sha256();
    let recipe_completions = w11.assemblers["assembler.01"].completed_recipes.clone();
    let event_log_count = w11.event_log.len();
    let event_log_sample = w11.event_log.iter().take(12).cloned().collect();

    let mut combined = wf_architecture_contracts::CanonicalHasher::new("wf-f007-combined/1.0");
    combined.write_str(&m6_010_sha256);
    combined.write_str(&m6_011_sha256);
    let automation_sha256 = combined.finalize_hex();

    let report = AutomationVerificationReport {
        schema_version: "1.0",
        work_package: "WP-F-007",
        recipes_verified: recipes.len(),
        m6_010: M6010Report {
            belt_items_per_sec,
            belt_power_kw,
            belt_timing_boundary_verified,
            same_tick_escrow_pacing_enforced,
            backpressure_release_clamped,
            backpressure_rule: BACKPRESSURE_RULE,
            belt_removal_rule: BELT_REMOVAL_RULE,
            wrong_direction_rejected,
            boundary_items_delivered_to_dst,
            settled_boundary_tx_count,
            upstream_full_belt_rejected_zero_debit,
            escrow_settled_after_dest_drain,
            backpressure_events,
            in_transit_before_removal,
            active_escrow_before_removal,
            recovered_to_owner_inventory,
            idempotent_removal_no_double_return,
            visual_projection_mutation_zero_effect,
            visual_as_authority_rejected,
            conserved_after_m6_010,
            m6_010_sha256,
        },
        m6_011: M6011Report {
            assembler_demand_kw,
            allocated_kw_when_powered,
            unpowered_start_rejected,
            mid_run_outage_zero_progress_ms,
            mechanical_parts_exact_6000ms,
            blocked_output_zero_progress_ms,
            blocked_output_start_rejected,
            unblocked_emitted_once,
            basic_circuit_exact_8000ms,
            paid_conveyor_segment_crafted,
            paid_expansion_belt_operational,
            expansion_belt_delivered_items,
            paid_circuit_expansion_unlocked,
            snapshot_roundtrip_bit_exact,
            snapshot_tamper_rejected,
            snapshot_key_identity_mismatch_rejected,
            conserved_final,
            recipe_completions,
            event_log_count,
            event_log_sample,
            m6_011_sha256,
        },
        automation_sha256,
    };
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}
