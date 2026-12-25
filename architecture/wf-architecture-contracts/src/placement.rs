//! D-17 HYBRID Placement & Blueprint Determinism Contract.
//! Enforces:
//! - Integer-millimeter world coordinates and integer-millidegree yaw (cross-OS bit-exact).
//! - H01: Concurrent overlapping placement is rejected atomically with zero double debit.
//! - H02: Save/reload and blueprint export/import preserve exact canonical SHA-256 hashes.

use crate::canonical::CanonicalHasher;
use crate::projection::ContractError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const GRID_CELL_MM: i64 = 2000;
pub const HYBRID_FINE_STEP_MM: i64 = 250;
pub const REGION_EDGE_MM: i64 = 256_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlacementMode {
    Grid,
    HybridGrid,
    HybridFineSnap,
    Free,
}

impl PlacementMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Grid => "GRID",
            Self::HybridGrid => "HYBRID_GRID",
            Self::HybridFineSnap => "HYBRID_FINE_SNAP",
            Self::Free => "FREE",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FootprintMm {
    pub width_x_mm: i64,
    pub depth_z_mm: i64,
    pub height_y_mm: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceStructureRequest {
    pub request_id: String,
    pub actor_id: String,
    pub region_id: String,
    pub archetype_id: String,
    pub mode: PlacementMode,
    pub pos_mm: [i64; 3],
    pub yaw_mdeg: i32,
    pub footprint_mm: FootprintMm,
    pub cost_item_id: String,
    pub cost_qty: u64,
}

impl PlaceStructureRequest {
    pub fn payload_digest(&self) -> String {
        let mut h = CanonicalHasher::new("wf-d17-place-req-v1.0");
        h.write_str(&self.actor_id);
        h.write_str(&self.region_id);
        h.write_str(&self.archetype_id);
        h.write_str(self.mode.as_str());
        h.write_i64(self.pos_mm[0]);
        h.write_i64(self.pos_mm[1]);
        h.write_i64(self.pos_mm[2]);
        h.write_i32(self.yaw_mdeg);
        h.write_i64(self.footprint_mm.width_x_mm);
        h.write_i64(self.footprint_mm.depth_z_mm);
        h.write_i64(self.footprint_mm.height_y_mm);
        h.write_str(&self.cost_item_id);
        h.write_u64(self.cost_qty);
        h.finalize_hex()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlacedStructure {
    pub structure_id: String,
    pub actor_id: String,
    pub region_id: String,
    pub archetype_id: String,
    pub mode: PlacementMode,
    pub snapped_pos_mm: [i64; 3],
    pub snapped_yaw_mdeg: i32,
    pub footprint_mm: FootprintMm,
    pub committed_revision: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlacementReceipt {
    pub request_id: String,
    pub structure_id: String,
    pub committed_revision: u64,
    pub snapped_pos_mm: [i64; 3],
    pub snapped_yaw_mdeg: i32,
    pub debited_item_id: String,
    pub debited_qty: u64,
    pub idempotent_replay: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlueprintEntry {
    pub archetype_id: String,
    pub mode: PlacementMode,
    pub rel_pos_mm: [i64; 3],
    pub yaw_mdeg: i32,
    pub footprint_mm: FootprintMm,
    pub cost_item_id: String,
    pub cost_qty: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlueprintPayload {
    pub schema_version: String,
    pub blueprint_name: String,
    pub entries: Vec<BlueprintEntry>,
    pub blueprint_sha256: String,
}

impl BlueprintPayload {
    pub fn compute_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-d17-blueprint-v1.0");
        h.write_str(&self.schema_version);
        h.write_str(&self.blueprint_name);
        h.write_u64(self.entries.len() as u64);
        for e in &self.entries {
            h.write_str(&e.archetype_id);
            h.write_str(e.mode.as_str());
            h.write_i64(e.rel_pos_mm[0]);
            h.write_i64(e.rel_pos_mm[1]);
            h.write_i64(e.rel_pos_mm[2]);
            h.write_i32(e.yaw_mdeg);
            h.write_i64(e.footprint_mm.width_x_mm);
            h.write_i64(e.footprint_mm.depth_z_mm);
            h.write_i64(e.footprint_mm.height_y_mm);
            h.write_str(&e.cost_item_id);
            h.write_u64(e.cost_qty);
        }
        h.finalize_hex()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct CommittedRequestRecord {
    payload_digest: String,
    receipt: PlacementReceipt,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HybridPlacementEngine {
    pub revision: u64,
    pub next_seq: u64,
    pub inventories: BTreeMap<String, BTreeMap<String, u64>>,
    pub structures: BTreeMap<String, PlacedStructure>,
    committed_requests: BTreeMap<String, CommittedRequestRecord>,
}

fn snap_coord(value_mm: i64, step_mm: i64) -> i64 {
    let half = step_mm / 2;
    if value_mm >= 0 {
        ((value_mm + half) / step_mm) * step_mm
    } else {
        ((value_mm - half) / step_mm) * step_mm
    }
}

fn normalize_yaw(yaw_mdeg: i32, step_mdeg: i32) -> i32 {
    let rem = yaw_mdeg.rem_euclid(360_000);
    let snapped = ((rem + step_mdeg / 2) / step_mdeg) * step_mdeg;
    snapped.rem_euclid(360_000)
}

fn snap_pose(mode: PlacementMode, pos_mm: [i64; 3], yaw_mdeg: i32) -> ([i64; 3], i32) {
    match mode {
        PlacementMode::Grid | PlacementMode::HybridGrid => (
            [
                snap_coord(pos_mm[0], GRID_CELL_MM),
                snap_coord(pos_mm[1], HYBRID_FINE_STEP_MM),
                snap_coord(pos_mm[2], GRID_CELL_MM),
            ],
            normalize_yaw(yaw_mdeg, 90_000),
        ),
        PlacementMode::HybridFineSnap => (
            [
                snap_coord(pos_mm[0], HYBRID_FINE_STEP_MM),
                snap_coord(pos_mm[1], HYBRID_FINE_STEP_MM),
                snap_coord(pos_mm[2], HYBRID_FINE_STEP_MM),
            ],
            normalize_yaw(yaw_mdeg, 15_000),
        ),
        PlacementMode::Free => (pos_mm, normalize_yaw(yaw_mdeg, 1_000)),
    }
}

fn aabb_overlaps(
    pos_a: [i64; 3],
    fp_a: &FootprintMm,
    pos_b: [i64; 3],
    fp_b: &FootprintMm,
) -> bool {
    let a_min_x = pos_a[0] - fp_a.width_x_mm / 2;
    let a_max_x = a_min_x + fp_a.width_x_mm;
    let b_min_x = pos_b[0] - fp_b.width_x_mm / 2;
    let b_max_x = b_min_x + fp_b.width_x_mm;

    let a_min_y = pos_a[1];
    let a_max_y = pos_a[1] + fp_a.height_y_mm;
    let b_min_y = pos_b[1];
    let b_max_y = pos_b[1] + fp_b.height_y_mm;

    let a_min_z = pos_a[2] - fp_a.depth_z_mm / 2;
    let a_max_z = a_min_z + fp_a.depth_z_mm;
    let b_min_z = pos_b[2] - fp_b.depth_z_mm / 2;
    let b_max_z = b_min_z + fp_b.depth_z_mm;

    a_min_x < b_max_x
        && a_max_x > b_min_x
        && a_min_y < b_max_y
        && a_max_y > b_min_y
        && a_min_z < b_max_z
        && a_max_z > b_min_z
}

impl Default for HybridPlacementEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl HybridPlacementEngine {
    pub fn new() -> Self {
        Self {
            revision: 0,
            next_seq: 1,
            inventories: BTreeMap::new(),
            structures: BTreeMap::new(),
            committed_requests: BTreeMap::new(),
        }
    }

    pub fn grant_inventory(&mut self, actor_id: &str, item_id: &str, qty: u64) {
        let entry = self
            .inventories
            .entry(actor_id.to_string())
            .or_default()
            .entry(item_id.to_string())
            .or_insert(0);
        *entry += qty;
    }

    pub fn inventory_qty(&self, actor_id: &str, item_id: &str) -> u64 {
        self.inventories
            .get(actor_id)
            .and_then(|inv| inv.get(item_id))
            .copied()
            .unwrap_or(0)
    }

    pub fn place_structure(
        &mut self,
        req: &PlaceStructureRequest,
    ) -> Result<PlacementReceipt, ContractError> {
        if req.footprint_mm.width_x_mm <= 0
            || req.footprint_mm.depth_z_mm <= 0
            || req.footprint_mm.height_y_mm <= 0
        {
            return Err(ContractError::new(
                "INVALID_FOOTPRINT",
                "footprint dimensions must be positive integer millimeters",
            ));
        }

        let payload_digest = req.payload_digest();
        if let Some(prev) = self.committed_requests.get(&req.request_id) {
            if prev.payload_digest == payload_digest {
                let mut replay = prev.receipt.clone();
                replay.idempotent_replay = true;
                return Ok(replay);
            }
            return Err(ContractError::new(
                "IDEMPOTENCY_CONFLICT",
                format!(
                    "request {} reused with conflicting payload",
                    req.request_id
                ),
            ));
        }

        let (snapped_pos, snapped_yaw) = snap_pose(req.mode, req.pos_mm, req.yaw_mdeg);

        for existing in self.structures.values() {
            if existing.region_id == req.region_id
                && aabb_overlaps(
                    snapped_pos,
                    &req.footprint_mm,
                    existing.snapped_pos_mm,
                    &existing.footprint_mm,
                )
            {
                return Err(ContractError::new(
                    "CONCURRENT_OVERLAP_REJECTED",
                    format!(
                        "placement overlaps existing structure {} in {}",
                        existing.structure_id, req.region_id
                    ),
                ));
            }
        }

        let available = self.inventory_qty(&req.actor_id, &req.cost_item_id);
        if available < req.cost_qty {
            return Err(ContractError::new(
                "INSUFFICIENT_FUNDS",
                format!(
                    "actor {} has {} of {}, needs {}",
                    req.actor_id, available, req.cost_item_id, req.cost_qty
                ),
            ));
        }

        if req.cost_qty > 0 {
            let bal = self
                .inventories
                .entry(req.actor_id.clone())
                .or_default()
                .entry(req.cost_item_id.clone())
                .or_insert(0);
            *bal -= req.cost_qty;
        }

        self.revision += 1;
        let structure_id = format!("struct:{}:{:04}", req.region_id, self.next_seq);
        self.next_seq += 1;

        self.structures.insert(
            structure_id.clone(),
            PlacedStructure {
                structure_id: structure_id.clone(),
                actor_id: req.actor_id.clone(),
                region_id: req.region_id.clone(),
                archetype_id: req.archetype_id.clone(),
                mode: req.mode,
                snapped_pos_mm: snapped_pos,
                snapped_yaw_mdeg: snapped_yaw,
                footprint_mm: req.footprint_mm.clone(),
                committed_revision: self.revision,
            },
        );

        let receipt = PlacementReceipt {
            request_id: req.request_id.clone(),
            structure_id,
            committed_revision: self.revision,
            snapped_pos_mm: snapped_pos,
            snapped_yaw_mdeg: snapped_yaw,
            debited_item_id: req.cost_item_id.clone(),
            debited_qty: req.cost_qty,
            idempotent_replay: false,
        };

        self.committed_requests.insert(
            req.request_id.clone(),
            CommittedRequestRecord {
                payload_digest,
                receipt: receipt.clone(),
            },
        );

        Ok(receipt)
    }

    pub fn export_blueprint(
        &self,
        blueprint_name: &str,
        structure_ids: &[String],
        cost_lookup: &BTreeMap<String, (String, u64)>,
    ) -> Result<BlueprintPayload, ContractError> {
        if structure_ids.is_empty() {
            return Err(ContractError::new(
                "EMPTY_BLUEPRINT",
                "blueprint requires at least one structure",
            ));
        }
        let mut selected: Vec<&PlacedStructure> = Vec::with_capacity(structure_ids.len());
        for id in structure_ids {
            let s = self.structures.get(id).ok_or_else(|| {
                ContractError::new("UNKNOWN_STRUCTURE", format!("structure {} missing", id))
            })?;
            selected.push(s);
        }
        selected.sort_by(|a, b| a.structure_id.cmp(&b.structure_id));
        let origin = selected[0].snapped_pos_mm;

        let mut entries = Vec::with_capacity(selected.len());
        for s in selected {
            let (cost_item, cost_qty) = cost_lookup
                .get(&s.archetype_id)
                .cloned()
                .unwrap_or_else(|| ("item.iron_plate".to_string(), 4));
            entries.push(BlueprintEntry {
                archetype_id: s.archetype_id.clone(),
                mode: s.mode,
                rel_pos_mm: [
                    s.snapped_pos_mm[0] - origin[0],
                    s.snapped_pos_mm[1] - origin[1],
                    s.snapped_pos_mm[2] - origin[2],
                ],
                yaw_mdeg: s.snapped_yaw_mdeg,
                footprint_mm: s.footprint_mm.clone(),
                cost_item_id: cost_item,
                cost_qty,
            });
        }

        let mut payload = BlueprintPayload {
            schema_version: "1.0".to_string(),
            blueprint_name: blueprint_name.to_string(),
            entries,
            blueprint_sha256: String::new(),
        };
        payload.blueprint_sha256 = payload.compute_sha256();
        Ok(payload)
    }

    /// Atomic all-or-nothing blueprint import. Any overlap or insufficient balance rolls back completely.
    pub fn import_blueprint_atomic(
        &mut self,
        actor_id: &str,
        region_id: &str,
        base_request_id: &str,
        origin_mm: [i64; 3],
        blueprint: &BlueprintPayload,
    ) -> Result<Vec<PlacementReceipt>, ContractError> {
        if blueprint.compute_sha256() != blueprint.blueprint_sha256 {
            return Err(ContractError::new(
                "BLUEPRINT_DIGEST_MISMATCH",
                "blueprint canonical sha256 mismatch",
            ));
        }
        let mut staged = self.clone();
        let mut receipts = Vec::with_capacity(blueprint.entries.len());
        for (idx, entry) in blueprint.entries.iter().enumerate() {
            let req = PlaceStructureRequest {
                request_id: format!("{}:{}", base_request_id, idx),
                actor_id: actor_id.to_string(),
                region_id: region_id.to_string(),
                archetype_id: entry.archetype_id.clone(),
                mode: entry.mode,
                pos_mm: [
                    origin_mm[0] + entry.rel_pos_mm[0],
                    origin_mm[1] + entry.rel_pos_mm[1],
                    origin_mm[2] + entry.rel_pos_mm[2],
                ],
                yaw_mdeg: entry.yaw_mdeg,
                footprint_mm: entry.footprint_mm.clone(),
                cost_item_id: entry.cost_item_id.clone(),
                cost_qty: entry.cost_qty,
            };
            let rec = staged.place_structure(&req)?;
            receipts.push(rec);
        }
        *self = staged;
        Ok(receipts)
    }

    pub fn canonical_state_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-d17-engine-state-v1.0");
        h.write_u64(self.revision);
        h.write_u64(self.next_seq);
        h.write_u64(self.inventories.len() as u64);
        for (actor, inv) in &self.inventories {
            h.write_str(actor);
            h.write_u64(inv.len() as u64);
            for (item, qty) in inv {
                h.write_str(item);
                h.write_u64(*qty);
            }
        }
        h.write_u64(self.structures.len() as u64);
        for (id, s) in &self.structures {
            h.write_str(id);
            h.write_str(&s.actor_id);
            h.write_str(&s.region_id);
            h.write_str(&s.archetype_id);
            h.write_str(s.mode.as_str());
            h.write_i64(s.snapped_pos_mm[0]);
            h.write_i64(s.snapped_pos_mm[1]);
            h.write_i64(s.snapped_pos_mm[2]);
            h.write_i32(s.snapped_yaw_mdeg);
            h.write_i64(s.footprint_mm.width_x_mm);
            h.write_i64(s.footprint_mm.depth_z_mm);
            h.write_i64(s.footprint_mm.height_y_mm);
            h.write_u64(s.committed_revision);
        }
        h.finalize_hex()
    }

    pub fn save_canonical_json(&self) -> Result<String, ContractError> {
        serde_json::to_string(self)
            .map_err(|e| ContractError::new("SERIALIZE_FAILED", e.to_string()))
    }

    pub fn load_canonical_json(raw: &str) -> Result<Self, ContractError> {
        serde_json::from_str(raw)
            .map_err(|e| ContractError::new("DESERIALIZE_FAILED", e.to_string()))
    }
}
