use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use wf_handoff_core::{AuthorityError, AuthorityState};
use wf_persistence_core::storage::atomic_write_bytes;
use wf_persistence_core::{sha256_hex, EXPECTED_CATALOG_SHA256};

/// Explicit legal state-transition matrix for region ownership lifecycle.
pub fn is_legal_transition(from: AuthorityState, to: AuthorityState) -> bool {
    matches!(
        (from, to),
        (AuthorityState::Unloaded, AuthorityState::Loading)
            | (AuthorityState::Loading, AuthorityState::Active)
            | (AuthorityState::Loading, AuthorityState::Unloaded)
            | (AuthorityState::Active, AuthorityState::Warm)
            | (AuthorityState::Active, AuthorityState::Dormant)
            | (AuthorityState::Active, AuthorityState::HandoffInProgress)
            | (AuthorityState::Active, AuthorityState::Saving)
            | (AuthorityState::Warm, AuthorityState::Active)
            | (AuthorityState::Warm, AuthorityState::Dormant)
            | (AuthorityState::Warm, AuthorityState::Saving)
            | (AuthorityState::Dormant, AuthorityState::Active)
            | (AuthorityState::Dormant, AuthorityState::Saving)
            | (AuthorityState::HandoffInProgress, AuthorityState::Active)
            | (AuthorityState::Saving, AuthorityState::Unloaded)
            | (AuthorityState::Saving, AuthorityState::Active)
            | (AuthorityState::Saving, AuthorityState::Dormant)
    )
}

#[derive(Debug)]
pub struct RegionProcessLock {
    lock_path: PathBuf,
}

impl Drop for RegionProcessLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.lock_path);
    }
}

