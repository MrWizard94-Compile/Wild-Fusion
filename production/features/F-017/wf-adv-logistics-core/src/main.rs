use serde::Serialize;
use std::collections::BTreeSet;
use wf_adv_logistics_core::{spec_cost_and_kind, AdvLogisticsWorld, FaultState, PortMedium};

#[derive(Serialize)]
struct F017Report {
    crate_name: String,
    structures_verified: usize,
    structure_ids: Vec<String>,
    m7_004: serde_json::Value,
    rc_r_102: serde_json::Value,
    rc_r_125: serde_json::Value,
    rc_r_157: serde_json::Value,
    final_canonical_sha256: String,
}

fn main() {
    let mut w = AdvLogisticsWorld::new();
    for (item, qty) in [
        ("material.iron_plate", 1000),
        ("component.mechanical_parts", 1000),
        ("component.basic_circuit", 200),
        ("component.machine_frame", 200),
        ("material.iron_rod", 200),
        ("material.steel_ingot", 500),
        ("material.copper_ingot", 500),
    ] {
        let _ = w.grant_stock("alice", item, qty);
    }

    let m9_rejected = w.place_node("m9_bad", "alice", "machine.rail_station", (0, 0)).err().as_deref() == Some("M9_SCOPE_EXCLUDED");
    let empty_req_rejected = w.place_node("", "alice", "build.belt_support", (0, 0)).err().as_deref() == Some("EMPTY_REQUEST_ID");
    let spl = w.place_node("p1", "alice", "build.belt_splitter", (0, 0)).ok().unwrap_or(0);
    let idem_conflict_rejected = w.place_node("p1", "alice", "build.belt_merger", (0, 0)).err().as_deref() == Some("IDEMPOTENCY_CONFLICT");
    let flt = w.place_node("p2", "alice", "build.belt_filter", (0, 0)).ok().unwrap_or(0);
    let lft = w.place_node("p3", "alice", "build.belt_lift", (0, 0)).ok().unwrap_or(0);
    let mrg = w.place_node("p4", "alice", "build.belt_merger", (1, 0)).ok().unwrap_or(0);
    let sto_a = w.place_node("p5", "alice", "build.bulk_storage", (1, 0)).ok().unwrap_or(0);
    let sto_b = w.place_node("p6", "alice", "build.bulk_storage", (1, 0)).ok().unwrap_or(0);
    let sto_c = w.place_node("p6b", "alice", "build.bulk_storage", (1, 0)).ok().unwrap_or(0);
    let sup = w.place_node("p7", "alice", "build.belt_support", (0, 0)).ok().unwrap_or(0);
    let flt_1out = w.place_node("p8", "alice", "build.belt_filter", (0, 0)).ok().unwrap_or(0);
    let sto_1out = w.place_node("p9", "alice", "build.bulk_storage", (0, 0)).ok().unwrap_or(0);

    let distinct_specs: BTreeSet<String> = w.nodes.values().map(|n| n.spec_id.clone()).collect();
    let structure_ids: Vec<String> = distinct_specs.into_iter().collect();

    // Port-type and endpoint negative controls (fluid, power, belt_support, unauthorized)
    let cross_type_rejected = w.connect_ports("alice", spl, flt, PortMedium::SolidItem, PortMedium::FluidVolume).err().as_deref() == Some("INCOMPATIBLE_PORT_TYPE")
        && w.connect_ports("alice", spl, flt, PortMedium::SolidItem, PortMedium::PowerWire).err().as_deref() == Some("INCOMPATIBLE_PORT_TYPE");
    let support_route_rejected = w.connect_ports("alice", spl, sup, PortMedium::SolidItem, PortMedium::SolidItem).err().as_deref() == Some("INVALID_ROUTE_ENDPOINT");
    let unauth_route_rejected = w.connect_ports("intruder", spl, flt, PortMedium::SolidItem, PortMedium::SolidItem).err().as_deref() == Some("UNAUTHORIZED_ROUTE")
        && w.deposit_item("intruder", spl, "material.steel_ingot").err().as_deref() == Some("UNAUTHORIZED_DEPOSIT")
        && w.configure_filter("intruder", flt, None, None).err().as_deref() == Some("UNAUTHORIZED_CONFIG")
        && w.remove_node("unauth_rem", "intruder", spl).err().as_deref() == Some("UNAUTHORIZED_REMOVAL")
        && w.inject_fault("intruder", spl, FaultState::Disabled).err().as_deref() == Some("UNAUTHORIZED_FAULT_INJECT");
    let insuff_rejected = w.deposit_item("alice", spl, "resource.sulfur").err().as_deref() == Some("INSUFFICIENT_RESOURCES");

    // 1-output filter strictly blocks non-matching copper (zero bypass!)
    let _ = w.connect_ports("alice", flt_1out, sto_1out, PortMedium::SolidItem, PortMedium::SolidItem);
    let _ = w.configure_filter("alice", flt_1out, Some("material.steel_ingot"), None);
    let _ = w.deposit_item("alice", flt_1out, "material.copper_ingot");
    let filter_1out_blocks_nonmatch = w.step_node(flt_1out).ok() == Some(false) && w.nodes[&sto_1out].buffer.is_empty();

    // Connect main cross-region topology + test 2-output filter separation of BOTH steel and copper!
    let _ = w.connect_ports("alice", spl, flt, PortMedium::SolidItem, PortMedium::SolidItem);
    let _ = w.connect_ports("alice", spl, lft, PortMedium::SolidItem, PortMedium::SolidItem);
    let _ = w.connect_ports("alice", flt, sto_a, PortMedium::SolidItem, PortMedium::SolidItem);
    let _ = w.connect_ports("alice", flt, mrg, PortMedium::SolidItem, PortMedium::SolidItem);
    let _ = w.connect_ports("alice", lft, mrg, PortMedium::SolidItem, PortMedium::SolidItem);
    let _ = w.connect_ports("alice", mrg, sto_b, PortMedium::SolidItem, PortMedium::SolidItem);
    let _ = w.connect_ports("alice", mrg, sto_c, PortMedium::SolidItem, PortMedium::SolidItem);
    let _ = w.configure_filter("alice", flt, Some("material.steel_ingot"), Some(sto_a));

    // Break phase alignment (i % 3) so BOTH steel and copper genuinely traverse flt and lft!
    for i in 0..460u64 {
        let item = if i % 3 == 0 { "material.copper_ingot" } else { "material.steel_ingot" };
        let _ = w.deposit_item("alice", spl, item);
        let _ = w.step_node(spl);
        let _ = w.step_node(flt);
        let _ = w.step_node(lft);
        // Leave last 2 ticks with live in-flight cross-region boundary_escrows before unloading!
        if i < 458 {
            let _ = w.settle_boundary_escrows();
        }
        let _ = w.step_node(mrg);
    }
    let filter_2out_separates_items = w.nodes[&sto_a].buffer.iter().all(|x| x == "material.steel_ingot")
        && !w.nodes[&sto_a].buffer.is_empty()
        && (w.nodes[&sto_b].buffer.iter().any(|x| x == "material.copper_ingot")
            || w.nodes[&sto_c].buffer.iter().any(|x| x == "material.copper_ingot"));

    // Unload region (1,0) WITH in-flight escrows active + test repeated unload idempotence + restore & settle!
    let escrows_at_unload = w.boundary_escrows.len();
    let ops_done = w.routed_operations;
    let unloaded = w.unload_region((1, 0));
    let repeat_unload_zero = w.unload_region((1, 0)) == 0;
    let conserved_unloaded = w.total_tracked_items() == w.total_minted_items;
    let restored = w.restore_region((1, 0));
    let _ = w.settle_boundary_escrows();
    let conserved_restored = w.total_tracked_items() == w.total_minted_items;

    // Trigger full-destination overflow rejection & verify atomic zero-mutation canonical_sha256!
    while w.deposit_item("alice", sto_a, "material.steel_ingot").is_ok() {}
    let h_pre_ov = w.canonical_sha256();
    let overflow_rejected = w.deposit_item("alice", sto_a, "material.steel_ingot").err().as_deref() == Some("DESTINATION_FULL");
    let rejected_op_atomic_hash = w.canonical_sha256() == h_pre_ov;

    // RC-R-102: verify all 6 fault diagnostics with exact visible capacity/occupancy & 6 distinct recovery hints!
    let mut hints = BTreeSet::new();
    let mut faults_verified = 0usize;
    let expected_mrg_cap = w.nodes[&mrg].capacity;
    let expected_mrg_occ = w.nodes[&mrg].buffer.len() as u64;
    for f in [
        FaultState::NoInput,
        FaultState::OutputBlocked,
        FaultState::NoPower,
        FaultState::Disabled,
        FaultState::Faulted,
        FaultState::RouteDisconnected,
    ] {
        if w.inject_fault("alice", mrg, f).is_ok() {
            if let Ok(view) = w.inspect_diagnostics("alice", mrg) {
                if view.fault_state == f
                    && !view.recovery_hint.is_empty()
                    && view.visible_capacity == expected_mrg_cap
                    && view.visible_occupancy == expected_mrg_occ
                {
                    hints.insert(view.recovery_hint);
                    faults_verified += 1;
                }
            }
        }
    }
    let _ = w.inject_fault("alice", mrg, FaultState::Healthy);
    let unauth_inspect_rejected = w.inspect_diagnostics("intruder", mrg).err().as_deref() == Some("UNAUTHORIZED_INSPECTION")
        && !w.player_inventories.contains_key("intruder");

    // Stage a pending cross-region escrow on lft + buffered item, then remove lft & verify exact recovery + post-removal reconnect!
    let _ = w.deposit_item("alice", lft, "material.copper_ingot");
    let _ = w.step_node(lft); // pushes cross-region escrow to mrg (not settled yet)
    let _ = w.deposit_item("alice", lft, "material.copper_ingot"); // buffered on lft
    let recovered = w.remove_node("rem_lft", "alice", lft).ok().unwrap_or(0);
    let idem_same = w.remove_node("rem_lft", "alice", lft).ok().unwrap_or(9999) == recovered;
    let lft_new = w.place_node("p_reconn", "alice", "build.belt_lift", (0, 0)).ok().unwrap_or(0);
    let post_removal_reconnect_ok = w.connect_ports("alice", spl, lft_new, PortMedium::SolidItem, PortMedium::SolidItem).is_ok()
        && w.connect_ports("alice", lft_new, mrg, PortMedium::SolidItem, PortMedium::SolidItem).is_ok();
    let conserved_final = w.total_tracked_items() == w.total_minted_items;

    let h_pre = w.canonical_sha256();
    let snap = w.save_snapshot().ok().unwrap_or_default();
    let reloaded = AdvLogisticsWorld::load_snapshot(&snap).ok().unwrap_or_else(AdvLogisticsWorld::new);
    let save_reload_hash_match = reloaded.canonical_sha256() == h_pre;
    let spec_costs: serde_json::Map<String, serde_json::Value> = structure_ids
        .iter()
        .filter_map(|sid| spec_cost_and_kind(sid).ok().map(|(_, _, cost)| (sid.clone(), serde_json::json!(cost))))
        .collect();

    let report = F017Report {
        crate_name: "wf-adv-logistics-core".to_string(),
        structures_verified: structure_ids.len(),
        structure_ids,
        m7_004: serde_json::json!({
            "seeded_operations_executed": ops_done,
            "escrows_in_flight_at_unload": escrows_at_unload,
            "region_unloaded_nodes": unloaded,
            "repeat_unload_idempotent": repeat_unload_zero,
            "region_restored_nodes": restored,
            "conserved_while_unloaded": conserved_unloaded,
            "conserved_after_restore": conserved_restored,
            "removed_segment_items_recovered": recovered,
            "idempotent_removal": idem_same,
            "post_removal_reconnect_ok": post_removal_reconnect_ok,
            "conserved_final": conserved_final,
            "save_reload_hash_match": save_reload_hash_match,
            "blocked_events_recorded": w.blocked_events,
            "filter_1out_blocks_nonmatch": filter_1out_blocks_nonmatch,
            "filter_2out_separates_items": filter_2out_separates_items,
            "structure_costs": spec_costs,
        }),
        rc_r_102: serde_json::json!({
            "six_machine_route_faults_verified": faults_verified == 6 && hints.len() == 6,
            "visible_capacity_and_occupancy_matched": faults_verified == 6,
            "unauthorized_inspection_rejected": unauth_inspect_rejected,
        }),
        rc_r_125: serde_json::json!({
            "cross_type_port_rejected": cross_type_rejected,
            "support_route_rejected": support_route_rejected,
            "overflow_rejected": overflow_rejected,
            "rejected_op_atomic_hash": rejected_op_atomic_hash,
            "atomic_paid_removal_conserved": conserved_final && idem_same,
        }),
        rc_r_157: serde_json::json!({
            "early_or_m9_machine_rejected": m9_rejected,
            "unauthorized_route_rejected": unauth_route_rejected,
            "empty_req_and_idem_conflict_rejected": empty_req_rejected && idem_conflict_rejected && insuff_rejected,
            "deterministic_backpressure_verified": w.blocked_events > 0 && overflow_rejected,
        }),
        final_canonical_sha256: w.canonical_sha256(),
    };
    println!("{}", serde_json::to_string_pretty(&report).unwrap_or_default());
}
