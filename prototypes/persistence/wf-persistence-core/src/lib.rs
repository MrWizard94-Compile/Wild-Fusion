pub mod backup;
pub mod journal;
pub mod migration;
pub mod state;
pub mod storage;

pub use backup::{create_backup, hash_dir_files, restore_backup, verify_backup, BackupManifest};
pub use journal::{
    append_partial_torn_frame, append_wal_frame, read_and_verify_wal, WalFrame, GENESIS_PREV_HASH,
};
pub use migration::{migrate_staged, MigrationResult};
pub use state::{
    sha256_hex, DurabilityClass, OpKind, PersistError, PersistedWorldState, WorldMetadata, WorldOp,
    BUILD_VERSION, EXPECTED_CATALOG_SHA256, GENERATOR_VERSION, MAX_PERIODIC_LOSS_MS,
    MAX_PERIODIC_LOSS_OPS, RULESET_VERSION, SCHEMA_VERSION_V1_0, SCHEMA_VERSION_V1_1,
};
pub use storage::{
    commit_op, expected_prefix_sha, read_snapshot, recover_layout, run_crash_step,
    run_rc_r007_step, sample_ops, write_snapshot, RecoveryReport, SnapshotEnvelope, StorageLayout,
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn temp_dir(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("wf-persist-ut-{}-{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn duplicate_tx_idempotent_and_payload_mismatch_rejected() {
        let mut s = PersistedWorldState::initial(EXPECTED_CATALOG_SHA256);
        let (op0, _, _) = sample_ops();
        assert_eq!(s.apply_op(&op0).unwrap(), true);
        assert_eq!(s.apply_op(&op0).unwrap(), false);
        let bad = WorldOp::new(&op0.tx_id, op0.durability, &op0.region_id, op0.kind, &op0.key, 99, op0.expected_revision);
        assert_eq!(s.apply_op(&bad).unwrap_err().code, "DUPLICATE_TX_PAYLOAD_MISMATCH");
        let mut forged = op0.clone();
        forged.payload_sha256 = "deadbeef".to_string();
        assert_eq!(s.apply_op(&forged).unwrap_err().code, "CORRUPT_OP_PAYLOAD");
    }

    #[test]
    fn torn_tail_discarded_and_mid_journal_corrupt_refused() {
        let d = temp_dir("wal");
        let wp = d.join("journal.wal");
        let (op0, op1, _) = sample_ops();
        let f0 = WalFrame::build(1, GENESIS_PREV_HASH, op0);
        let f1 = WalFrame::build(2, &f0.frame_hash, op1);
        append_wal_frame(&wp, &f0, true).unwrap();
        append_partial_torn_frame(&wp, &f1).unwrap();
        let rep = read_and_verify_wal(&wp, None).unwrap();
        assert_eq!(rep.frames.len(), 1);
        assert!(rep.torn_tail_bytes_discarded > 0);

        let d2 = temp_dir("wal_bad");
        let wp2 = d2.join("journal.wal");
        fs::write(&wp2, b"{\"broken\":true}\n{\"second\":true}\n").unwrap();
        assert_eq!(read_and_verify_wal(&wp2, None).unwrap_err().code, "CORRUPT_WAL_FRAME");
        let _ = fs::remove_dir_all(&d);
        let _ = fs::remove_dir_all(&d2);
    }

    #[test]
    fn backup_restore_and_failed_migration_preserve_original() {
        let src = temp_dir("mig_src");
        let bak = temp_dir("mig_bak");
        let dst = temp_dir("mig_dst");
        run_crash_step(StorageLayout::RegionShardedWal, &src, "after_ack", false).unwrap();
        let orig_files = hash_dir_files(&src).unwrap();

        let err = migrate_staged(&src, &bak, StorageLayout::RegionShardedWal, "1.1", true).unwrap_err();
        assert_eq!(err.code, "MIGRATION_INJECTED_FAILURE");
        assert_eq!(hash_dir_files(&src).unwrap(), orig_files);

        let ok = migrate_staged(&src, &bak, StorageLayout::RegionShardedWal, "1.1", false).unwrap();
        assert!(!ok.idempotent_noop);
        let again = migrate_staged(&src, &bak, StorageLayout::RegionShardedWal, "1.1", false).unwrap();
        assert!(again.idempotent_noop);
        assert_eq!(ok.result_state_sha256, again.result_state_sha256);

        let _ = restore_backup(&bak, &dst).unwrap();
        let (restored, _) = recover_layout(StorageLayout::RegionShardedWal, &dst).unwrap();
        assert_eq!(restored.metadata.schema_version, "1.0");
        let _ = fs::remove_dir_all(&src);
        let _ = fs::remove_dir_all(&bak);
        let _ = fs::remove_dir_all(&dst);
    }

    #[test]
    fn wal_payload_value_mutation_and_deleted_first_frame_rejected() {
        let d = temp_dir("tamper_val");
        run_crash_step(StorageLayout::SnapshotPlusWal, &d, "after_ack", false).unwrap();
        let wp = d.join("journal.wal");
        let orig = fs::read_to_string(&wp).unwrap();
        // Mutate op.value without touching payload_sha256 or frame_hash
        let tampered = orig.replacen("\"value\":4", "\"value\":9", 1);
        assert_ne!(orig, tampered);
        fs::write(&wp, &tampered).unwrap();
        assert_eq!(read_and_verify_wal(&wp, None).unwrap_err().code, "CORRUPT_WAL_HASH");

        // Deleting first frame breaks SnapshotPlusWal anchor
        let d2 = temp_dir("tamper_del");
        run_crash_step(StorageLayout::SnapshotPlusWal, &d2, "after_ack", false).unwrap();
        let wp2 = d2.join("journal.wal");
        let raw2 = fs::read_to_string(&wp2).unwrap();
        let lines: Vec<&str> = raw2.lines().collect();
        fs::write(&wp2, format!("{}\n", lines[1])).unwrap();
        assert_eq!(recover_layout(StorageLayout::SnapshotPlusWal, &d2).unwrap_err().code, "CORRUPT_WAL_CHAIN");

        let _ = fs::remove_dir_all(&d);
        let _ = fs::remove_dir_all(&d2);
    }
}
