use serde::Serialize;
use std::collections::BTreeMap;
use std::env;
use std::process;
use wf_architecture_contracts::{
    FaultDiagnosticView, FootprintMm, HybridPlacementEngine, IntentOutcomeView,
    MachineProjectionView, MachineVisualState, PlaceStructureRequest, PlacementMode,
    PowerNetworkProjectionView, PredictionLifecycle, PresentationCommandIntent, ProjectionReceiver,
    ReadOnlyProjectionSnapshot, IF08_SCHEMA_VERSION,
};

#[derive(Serialize)]
struct If08ProbeReport {
    probe: &'static str,
    schema_version: &'static str,
    local_commit_rejected_code: String,
    bad_schema_rejected_code: String,
    tampered_digest_rejected_code: String,
    stale_revision_rejected_code: String,
    stale_discard_count: u64,
    predicted_rollback_reason: String,
    final_revision: u64,
    final_snapshot_sha256: String,
    all_passed: bool,
}

#[derive(Serialize)]
struct D17ProbeReport {
    probe: &'static str,
    selected_mode: &'static str,
    snapped_grid_pos_mm: [i64; 3],
    snapped_fine_pos_mm: [i64; 3],
    idempotent_replay_verified: bool,
    overlap_rejected_code: String,
    p2_balance_unchanged_after_overlap: bool,
    blueprint_sha256: String,
    pre_reload_state_sha256: String,
    post_reload_state_sha256: String,
    bit_exact_reload: bool,
    atomic_blueprint_rollback_verified: bool,
    all_passed: bool,
}

