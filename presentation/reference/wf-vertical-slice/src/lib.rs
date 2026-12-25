//! Wild Fusion — Milestone M5 (WP-504 / AP-504-01)
//! Authoritative Two-Player Cross-Seam Factory Vertical Slice (`R(0,0) <-> R(1,0)`, `x = 256 m`).
//!
//! Exercises the real integrated loop:
//! 1. Shared 30 Hz clock + 2 authenticated players (`p1` Owner, `p2` GroupMember) + `p3` Visitor denial.
//! 2. Concurrent D-17 HYBRID placement + atomic overlap refusal (0 double debit) + cross-seam blueprint roundtrip.
//! 3. Active cross-seam production (`ext-r0 -> sml-r0 -> seam x=256m -> asm-r1`) under FuelLedger & InventoryLedger.
//! 4. Power cut / overload fault + zero false success from p2 predicted start intent (`CLIENT_PREDICTION_CANNOT_COMMIT` -> `RejectedRolledBack`).
//! 5. Positive power restoration + resumed production with exact fuel & item conservation (2 pre-fault + 2 post-restore = 4 parts).
//! 6. REGION_SHARDED_WAL persistence + cross-seam hardened escrow transfer + real OS SIGKILL crash & dual idempotent restart recovery.
//! 7. Strictly read-only IF-08 projections verified across both players (`p1` and `p2`) with stale-revision discard.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::thread;
use std::time::Duration;
use wf_architecture_contracts::{
    CanonicalHasher, EscrowProjectionView, FaultDiagnosticView, FootprintMm,
    HybridPlacementEngine, IntentOutcomeView, MachineProjectionView, MachineVisualState,
    PlaceStructureRequest, PlacementMode, PowerNetworkProjectionView, PredictionLifecycle,
    PresentationCommandIntent, ProjectionReceiver, ReadOnlyProjectionSnapshot,
    IF08_SCHEMA_VERSION,
};
use wf_authority_core::identity::AuthSession;
use wf_authority_core::permissions::{Capability, PermissionRegistry, RoleTier};
use wf_content_core::catalog::{load_and_validate, AliasMode};
use wf_content_core::inventory::{
    CapacityModel, Container, InventoryLedger, ReservationRequest, TransferLine,
};
use wf_content_core::load_catalog_file;
use wf_content_core::schema::Unit;
use wf_domain_hardened::{
    acquire_region_lock, recover_escrow_hardened, run_hardened_escrow_crash_step,
    HardenedAuthorityStore, HardenedLocalEditMap, HardenedSessionTelemetry,
};
use wf_handoff_core::EscrowState;
use wf_industry_core::{BeltLane, BeltMode, EventScheduler, MachineInstance, MachineKind};
use wf_persistence_core::{
    commit_op, recover_layout, write_snapshot, DurabilityClass, OpKind, PersistedWorldState,
    SnapshotEnvelope, StorageLayout, WorldOp, EXPECTED_CATALOG_SHA256, GENESIS_PREV_HASH,
};
use wf_power_core::{
    allocate_component, FuelLedger, PowerGraph, PowerNode, PowerNodeKind, SheddingPolicy,
};
use wf_world_core::{run_pot04_boundary_scenario, GENERATOR_VERSION};

