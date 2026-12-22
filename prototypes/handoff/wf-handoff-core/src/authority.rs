use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use wf_persistence_core::storage::atomic_write_bytes;
use wf_persistence_core::{sha256_hex, EXPECTED_CATALOG_SHA256};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthorityState {
    Unloaded,
    Loading,
    Active,
    Warm,
    Dormant,
    HandoffInProgress,
    Saving,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthorityError {
    pub code: String,
    pub message: String,
}

impl AuthorityError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegionAuthorityRecord {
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
pub struct AuthorityStore {
    pub records: BTreeMap<String, RegionAuthorityRecord>,
    pub highest_issued_epoch: BTreeMap<String, u64>,
}

impl AuthorityStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Persists authority metadata durably so owner_epoch remains monotonic across restarts.
    pub fn save_to_file(&self, path: &Path) -> Result<(), AuthorityError> {
        let bytes = serde_json::to_vec_pretty(self)
            .map_err(|e| AuthorityError::new("SERDE_ERROR", e.to_string()))?;
        atomic_write_bytes(path, &bytes)
            .map_err(|e| AuthorityError::new(&e.code, e.message))
    }

    pub fn load_from_file(path: &Path) -> Result<Self, AuthorityError> {
        let bytes = fs::read(path).map_err(|e| AuthorityError::new("IO_ERROR", e.to_string()))?;
        serde_json::from_slice(&bytes).map_err(|e| AuthorityError::new("SERDE_ERROR", e.to_string()))
    }

    /// Loads or activates a region. Guards ALL non-Unloaded resident states (including Dormant
    /// and HandoffInProgress!) against duplicate load, enforces catalog SHA match, and issues
    /// strictly monotonic owner_epoch derived from durable highest_issued_epoch.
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
        let epoch = prev_high.saturating_add(1);
        self.highest_issued_epoch.insert(region_id.to_string(), epoch);

        let rec = self
            .records
            .entry(region_id.to_string())
            .or_insert_with(|| RegionAuthorityRecord {
                region_id: region_id.to_string(),
                state: AuthorityState::Unloaded,
                owner_node: node_id.to_string(),
                owner_epoch: epoch,
                content_catalog_sha256: catalog_sha256.to_string(),
                generator_version: generator_version.to_string(),
                last_tick_s: 0,
                allowed_actors: vec!["system".to_string(), "p1".to_string()],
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
        rec.state = target;
        Ok(())
    }

    pub fn handoff_region(
        &mut self,
        region_id: &str,
        old_epoch: u64,
        new_node: &str,
        actor: &str,
    ) -> Result<u64, AuthorityError> {
        let rec = self
            .records
            .get_mut(region_id)
            .ok_or_else(|| AuthorityError::new("REGION_NOT_FOUND", region_id))?;
        if !rec.allowed_actors.iter().any(|a| a == actor) {
            return Err(AuthorityError::new("UNAUTHORIZED_TRANSITION_MUTATION", actor));
        }
        if rec.owner_epoch != old_epoch {
            return Err(AuthorityError::new(
                "STALE_OWNER_EPOCH",
                format!("got {} != current {}", old_epoch, rec.owner_epoch),
            ));
        }
        rec.state = AuthorityState::HandoffInProgress;
        let next = self
            .highest_issued_epoch
            .get(region_id)
            .copied()
            .unwrap_or(old_epoch)
            .saturating_add(1);
        self.highest_issued_epoch.insert(region_id.to_string(), next);
        rec.owner_node = new_node.to_string();
        rec.owner_epoch = next;
        rec.state = AuthorityState::Active;
        Ok(next)
    }

    pub fn active_owner_count(&self, region_id: &str) -> usize {
        match self.records.get(region_id) {
            Some(r) if r.state != AuthorityState::Unloaded => 1,
            _ => 0,
        }
    }

    pub fn digest_sha256(&self) -> String {
        sha256_hex(&serde_json::to_vec(self).unwrap_or_default())
    }
}