fn run_if08_probe() -> If08ProbeReport {
    let mut rx = ProjectionReceiver::new();
    let intent = PresentationCommandIntent {
        request_id: "req:fault:2".to_string(),
        actor_id: "p1".to_string(),
        target_revision: 1,
        operation: "START_SMELTER".to_string(),
        payload_json: "{\"machine\":\"m:smelter:01\"}".to_string(),
    };
    rx.submit_predicted_intent(intent).expect("submit intent");
    let local_err = rx
        .attempt_local_commit_without_authority("req:fault:2")
        .expect_err("must reject local commit");

    let snap1 = ReadOnlyProjectionSnapshot {
        schema_version: IF08_SCHEMA_VERSION.to_string(),
        snapshot_revision: 1,
        sim_tick: 30,
        region_id: "reg:0_0".to_string(),
        viewer_player_id: "p1".to_string(),
        viewer_role: "Owner".to_string(),
        machines: vec![MachineProjectionView {
            machine_id: "m:smelter:01".to_string(),
            archetype_id: "machine.smelter_t1".to_string(),
            region_id: "reg:0_0".to_string(),
            pos_mm: [248_000, 0, 128_000],
            state: MachineVisualState::Running,
            reason_code: "OK".to_string(),
            input_buffered: 8,
            output_buffered: 2,
            completed_jobs: 1,
            power_allocated_mw: 20,
            power_demand_mw: 20,
        }],
        power_networks: vec![PowerNetworkProjectionView {
            network_id: "net:alpha".to_string(),
            network_revision: 1,
            generation_mw: 40,
            demand_mw: 20,
            fuel_units_remaining: 20,
            grid_healthy: true,
            fault_reason: None,
        }],
        escrow_transfers: vec![],
        intent_outcomes: vec![],
        active_faults: vec![],
        canonical_sha256: String::new(),
    }
    .seal();

    let mut bad_schema = snap1.clone();
    bad_schema.schema_version = "9.9".to_string();
    bad_schema = bad_schema.seal();
    let bad_schema_err = rx
        .apply_authoritative_snapshot(bad_schema)
        .expect_err("bad schema rejected");

    let mut tampered = snap1.clone();
    tampered.sim_tick = 999;
    let tampered_err = rx
        .apply_authoritative_snapshot(tampered)
        .expect_err("tampered rejected");

    rx.apply_authoritative_snapshot(snap1.clone())
        .expect("rev 1 ok");
    let stale_err = rx
        .apply_authoritative_snapshot(snap1)
        .expect_err("stale rev rejected");

    let snap2 = ReadOnlyProjectionSnapshot {
        schema_version: IF08_SCHEMA_VERSION.to_string(),
        snapshot_revision: 2,
        sim_tick: 60,
        region_id: "reg:0_0".to_string(),
        viewer_player_id: "p1".to_string(),
        viewer_role: "Owner".to_string(),
        machines: vec![MachineProjectionView {
            machine_id: "m:smelter:01".to_string(),
            archetype_id: "machine.smelter_t1".to_string(),
            region_id: "reg:0_0".to_string(),
            pos_mm: [248_000, 0, 128_000],
            state: MachineVisualState::FaultPowerCut,
            reason_code: "POWER_CUT_OVERLOAD".to_string(),
            input_buffered: 8,
            output_buffered: 2,
            completed_jobs: 1,
            power_allocated_mw: 0,
            power_demand_mw: 20,
        }],
        power_networks: vec![PowerNetworkProjectionView {
            network_id: "net:alpha".to_string(),
            network_revision: 2,
            generation_mw: 0,
            demand_mw: 20,
            fuel_units_remaining: 20,
            grid_healthy: false,
            fault_reason: Some("POWER_CUT_OVERLOAD".to_string()),
        }],
        escrow_transfers: vec![],
        intent_outcomes: vec![IntentOutcomeView {
            request_id: "req:fault:2".to_string(),
            actor_id: "p1".to_string(),
            operation: "START_SMELTER".to_string(),
            authoritative_accepted: false,
            reason_code: "POWER_CUT_OVERLOAD".to_string(),
            committed_revision: 2,
        }],
        active_faults: vec![FaultDiagnosticView {
            fault_id: "flt:power:cut".to_string(),
            severity: "CRITICAL".to_string(),
            region_id: "reg:0_0".to_string(),
            code: "POWER_CUT_OVERLOAD".to_string(),
            accessible_label: "Power cut active on net:alpha".to_string(),
            non_color_shape: "TRIANGLE_EXCLAMATION".to_string(),
        }],
        canonical_sha256: String::new(),
    }
    .seal();

    rx.apply_authoritative_snapshot(snap2).expect("rev 2 ok");
    let rollback_reason = match &rx.intent_record("req:fault:2").expect("intent").lifecycle {
        PredictionLifecycle::RejectedRolledBack { reason_code } => reason_code.clone(),
        other => panic!("unexpected lifecycle {:?}", other),
    };

    let final_sha = rx
        .latest_snapshot()
        .expect("latest")
        .canonical_sha256
        .clone();
    let all_passed = local_err.code == "CLIENT_PREDICTION_CANNOT_COMMIT"
        && bad_schema_err.code == "SCHEMA_VERSION_INCOMPATIBLE"
        && tampered_err.code == "PROJECTION_DIGEST_MISMATCH"
        && stale_err.code == "STALE_REVISION_DISCARDED"
        && rx.stale_discard_count() == 1
        && rollback_reason == "POWER_CUT_OVERLOAD"
        && rx.last_applied_revision() == 2;

    If08ProbeReport {
        probe: "if08_read_only_projection",
        schema_version: IF08_SCHEMA_VERSION,
        local_commit_rejected_code: local_err.code,
        bad_schema_rejected_code: bad_schema_err.code,
        tampered_digest_rejected_code: tampered_err.code,
        stale_revision_rejected_code: stale_err.code,
        stale_discard_count: rx.stale_discard_count(),
        predicted_rollback_reason: rollback_reason,
        final_revision: rx.last_applied_revision(),
        final_snapshot_sha256: final_sha,
        all_passed,
    }
}

