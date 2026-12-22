use crate::seed::{generate_region_baseline, sha256_hex, RegionBaseline};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct RegionCoord {
    pub rx: i32,
    pub ry: i32,
}

impl RegionCoord {
    pub fn id(&self) -> String {
        format!("reg:{}_{}", self.rx, self.ry)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RegionState {
    Unloaded,
    Loading,
    Active,
    Warm,
    Dormant,
    Saving,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlacedStructure {
    pub structure_id: String,
    pub kind: String,
    pub owner_id: String,
    pub wx_m: i32,
    pub wy_m: i32,
    pub reinforced_foundation: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoundaryEndpoint {
    pub endpoint_id: String,
    pub peer_region_id: String,
    pub peer_endpoint_id: String,
    pub link_kind: String, // "belt" | "power"
    pub wx_m: i32,
    pub wy_m: i32,
    pub escrow_items: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegionDeltas {
    pub deposit_depletion: BTreeMap<String, u64>,
    pub claimed_pois: BTreeSet<String>,
    pub terrain_edits_mm: BTreeMap<String, i32>, // key "wx:wy"
    pub structures: BTreeMap<String, PlacedStructure>,
    pub boundary_endpoints: BTreeMap<String, BoundaryEndpoint>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistedRegionRecord {
    pub region_id: String,
    pub rx: i32,
    pub ry: i32,
    pub edge_m: i32,
    pub generator_version: String,
    pub content_catalog_sha256: String,
    pub persistence_revision: u64,
    pub owner_epoch: u64,
    pub baseline_sha256: String,
    pub state: RegionState,
    pub deltas: RegionDeltas,
}

impl PersistedRegionRecord {
    pub fn canonical_sha256(&self) -> String {
        sha256_hex(&serde_json::to_vec(self).unwrap_or_default())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegionError {
    pub code: String,
    pub message: String,
}

impl RegionError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

pub struct ResidentRegion {
    pub baseline: RegionBaseline,
    pub record: PersistedRegionRecord,
    pub owner_node_id: String,
}

pub struct RegionLifecycleManager {
    pub seed: u64,
    pub generator_version: String,
    pub content_catalog_sha256: String,
    pub edge_m: i32,
    pub catalog_items: Vec<String>,
    pub resident: BTreeMap<RegionCoord, ResidentRegion>,
    pub persisted_store: BTreeMap<RegionCoord, PersistedRegionRecord>,
    pub next_epoch: BTreeMap<RegionCoord, u64>,
}

impl RegionLifecycleManager {
    pub fn new(
        seed: u64,
        generator_version: &str,
        content_catalog_sha256: &str,
        edge_m: i32,
        catalog_items: Vec<String>,
    ) -> Self {
        Self {
            seed,
            generator_version: generator_version.to_string(),
            content_catalog_sha256: content_catalog_sha256.to_string(),
            edge_m,
            catalog_items,
            resident: BTreeMap::new(),
            persisted_store: BTreeMap::new(),
            next_epoch: BTreeMap::new(),
        }
    }

    pub fn load_region(&mut self, coord: RegionCoord, node_id: &str) -> Result<u64, RegionError> {
        if let Some(existing) = self.resident.get(&coord) {
            if matches!(
                existing.record.state,
                RegionState::Loading | RegionState::Active | RegionState::Warm | RegionState::Saving
            ) {
                return Err(RegionError::new(
                    "DUPLICATE_LOAD_REJECTED",
                    format!("region {} already owned in state {:?}", coord.id(), existing.record.state),
                ));
            }
        }

        let baseline = generate_region_baseline(
            self.seed,
            &self.generator_version,
            coord.rx,
            coord.ry,
            self.edge_m,
            &self.catalog_items,
        );

        let mut record = if let Some(saved) = self.persisted_store.get(&coord) {
            if saved.generator_version != self.generator_version {
                return Err(RegionError::new(
                    "GENERATOR_VERSION_MISMATCH_NO_SILENT_REROLL",
                    format!(
                        "persisted {} != requested {}",
                        saved.generator_version, self.generator_version
                    ),
                ));
            }
            if saved.baseline_sha256 != baseline.baseline_sha256 {
                return Err(RegionError::new(
                    "BASELINE_DIGEST_MISMATCH",
                    format!("region {} baseline changed unexpectedly", coord.id()),
                ));
            }
            saved.clone()
        } else {
            PersistedRegionRecord {
                region_id: coord.id(),
                rx: coord.rx,
                ry: coord.ry,
                edge_m: self.edge_m,
                generator_version: self.generator_version.clone(),
                content_catalog_sha256: self.content_catalog_sha256.clone(),
                persistence_revision: 0,
                owner_epoch: 0,
                baseline_sha256: baseline.baseline_sha256.clone(),
                state: RegionState::Unloaded,
                deltas: RegionDeltas::default(),
            }
        };

        let epoch = self.next_epoch.get(&coord).copied().unwrap_or(0) + 1;
        self.next_epoch.insert(coord, epoch);
        record.owner_epoch = epoch;
        record.state = RegionState::Loading;
        record.state = RegionState::Active;

        self.resident.insert(
            coord,
            ResidentRegion {
                baseline,
                record,
                owner_node_id: node_id.to_string(),
            },
        );
        Ok(epoch)
    }

    pub fn transition_state(
        &mut self,
        coord: RegionCoord,
        epoch: u64,
        target: RegionState,
    ) -> Result<(), RegionError> {
        let reg = self
            .resident
            .get_mut(&coord)
            .ok_or_else(|| RegionError::new("REGION_NOT_LOADED", coord.id()))?;
        if reg.record.owner_epoch != epoch {
            return Err(RegionError::new(
                "STALE_OWNER_EPOCH",
                format!("got epoch {} != current {}", epoch, reg.record.owner_epoch),
            ));
        }
        reg.record.state = target;
        Ok(())
    }

    pub fn deplete_deposit(
        &mut self,
        coord: RegionCoord,
        epoch: u64,
        deposit_id: &str,
        amount: u64,
    ) -> Result<u64, RegionError> {
        let reg = self
            .resident
            .get_mut(&coord)
            .ok_or_else(|| RegionError::new("REGION_NOT_LOADED", coord.id()))?;
        if reg.record.owner_epoch != epoch {
            return Err(RegionError::new("STALE_OWNER_EPOCH", coord.id()));
        }
        let dep = reg
            .baseline
            .deposits
            .iter()
            .find(|d| d.deposit_id == deposit_id)
            .ok_or_else(|| RegionError::new("DEPOSIT_NOT_FOUND", deposit_id))?;
        let already = reg.record.deltas.deposit_depletion.get(deposit_id).copied().unwrap_or(0);
        let rem = dep.initial_capacity.saturating_sub(already);
        if amount > rem {
            return Err(RegionError::new(
                "DEPOSIT_EXHAUSTED",
                format!("requested {} > remaining {}", amount, rem),
            ));
        }
        let next = already.saturating_add(amount);
        reg.record.deltas.deposit_depletion.insert(deposit_id.to_string(), next);
        reg.record.persistence_revision = reg.record.persistence_revision.saturating_add(1);
        Ok(dep.initial_capacity.saturating_sub(next))
    }

    pub fn claim_poi(&mut self, coord: RegionCoord, epoch: u64, poi_id: &str) -> Result<u64, RegionError> {
        let reg = self
            .resident
            .get_mut(&coord)
            .ok_or_else(|| RegionError::new("REGION_NOT_LOADED", coord.id()))?;
        if reg.record.owner_epoch != epoch {
            return Err(RegionError::new("STALE_OWNER_EPOCH", coord.id()));
        }
        let poi = reg
            .baseline
            .pois
            .iter()
            .find(|p| p.poi_id == poi_id)
            .ok_or_else(|| RegionError::new("POI_NOT_FOUND", poi_id))?;
        if poi.finite_per_instance && reg.record.deltas.claimed_pois.contains(poi_id) {
            return Err(RegionError::new("POI_ALREADY_CLAIMED", poi_id));
        }
        if poi.finite_per_instance {
            reg.record.deltas.claimed_pois.insert(poi_id.to_string());
        }
        reg.record.persistence_revision = reg.record.persistence_revision.saturating_add(1);
        Ok(poi.reward_qty)
    }

    pub fn save_and_unload(&mut self, coord: RegionCoord, epoch: u64) -> Result<PersistedRegionRecord, RegionError> {
        {
            let reg = self
                .resident
                .get_mut(&coord)
                .ok_or_else(|| RegionError::new("REGION_NOT_LOADED", coord.id()))?;
            if reg.record.owner_epoch != epoch {
                return Err(RegionError::new("STALE_OWNER_EPOCH", coord.id()));
            }
            reg.record.state = RegionState::Saving;
            reg.record.state = RegionState::Unloaded;
        }
        let removed = self.resident.remove(&coord).unwrap();
        self.persisted_store.insert(coord, removed.record.clone());
        Ok(removed.record)
    }

    pub fn remaining_deposit(&self, coord: RegionCoord, deposit_id: &str) -> Option<u64> {
        let reg = self.resident.get(&coord)?;
        let dep = reg.baseline.deposits.iter().find(|d| d.deposit_id == deposit_id)?;
        let used = reg.record.deltas.deposit_depletion.get(deposit_id).copied().unwrap_or(0);
        Some(dep.initial_capacity.saturating_sub(used))
    }
}