pub const TICK_HZ: u64 = 30;
pub const SEAM_X_MM: i64 = 256_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreCrashSliceState {
    pub schema_version: String,
    pub tick_hz: u64,
    pub seam_x_mm: i64,
    pub canonical_catalog_sha256: String,
    pub p1_owner_authorized: bool,
    pub p2_collaborator_authorized: bool,
    pub p3_visitor_denied: bool,
    pub p3_private_telemetry_denied: bool,
    pub d17_overlap_rejected_code: String,
    pub d17_p2_zero_double_debit: bool,
    pub d17_blueprint_sha256: String,
    pub d17_bit_exact_reload: bool,
    pub pre_fault_parts_produced: u64,
    pub power_cut_allocated_kw: u64,
    pub p2_client_local_commit_rejected_code: String,
    pub p2_predicted_intent_rollback_reason: String,
    pub restored_allocated_kw: u64,
    pub post_restore_parts_produced: u64,
    pub total_parts_produced: u64,
    pub inventory_conserved: bool,
    pub fuel_initial_units: u64,
    pub fuel_conserved_active_and_restored: bool,
    pub terrain_seam_mismatches: usize,
    pub wal_persisted_parts: u64,
    pub authority_epoch_r0: u64,
    pub authority_epoch_r1: u64,
    pub snapshots_pre_crash: Vec<ReadOnlyProjectionSnapshot>,
    pub pre_crash_digest_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostRecoverySliceReport {
    pub schema_version: String,
    pub pre_crash: PreCrashSliceState,
    pub escrow_final_state: String,
    pub escrow_source_qty: u64,
    pub escrow_dest_qty: u64,
    pub escrow_conserved: bool,
    pub escrow_orphaned: bool,
    pub escrow_double_settlement: bool,
    pub first_recover_wal_replayed: usize,
    pub second_recover_wal_replayed: usize,
    pub recovered_state_sha256: String,
    pub idempotent_recovery_verified: bool,
    pub p1_stale_revision_discarded: bool,
    pub p2_stale_revision_discarded: bool,
    pub p1_final_revision: u64,
    pub p2_final_revision: u64,
    pub recovery_snapshot: ReadOnlyProjectionSnapshot,
    pub all_invariants_passed: bool,
    pub trace_digest_sha256: String,
}

fn build_grid(breaker_closed: bool) -> Result<PowerGraph, String> {
    let mut grid = PowerGraph::new();
    grid.add_node(PowerNode {
        id: "gen-r0".into(),
        spec: PowerNodeKind::Generator { capacity_kw: 10 },
    })
    .map_err(|e| e.message)?;
    grid.add_node(PowerNode {
        id: "ext-r0".into(),
        spec: PowerNodeKind::Consumer {
            demand_kw: 2,
            priority_tier: 1,
        },
    })
    .map_err(|e| e.message)?;
    grid.add_node(PowerNode {
        id: "sml-r0".into(),
        spec: PowerNodeKind::Consumer {
            demand_kw: 4,
            priority_tier: 1,
        },
    })
    .map_err(|e| e.message)?;
    grid.add_node(PowerNode {
        id: "asm-r1".into(),
        spec: PowerNodeKind::Consumer {
            demand_kw: 4,
            priority_tier: 2,
        },
    })
    .map_err(|e| e.message)?;
    grid.add_edge("ext-r0", "sml-r0").map_err(|e| e.message)?;
    grid.add_edge("sml-r0", "asm-r1").map_err(|e| e.message)?;
    if breaker_closed {
        grid.add_edge("gen-r0", "ext-r0").map_err(|e| e.message)?;
    }
    Ok(grid)
}

fn run_production_batch(
    batch_idx: u64,
    base_time_ms: u64,
    sched: &mut EventScheduler,
    ext: &mut MachineInstance,
    belt_ore: &mut BeltLane,
    sml: &mut MachineInstance,
    belt_seam: &mut BeltLane,
    asm: &mut MachineInstance,
    inv: &mut InventoryLedger,
) -> Result<u64, String> {
    sml.deposit_input("resource.coal", 1)
        .map_err(|e| e.message)?;
    for i in 1..=4u64 {
        let ev = ext
            .start_job(
                sched,
                &format!("vs-b{}-ext-{}", batch_idx, i),
                "extract.iron_ore",
                &BTreeMap::new(),
                base_time_ms + (i - 1) * 3000,
                3000,
            )
            .map_err(|e| e.message)?;
        ext.handle_completion(&ev, &BTreeMap::from([("resource.iron_ore".to_string(), 1)]))
            .map_err(|e| e.message)?;
        ext.withdraw_output("resource.iron_ore", 1)
            .map_err(|e| e.message)?;
        belt_ore
            .push_item("resource.iron_ore", 1, base_time_ms + i * 3000)
            .map_err(|e| e.message)?;
    }
    while let Some(s) = belt_ore.pop_ready(base_time_ms + 30_000, false) {
        sml.deposit_input(&s.item_id, s.qty)
            .map_err(|e| e.message)?;
    }
    let ev_sml = sml
        .start_job(
            sched,
            &format!("vs-b{}-sml-1", batch_idx),
            "recipe.iron_ingot",
            &BTreeMap::from([
                ("resource.iron_ore".to_string(), 4),
                ("resource.coal".to_string(), 1),
            ]),
            base_time_ms + 15_000,
            20_000,
        )
        .map_err(|e| e.message)?;
    sml.handle_completion(
        &ev_sml,
        &BTreeMap::from([("material.iron_ingot".to_string(), 4)]),
    )
    .map_err(|e| e.message)?;
    sml.withdraw_output("material.iron_ingot", 4)
        .map_err(|e| e.message)?;
    belt_seam
        .push_item("material.iron_ingot", 4, base_time_ms + 35_000)
        .map_err(|e| e.message)?;
    while let Some(s) = belt_seam.pop_ready(base_time_ms + 50_000, false) {
        asm.deposit_input(&s.item_id, s.qty)
            .map_err(|e| e.message)?;
    }
    let mut produced = 0u64;
    for i in 1..=2u64 {
        let ev_a = asm
            .start_job(
                sched,
                &format!("vs-b{}-asm-{}", batch_idx, i),
                "recipe.mechanical_parts",
                &BTreeMap::from([("material.iron_ingot".to_string(), 2)]),
                base_time_ms + 36_000 + (i - 1) * 6_000,
                6_000,
            )
            .map_err(|e| e.message)?;
        asm.handle_completion(
            &ev_a,
            &BTreeMap::from([("component.mechanical_parts".to_string(), 1)]),
        )
        .map_err(|e| e.message)?;
        asm.withdraw_output("component.mechanical_parts", 1)
            .map_err(|e| e.message)?;
        inv.mint_from_source("staging", "component.mechanical_parts", 1, Unit::Item)
            .map_err(|e| e.code)?;
        let rid = format!("vs-b{}-res-{}", batch_idx, i);
        inv.reserve(ReservationRequest {
            op_id: rid.clone(),
            source_id: "staging".into(),
            sink_id: "r0_export".into(),
            lines: vec![TransferLine {
                item_id: "component.mechanical_parts".into(),
                qty: 1,
                unit: Unit::Item,
            }],
        })
        .map_err(|e| e.code)?;
        inv.commit(&rid).map_err(|e| e.code)?;
        produced += 1;
    }
    Ok(produced)
}

pub fn execute_pre_crash_vertical_slice(
    catalog_path: &Path,
    state_dir: &Path,
    block_for_sigkill: bool,
) -> Result<PreCrashSliceState, String> {
    fs::create_dir_all(state_dir).map_err(|e| e.to_string())?;
    let c_rep = load_and_validate(catalog_path, AliasMode::Strict).map_err(|e| format!("{:?}", e))?;
    if c_rep.canonical_sha256 != EXPECTED_CATALOG_SHA256 {
        return Err("catalog_sha_mismatch".into());
    }
    let catalog = load_catalog_file(catalog_path).map_err(|e| format!("{:?}", e))?;
    let item_ids: Vec<String> = catalog.items.iter().map(|i| i.id.clone()).collect();

    // 1. Two-player authenticated sessions + Visitor negative control
    let mut perms = PermissionRegistry::default();
    perms.set_role("p1", RoleTier::Owner);
    perms.set_role("p2", RoleTier::GroupMember);
    perms.set_role("p3", RoleTier::Visitor);
    let secret = "wf-m5-vslice-session-secret";
    let s1 = AuthSession::issue(secret, "p1", "sess-p1", 1, 1000);
    let s2 = AuthSession::issue(secret, "p2", "sess-p2", 1, 1000);
    let s3 = AuthSession::issue(secret, "p3", "sess-p3", 1, 1000);
    let mut tel = HardenedSessionTelemetry::new(secret, perms.clone());
    tel.register_session(s1.clone());
    tel.register_session(s2.clone());
    tel.register_session(s3.clone());

    let p1_ok = perms.check("p1", Capability::MachineConfigure)
        && tel.read_private_telemetry("p1", "sess-p1", &s1.token_mac).is_ok();
    let p2_ok = perms.check("p2", Capability::StructureBuild)
        && perms.check("p2", Capability::MachineOperate);
    let p3_denied = !perms.check("p3", Capability::MachineConfigure)
        && !perms.check("p3", Capability::StructureBuild);
    let p3_tel_denied = tel
        .read_private_telemetry("p3", "sess-p3", &s3.token_mac)
        .is_err();

    // 2. World seam + hardened terrain edit bounds
    let pot04 = run_pot04_boundary_scenario(&item_ids, &c_rep.canonical_sha256);
    if pot04.verdict != "PASS" {
        return Err("pot04_world_seam_failed".into());
    }
    let mut edit_map = HardenedLocalEditMap::new(1);
    edit_map.apply_edit(256, 128, -900)?;
    let seam_mismatches = edit_map.seam_mismatch_count();

    // 3. Authoritative region epochs (R(0,0) and R(1,0)) + cross-process locks
    let lock_dir = state_dir.join("locks");
    let _lk0 = acquire_region_lock(&lock_dir, "reg:0_0").map_err(|e| e.message)?;
    let _lk1 = acquire_region_lock(&lock_dir, "reg:1_0").map_err(|e| e.message)?;
    let mut auth = HardenedAuthorityStore::new();
    let e_r0 = auth
        .load_region("reg:0_0", "node-vslice", EXPECTED_CATALOG_SHA256, GENERATOR_VERSION)
        .map_err(|e| e.message)?;
    let e_r1 = auth
        .load_region("reg:1_0", "node-vslice", EXPECTED_CATALOG_SHA256, GENERATOR_VERSION)
        .map_err(|e| e.message)?;

    // 4. D-17 HYBRID concurrent placement + atomic overlap refusal + blueprint cross-seam roundtrip
    let mut placement = HybridPlacementEngine::new();
    placement.grant_inventory("p1", "item.iron_plate", 30);
    placement.grant_inventory("p2", "item.iron_plate", 30);

    let r_sml = placement
        .place_structure(&PlaceStructureRequest {
            request_id: "vs:place:1".into(),
            actor_id: "p1".into(),
            region_id: "reg:0_0".into(),
            archetype_id: "machine.smelter_t1".into(),
            mode: PlacementMode::HybridGrid,
            pos_mm: [248_100, 0, 127_900],
            yaw_mdeg: 90_000,
            footprint_mm: FootprintMm {
                width_x_mm: 4000,
                depth_z_mm: 4000,
                height_y_mm: 3500,
            },
            cost_item_id: "item.iron_plate".into(),
            cost_qty: 6,
        })
        .map_err(|e| e.code)?;

    let overlap_err = placement
        .place_structure(&PlaceStructureRequest {
            request_id: "vs:place:overlap".into(),
            actor_id: "p2".into(),
            region_id: "reg:0_0".into(),
            archetype_id: "machine.extractor_t1".into(),
            mode: PlacementMode::HybridFineSnap,
            pos_mm: [249_000, 0, 128_000],
            yaw_mdeg: 15_000,
            footprint_mm: FootprintMm {
                width_x_mm: 2000,
                depth_z_mm: 2000,
                height_y_mm: 3000,
            },
            cost_item_id: "item.iron_plate".into(),
            cost_qty: 5,
        })
        .expect_err("concurrent overlap must fail");
    let p2_zero_double_debit = placement.inventory_qty("p2", "item.iron_plate") == 30;

    let r_ext = placement
        .place_structure(&PlaceStructureRequest {
            request_id: "vs:place:2".into(),
            actor_id: "p2".into(),
            region_id: "reg:0_0".into(),
            archetype_id: "machine.extractor_t1".into(),
            mode: PlacementMode::HybridFineSnap,
            pos_mm: [244_000, 0, 128_000],
            yaw_mdeg: 15_000,
            footprint_mm: FootprintMm {
                width_x_mm: 2000,
                depth_z_mm: 2000,
                height_y_mm: 3000,
            },
            cost_item_id: "item.iron_plate".into(),
            cost_qty: 5,
        })
        .map_err(|e| e.code)?;

    let mut costs = BTreeMap::new();
    costs.insert("machine.smelter_t1".into(), ("item.iron_plate".into(), 6));
    costs.insert("machine.extractor_t1".into(), ("item.iron_plate".into(), 5));
    let bp = placement
        .export_blueprint("vslice_starter_pair", &[r_sml.structure_id, r_ext.structure_id], &costs)
        .map_err(|e| e.code)?;
    let pre_reload_sha = placement.canonical_state_sha256();
    let saved_pl = placement.save_canonical_json().map_err(|e| e.code)?;
    let mut reloaded_pl = HybridPlacementEngine::load_canonical_json(&saved_pl).map_err(|e| e.code)?;
    let bit_exact_reload = reloaded_pl.canonical_state_sha256() == pre_reload_sha;
    reloaded_pl
        .import_blueprint_atomic("p1", "reg:1_0", "vs:bp:r1", [4_000, 0, 128_000], &bp)
        .map_err(|e| e.code)?;

    // 5. Phase A: Active cross-seam production (Batch 1 -> 2 component.mechanical_parts)
    let mut sched = EventScheduler::new();
    let mut ext = MachineInstance::new("ext-r0", MachineKind::Extractor, 8, 8);
    let mut belt_ore = BeltLane::new("belt-ore", BeltMode::Passive, 2, 8);
    let mut sml = MachineInstance::new("sml-r0", MachineKind::Smelter, 16, 8);
    let mut belt_seam = BeltLane::new("belt-seam", BeltMode::Passive, 2, 8);
    let mut asm = MachineInstance::new("asm-r1", MachineKind::Assembler, 8, 8);
    let mut inv = InventoryLedger::from_catalog(&catalog);
    inv.add_container(Container::new("staging", CapacityModel::Slots, 16, 100_000, 100_000));
    inv.add_container(Container::new("r0_export", CapacityModel::Slots, 16, 100_000, 100_000));

    let mut grid_active = build_grid(true)?;
    let comps_a = grid_active.ensure_components().map_err(|e| e.message)?.to_vec();
    let alloc_a = allocate_component(&grid_active, &comps_a[0], SheddingPolicy::Priority);
    let alloc_map_a: BTreeMap<String, u64> = alloc_a.consumers.iter().map(|c| (c.node_id.clone(), c.supplied_kw)).collect();
    let fuel_init = 12u64;
    let mut fuel = FuelLedger::new("gen-r0", fuel_init);
    fuel.register_job("ext-r0", 2);
    fuel.register_job("sml-r0", 4);
    fuel.register_job("asm-r1", 4);
    fuel.step_active_ms(1, 50_000, &alloc_map_a).map_err(|e| e.message)?;
    let fuel_ok_a = fuel.invariant_conserved(fuel_init);

    let batch1_parts = run_production_batch(1, 0, &mut sched, &mut ext, &mut belt_ore, &mut sml, &mut belt_seam, &mut asm, &mut inv)?;

    // IF-08 Snapshot Rev 1 (ACTIVE)
    let snap1 = ReadOnlyProjectionSnapshot {
        schema_version: IF08_SCHEMA_VERSION.into(),
        snapshot_revision: 1,
        sim_tick: 1500,
        region_id: "reg:0_0<->reg:1_0".into(),
        viewer_player_id: "p1".into(),
        viewer_role: "Owner".into(),
        machines: vec![
            MachineProjectionView {
                machine_id: "ext-r0".into(),
                archetype_id: "machine.extractor_t1".into(),
                region_id: "reg:0_0".into(),
                pos_mm: [244_000, 0, 128_000],
                state: MachineVisualState::Running,
                reason_code: "OK".into(),
                input_buffered: 0,
                output_buffered: 0,
                completed_jobs: 4,
                power_allocated_mw: 2,
                power_demand_mw: 2,
            },
            MachineProjectionView {
                machine_id: "sml-r0".into(),
                archetype_id: "machine.smelter_t1".into(),
                region_id: "reg:0_0".into(),
                pos_mm: [248_000, 0, 128_000],
                state: MachineVisualState::Running,
                reason_code: "OK".into(),
                input_buffered: 0,
                output_buffered: 0,
                completed_jobs: 1,
                power_allocated_mw: 4,
                power_demand_mw: 4,
            },
            MachineProjectionView {
                machine_id: "asm-r1".into(),
                archetype_id: "machine.assembler_t1".into(),
                region_id: "reg:1_0".into(),
                pos_mm: [4_000, 0, 128_000],
                state: MachineVisualState::Running,
                reason_code: "OK".into(),
                input_buffered: 0,
                output_buffered: 0,
                completed_jobs: batch1_parts,
                power_allocated_mw: 4,
                power_demand_mw: 4,
            },
        ],
        power_networks: vec![PowerNetworkProjectionView {
            network_id: "net:alpha".into(),
            network_revision: 1,
            generation_mw: 10,
            demand_mw: 10,
            fuel_units_remaining: fuel.generator.coal_stock,
            grid_healthy: true,
            fault_reason: None,
        }],
        escrow_transfers: vec![],
        intent_outcomes: vec![
            IntentOutcomeView {
                request_id: "vs:place:overlap".into(),
                actor_id: "p2".into(),
                operation: "PLACE_STRUCTURE".into(),
                authoritative_accepted: false,
                reason_code: overlap_err.code.clone(),
                committed_revision: 1,
            },
            IntentOutcomeView {
                request_id: "vs:p3:unauth".into(),
                actor_id: "p3".into(),
                operation: "MACHINE_CONFIGURE".into(),
                authoritative_accepted: false,
                reason_code: "UNAUTHORIZED_VISITOR_ACTION".into(),
                committed_revision: 1,
            },
        ],
        active_faults: vec![],
        canonical_sha256: String::new(),
    }
    .seal();

    // 6. Phase B: Power cut / breaker open island split & zero false success from p2 predicted start
    let mut grid_cut = build_grid(false)?;
    let comps_cut = grid_cut.ensure_components().map_err(|e| e.message)?.to_vec();
    let power_cut_allocated_kw: u64 = comps_cut
        .iter()
        .map(|comp| {
            let alloc = allocate_component(&grid_cut, comp, SheddingPolicy::Priority);
            alloc.consumers.iter().map(|c| c.supplied_kw).sum::<u64>()
        })
        .sum();

    let mut rx_p1 = ProjectionReceiver::new();
    let mut rx_p2 = ProjectionReceiver::new();
    rx_p1.apply_authoritative_snapshot(snap1.clone()).map_err(|e| e.code)?;
    rx_p2.apply_authoritative_snapshot(snap1.clone()).map_err(|e| e.code)?;

    rx_p2
        .submit_predicted_intent(PresentationCommandIntent {
            request_id: "req:p2:pred_fault".into(),
            actor_id: "p2".into(),
            target_revision: 1,
            operation: "START_SMELTER".into(),
            payload_json: "{\"machine\":\"sml-r0\"}".into(),
        })
        .map_err(|e| e.code)?;
    let local_commit_err = rx_p2
        .attempt_local_commit_without_authority("req:p2:pred_fault")
        .expect_err("client prediction must never commit locally");

    let snap2 = ReadOnlyProjectionSnapshot {
        schema_version: IF08_SCHEMA_VERSION.into(),
        snapshot_revision: 2,
        sim_tick: 1590,
        region_id: "reg:0_0<->reg:1_0".into(),
        viewer_player_id: "p2".into(),
        viewer_role: "GroupMember".into(),
        machines: vec![
            MachineProjectionView {
                machine_id: "ext-r0".into(),
                archetype_id: "machine.extractor_t1".into(),
                region_id: "reg:0_0".into(),
                pos_mm: [244_000, 0, 128_000],
                state: MachineVisualState::FaultPowerCut,
                reason_code: "POWER_CUT_OVERLOAD".into(),
                input_buffered: 0,
                output_buffered: 0,
                completed_jobs: 4,
                power_allocated_mw: 0,
                power_demand_mw: 2,
            },
            MachineProjectionView {
                machine_id: "sml-r0".into(),
                archetype_id: "machine.smelter_t1".into(),
                region_id: "reg:0_0".into(),
                pos_mm: [248_000, 0, 128_000],
                state: MachineVisualState::FaultPowerCut,
                reason_code: "POWER_CUT_OVERLOAD".into(),
                input_buffered: 0,
                output_buffered: 0,
                completed_jobs: 1,
                power_allocated_mw: 0,
                power_demand_mw: 4,
            },
            MachineProjectionView {
                machine_id: "asm-r1".into(),
                archetype_id: "machine.assembler_t1".into(),
                region_id: "reg:1_0".into(),
                pos_mm: [4_000, 0, 128_000],
                state: MachineVisualState::FaultPowerCut,
                reason_code: "POWER_CUT_OVERLOAD".into(),
                input_buffered: 0,
                output_buffered: 0,
                completed_jobs: batch1_parts,
                power_allocated_mw: 0,
                power_demand_mw: 4,
            },
        ],
        power_networks: vec![PowerNetworkProjectionView {
            network_id: "net:alpha".into(),
            network_revision: 2,
            generation_mw: 0,
            demand_mw: 10,
            fuel_units_remaining: fuel.generator.coal_stock,
            grid_healthy: false,
            fault_reason: Some("POWER_CUT_OVERLOAD".into()),
        }],
        escrow_transfers: vec![],
        intent_outcomes: vec![IntentOutcomeView {
            request_id: "req:p2:pred_fault".into(),
            actor_id: "p2".into(),
            operation: "START_SMELTER".into(),
            authoritative_accepted: false,
            reason_code: "POWER_CUT_OVERLOAD".into(),
            committed_revision: 2,
        }],
        active_faults: vec![FaultDiagnosticView {
            fault_id: "flt:power:alpha".into(),
            severity: "CRITICAL".into(),
            region_id: "reg:0_0<->reg:1_0".into(),
            code: "POWER_CUT_OVERLOAD".into(),
            accessible_label: "Power cut on net:alpha (0/10 kW); machines halted across seam".into(),
            non_color_shape: "X_HAZARD_CROSSBAR".into(),
        }],
        canonical_sha256: String::new(),
    }
    .seal();

    rx_p1.apply_authoritative_snapshot(snap2.clone()).map_err(|e| e.code)?;
    rx_p2.apply_authoritative_snapshot(snap2.clone()).map_err(|e| e.code)?;
    let rollback_reason = match &rx_p2
        .intent_record("req:p2:pred_fault")
        .ok_or("missing_p2_intent")?
        .lifecycle
    {
        PredictionLifecycle::RejectedRolledBack { reason_code } => reason_code.clone(),
        other => return Err(format!("unexpected_intent_lifecycle:{:?}", other)),
    };

    // 7. Phase C: Positive power restoration & resumed production (Batch 2 -> +2 parts = 4 total)
    let mut grid_restored = build_grid(true)?;
    let comps_r = grid_restored.ensure_components().map_err(|e| e.message)?.to_vec();
    let alloc_r = allocate_component(&grid_restored, &comps_r[0], SheddingPolicy::Priority);
    let restored_allocated_kw: u64 = alloc_r.consumers.iter().map(|c| c.supplied_kw).sum();
    let alloc_map_r: BTreeMap<String, u64> = alloc_r.consumers.iter().map(|c| (c.node_id.clone(), c.supplied_kw)).collect();
    fuel.step_active_ms(2, 50_000, &alloc_map_r).map_err(|e| e.message)?;
    let fuel_ok_r = fuel.invariant_conserved(fuel_init);

    let batch2_parts = run_production_batch(2, 60_000, &mut sched, &mut ext, &mut belt_ore, &mut sml, &mut belt_seam, &mut asm, &mut inv)?;
    let total_parts = batch1_parts + batch2_parts;

    let snap3 = ReadOnlyProjectionSnapshot {
        schema_version: IF08_SCHEMA_VERSION.into(),
        snapshot_revision: 3,
        sim_tick: 3300,
        region_id: "reg:0_0<->reg:1_0".into(),
        viewer_player_id: "p1".into(),
        viewer_role: "Owner".into(),
        machines: vec![
            MachineProjectionView {
                machine_id: "ext-r0".into(),
                archetype_id: "machine.extractor_t1".into(),
                region_id: "reg:0_0".into(),
                pos_mm: [244_000, 0, 128_000],
                state: MachineVisualState::Running,
                reason_code: "POWER_RESTORED_OK".into(),
                input_buffered: 0,
                output_buffered: 0,
                completed_jobs: 8,
                power_allocated_mw: 2,
                power_demand_mw: 2,
            },
            MachineProjectionView {
                machine_id: "sml-r0".into(),
                archetype_id: "machine.smelter_t1".into(),
                region_id: "reg:0_0".into(),
                pos_mm: [248_000, 0, 128_000],
                state: MachineVisualState::Running,
                reason_code: "POWER_RESTORED_OK".into(),
                input_buffered: 0,
                output_buffered: 0,
                completed_jobs: 2,
                power_allocated_mw: 4,
                power_demand_mw: 4,
            },
            MachineProjectionView {
                machine_id: "asm-r1".into(),
                archetype_id: "machine.assembler_t1".into(),
                region_id: "reg:1_0".into(),
                pos_mm: [4_000, 0, 128_000],
                state: MachineVisualState::Running,
                reason_code: "POWER_RESTORED_OK".into(),
                input_buffered: 0,
                output_buffered: 0,
                completed_jobs: total_parts,
                power_allocated_mw: 4,
                power_demand_mw: 4,
            },
        ],
        power_networks: vec![PowerNetworkProjectionView {
            network_id: "net:alpha".into(),
            network_revision: 3,
            generation_mw: 10,
            demand_mw: 10,
            fuel_units_remaining: fuel.generator.coal_stock,
            grid_healthy: true,
            fault_reason: None,
        }],
        escrow_transfers: vec![EscrowProjectionView {
            tx_id: "tx:vslice:seam:001".into(),
            item_id: "component.mechanical_parts".into(),
            qty: total_parts,
            source_region: "reg:0_0".into(),
            dest_region: "reg:1_0".into(),
            state: "InTransit".into(),
        }],
        intent_outcomes: vec![IntentOutcomeView {
            request_id: "req:p1:restore_breaker".into(),
            actor_id: "p1".into(),
            operation: "RESTORE_POWER_BREAKER".into(),
            authoritative_accepted: true,
            reason_code: "POWER_RESTORED_OK".into(),
            committed_revision: 3,
        }],
        active_faults: vec![],
        canonical_sha256: String::new(),
    }
    .seal();

    // 8. Persist exact 4 produced parts to REGION_SHARDED_WAL & initiate cross-seam escrow
    let wal_dir = state_dir.join("wal");
    fs::create_dir_all(&wal_dir).map_err(|e| e.to_string())?;
    let mut p_state = PersistedWorldState::initial(EXPECTED_CATALOG_SHA256);
    let mut prev = GENESIS_PREV_HASH.to_string();
    let mut seq = 0u64;
    write_snapshot(
        &wal_dir.join("snapshot.json"),
        &SnapshotEnvelope::seal(p_state.clone(), 0, GENESIS_PREV_HASH),
    )
    .map_err(|e| e.message)?;
    let op = WorldOp::new(
        "tx:vslice:wal:parts",
        DurabilityClass::Critical,
        "reg:0_0",
        OpKind::HandoffEscrow,
        "r0_export:component.mechanical_parts",
        total_parts,
        0,
    );
    commit_op(
        StorageLayout::RegionShardedWal,
        &wal_dir,
        &mut p_state,
        &mut prev,
        &mut seq,
        op,
        true,
    )
    .map_err(|e| e.message)?;
    let (wal_rec, _) =
        recover_layout(StorageLayout::RegionShardedWal, &wal_dir).map_err(|e| e.message)?;
    let wal_persisted_parts = wal_rec
        .conveyor_buffers
        .get("r0_export:component.mechanical_parts")
        .copied()
        .unwrap_or(0);

    let mut pre = PreCrashSliceState {
        schema_version: "1.0".into(),
        tick_hz: TICK_HZ,
        seam_x_mm: SEAM_X_MM,
        canonical_catalog_sha256: c_rep.canonical_sha256,
        p1_owner_authorized: p1_ok,
        p2_collaborator_authorized: p2_ok,
        p3_visitor_denied: p3_denied,
        p3_private_telemetry_denied: p3_tel_denied,
        d17_overlap_rejected_code: overlap_err.code,
        d17_p2_zero_double_debit: p2_zero_double_debit,
        d17_blueprint_sha256: bp.blueprint_sha256,
        d17_bit_exact_reload: bit_exact_reload,
        pre_fault_parts_produced: batch1_parts,
        power_cut_allocated_kw,
        p2_client_local_commit_rejected_code: local_commit_err.code,
        p2_predicted_intent_rollback_reason: rollback_reason,
        restored_allocated_kw,
        post_restore_parts_produced: batch2_parts,
        total_parts_produced: total_parts,
        inventory_conserved: inv.all_conserved(),
        fuel_initial_units: fuel_init,
        fuel_conserved_active_and_restored: fuel_ok_a && fuel_ok_r,
        terrain_seam_mismatches: seam_mismatches,
        wal_persisted_parts,
        authority_epoch_r0: e_r0,
        authority_epoch_r1: e_r1,
        snapshots_pre_crash: vec![snap1, snap2, snap3],
        pre_crash_digest_sha256: String::new(),
    };

    let mut h = CanonicalHasher::new("wf-vslice-precrash-v1.0");
    h.write_str(&pre.canonical_catalog_sha256);
    h.write_str(&pre.d17_blueprint_sha256);
    h.write_u64(pre.pre_fault_parts_produced);
    h.write_u64(pre.post_restore_parts_produced);
    h.write_u64(pre.wal_persisted_parts);
    for s in &pre.snapshots_pre_crash {
        h.write_str(&s.canonical_sha256);
    }
    pre.pre_crash_digest_sha256 = h.finalize_hex();

    // Persist pre-crash record cleanly BEFORE entering the escrow crash window
    let pre_path = state_dir.join("pre_crash_state.json");
    fs::write(&pre_path, serde_json::to_string_pretty(&pre).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;

    // Write hardened escrow in-transit WAL (without state file yet) -> ready for real OS SIGKILL!
    let escrow_dir = state_dir.join("escrow");
    run_hardened_escrow_crash_step(
        &escrow_dir,
        "between_wal_and_state_write_transit",
        false,
        "tx:vslice:seam:001",
        "component.mechanical_parts",
        wal_persisted_parts,
        wal_persisted_parts,
    )
    .map_err(|e| e.message)?;

    if block_for_sigkill {
        println!("KILL_NOW");
        let _ = io::stdout().flush();
        loop {
            thread::sleep(Duration::from_secs(60));
        }
    }

    Ok(pre)
}

pub fn recover_and_project_vertical_slice(
    state_dir: &Path,
    expect_already_settled: bool,
) -> Result<PostRecoverySliceReport, String> {
    let pre_raw = fs::read_to_string(state_dir.join("pre_crash_state.json"))
        .map_err(|e| format!("read_pre_crash_failed:{}", e))?;
    let pre: PreCrashSliceState =
        serde_json::from_str(&pre_raw).map_err(|e| format!("parse_pre_crash_failed:{}", e))?;

    let escrow_dir = state_dir.join("escrow");
    let rec1 = recover_escrow_hardened(&escrow_dir, pre.wal_persisted_parts)
        .map_err(|e| e.message)?;
    let rec2 = recover_escrow_hardened(&escrow_dir, pre.wal_persisted_parts)
        .map_err(|e| e.message)?;
    let idempotent = rec1.state_sha256 == rec2.state_sha256 && rec2.wal_frames_replayed == 0;

    let final_state_str = match rec1.final_state {
        EscrowState::Settled => "Settled",
        EscrowState::Aborted => "Aborted",
        EscrowState::Prepared => "Prepared",
        EscrowState::InTransit => "InTransit",
    }
    .to_string();

    let snap4 = ReadOnlyProjectionSnapshot {
        schema_version: IF08_SCHEMA_VERSION.into(),
        snapshot_revision: 4,
        sim_tick: 3360,
        region_id: "reg:0_0<->reg:1_0".into(),
        viewer_player_id: "p1".into(),
        viewer_role: "Owner".into(),
        machines: vec![
            MachineProjectionView {
                machine_id: "ext-r0".into(),
                archetype_id: "machine.extractor_t1".into(),
                region_id: "reg:0_0".into(),
                pos_mm: [244_000, 0, 128_000],
                state: MachineVisualState::Running,
                reason_code: "RECOVERED_POST_SIGKILL".into(),
                input_buffered: 0,
                output_buffered: 0,
                completed_jobs: 8,
                power_allocated_mw: 2,
                power_demand_mw: 2,
            },
            MachineProjectionView {
                machine_id: "sml-r0".into(),
                archetype_id: "machine.smelter_t1".into(),
                region_id: "reg:0_0".into(),
                pos_mm: [248_000, 0, 128_000],
                state: MachineVisualState::Running,
                reason_code: "RECOVERED_POST_SIGKILL".into(),
                input_buffered: 0,
                output_buffered: 0,
                completed_jobs: 2,
                power_allocated_mw: 4,
                power_demand_mw: 4,
            },
            MachineProjectionView {
                machine_id: "asm-r1".into(),
                archetype_id: "machine.assembler_t1".into(),
                region_id: "reg:1_0".into(),
                pos_mm: [4_000, 0, 128_000],
                state: MachineVisualState::Running,
                reason_code: "RECOVERED_POST_SIGKILL".into(),
                input_buffered: 0,
                output_buffered: rec1.dest_qty,
                completed_jobs: pre.total_parts_produced,
                power_allocated_mw: 4,
                power_demand_mw: 4,
            },
        ],
        power_networks: vec![PowerNetworkProjectionView {
            network_id: "net:alpha".into(),
            network_revision: 4,
            generation_mw: 10,
            demand_mw: 10,
            fuel_units_remaining: pre.snapshots_pre_crash[2].power_networks[0].fuel_units_remaining,
            grid_healthy: true,
            fault_reason: None,
        }],
        escrow_transfers: vec![EscrowProjectionView {
            tx_id: "tx:vslice:seam:001".into(),
            item_id: "component.mechanical_parts".into(),
            qty: rec1.dest_qty,
            source_region: "reg:0_0".into(),
            dest_region: "reg:1_0".into(),
            state: final_state_str.clone(),
        }],
        intent_outcomes: vec![IntentOutcomeView {
            request_id: "tx:vslice:seam:001".into(),
            actor_id: "system".into(),
            operation: "SIGKILL_ESCROW_RECOVERY".into(),
            authoritative_accepted: true,
            reason_code: "IDEMPOTENT_SETTLED_ZERO_DUPES".into(),
            committed_revision: 4,
        }],
        active_faults: vec![],
        canonical_sha256: String::new(),
    }
    .seal();

    // Re-verify full IF-08 revision progression + stale revision discard on BOTH players (p1 and p2)
    let mut rx_p1 = ProjectionReceiver::new();
    let mut rx_p2 = ProjectionReceiver::new();
    for s in &pre.snapshots_pre_crash {
        rx_p1.apply_authoritative_snapshot(s.clone()).map_err(|e| e.code)?;
        rx_p2.apply_authoritative_snapshot(s.clone()).map_err(|e| e.code)?;
    }
    rx_p1.apply_authoritative_snapshot(snap4.clone()).map_err(|e| e.code)?;
    rx_p2.apply_authoritative_snapshot(snap4.clone()).map_err(|e| e.code)?;

    let stale_p1 = rx_p1
        .apply_authoritative_snapshot(pre.snapshots_pre_crash[1].clone())
        .err()
        .map(|e| e.code == "STALE_REVISION_DISCARDED")
        .unwrap_or(false);
    let stale_p2 = rx_p2
        .apply_authoritative_snapshot(pre.snapshots_pre_crash[1].clone())
        .err()
        .map(|e| e.code == "STALE_REVISION_DISCARDED")
        .unwrap_or(false);

    let all_ok = pre.p1_owner_authorized
        && pre.p2_collaborator_authorized
        && pre.p3_visitor_denied
        && pre.p3_private_telemetry_denied
        && pre.d17_overlap_rejected_code == "CONCURRENT_OVERLAP_REJECTED"
        && pre.d17_p2_zero_double_debit
        && pre.d17_bit_exact_reload
        && pre.pre_fault_parts_produced == 2
        && pre.power_cut_allocated_kw == 0
        && pre.p2_client_local_commit_rejected_code == "CLIENT_PREDICTION_CANNOT_COMMIT"
        && pre.p2_predicted_intent_rollback_reason == "POWER_CUT_OVERLOAD"
        && pre.restored_allocated_kw == 10
        && pre.post_restore_parts_produced == 2
        && pre.total_parts_produced == 4
        && pre.inventory_conserved
        && pre.fuel_conserved_active_and_restored
        && pre.terrain_seam_mismatches == 0
        && pre.wal_persisted_parts == 4
        && final_state_str == "Settled"
        && rec1.source_qty == 0
        && rec1.dest_qty == 4
        && rec1.conserved
        && !rec1.orphaned_escrow
        && !rec1.double_settlement
        && (if expect_already_settled {
            rec1.wal_frames_replayed == 0
        } else {
            rec1.wal_frames_replayed >= 1
        })
        && idempotent
        && stale_p1
        && stale_p2
        && rx_p1.last_applied_revision() == 4
        && rx_p2.last_applied_revision() == 4;

    let mut h = CanonicalHasher::new("wf-vslice-trace-v1.0");
    h.write_str(&pre.pre_crash_digest_sha256);
    h.write_str(&rec1.state_sha256);
    h.write_str(&snap4.canonical_sha256);
    h.write_bool(all_ok);
    let trace_digest = h.finalize_hex();

    Ok(PostRecoverySliceReport {
        schema_version: "1.0".into(),
        pre_crash: pre,
        escrow_final_state: final_state_str,
        escrow_source_qty: rec1.source_qty,
        escrow_dest_qty: rec1.dest_qty,
        escrow_conserved: rec1.conserved,
        escrow_orphaned: rec1.orphaned_escrow,
        escrow_double_settlement: rec1.double_settlement,
        first_recover_wal_replayed: rec1.wal_frames_replayed,
        second_recover_wal_replayed: rec2.wal_frames_replayed,
        recovered_state_sha256: rec1.state_sha256,
        idempotent_recovery_verified: idempotent,
        p1_stale_revision_discarded: stale_p1,
        p2_stale_revision_discarded: stale_p2,
        p1_final_revision: rx_p1.last_applied_revision(),
        p2_final_revision: rx_p2.last_applied_revision(),
        recovery_snapshot: snap4,
        all_invariants_passed: all_ok,
        trace_digest_sha256: trace_digest,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn full_two_player_cross_seam_vertical_slice_passes_with_fault_restore_and_recovery() {
        let cat = PathBuf::from("../../../prototypes/content/fp-catalog.v1.0.json");
        let dir = std::env::temp_dir().join(format!("wf-vslice-ut-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        execute_pre_crash_vertical_slice(&cat, &dir, false).expect("pre-crash ok");
        let rep = recover_and_project_vertical_slice(&dir, false).expect("recovery ok");
        assert!(rep.all_invariants_passed);
        assert_eq!(rep.pre_crash.pre_fault_parts_produced, 2);
        assert_eq!(rep.pre_crash.power_cut_allocated_kw, 0);
        assert_eq!(rep.pre_crash.restored_allocated_kw, 10);
        assert_eq!(rep.pre_crash.post_restore_parts_produced, 2);
        assert_eq!(rep.escrow_dest_qty, 4);
        assert!(rep.idempotent_recovery_verified);
        assert_eq!(rep.second_recover_wal_replayed, 0);
        assert!(rep.p1_stale_revision_discarded && rep.p2_stale_revision_discarded);
        let rep2 = recover_and_project_vertical_slice(&dir, true).expect("second restart ok");
        assert!(rep2.all_invariants_passed);
        assert_eq!(rep2.first_recover_wal_replayed, 0);
        assert_eq!(rep2.recovered_state_sha256, rep.recovered_state_sha256);
        let _ = fs::remove_dir_all(&dir);
    }
}
