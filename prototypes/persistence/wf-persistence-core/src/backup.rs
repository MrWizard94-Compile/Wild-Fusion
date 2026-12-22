use crate::state::{sha256_hex, PersistError};
use crate::storage::{atomic_write_bytes, recover_layout, StorageLayout};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupManifest {
    pub schema_version: String,
    pub backup_id: String,
    pub files: BTreeMap<String, String>,
    pub state_sha256: String,
    pub manifest_sha256: String,
}

pub fn hash_dir_files(dir: &Path) -> Result<BTreeMap<String, String>, PersistError> {
    let mut map = BTreeMap::new();
    for ent in fs::read_dir(dir).map_err(|e| PersistError::new("IO_ERROR", e.to_string()))? {
        let ent = ent.map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
        let name = ent.file_name().to_string_lossy().to_string();
        if name == "backup-manifest.json" || name.ends_with(".tmp") {
            continue;
        }
        let path = ent.path();
        if path.is_file() {
            let bytes = fs::read(&path).map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
            map.insert(name, sha256_hex(&bytes));
        }
    }
    Ok(map)
}

pub fn create_backup(src_dir: &Path, backup_dir: &Path, layout: StorageLayout, backup_id: &str) -> Result<BackupManifest, PersistError> {
    let (state, _) = recover_layout(layout, src_dir)?;
    fs::create_dir_all(backup_dir).map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
    let mut files = BTreeMap::new();
    for ent in fs::read_dir(src_dir).map_err(|e| PersistError::new("IO_ERROR", e.to_string()))? {
        let ent = ent.map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
        let name = ent.file_name().to_string_lossy().to_string();
        if name == "backup-manifest.json" || name.ends_with(".tmp") {
            continue;
        }
        let p = ent.path();
        if p.is_file() {
            let bytes = fs::read(&p).map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
            atomic_write_bytes(&backup_dir.join(&name), &bytes)?;
            files.insert(name, sha256_hex(&bytes));
        }
    }
    let raw = format!("{}|{}|{}", state.metadata.schema_version, backup_id, serde_json::to_string(&files).unwrap_or_default());
    let manifest = BackupManifest {
        schema_version: state.metadata.schema_version.clone(),
        backup_id: backup_id.to_string(),
        files,
        state_sha256: state.canonical_sha256(),
        manifest_sha256: sha256_hex(raw.as_bytes()),
    };
    atomic_write_bytes(
        &backup_dir.join("backup-manifest.json"),
        &serde_json::to_vec_pretty(&manifest).unwrap(),
    )?;
    Ok(manifest)
}

pub fn verify_backup(backup_dir: &Path) -> Result<BackupManifest, PersistError> {
    let mbytes = fs::read(backup_dir.join("backup-manifest.json"))
        .map_err(|e| PersistError::new("MISSING_BACKUP_MANIFEST", e.to_string()))?;
    let manifest: BackupManifest = serde_json::from_slice(&mbytes)
        .map_err(|e| PersistError::new("CORRUPT_BACKUP", e.to_string()))?;
    for (fname, expected) in &manifest.files {
        let actual_bytes = fs::read(backup_dir.join(fname))
            .map_err(|_| PersistError::new("CORRUPT_BACKUP", format!("missing {}", fname)))?;
        if sha256_hex(&actual_bytes) != *expected {
            return Err(PersistError::new("CORRUPT_BACKUP", format!("checksum mismatch {}", fname)));
        }
    }
    let raw = format!(
        "{}|{}|{}",
        manifest.schema_version,
        manifest.backup_id,
        serde_json::to_string(&manifest.files).unwrap_or_default()
    );
    if manifest.manifest_sha256 != sha256_hex(raw.as_bytes()) {
        return Err(PersistError::new("CORRUPT_BACKUP", "manifest_sha256 mismatch"));
    }
    Ok(manifest)
}

pub fn restore_backup(backup_dir: &Path, dst_dir: &Path) -> Result<BackupManifest, PersistError> {
    let manifest = verify_backup(backup_dir)?;
    fs::create_dir_all(dst_dir).map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
    for fname in manifest.files.keys() {
        let bytes = fs::read(backup_dir.join(fname))
            .map_err(|e| PersistError::new("IO_ERROR", e.to_string()))?;
        atomic_write_bytes(&dst_dir.join(fname), &bytes)?;
    }
    Ok(manifest)
}
