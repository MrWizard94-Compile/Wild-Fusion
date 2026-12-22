use crate::authority::{acquire_region_lock, HardenedAuthorityStore};
use crate::dormant::run_hardened_dormant_comparison;
use crate::escrow::{recover_escrow_hardened, run_hardened_escrow_crash_step};
use crate::telemetry::HardenedSessionTelemetry;
use crate::terrain::HardenedLocalEditMap;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use wf_authority_core::identity::AuthSession;
use wf_authority_core::permissions::{Capability, PermissionRegistry, RoleTier};
use wf_content_core::catalog::{load_and_validate, AliasMode};
use wf_content_core::inventory::{
    CapacityModel, Container, InventoryLedger, ReservationRequest, TransferLine,
};
use wf_content_core::load_catalog_file;
use wf_content_core::schema::Unit;
use wf_handoff_core::AuthorityState;
use wf_industry_core::{BeltLane, BeltMode, EventScheduler, MachineInstance, MachineKind};
use wf_persistence_core::{
    commit_op, recover_layout, sha256_hex, write_snapshot, DurabilityClass, OpKind,
    PersistedWorldState, SnapshotEnvelope, StorageLayout, WorldOp, EXPECTED_CATALOG_SHA256,
    GENESIS_PREV_HASH,
};
use wf_power_core::{
    allocate_component, FuelLedger, PowerGraph, PowerNode, PowerNodeKind, SheddingPolicy,
};
use wf_world_core::{run_pot04_boundary_scenario, GENERATOR_VERSION};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoupledChainReport {
    pub schema_version: String,
    pub canonical_catalog_sha256: String,
    pub telemetry_spoof_denied: bool,
    pub telemetry_owner_allowed: bool,
    pub mechanical_parts_produced: u64,
    pub inventory_conserved: bool,
    pub persisted_parts_recovered: u64,
    pub escrow_item_id: String,
    pub escrow_qty_transferred: u64,
    pub escrow_conserved: bool,
    pub escrow_orphaned: bool,
    pub authority_e1: u64,
    pub authority_e2: u64,
    pub authority_e3_after_restart: u64,
    pub authority_p1_denied: bool,
    pub authority_handoff_dupload_denied: bool,
    pub cross_process_lock_denied: bool,
    pub cumulative_edit_cap_rejected: bool,
    pub terrain_seam_mismatches: usize,
    pub dormant_distinct_steps_at_86400: bool,
    pub all_invariants_passed: bool,
    pub report_digest_sha256: String,
}

