pub mod authority;
pub mod dormant;
pub mod escrow;

pub use authority::{AuthorityError, AuthorityState, AuthorityStore, RegionAuthorityRecord};
pub use dormant::{
    run_active_oracle, run_dormant_comparison, run_dormant_policy, validate_elapsed_window,
    DormantComparisonReport, DormantPolicy, PolicyWindowResult, SimState,
};
pub use escrow::{
    recover_escrow, run_escrow_crash_step, CargoManifest, EscrowLedgerState, EscrowRecoveryResult,
    EscrowState, INITIAL_SOURCE_QTY, TRANSFER_QTY,
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use wf_persistence_core::EXPECTED_CATALOG_SHA256;
    use wf_world_core::GENERATOR_VERSION;

    fn temp_dir(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("wf-handoff-ut-{}-{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn authority_guards_dormant_and_monotonic_epoch_across_restart() {
        let d = temp_dir("auth");
        let fp = d.join("auth.json");
        let mut s = AuthorityStore::new();
        let e1 = s.load_region("reg:0_0", "node-a", EXPECTED_CATALOG_SHA256, GENERATOR_VERSION).unwrap();
        // Dormant region cannot be duplicate-loaded
        s.transition_state("reg:0_0", e1, "system", AuthorityState::Dormant).unwrap();
        assert_eq!(
            s.load_region("reg:0_0", "node-b", EXPECTED_CATALOG_SHA256, GENERATOR_VERSION).unwrap_err().code,
            "DUPLICATE_LOAD_REJECTED"
        );
        // Unauthorized actor cannot transition/wake
        assert_eq!(
            s.transition_state("reg:0_0", e1, "mallory", AuthorityState::Active).unwrap_err().code,
            "UNAUTHORIZED_TRANSITION_MUTATION"
        );
        // Handoff issues e2; previously issued e1 rejected as STALE_OWNER_EPOCH
        let e2 = s.handoff_region("reg:0_0", e1, "node-b", "system").unwrap();
        assert!(e2 > e1);
        assert_eq!(
            s.transition_state("reg:0_0", e1, "system", AuthorityState::Dormant).unwrap_err().code,
            "STALE_OWNER_EPOCH"
        );
        // Persist, unload, reload in FRESH AuthorityStore instance -> epoch stays strictly > e2!
        s.transition_state("reg:0_0", e2, "system", AuthorityState::Unloaded).unwrap();
        s.save_to_file(&fp).unwrap();
        let mut s2 = AuthorityStore::load_from_file(&fp).unwrap();
        let e3 = s2.load_region("reg:0_0", "node-c", EXPECTED_CATALOG_SHA256, GENERATOR_VERSION).unwrap();
        assert!(e3 > e2);
        assert_eq!(
            s2.load_region("reg:0_0", "node-d", "bad_sha", GENERATOR_VERSION).unwrap_err().code,
            "CONTENT_CATALOG_MISMATCH"
        );
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn escrow_crash_recovery_conserves_items() {
        for pt in ["before_prepare", "after_prepare_before_transit", "mid_in_transit", "after_settle_before_ack", "after_settle_ack"] {
            let d = temp_dir(&format!("escrow_{}", pt));
            run_escrow_crash_step(&d, pt, false).unwrap();
            let rec = recover_escrow(&d).unwrap();
            assert!(rec.conserved && !rec.orphaned_escrow && !rec.double_settlement);
            let rec2 = recover_escrow(&d).unwrap();
            assert_eq!(rec.state_sha256, rec2.state_sha256);
            let _ = fs::remove_dir_all(&d);
        }
    }

    #[test]
    fn dormant_comparator_conserves_and_rejects_bad_windows() {
        let rep = run_dormant_comparison();
        assert!(rep.all_conserved && rep.all_within_bound);
        assert_eq!(validate_elapsed_window(10, 5, "CAPPED").unwrap_err().code, "CLOCK_REWIND_REJECTED");
        assert_eq!(validate_elapsed_window(0, 60, "TURBO").unwrap_err().code, "UNKNOWN_ELAPSED_POLICY");
    }
}