fn run_d17_probe() -> D17ProbeReport {
    let mut eng = HybridPlacementEngine::new();
    eng.grant_inventory("p1", "item.iron_plate", 30);
    eng.grant_inventory("p2", "item.iron_plate", 30);

    let req1 = PlaceStructureRequest {
        request_id: "d17:req:1".to_string(),
        actor_id: "p1".to_string(),
        region_id: "reg:0_0".to_string(),
        archetype_id: "machine.smelter_t1".to_string(),
        mode: PlacementMode::HybridGrid,
        pos_mm: [248_120, 0, 127_910],
        yaw_mdeg: 91_000,
        footprint_mm: FootprintMm {
            width_x_mm: 4000,
            depth_z_mm: 4000,
            height_y_mm: 3500,
        },
        cost_item_id: "item.iron_plate".to_string(),
        cost_qty: 6,
    };
    let r1 = eng.place_structure(&req1).expect("p1 grid place");
    let replay = eng.place_structure(&req1).expect("idempotent replay");

    let req_overlap = PlaceStructureRequest {
        request_id: "d17:req:2".to_string(),
        actor_id: "p2".to_string(),
        region_id: "reg:0_0".to_string(),
        archetype_id: "machine.extractor_t1".to_string(),
        mode: PlacementMode::HybridFineSnap,
        pos_mm: [249_200, 0, 128_000],
        yaw_mdeg: 15_000,
        footprint_mm: FootprintMm {
            width_x_mm: 2000,
            depth_z_mm: 2000,
            height_y_mm: 3000,
        },
        cost_item_id: "item.iron_plate".to_string(),
        cost_qty: 5,
    };
    let overlap_err = eng
        .place_structure(&req_overlap)
        .expect_err("overlap rejected");
    let p2_unchanged = eng.inventory_qty("p2", "item.iron_plate") == 30;

    let req_fine = PlaceStructureRequest {
        request_id: "d17:req:3".to_string(),
        pos_mm: [251_260, 0, 128_000],
        ..req_overlap
    };
    let r2 = eng.place_structure(&req_fine).expect("p2 fine snap place");

    let mut costs = BTreeMap::new();
    costs.insert("machine.smelter_t1".to_string(), ("item.iron_plate".to_string(), 6));
    costs.insert("machine.extractor_t1".to_string(), ("item.iron_plate".to_string(), 5));
    let bp = eng
        .export_blueprint(
            "m5_hybrid_pair",
            &[r1.structure_id.clone(), r2.structure_id.clone()],
            &costs,
        )
        .expect("export blueprint");

    let pre_sha = eng.canonical_state_sha256();
    let json = eng.save_canonical_json().expect("save");
    let mut reloaded = HybridPlacementEngine::load_canonical_json(&json).expect("reload");
    let post_sha = reloaded.canonical_state_sha256();

    reloaded
        .import_blueprint_atomic("p1", "reg:1_0", "d17:bp:1", [4_000, 0, 128_000], &bp)
        .expect("import reg:1_0");
    let bal_before_fail = reloaded.inventory_qty("p2", "item.iron_plate");
    let rollback_err = reloaded
        .import_blueprint_atomic("p2", "reg:1_0", "d17:bp:2", [4_000, 0, 128_000], &bp)
        .expect_err("re-import overlaps");
    let atomic_rollback = rollback_err.code == "CONCURRENT_OVERLAP_REJECTED"
        && reloaded.inventory_qty("p2", "item.iron_plate") == bal_before_fail;

    let bit_exact_reload = pre_sha == post_sha;
    let all_passed = r1.snapped_pos_mm == [248_000, 0, 128_000]
        && r2.snapped_pos_mm == [251_250, 0, 128_000]
        && replay.idempotent_replay
        && overlap_err.code == "CONCURRENT_OVERLAP_REJECTED"
        && p2_unchanged
        && bit_exact_reload
        && atomic_rollback;

    D17ProbeReport {
        probe: "d17_hybrid_placement_and_blueprint",
        selected_mode: "HYBRID",
        snapped_grid_pos_mm: r1.snapped_pos_mm,
        snapped_fine_pos_mm: r2.snapped_pos_mm,
        idempotent_replay_verified: replay.idempotent_replay,
        overlap_rejected_code: overlap_err.code,
        p2_balance_unchanged_after_overlap: p2_unchanged,
        blueprint_sha256: bp.blueprint_sha256,
        pre_reload_state_sha256: pre_sha,
        post_reload_state_sha256: post_sha,
        bit_exact_reload,
        atomic_blueprint_rollback_verified: atomic_rollback,
        all_passed,
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("if08-probe") => {
            let rep = run_if08_probe();
            println!("{}", serde_json::to_string_pretty(&rep).unwrap());
            if !rep.all_passed {
                process::exit(1);
            }
        }
        Some("d17-probe") => {
            let rep = run_d17_probe();
            println!("{}", serde_json::to_string_pretty(&rep).unwrap());
            if !rep.all_passed {
                process::exit(1);
            }
        }
        _ => {
            eprintln!("Usage: contracts_cli <if08-probe|d17-probe>");
            process::exit(2);
        }
    }
}