/// Cross-process exclusive ownership lock using O_CREAT | O_EXCL (`create_new(true)`).
pub fn acquire_region_lock(dir: &Path, region_id: &str) -> Result<RegionProcessLock, AuthorityError> {
    fs::create_dir_all(dir).map_err(|e| AuthorityError::new("IO_ERROR", e.to_string()))?;
    let safe = region_id.replace([':', '/'], "_");
    let lock_path = dir.join(format!("{}.owner.lock", safe));
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&lock_path)
        .map_err(|_| AuthorityError::new("CROSS_PROCESS_LOCK_HELD", format!("lock held for {}", region_id)))?;
    let _ = writeln!(f, "pid={}", std::process::id());
    let _ = f.sync_all();
    Ok(RegionProcessLock { lock_path })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardenedAuthorityRecord {
    pub region_id: String,
    pub state: AuthorityState,
    pub owner_node: String,
    pub owner_epoch: u64,
    pub content_catalog_sha256: String,
    pub generator_version: String,
    pub last_tick_s: u64,
    pub allowed_actors: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HardenedAuthorityStore {
    pub records: BTreeMap<String, HardenedAuthorityRecord>,
    pub highest_issued_epoch: BTreeMap<String, u64>,
}

impl HardenedAuthorityStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn save_to_file(&self, path: &Path) -> Result<(), AuthorityError> {
        let bytes = serde_json::to_vec_pretty(self)
            .map_err(|e| AuthorityError::new("SERDE_ERROR", e.to_string()))?;
        atomic_write_bytes(path, &bytes).map_err(|e| AuthorityError::new(&e.code, e.message))
    }

    pub fn load_from_file(path: &Path) -> Result<Self, AuthorityError> {
        let bytes = fs::read(path).map_err(|e| AuthorityError::new("IO_ERROR", e.to_string()))?;
        serde_json::from_slice(&bytes).map_err(|e| AuthorityError::new("SERDE_ERROR", e.to_string()))
    }

    pub fn load_region(
        &mut self,
        region_id: &str,
        node_id: &str,
        catalog_sha256: &str,
        generator_version: &str,
    ) -> Result<u64, AuthorityError> {
        if catalog_sha256 != EXPECTED_CATALOG_SHA256 {
            return Err(AuthorityError::new(
                "CONTENT_CATALOG_MISMATCH",
                format!("got {} != expected {}", catalog_sha256, EXPECTED_CATALOG_SHA256),
            ));
        }
        if let Some(existing) = self.records.get(region_id) {
            if existing.state != AuthorityState::Unloaded {
                return Err(AuthorityError::new(
                    "DUPLICATE_LOAD_REJECTED",
                    format!(
                        "region {} already resident on {} in state {:?}",
                        region_id, existing.owner_node, existing.state
                    ),
                ));
            }
            if existing.content_catalog_sha256 != catalog_sha256 {
                return Err(AuthorityError::new("CONTENT_CATALOG_MISMATCH", region_id));
            }
            if existing.generator_version != generator_version {
                return Err(AuthorityError::new(
                    "GENERATOR_VERSION_MISMATCH_NO_SILENT_REROLL",
                    region_id,
                ));
            }
        }

        let prev_high = self
            .highest_issued_epoch
            .get(region_id)
            .copied()
            .unwrap_or(0)
            .max(self.records.get(region_id).map(|r| r.owner_epoch).unwrap_or(0));
        let epoch = prev_high
            .checked_add(1)
            .ok_or_else(|| AuthorityError::new("EPOCH_OVERFLOW", region_id))?;
        self.highest_issued_epoch.insert(region_id.to_string(), epoch);

        // Player "p1" is explicitly excluded from lifecycle controller actors.
        let rec = self
            .records
            .entry(region_id.to_string())
            .or_insert_with(|| HardenedAuthorityRecord {
                region_id: region_id.to_string(),
                state: AuthorityState::Unloaded,
                owner_node: node_id.to_string(),
                owner_epoch: epoch,
                content_catalog_sha256: catalog_sha256.to_string(),
                generator_version: generator_version.to_string(),
                last_tick_s: 0,
                allowed_actors: vec!["system".to_string(), "region_controller".to_string()],
            });
        rec.state = AuthorityState::Loading;
        rec.owner_node = node_id.to_string();
        rec.owner_epoch = epoch;
        rec.state = AuthorityState::Active;
        Ok(epoch)
    }

    pub fn transition_state(
        &mut self,
        region_id: &str,
        epoch: u64,
        actor: &str,
        target: AuthorityState,
    ) -> Result<(), AuthorityError> {
        let rec = self
            .records
            .get_mut(region_id)
            .ok_or_else(|| AuthorityError::new("REGION_NOT_FOUND", region_id))?;
        if !rec.allowed_actors.iter().any(|a| a == actor) {
            return Err(AuthorityError::new(
                "UNAUTHORIZED_TRANSITION_MUTATION",
                format!("actor {} denied transition on {}", actor, region_id),
            ));
        }
        if rec.owner_epoch != epoch {
            return Err(AuthorityError::new(
                "STALE_OWNER_EPOCH",
                format!("got epoch {} != current {}", epoch, rec.owner_epoch),
            ));
        }
        if !is_legal_transition(rec.state, target) {
            return Err(AuthorityError::new(
                "ILLEGAL_STATE_TRANSITION",
                format!("{:?} -> {:?}", rec.state, target),
            ));
        }
        rec.state = target;
        Ok(())
    }

    pub fn begin_handoff(
        &mut self,
        region_id: &str,
        old_epoch: u64,
        actor: &str,
    ) -> Result<(), AuthorityError> {
        let rec = self
            .records
            .get_mut(region_id)
            .ok_or_else(|| AuthorityError::new("REGION_NOT_FOUND", region_id))?;
        if !rec.allowed_actors.iter().any(|a| a == actor) {
            return Err(AuthorityError::new("UNAUTHORIZED_TRANSITION_MUTATION", actor));
        }
        if rec.owner_epoch != old_epoch {
            return Err(AuthorityError::new("STALE_OWNER_EPOCH", format!("{} != {}", old_epoch, rec.owner_epoch)));
        }
        if !matches!(rec.state, AuthorityState::Active) {
            return Err(AuthorityError::new(
                "ILLEGAL_HANDOFF_STATE",
                format!("cannot begin handoff from {:?}", rec.state),
            ));
        }
        rec.state = AuthorityState::HandoffInProgress;
        Ok(())
    }

    pub fn complete_handoff(
        &mut self,
        region_id: &str,
        old_epoch: u64,
        new_node: &str,
        actor: &str,
    ) -> Result<u64, AuthorityError> {
        let prev_high = self.highest_issued_epoch.get(region_id).copied().unwrap_or(0);
        let rec = self
            .records
            .get_mut(region_id)
            .ok_or_else(|| AuthorityError::new("REGION_NOT_FOUND", region_id))?;
        if !rec.allowed_actors.iter().any(|a| a == actor) {
            return Err(AuthorityError::new("UNAUTHORIZED_TRANSITION_MUTATION", actor));
        }
        if rec.owner_epoch != old_epoch {
            return Err(AuthorityError::new("STALE_OWNER_EPOCH", format!("{} != {}", old_epoch, rec.owner_epoch)));
        }
        if rec.state != AuthorityState::HandoffInProgress {
            return Err(AuthorityError::new("ILLEGAL_HANDOFF_STATE", format!("{:?}", rec.state)));
        }
        let next = prev_high
            .max(old_epoch)
            .checked_add(1)
            .ok_or_else(|| AuthorityError::new("EPOCH_OVERFLOW", region_id))?;
        self.highest_issued_epoch.insert(region_id.to_string(), next);
        rec.owner_node = new_node.to_string();
        rec.owner_epoch = next;
        rec.state = AuthorityState::Active;
        Ok(next)
    }

    pub fn handoff_region(
        &mut self,
        region_id: &str,
        old_epoch: u64,
        new_node: &str,
        actor: &str,
    ) -> Result<u64, AuthorityError> {
        self.begin_handoff(region_id, old_epoch, actor)?;
        self.complete_handoff(region_id, old_epoch, new_node, actor)
    }

    pub fn digest_sha256(&self) -> String {
        sha256_hex(&serde_json::to_vec(self).unwrap_or_default())
    }
}
