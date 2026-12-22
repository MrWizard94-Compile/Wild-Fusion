pub mod authority;
pub mod coupled;
pub mod dormant;
pub mod escrow;
pub mod telemetry;
pub mod terrain;

pub use authority::{
    acquire_region_lock, is_legal_transition, HardenedAuthorityRecord, HardenedAuthorityStore,
};
pub use coupled::{run_coupled_seven_crate_chain, CoupledChainReport};
pub use dormant::{
    run_hardened_dormant_comparison, run_hardened_dormant_policy, run_hardened_oracle,
    HardenedDormantReport, HardenedPolicyRow, HardenedSimState,
    REDUCED_MAX_STEPS, REDUCED_STEP_SECONDS,
};
pub use escrow::{
    recover_escrow_hardened, run_hardened_escrow_crash_step, HardenedCargoManifest,
    HardenedEscrowLedger, HardenedEscrowRecoveryResult,
};
pub use telemetry::{HardenedSessionTelemetry, PrivateOwnerTelemetry};
pub use terrain::{HardenedLocalEditMap, CUMULATIVE_EDIT_CAP_MM};

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use wf_authority_core::identity::AuthSession;
    use wf_authority_core::permissions::{PermissionRegistry, RoleTier};
    use wf_handoff_core::{AuthorityState, EscrowState, INITIAL_SOURCE_QTY, TRANSFER_QTY};
    use wf_persistence_core::EXPECTED_CATALOG_SHA256;
    use wf_world_core::GENERATOR_VERSION;

    fn temp_dir(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("wf-hardened-ut-{}-{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn escrow_wal_replay_recovers_all_seven_crash_points_and_length_prefix_seal() {
        let m1 = HardenedCargoManifest {
            manifest_id: "a|b".into(),
            version: "1.0".into(),
            item_id: "c".into(),
            qty: 2,
            owner_id: "o".into(),
            source_region: "r0".into(),
            dest_region: "r1".into(),
            owner_epoch: 1,
            tx_id: "t1".into(),
            state: EscrowState::Prepared,
            manifest_sha256: String::new(),
        }
        .seal();
        let m2 = HardenedCargoManifest {
            manifest_id: "a".into(),
            version: "1.0".into(),
            item_id: "b|c".into(),
            qty: 2,
            owner_id: "o".into(),
            source_region: "r0".into(),
            dest_region: "r1".into(),
            owner_epoch: 1,
            tx_id: "t1".into(),
            state: EscrowState::Prepared,
            manifest_sha256: String::new(),
        }
        .seal();
        assert_ne!(m1.manifest_sha256, m2.manifest_sha256);

        for (pt, expected_state, expected_src, expected_dst) in [
            ("before_prepare", EscrowState::Aborted, INITIAL_SOURCE_QTY, 0),
            ("after_prepare_before_transit", EscrowState::Aborted, INITIAL_SOURCE_QTY, 0),
            ("between_wal_and_state_write_prep", EscrowState::Aborted, INITIAL_SOURCE_QTY, 0),
            ("mid_in_transit", EscrowState::Settled, INITIAL_SOURCE_QTY - TRANSFER_QTY, TRANSFER_QTY),
            ("between_wal_and_state_write_transit", EscrowState::Settled, INITIAL_SOURCE_QTY - TRANSFER_QTY, TRANSFER_QTY),
            ("missing_state_file_wal_only", EscrowState::Settled, INITIAL_SOURCE_QTY - TRANSFER_QTY, TRANSFER_QTY),
            ("after_settle_ack", EscrowState::Settled, INITIAL_SOURCE_QTY - TRANSFER_QTY, TRANSFER_QTY),
        ] {
            let d = temp_dir(pt);
            run_hardened_escrow_crash_step(&d, pt, false, "tx:dyn:001", "resource.iron_ore", INITIAL_SOURCE_QTY, TRANSFER_QTY).unwrap();
            let rec = recover_escrow_hardened(&d, INITIAL_SOURCE_QTY).unwrap();
            assert_eq!(rec.final_state, expected_state, "point={}", pt);
            assert_eq!(rec.source_qty, expected_src, "point={}", pt);
            assert_eq!(rec.dest_qty, expected_dst, "point={}", pt);
            assert!(rec.conserved && !rec.orphaned_escrow && !rec.double_settlement);
            let rec2 = recover_escrow_hardened(&d, INITIAL_SOURCE_QTY).unwrap();
            assert_eq!(rec.state_sha256, rec2.state_sha256);
            assert_eq!(rec2.wal_frames_replayed, 0);
            let _ = fs::remove_dir_all(&d);
        }
    }

    #[test]
    fn authority_transition_matrix_no_p1_handoff_dupload_and_lock() {
        let d = temp_dir("auth_lock");
        let _lock = acquire_region_lock(&d, "reg:0_0").unwrap();
        assert_eq!(acquire_region_lock(&d, "reg:0_0").unwrap_err().code, "CROSS_PROCESS_LOCK_HELD");
        drop(_lock);

        let mut s = HardenedAuthorityStore::new();
        let e1 = s.load_region("reg:0_0", "node-a", EXPECTED_CATALOG_SHA256, GENERATOR_VERSION).unwrap();
        assert_eq!(s.transition_state("reg:0_0", e1, "p1", AuthorityState::Dormant).unwrap_err().code, "UNAUTHORIZED_TRANSITION_MUTATION");
        assert_eq!(s.transition_state("reg:0_0", e1, "system", AuthorityState::Loading).unwrap_err().code, "ILLEGAL_STATE_TRANSITION");
        assert_eq!(s.begin_handoff("reg:0_0", e1, "system").unwrap(), ());
        assert_eq!(s.load_region("reg:0_0", "node-b", EXPECTED_CATALOG_SHA256, GENERATOR_VERSION).unwrap_err().code, "DUPLICATE_LOAD_REJECTED");
        assert_eq!(s.transition_state("reg:0_0", e1, "system", AuthorityState::Dormant).unwrap_err().code, "ILLEGAL_STATE_TRANSITION");
        let e2 = s.complete_handoff("reg:0_0", e1, "node-b", "system").unwrap();
        assert!(e2 > e1);
        assert_eq!(s.handoff_region("reg:0_0", e2, "node-c", "system").unwrap(), e2 + 1);
        s.records.get_mut("reg:0_0").unwrap().state = AuthorityState::Dormant;
        assert_eq!(s.handoff_region("reg:0_0", e2 + 1, "node-d", "system").unwrap_err().code, "ILLEGAL_HANDOFF_STATE");
        s.records.get_mut("reg:0_0").unwrap().state = AuthorityState::Active;
        s.highest_issued_epoch.insert("reg:0_0".into(), u64::MAX);
        assert_eq!(s.handoff_region("reg:0_0", e2 + 1, "node-d", "system").unwrap_err().code, "EPOCH_OVERFLOW");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn dormant_distinct_reduced_scheduled_remainders_and_computed_conservation() {
        let rep = run_hardened_dormant_comparison();
        assert!(rep.all_conserved && rep.all_within_bound);
        let cap_86 = rep.results.iter().find(|r| r.policy == wf_handoff_core::DormantPolicy::Capped && r.elapsed_window_s == 86400).unwrap();
        let red_86 = rep.results.iter().find(|r| r.policy == wf_handoff_core::DormantPolicy::Reduced && r.elapsed_window_s == 86400).unwrap();
        let sch_86 = rep.results.iter().find(|r| r.policy == wf_handoff_core::DormantPolicy::Scheduled && r.elapsed_window_s == 86400).unwrap();
        assert_ne!(cap_86.sim_steps_executed, red_86.sim_steps_executed);
        assert_ne!(red_86.sim_steps_executed, sch_86.sim_steps_executed);
        assert_eq!(cap_86.sim_steps_executed, 180);
        assert_eq!(red_86.sim_steps_executed, 60);
        assert_eq!(sch_86.sim_steps_executed, 16);

        let sch_25 = run_hardened_dormant_policy(wf_handoff_core::DormantPolicy::Scheduled, 25);
        assert_eq!(sch_25.cycle_remainder_s, 5);
        assert_eq!(sch_25.fauna_remainder_s, 25);

        let mut tampered = run_hardened_oracle(60);
        tampered.ingots_produced += 2;
        let (inv, dup) = dormant::compute_conservation_deficits(&tampered);
        assert!(inv > 0 || dup > 0);
    }

    #[test]
    fn terrain_cumulative_edit_cap_and_seam_sync() {
        let mut m = HardenedLocalEditMap::new(1);
        m.apply_edit(256, 128, -1200).unwrap();
        assert_eq!(m.seam_mismatch_count(), 0);
        assert_eq!(m.apply_edit(256, 128, -1000).unwrap_err(), "CUMULATIVE_EDIT_DEPTH_EXCEEDED:2200mm");
        assert_eq!(m.delta_at(256, 128), -1200);
        assert_eq!(m.apply_edit(128, 128, 2500).unwrap_err(), "EDIT_DEPTH_EXCEEDED:2500mm_exceeds_2000mm");
    }

    #[test]
    fn telemetry_blocks_spoofed_player_id_and_revoked_session() {
        let mut perms = PermissionRegistry::default();
        perms.set_role("p1", RoleTier::Owner);
        perms.set_role("p2", RoleTier::Visitor);
        let secret = "wf-hardened-test-secret";
        let s1 = AuthSession::issue(secret, "p1", "sess-1", 1, 100);
        let mut tel = HardenedSessionTelemetry::new(secret, perms);
        tel.register_session(s1.clone());
        let ok = tel.read_private_telemetry("p1", "sess-1", &s1.token_mac).unwrap();
        assert_eq!(ok.player_id, "p1");
        assert_eq!(tel.read_private_telemetry("p1", "sess-1", "forged").unwrap_err(), "PRIVATE_TELEMETRY_DENIED");
        assert_eq!(tel.read_private_telemetry("p1", "sess-missing", &s1.token_mac).unwrap_err(), "PRIVATE_TELEMETRY_DENIED");
        let s_bad = AuthSession::issue("wrong-secret", "p1", "sess-bad", 1, 100);
        tel.register_session(s_bad.clone());
        assert_eq!(tel.read_private_telemetry("p1", "sess-bad", &s_bad.token_mac).unwrap_err(), "PRIVATE_TELEMETRY_DENIED");
        tel.revoke_session("sess-1");
        assert_eq!(tel.read_private_telemetry("p1", "sess-1", &s1.token_mac).unwrap_err(), "PRIVATE_TELEMETRY_DENIED");
    }

    #[test]
    fn coupled_seven_crate_workflow_passes() {
        let cat = PathBuf::from("../../../prototypes/content/fp-catalog.v1.0.json");
        let dir = temp_dir("coupled");
        let rep = run_coupled_seven_crate_chain(&cat, &dir).unwrap();
        assert!(rep.all_invariants_passed);
        assert_eq!(rep.escrow_item_id, "component.mechanical_parts");
        assert_eq!(rep.escrow_qty_transferred, 2);
        assert!(rep.escrow_conserved && !rep.escrow_orphaned);
        assert!(rep.authority_p1_denied && rep.telemetry_spoof_denied);
        assert!(rep.cumulative_edit_cap_rejected);
        let _ = fs::remove_dir_all(&dir);
    }
}
