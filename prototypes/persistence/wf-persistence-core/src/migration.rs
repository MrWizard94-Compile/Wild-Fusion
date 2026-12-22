use crate::backup::{create_backup, hash_dir_files};
use crate::state::{
    PersistError, EXPECTED_CATALOG_SHA256, SCHEMA_VERSION_V1_0, SCHEMA_VERSION_V1_1,
};
use crate::storage::{read_snapshot, recover_layout, write_snapshot, SnapshotEnvelope, StorageLayout};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationResult {
    pub source_schema: String,
    pub target_schema: String,
    pub original_state_sha256: String,
    pub result_state_sha256: String,
    pub idempotent_noop: bool,
    pub backup_manifest_sha256: String,
    pub staging_quarantined: bool,
}

pub fn migrate_staged(
    src_dir: &Path,
    backup_dir: &Path,
    layout: StorageLayout,
    target_schema: &str,
    inject_fail: bool,
) -> Result<MigrationResult, PersistError> {
    if target_schema != SCHEMA_VERSION_V1_0 && target_schema != SCHEMA_VERSION_V1_1 {
        return Err(PersistError::new(
            "UNSUPPORTED_SCHEMA_VERSION",
            format!("unsupported target schema {}", target_schema),
        ));
    }

    // 1. Validate source integrity strictly before creating staging copy
    let orig_snap = read_snapshot(&src_dir.join("snapshot.json"))?;
    if orig_snap.schema_version != SCHEMA_VERSION_V1_0 && orig_snap.schema_version != SCHEMA_VERSION_V1_1 {
        return Err(PersistError::new(
            "UNSUPPORTED_SCHEMA_VERSION",
            format!("unsupported source schema {}", orig_snap.schema_version),
        ));
    }
    if orig_snap.state.metadata.content_catalog_sha256 != EXPECTED_CATALOG_SHA256 {
        return Err(PersistError::new(
            "CONTENT_VERSION_MISMATCH",
            "catalog sha256 mismatch; refusing silent migration",
        ));
    }
    let (mut state, _) = recover_layout(layout, src_dir)?;
    let original_sha = state.canonical_sha256();
    let original_files = hash_dir_files(src_dir)?;

    // 2. Idempotent repeat migration check — never overwrite an existing pre-migration backup!
    if state.metadata.schema_version == target_schema {
        let backup_manifest_sha = if backup_dir.join("backup-manifest.json").exists() {
            crate::backup::verify_backup(backup_dir)?.manifest_sha256
        } else {
            create_backup(src_dir, backup_dir, layout, "backup:idempotent")?.manifest_sha256
        };
        return Ok(MigrationResult {
            source_schema: orig_snap.schema_version,
            target_schema: target_schema.to_string(),
            original_state_sha256: original_sha.clone(),
            result_state_sha256: original_sha,
            idempotent_noop: true,
            backup_manifest_sha256: backup_manifest_sha,
            staging_quarantined: false,
        });
    }

    if state.metadata.schema_version == SCHEMA_VERSION_V1_1 && target_schema == SCHEMA_VERSION_V1_0 {
        return Err(PersistError::new(
            "UNSUPPORTED_DOWNGRADE",
            "cannot silently downgrade schema 1.1 to 1.0; use backup restore",
        ));
    }

    // 3. Create verified backup before touching staging copy
    let backup = create_backup(src_dir, backup_dir, layout, "backup:pre_migration")?;

    // 4. Perform migration strictly in staging copy
    let staging_dir = src_dir.with_extension("staging");
    let _ = fs::remove_dir_all(&staging_dir);
    fs::create_dir_all(&staging_dir).map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;

    state.metadata.schema_version = SCHEMA_VERSION_V1_1.to_string();
    state.metadata.migration_note = Some("migrated_v1.0_to_v1.1".to_string());
    let staged_env = SnapshotEnvelope::seal(state.clone(), orig_snap.wal_seq, &orig_snap.wal_hash);
    write_snapshot(&staging_dir.join("snapshot.json"), &staged_env)?;

    if inject_fail {
        let _ = fs::remove_dir_all(&staging_dir);
        let after_files = hash_dir_files(src_dir)?;
        assert_eq!(original_files, after_files, "original directory must stay untouched on failed migration");
        return Err(PersistError::new(
            "MIGRATION_INJECTED_FAILURE",
            "failed migration aborted cleanly; original and backup intact",
        ));
    }

    // 5. Re-validate staged snapshot before atomic swap into source
    let verified = read_snapshot(&staging_dir.join("snapshot.json"))?;
    fs::rename(staging_dir.join("snapshot.json"), src_dir.join("snapshot.json"))
        .map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
    crate::journal::fsync_dir(src_dir);
    let _ = fs::remove_dir_all(&staging_dir);

    Ok(MigrationResult {
        source_schema: orig_snap.schema_version,
        target_schema: verified.schema_version,
        original_state_sha256: original_sha,
        result_state_sha256: verified.state_sha256,
        idempotent_noop: false,
        backup_manifest_sha256: backup.manifest_sha256,
        staging_quarantined: false,
    })
}