/// Executes a single continuous state chain linking all 7 prototype crates + hardened layers:
/// produced items (`2 component.mechanical_parts`) flow into InventoryLedger -> persisted to
/// REGION_SHARDED_WAL -> recovered -> transferred across R(0,0)->R(1,0) via hardened escrow.
pub fn run_coupled_seven_crate_chain(
    catalog_path: &Path,
    work_dir: &Path,
) -> Result<CoupledChainReport, String> {
    std::fs::create_dir_all(work_dir).map_err(|e| e.to_string())?;
    let c_rep = load_and_validate(catalog_path, AliasMode::Strict).map_err(|e| format!("{:?}", e))?;
    if c_rep.canonical_sha256 != EXPECTED_CATALOG_SHA256 {
        return Err("catalog_sha_mismatch".into());
    }
    let catalog = load_catalog_file(catalog_path).map_err(|e| format!("{:?}", e))?;
    let item_ids: Vec<String> = catalog.items.iter().map(|i| i.id.clone()).collect();

    // 1. Authenticated owner session & telemetry guard
    let mut perms = PermissionRegistry::default();
    perms.set_role("owner-1", RoleTier::Owner);
    perms.set_role("p2", RoleTier::Visitor);
    let secret = "wf-m5-coupled-session-secret";
    let sess = AuthSession::issue(secret, "owner-1", "sess-coupled-1", 1, 100);
    let mut tel = HardenedSessionTelemetry::new(secret, perms.clone());
    tel.register_session(sess.clone());
    let owner_ok = perms.check("owner-1", Capability::MachineConfigure)
        && tel.read_private_telemetry("owner-1", "sess-coupled-1", &sess.token_mac).is_ok();
    let spoof_denied = tel.read_private_telemetry("owner-1", "sess-coupled-1", "forged_mac").is_err();

    // 2. World seam + hardened cumulative LOCAL_EDIT cap
    let pot04 = run_pot04_boundary_scenario(&item_ids, &c_rep.canonical_sha256);
    let mut edit_map = HardenedLocalEditMap::new(1);
    edit_map.apply_edit(256, 128, -1200)?;
    let cum_rejected = edit_map.apply_edit(256, 128, -1000).is_err();
    let seam_mismatches = edit_map.seam_mismatch_count();

    // 3. Power + canonical industry chain -> InventoryLedger (produces 2 component.mechanical_parts)
    let mut grid = PowerGraph::new();
    grid.add_node(PowerNode { id: "gen-r0".into(), spec: PowerNodeKind::Generator { capacity_kw: 10 } }).map_err(|e| e.message)?;
    grid.add_node(PowerNode { id: "ext-r0".into(), spec: PowerNodeKind::Consumer { demand_kw: 2, priority_tier: 1 } }).map_err(|e| e.message)?;
    grid.add_node(PowerNode { id: "asm-r1".into(), spec: PowerNodeKind::Consumer { demand_kw: 4, priority_tier: 2 } }).map_err(|e| e.message)?;
    grid.add_edge("gen-r0", "ext-r0").map_err(|e| e.message)?;
    grid.add_edge("gen-r0", "asm-r1").map_err(|e| e.message)?;
    let comps = grid.ensure_components().map_err(|e| e.message)?.to_vec();
    let alloc = allocate_component(&grid, &comps[0], SheddingPolicy::Priority);
    let alloc_map: BTreeMap<String, u64> = alloc.consumers.iter().map(|c| (c.node_id.clone(), c.supplied_kw)).collect();
    let mut fuel = FuelLedger::new("gen-r0", 5);
    fuel.register_job("ext-r0", 2);
    fuel.register_job("asm-r1", 4);
    fuel.step_active_ms(1, 50_000, &alloc_map).map_err(|e| e.message)?;
    if !fuel.invariant_conserved(5) {
        return Err("fuel_not_conserved".into());
    }

    let mut sched = EventScheduler::new();
    let mut ext = MachineInstance::new("ext-r0", MachineKind::Extractor, 8, 8);
    let mut belt_ore = BeltLane::new("belt-ore", BeltMode::Passive, 2, 8);
    let mut sml = MachineInstance::new("sml-r0", MachineKind::Smelter, 16, 8);
    let mut belt_seam = BeltLane::new("belt-seam", BeltMode::Passive, 2, 8);
    let mut asm = MachineInstance::new("asm-r1", MachineKind::Assembler, 8, 8);
    let mut inv = InventoryLedger::from_catalog(&catalog);
    inv.add_container(Container::new("staging", CapacityModel::Slots, 8, 100_000, 100_000));
    inv.add_container(Container::new("r0_export", CapacityModel::Slots, 8, 100_000, 100_000));

    sml.deposit_input("resource.coal", 1).map_err(|e| e.message)?;
    for i in 1..=4u64 {
        let ev = ext.start_job(&mut sched, &format!("c-ext-{}", i), "extract.iron_ore", &BTreeMap::new(), (i - 1) * 3000, 3000).map_err(|e| e.message)?;
        ext.handle_completion(&ev, &BTreeMap::from([("resource.iron_ore".to_string(), 1)])).map_err(|e| e.message)?;
        ext.withdraw_output("resource.iron_ore", 1).map_err(|e| e.message)?;
        belt_ore.push_item("resource.iron_ore", 1, i * 3000).map_err(|e| e.message)?;
    }
    while let Some(s) = belt_ore.pop_ready(30_000, false) {
        sml.deposit_input(&s.item_id, s.qty).map_err(|e| e.message)?;
    }
    let ev_sml = sml.start_job(&mut sched, "c-sml-1", "recipe.iron_ingot", &BTreeMap::from([("resource.iron_ore".to_string(), 4), ("resource.coal".to_string(), 1)]), 15_000, 20_000).map_err(|e| e.message)?;
    sml.handle_completion(&ev_sml, &BTreeMap::from([("material.iron_ingot".to_string(), 4)])).map_err(|e| e.message)?;
    sml.withdraw_output("material.iron_ingot", 4).map_err(|e| e.message)?;
    belt_seam.push_item("material.iron_ingot", 4, 35_000).map_err(|e| e.message)?;
    while let Some(s) = belt_seam.pop_ready(50_000, false) {
        asm.deposit_input(&s.item_id, s.qty).map_err(|e| e.message)?;
    }
    let mut parts_produced = 0u64;
    for i in 1..=2u64 {
        let ev_a = asm.start_job(&mut sched, &format!("c-asm-{}", i), "recipe.mechanical_parts", &BTreeMap::from([("material.iron_ingot".to_string(), 2)]), 36_000 + (i - 1) * 6_000, 6_000).map_err(|e| e.message)?;
        asm.handle_completion(&ev_a, &BTreeMap::from([("component.mechanical_parts".to_string(), 1)])).map_err(|e| e.message)?;
        asm.withdraw_output("component.mechanical_parts", 1).map_err(|e| e.message)?;
        inv.mint_from_source("staging", "component.mechanical_parts", 1, Unit::Item).map_err(|e| e.code)?;
        let rid = format!("c-res-{}", i);
        inv.reserve(ReservationRequest {
            op_id: rid.clone(),
            source_id: "staging".into(),
            sink_id: "r0_export".into(),
            lines: vec![TransferLine { item_id: "component.mechanical_parts".into(), qty: 1, unit: Unit::Item }],
        }).map_err(|e| e.code)?;
        inv.commit(&rid).map_err(|e| e.code)?;
        parts_produced += 1;
    }

    // 4. Persist EXACT produced quantity via REGION_SHARDED_WAL and recover from disk
    let p_dir = work_dir.join("persisted_coupled");
    std::fs::create_dir_all(&p_dir).map_err(|e| e.to_string())?;
    let mut p_state = PersistedWorldState::initial(EXPECTED_CATALOG_SHA256);
    let mut prev = GENESIS_PREV_HASH.to_string();
    let mut seq = 0u64;
    write_snapshot(&p_dir.join("snapshot.json"), &SnapshotEnvelope::seal(p_state.clone(), 0, GENESIS_PREV_HASH)).map_err(|e| e.message)?;
    let op = WorldOp::new(
        "tx:coupled:parts",
        DurabilityClass::Critical,
        "reg:0_0",
        OpKind::HandoffEscrow,
        "r0_export:component.mechanical_parts",
        parts_produced,
        0,
    );
    commit_op(StorageLayout::RegionShardedWal, &p_dir, &mut p_state, &mut prev, &mut seq, op, true).map_err(|e| e.message)?;
    let (recovered_state, _) = recover_layout(StorageLayout::RegionShardedWal, &p_dir).map_err(|e| e.message)?;
    let persisted_qty = recovered_state
        .conveyor_buffers
        .get("r0_export:component.mechanical_parts")
        .copied()
        .unwrap_or(0);

    // 5. Feed EXACT recovered quantity into hardened escrow transfer across R(0,0)->R(1,0)
    let e_dir = work_dir.join("escrow_coupled");
    let item_id = "component.mechanical_parts";
    run_hardened_escrow_crash_step(&e_dir, "between_wal_and_state_write_transit", false, "tx:coupled:escrow", item_id, persisted_qty, persisted_qty)
        .map_err(|e| e.message)?;
    let esc_rec = recover_escrow_hardened(&e_dir, persisted_qty).map_err(|e| e.message)?;

    // 6. Hardened authority lifecycle + cross-process lock + dormant differentiation
    let lock_dir = work_dir.join("locks");
    let _lk = acquire_region_lock(&lock_dir, "reg:0_0").map_err(|e| e.message)?;
    let lock_denied = acquire_region_lock(&lock_dir, "reg:0_0").is_err();
    drop(_lk);

    let auth_fp = work_dir.join("auth.json");
    let mut auth = HardenedAuthorityStore::new();
    let e1 = auth.load_region("reg:0_0", "node-a", EXPECTED_CATALOG_SHA256, GENERATOR_VERSION).map_err(|e| e.message)?;
    let p1_denied = auth.transition_state("reg:0_0", e1, "p1", AuthorityState::Dormant).is_err();
    auth.begin_handoff("reg:0_0", e1, "system").map_err(|e| e.message)?;
    let dup_handoff_denied = auth.load_region("reg:0_0", "node-b", EXPECTED_CATALOG_SHA256, GENERATOR_VERSION).is_err();
    let e2 = auth.complete_handoff("reg:0_0", e1, "node-b", "system").map_err(|e| e.message)?;
    auth.transition_state("reg:0_0", e2, "system", AuthorityState::Saving).map_err(|e| e.message)?;
    auth.transition_state("reg:0_0", e2, "system", AuthorityState::Unloaded).map_err(|e| e.message)?;
    auth.save_to_file(&auth_fp).map_err(|e| e.message)?;
    let mut auth2 = HardenedAuthorityStore::load_from_file(&auth_fp).map_err(|e| e.message)?;
    let e3 = auth2.load_region("reg:0_0", "node-c", EXPECTED_CATALOG_SHA256, GENERATOR_VERSION).map_err(|e| e.message)?;

    let dorm = run_hardened_dormant_comparison();

    let all_ok = owner_ok
        && spoof_denied
        && pot04.verdict == "PASS"
        && cum_rejected
        && seam_mismatches == 0
        && inv.all_conserved()
        && persisted_qty == 2
        && esc_rec.dest_qty == 2
        && esc_rec.conserved
        && !esc_rec.orphaned_escrow
        && !esc_rec.double_settlement
        && e3 > e2 && e2 > e1
        && p1_denied
        && dup_handoff_denied
        && lock_denied
        && dorm.all_conserved
        && dorm.distinct_step_counts_at_86400;

    let mut report = CoupledChainReport {
        schema_version: "1.0".into(),
        canonical_catalog_sha256: c_rep.canonical_sha256,
        telemetry_spoof_denied: spoof_denied,
        telemetry_owner_allowed: owner_ok,
        mechanical_parts_produced: parts_produced,
        inventory_conserved: inv.all_conserved(),
        persisted_parts_recovered: persisted_qty,
        escrow_item_id: item_id.into(),
        escrow_qty_transferred: esc_rec.dest_qty,
        escrow_conserved: esc_rec.conserved,
        escrow_orphaned: esc_rec.orphaned_escrow,
        authority_e1: e1,
        authority_e2: e2,
        authority_e3_after_restart: e3,
        authority_p1_denied: p1_denied,
        authority_handoff_dupload_denied: dup_handoff_denied,
        cross_process_lock_denied: lock_denied,
        cumulative_edit_cap_rejected: cum_rejected,
        terrain_seam_mismatches: seam_mismatches,
        dormant_distinct_steps_at_86400: dorm.distinct_step_counts_at_86400,
        all_invariants_passed: all_ok,
        report_digest_sha256: String::new(),
    };
    report.report_digest_sha256 = sha256_hex(&serde_json::to_vec(&report).unwrap_or_default());
    Ok(report)
}
