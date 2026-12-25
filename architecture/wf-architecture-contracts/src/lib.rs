pub mod canonical;
pub mod placement;
pub mod projection;

pub use canonical::CanonicalHasher;
pub use placement::{
    BlueprintEntry, BlueprintPayload, FootprintMm, HybridPlacementEngine, PlaceStructureRequest,
    PlacedStructure, PlacementMode, PlacementReceipt, GRID_CELL_MM, HYBRID_FINE_STEP_MM,
    REGION_EDGE_MM,
};
pub use projection::{
    ContractError, EscrowProjectionView, FaultDiagnosticView, IntentOutcomeView,
    MachineProjectionView, MachineVisualState, PendingIntentRecord, PowerNetworkProjectionView,
    PredictionLifecycle, PresentationCommandIntent, ProjectionReceiver,
    ReadOnlyProjectionSnapshot, IF08_SCHEMA_VERSION,
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn sample_snapshot(revision: u64, accepted: bool, reason: &str) -> ReadOnlyProjectionSnapshot {
        ReadOnlyProjectionSnapshot {
            schema_version: IF08_SCHEMA_VERSION.to_string(),
            snapshot_revision: revision,
            sim_tick: revision * 30,
            region_id: "reg:0_0".to_string(),
            viewer_player_id: "p1".to_string(),
            viewer_role: "Owner".to_string(),
            machines: vec![MachineProjectionView {
                machine_id: "m:smelter:01".to_string(),
                archetype_id: "machine.smelter_t1".to_string(),
                region_id: "reg:0_0".to_string(),
                pos_mm: [248_000, 0, 128_000],
                state: if accepted {
                    MachineVisualState::Running
                } else {
                    MachineVisualState::FaultPowerCut
                },
                reason_code: reason.to_string(),
                input_buffered: 4,
                output_buffered: 2,
                completed_jobs: 1,
                power_allocated_mw: if accepted { 20 } else { 0 },
                power_demand_mw: 20,
            }],
            power_networks: vec![PowerNetworkProjectionView {
                network_id: "net:alpha".to_string(),
                network_revision: revision,
                generation_mw: if accepted { 40 } else { 0 },
                demand_mw: 20,
                fuel_units_remaining: 18,
                grid_healthy: accepted,
                fault_reason: if accepted {
                    None
                } else {
                    Some("POWER_CUT_OVERLOAD".to_string())
                },
            }],
            escrow_transfers: vec![],
            intent_outcomes: vec![IntentOutcomeView {
                request_id: format!("req:{}", revision),
                actor_id: "p1".to_string(),
                operation: "START_SMELTER".to_string(),
                authoritative_accepted: accepted,
                reason_code: reason.to_string(),
                committed_revision: revision,
            }],
            active_faults: if accepted {
                vec![]
            } else {
                vec![FaultDiagnosticView {
                    fault_id: "flt:power:1".to_string(),
                    severity: "CRITICAL".to_string(),
                    region_id: "reg:0_0".to_string(),
                    code: "POWER_CUT_OVERLOAD".to_string(),
                    accessible_label: "Power cut on net:alpha; machine halted".to_string(),
                    non_color_shape: "TRIANGLE_EXCLAMATION".to_string(),
                }]
            },
            canonical_sha256: String::new(),
        }
        .seal()
    }

    #[test]
    fn if08_enforces_schema_digest_monotonic_revision_and_zero_client_commit() {
        let mut rx = ProjectionReceiver::new();
        let intent = PresentationCommandIntent {
            request_id: "req:2".to_string(),
            actor_id: "p1".to_string(),
            target_revision: 1,
            operation: "START_SMELTER".to_string(),
            payload_json: "{\"machine\":\"m:smelter:01\"}".to_string(),
        };
        let pending = rx.submit_predicted_intent(intent).unwrap();
        assert_eq!(pending.lifecycle, PredictionLifecycle::PendingAuthoritativeAck);

        // Client prediction must never self-commit.
        let local_err = rx.attempt_local_commit_without_authority("req:2").unwrap_err();
        assert_eq!(local_err.code, "CLIENT_PREDICTION_CANNOT_COMMIT");

        // Incompatible schema version rejected fail-closed.
        let mut bad_schema = sample_snapshot(1, true, "OK");
        bad_schema.schema_version = "2.0".to_string();
        bad_schema = bad_schema.seal();
        assert_eq!(
            rx.apply_authoritative_snapshot(bad_schema).unwrap_err().code,
            "SCHEMA_VERSION_INCOMPATIBLE"
        );

        // Tampered digest rejected fail-closed.
        let mut tampered = sample_snapshot(1, true, "OK");
        tampered.sim_tick += 1;
        assert_eq!(
            rx.apply_authoritative_snapshot(tampered).unwrap_err().code,
            "PROJECTION_DIGEST_MISMATCH"
        );

        // Revision 1 applies cleanly.
        rx.apply_authoritative_snapshot(sample_snapshot(1, true, "OK"))
            .unwrap();
        assert_eq!(rx.last_applied_revision(), 1);

        // Stale revision 1 discarded fail-closed.
        assert_eq!(
            rx.apply_authoritative_snapshot(sample_snapshot(1, true, "OK"))
                .unwrap_err()
                .code,
            "STALE_REVISION_DISCARDED"
        );
        assert_eq!(rx.stale_discard_count(), 1);

        // Authoritative rejection rolls back predicted intent req:2 cleanly.
        rx.apply_authoritative_snapshot(sample_snapshot(2, false, "POWER_CUT_OVERLOAD"))
            .unwrap();
        assert_eq!(
            rx.intent_record("req:2").unwrap().lifecycle,
            PredictionLifecycle::RejectedRolledBack {
                reason_code: "POWER_CUT_OVERLOAD".to_string()
            }
        );
    }

    #[test]
    fn d17_hybrid_concurrent_overlap_refusal_and_blueprint_roundtrip() {
        let mut eng = HybridPlacementEngine::new();
        eng.grant_inventory("p1", "item.iron_plate", 20);
        eng.grant_inventory("p2", "item.iron_plate", 20);

        let req_p1 = PlaceStructureRequest {
            request_id: "place:1".to_string(),
            actor_id: "p1".to_string(),
            region_id: "reg:0_0".to_string(),
            archetype_id: "machine.smelter_t1".to_string(),
            mode: PlacementMode::HybridGrid,
            pos_mm: [248_100, 0, 127_950],
            yaw_mdeg: 92_000,
            footprint_mm: FootprintMm {
                width_x_mm: 4000,
                depth_z_mm: 4000,
                height_y_mm: 3500,
            },
            cost_item_id: "item.iron_plate".to_string(),
            cost_qty: 6,
        };
        let r1 = eng.place_structure(&req_p1).unwrap();
        assert_eq!(r1.snapped_pos_mm, [248_000, 0, 128_000]);
        assert_eq!(r1.snapped_yaw_mdeg, 90_000);
        assert_eq!(eng.inventory_qty("p1", "item.iron_plate"), 14);

        // Identical request_id + payload replays idempotently without second debit.
        let r1_replay = eng.place_structure(&req_p1).unwrap();
        assert!(r1_replay.idempotent_replay);
        assert_eq!(eng.inventory_qty("p1", "item.iron_plate"), 14);

        // Concurrent player p2 overlapping footprint rejected with zero debit (H01).
        let req_p2_overlap = PlaceStructureRequest {
            request_id: "place:2".to_string(),
            actor_id: "p2".to_string(),
            region_id: "reg:0_0".to_string(),
            archetype_id: "machine.extractor_t1".to_string(),
            mode: PlacementMode::HybridFineSnap,
            pos_mm: [249_500, 0, 128_500],
            yaw_mdeg: 16_000,
            footprint_mm: FootprintMm {
                width_x_mm: 2000,
                depth_z_mm: 2000,
                height_y_mm: 3000,
            },
            cost_item_id: "item.iron_plate".to_string(),
            cost_qty: 5,
        };
        assert_eq!(
            eng.place_structure(&req_p2_overlap).unwrap_err().code,
            "CONCURRENT_OVERLAP_REJECTED"
        );
        assert_eq!(eng.inventory_qty("p2", "item.iron_plate"), 20);

        // Fine-snap conduit adjacent without overlap succeeds.
        let req_p2_ok = PlaceStructureRequest {
            request_id: "place:3".to_string(),
            pos_mm: [251_260, 0, 128_000],
            yaw_mdeg: 15_000,
            ..req_p2_overlap
        };
        let r2 = eng.place_structure(&req_p2_ok).unwrap();
        assert_eq!(r2.snapped_pos_mm, [251_250, 0, 128_000]);
        assert_eq!(eng.inventory_qty("p2", "item.iron_plate"), 15);

        // Export blueprint, save/reload bit-exact roundtrip (H02), and import into reg:1_0.
        let mut costs = BTreeMap::new();
        costs.insert("machine.smelter_t1".to_string(), ("item.iron_plate".to_string(), 6));
        costs.insert("machine.extractor_t1".to_string(), ("item.iron_plate".to_string(), 5));
        let bp = eng
            .export_blueprint("starter_pair", &[r1.structure_id.clone(), r2.structure_id.clone()], &costs)
            .unwrap();
        let saved = eng.save_canonical_json().unwrap();
        let reloaded = HybridPlacementEngine::load_canonical_json(&saved).unwrap();
        assert_eq!(eng.canonical_state_sha256(), reloaded.canonical_state_sha256());

        let mut eng2 = reloaded;
        let imported = eng2
            .import_blueprint_atomic("p1", "reg:1_0", "bp:import:1", [4_000, 0, 128_000], &bp)
            .unwrap();
        assert_eq!(imported.len(), 2);
        assert_eq!(eng2.inventory_qty("p1", "item.iron_plate"), 3);

        // Re-importing at same coordinates fails atomically with zero debit.
        assert_eq!(
            eng2.import_blueprint_atomic("p2", "reg:1_0", "bp:import:2", [4_000, 0, 128_000], &bp)
                .unwrap_err()
                .code,
            "CONCURRENT_OVERLAP_REJECTED"
        );
        assert_eq!(eng2.inventory_qty("p2", "item.iron_plate"), 15);
    }
}
