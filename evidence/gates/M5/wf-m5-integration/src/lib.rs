//! Wild Fusion — Milestone M5 Gate (`G-M5 / AP-G-M5-01`)
//! Unified pure-Rust offline integration gate crate verifying end-to-end parity across:
//! - GAP-CLOSURE-M4 7-crate coupled hardened chain (`wf-domain-hardened`)
//! - WP-502 IF-08 read-only projection & D-17 HYBRID placement contracts (`wf-architecture-contracts`)
//! - WP-504 two-player cross-seam factory vertical slice with power cut/restore & OS SIGKILL recovery (`wf-vertical-slice`)

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use wf_architecture_contracts::{CanonicalHasher, ProjectionReceiver};
use wf_domain_hardened::{run_coupled_seven_crate_chain, CoupledChainReport};
use wf_vertical_slice::{
    execute_pre_crash_vertical_slice, recover_and_project_vertical_slice, PostRecoverySliceReport,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct M5GateIntegratedReport {
    pub schema_version: String,
    pub milestone: String,
    pub gate: String,
    pub coupled_seven_crate_digest_sha256: String,
    pub coupled_all_invariants_passed: bool,
    pub vslice_trace_digest_sha256: String,
    pub vslice_recovered_state_sha256: String,
    pub vslice_parts_settled_across_seam: u64,
    pub vslice_first_recover_replayed: usize,
    pub vslice_second_recover_replayed: usize,
    pub vslice_external_second_restart_replayed: usize,
    pub if08_monotonic_four_revisions_verified: bool,
    pub all_invariants_passed: bool,
    pub gate_integration_digest_sha256: String,
}

pub fn prepare_m5_gate_crash(
    catalog_path: &Path,
    state_dir: &Path,
    block_for_sigkill: bool,
) -> Result<(), String> {
    let _ = execute_pre_crash_vertical_slice(catalog_path, state_dir, block_for_sigkill)?;
    Ok(())
}

pub fn run_m5_gate_post_crash_verification(
    catalog_path: &Path,
    state_dir: &Path,
) -> Result<M5GateIntegratedReport, String> {
    let coupled_dir = state_dir.join("coupled_m4_check");
    fs::create_dir_all(&coupled_dir).map_err(|e| e.to_string())?;
    let coupled: CoupledChainReport = run_coupled_seven_crate_chain(catalog_path, &coupled_dir)?;

    let vslice1: PostRecoverySliceReport = recover_and_project_vertical_slice(state_dir, false)?;
    let vslice2: PostRecoverySliceReport = recover_and_project_vertical_slice(state_dir, true)?;

    // Independently replay all 4 sealed IF-08 snapshots through a fresh ProjectionReceiver
    let mut rx = ProjectionReceiver::new();
    for snap in &vslice1.pre_crash.snapshots_pre_crash {
        rx.apply_authoritative_snapshot(snap.clone())
            .map_err(|e| e.code)?;
    }
    rx.apply_authoritative_snapshot(vslice1.recovery_snapshot.clone())
        .map_err(|e| e.code)?;
    let stale_rejected = rx
        .apply_authoritative_snapshot(vslice1.pre_crash.snapshots_pre_crash[0].clone())
        .err()
        .map(|e| e.code == "STALE_REVISION_DISCARDED")
        .unwrap_or(false);
    let if08_ok = rx.last_applied_revision() == 4 && stale_rejected;

    let all_ok = coupled.all_invariants_passed
        && vslice1.all_invariants_passed
        && vslice2.all_invariants_passed
        && vslice1.recovered_state_sha256 == vslice2.recovered_state_sha256
        && vslice1.first_recover_wal_replayed >= 1
        && vslice1.second_recover_wal_replayed == 0
        && vslice2.first_recover_wal_replayed == 0
        && vslice1.escrow_dest_qty == 4
        && if08_ok;

    let mut h = CanonicalHasher::new("wf-g-m5-integrated-v1.0");
    h.write_str(&coupled.report_digest_sha256);
    h.write_str(&vslice1.trace_digest_sha256);
    h.write_str(&vslice1.recovered_state_sha256);
    h.write_u64(vslice1.escrow_dest_qty);
    h.write_bool(all_ok);
    let gate_digest = h.finalize_hex();

    Ok(M5GateIntegratedReport {
        schema_version: "1.0".into(),
        milestone: "M5".into(),
        gate: "G-M5".into(),
        coupled_seven_crate_digest_sha256: coupled.report_digest_sha256,
        coupled_all_invariants_passed: coupled.all_invariants_passed,
        vslice_trace_digest_sha256: vslice1.trace_digest_sha256,
        vslice_recovered_state_sha256: vslice1.recovered_state_sha256,
        vslice_parts_settled_across_seam: vslice1.escrow_dest_qty,
        vslice_first_recover_replayed: vslice1.first_recover_wal_replayed,
        vslice_second_recover_replayed: vslice1.second_recover_wal_replayed,
        vslice_external_second_restart_replayed: vslice2.first_recover_wal_replayed,
        if08_monotonic_four_revisions_verified: if08_ok,
        all_invariants_passed: all_ok,
        gate_integration_digest_sha256: gate_digest,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn g_m5_integrated_verification_passes_end_to_end() {
        let cat = PathBuf::from("../../../../prototypes/content/fp-catalog.v1.0.json");
        let dir = std::env::temp_dir().join(format!("wf-gm5-ut-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        prepare_m5_gate_crash(&cat, &dir, false).expect("prepare ok");
        let rep = run_m5_gate_post_crash_verification(&cat, &dir).expect("gate verify ok");
        assert!(rep.all_invariants_passed);
        assert!(rep.coupled_all_invariants_passed);
        assert_eq!(rep.vslice_parts_settled_across_seam, 4);
        assert_eq!(rep.vslice_second_recover_replayed, 0);
        assert_eq!(rep.vslice_external_second_restart_replayed, 0);
        assert!(rep.if08_monotonic_four_revisions_verified);
        let _ = fs::remove_dir_all(&dir);
    }
}
