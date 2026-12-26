use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use wf_architecture_contracts::{CanonicalHasher, GRID_CELL_MM, HYBRID_FINE_STEP_MM};
use wf_authority_core::permissions::{Capability, PermissionRegistry};
use wf_inventory_core::InventoryEconomy;

pub const BUILD_REACH_MM: i64 = 6_000;
pub const FOUNDATION_TOP_Z_MM: i64 = 420;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SnapMode {
    GridSnap,
    HybridFine,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildDef {
    pub id: &'static str,
    pub width_mm: i64,
    pub depth_mm: i64,
    pub height_mm: i64,
    pub requires_support: bool,
    pub cost: &'static [(&'static str, u64)],
}

pub const M6_BUILDS: &[BuildDef] = &[
    BuildDef { id: "build.foundation", width_mm: 2_000, depth_mm: 2_000, height_mm: 420, requires_support: false, cost: &[("resource.wood", 4), ("resource.stone", 2)] },
    BuildDef { id: "build.wall", width_mm: 2_000, depth_mm: 240, height_mm: 3_000, requires_support: true, cost: &[("resource.wood", 3)] },
    BuildDef { id: "build.opening", width_mm: 2_000, depth_mm: 240, height_mm: 3_000, requires_support: true, cost: &[("resource.wood", 4)] },
    BuildDef { id: "build.storage", width_mm: 1_600, depth_mm: 1_200, height_mm: 1_200, requires_support: true, cost: &[("resource.wood", 6), ("resource.scrap", 2)] },
    BuildDef { id: "build.workbench", width_mm: 2_000, depth_mm: 1_000, height_mm: 1_700, requires_support: true, cost: &[("resource.wood", 6), ("resource.stone", 4), ("resource.scrap", 2)] },
    BuildDef { id: "build.smelter", width_mm: 2_200, depth_mm: 2_200, height_mm: 3_200, requires_support: false, cost: &[("resource.stone", 12), ("resource.scrap", 4), ("resource.wood", 2)] },
    BuildDef { id: "build.generator", width_mm: 2_400, depth_mm: 1_600, height_mm: 2_200, requires_support: false, cost: &[("material.iron_ingot", 8), ("component.wire", 4), ("resource.scrap", 4)] },
    BuildDef { id: "build.extractor", width_mm: 2_200, depth_mm: 2_200, height_mm: 3_400, requires_support: false, cost: &[("material.iron_ingot", 6), ("component.wire", 2), ("resource.scrap", 3)] },
    BuildDef { id: "build.assembler", width_mm: 2_800, depth_mm: 2_200, height_mm: 2_300, requires_support: false, cost: &[("material.iron_ingot", 8), ("component.wire", 4), ("resource.scrap", 4)] },
    BuildDef { id: "build.power_node", width_mm: 700, depth_mm: 700, height_mm: 3_400, requires_support: false, cost: &[("resource.wood", 2), ("component.wire", 1)] },
    BuildDef { id: "build.conveyor", width_mm: 2_000, depth_mm: 900, height_mm: 850, requires_support: false, cost: &[("component.conveyor_segment", 1)] },
    BuildDef { id: "build.obstacle", width_mm: 2_000, depth_mm: 600, height_mm: 1_120, requires_support: false, cost: &[("resource.wood", 4), ("resource.stone", 2)] },
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuildDenial {
    M7FeatureDisallowedInM6(String),
    InvalidYawQuarterTurn,
    SnapAlignmentViolation,
    OutOfRange,
    PermissionDenied,
    OverlapRejected,
    SupportFailureRejected,
    InsufficientResources,
    IdempotencyConflict,
    AlreadyDismantledOrMissing,
    DependentsPresentBlockDismantle,
    BlueprintDigestMismatch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AabbMm {
    pub min_x: i64,
    pub max_x: i64,
    pub min_y: i64,
    pub max_y: i64,
    pub min_z: i64,
    pub max_z: i64,
}

impl AabbMm {
    pub fn from_center_yaw(cx: i64, cy: i64, base_z: i64, width_mm: i64, depth_mm: i64, height_mm: i64, yaw_deg: i32) -> Result<Self, BuildDenial> {
        let (eff_w, eff_d) = match yaw_deg.rem_euclid(360) {
            0 | 180 => (width_mm, depth_mm),
            90 | 270 => (depth_mm, width_mm),
            _ => return Err(BuildDenial::InvalidYawQuarterTurn),
        };
        let hw = eff_w / 2;
        let hd = eff_d / 2;
        Ok(Self {
            min_x: cx - hw,
            max_x: cx + hw,
            min_y: cy - hd,
            max_y: cy + hd,
            min_z: base_z,
            max_z: base_z + height_mm,
        })
    }

    pub fn overlaps(&self, other: &Self) -> bool {
        self.min_x < other.max_x
            && self.max_x > other.min_x
            && self.min_y < other.max_y
            && self.max_y > other.min_y
            && self.min_z < other.max_z
            && self.max_z > other.min_z
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlacedEntity {
    pub entity_id: String,
    pub build_id: String,
    pub owner_player_id: String,
    pub x_mm: i64,
    pub y_mm: i64,
    pub z_mm: i64,
    pub yaw_deg: i32,
    pub snap_mode: SnapMode,
    pub bounds: AabbMm,
    pub supported_by: Option<String>,
    pub paid_cost: BTreeMap<String, u64>,
    pub stored_contents: BTreeMap<String, u64>,
    pub pending_reservations: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceRequest {
    pub request_id: String,
    pub player_id: String,
    pub player_x_mm: i64,
    pub player_y_mm: i64,
    pub build_id: String,
    pub x_mm: i64,
    pub y_mm: i64,
    pub z_mm: i64,
    pub yaw_deg: i32,
    pub snap_mode: SnapMode,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConstructionReceipt {
    pub request_id: String,
    pub accepted: bool,
    pub idempotent_replay: bool,
    pub entity_id: Option<String>,
    pub denial: Option<BuildDenial>,
    pub detail: String,
    pub world_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlueprintSnapshot {
    pub schema_version: u32,
    pub entities: Vec<PlacedEntity>,
    pub digest_sha256: String,
}

pub struct ConstructionWorld {
    pub permissions: PermissionRegistry,
    pub ground_z_mm: i64,
    pub entities: BTreeMap<String, PlacedEntity>,
    pub next_entity_seq: u64,
    processed: BTreeMap<String, (String, ConstructionReceipt)>,
    pub total_dismantles_committed: u64,
}

impl ConstructionWorld {
    pub fn new(permissions: PermissionRegistry, ground_z_mm: i64) -> Self {
        Self {
            permissions,
            ground_z_mm,
            entities: BTreeMap::new(),
            next_entity_seq: 1,
            processed: BTreeMap::new(),
            total_dismantles_committed: 0,
        }
    }

    pub fn world_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-f005-construction/1.0");
        h.write_u64(self.next_entity_seq);
        h.write_u64(self.total_dismantles_committed);
        for e in self.entities.values() {
            h.write_str(&e.entity_id);
            h.write_str(&e.build_id);
            h.write_str(&e.owner_player_id);
            h.write_i64(e.x_mm);
            h.write_i64(e.y_mm);
            h.write_i64(e.z_mm);
            h.write_i32(e.yaw_deg);
            h.write_i64(e.bounds.min_x);
            h.write_i64(e.bounds.max_x);
            h.write_i64(e.bounds.min_y);
            h.write_i64(e.bounds.max_y);
        }
        h.finalize_hex()
    }

    pub fn compute_blueprint_digest(entities: &[PlacedEntity]) -> String {
        let mut ordered: BTreeMap<&str, &PlacedEntity> = BTreeMap::new();
        for e in entities {
            ordered.insert(e.entity_id.as_str(), e);
        }
        let mut h = CanonicalHasher::new("wf-f005-blueprint/1.0");
        for e in ordered.values() {
            h.write_str(&e.entity_id);
            h.write_str(&e.build_id);
            h.write_str(&e.owner_player_id);
            h.write_i64(e.x_mm);
            h.write_i64(e.y_mm);
            h.write_i64(e.z_mm);
            h.write_i32(e.yaw_deg);
            h.write_i64(e.bounds.min_x);
            h.write_i64(e.bounds.max_x);
            h.write_i64(e.bounds.min_y);
            h.write_i64(e.bounds.max_y);
            h.write_i64(e.bounds.min_z);
            h.write_i64(e.bounds.max_z);
        }
        h.finalize_hex()
    }

    pub fn export_blueprint(&self) -> BlueprintSnapshot {
        let entities: Vec<PlacedEntity> = self.entities.values().cloned().collect();
        let digest_sha256 = Self::compute_blueprint_digest(&entities);
        BlueprintSnapshot {
            schema_version: 1,
            entities,
            digest_sha256,
        }
    }

    pub fn verify_blueprint_digest(bp: &BlueprintSnapshot) -> Result<(), BuildDenial> {
        let computed = Self::compute_blueprint_digest(&bp.entities);
        if computed != bp.digest_sha256 {
            return Err(BuildDenial::BlueprintDigestMismatch);
        }
        Ok(())
    }

    fn place_fp(req: &PlaceRequest) -> String {
        let mut h = CanonicalHasher::new("wf-f005-place-req/1.0");
        h.write_str(&req.player_id);
        h.write_str(&req.build_id);
        h.write_i64(req.x_mm);
        h.write_i64(req.y_mm);
        h.write_i64(req.z_mm);
        h.write_i32(req.yaw_deg);
        h.write_u32(match req.snap_mode {
            SnapMode::GridSnap => 1,
            SnapMode::HybridFine => 2,
        });
        h.finalize_hex()
    }

    fn finish(&mut self, req_id: &str, fp: String, accepted: bool, eid: Option<String>, denial: Option<BuildDenial>, detail: &str) -> ConstructionReceipt {
        let r = ConstructionReceipt {
            request_id: req_id.to_string(),
            accepted,
            idempotent_replay: false,
            entity_id: eid,
            denial,
            detail: detail.to_string(),
            world_sha256: self.world_sha256(),
        };
        self.processed.insert(req_id.to_string(), (fp, r.clone()));
        r
    }

    pub fn place(&mut self, eco: &mut InventoryEconomy, req: &PlaceRequest) -> ConstructionReceipt {
        let fp = Self::place_fp(req);
        if let Some((prior_fp, prior)) = self.processed.get(&req.request_id) {
            if prior_fp == &fp {
                let mut rep = prior.clone();
                rep.idempotent_replay = true;
                return rep;
            }
            return ConstructionReceipt {
                request_id: req.request_id.clone(),
                accepted: false,
                idempotent_replay: false,
                entity_id: None,
                denial: Some(BuildDenial::IdempotencyConflict),
                detail: "IDEMPOTENCY_CONFLICT: request_id reused with different geometry/build".to_string(),
                world_sha256: self.world_sha256(),
            };
        }

        // 1. Scoped M6 build catalog guard
        let Some(def) = M6_BUILDS.iter().find(|b| b.id == req.build_id) else {
            return self.finish(&req.request_id, fp, false, None, Some(BuildDenial::M7FeatureDisallowedInM6(req.build_id.clone())), "M7+ build disallowed in M6");
        };

        // 2. Permission check
        if !self.permissions.check(&req.player_id, Capability::StructureBuild) {
            return self.finish(&req.request_id, fp, false, None, Some(BuildDenial::PermissionDenied), "permission denied");
        }

        // 3. Range check (integer squared distance <= BUILD_REACH_MM^2)
        let dx = (req.x_mm - req.player_x_mm) as i128;
        let dy = (req.y_mm - req.player_y_mm) as i128;
        if dx * dx + dy * dy > (BUILD_REACH_MM as i128) * (BUILD_REACH_MM as i128) {
            return self.finish(&req.request_id, fp, false, None, Some(BuildDenial::OutOfRange), "out of build range");
        }

        // 4. D-17 HYBRID snap alignment check (2000 mm grid or 250 mm hybrid fine step)
        let step = match req.snap_mode {
            SnapMode::GridSnap => GRID_CELL_MM,
            SnapMode::HybridFine => HYBRID_FINE_STEP_MM,
        };
        if req.x_mm.rem_euclid(step) != 0 || req.y_mm.rem_euclid(step) != 0 {
            return self.finish(&req.request_id, fp, false, None, Some(BuildDenial::SnapAlignmentViolation), "off-grid/step alignment");
        }

        // 5. Yaw-rotated footprint bounds & overlap check
        let bounds = match AabbMm::from_center_yaw(req.x_mm, req.y_mm, req.z_mm, def.width_mm, def.depth_mm, def.height_mm, req.yaw_deg) {
            Ok(b) => b,
            Err(e) => return self.finish(&req.request_id, fp, false, None, Some(e), "invalid yaw"),
        };
        if self.entities.values().any(|e| e.bounds.overlaps(&bounds)) {
            return self.finish(&req.request_id, fp, false, None, Some(BuildDenial::OverlapRejected), "H01 footprint overlap refused");
        }

        // 6. Bounded M6 structural support rule (enforces BuildDef.requires_support; rejects floating placement)
        let mut supported_by = None;
        if req.z_mm == self.ground_z_mm {
            if def.requires_support {
                return self.finish(&req.request_id, fp, false, None, Some(BuildDenial::SupportFailureRejected), "build requires foundation support");
            }
        } else if req.z_mm == self.ground_z_mm + FOUNDATION_TOP_Z_MM {
            // Must rest directly on an existing foundation supporting the anchor center
            let sup = self.entities.values().find(|e| {
                e.build_id == "build.foundation"
                    && req.x_mm >= e.bounds.min_x
                    && req.x_mm <= e.bounds.max_x
                    && req.y_mm >= e.bounds.min_y
                    && req.y_mm <= e.bounds.max_y
            });
            match sup {
                Some(f) => supported_by = Some(f.entity_id.clone()),
                None => return self.finish(&req.request_id, fp, false, None, Some(BuildDenial::SupportFailureRejected), "unsupported elevated placement"),
            }
        } else {
            return self.finish(&req.request_id, fp, false, None, Some(BuildDenial::SupportFailureRejected), "unsupported floating z");
        }

        // 7. Atomic paid cost check & debit (uses InventoryEconomy declared sink/holding conservation!)
        for &(item, need) in def.cost {
            if eco.player_qty(&req.player_id, item) < need {
                return self.finish(&req.request_id, fp, false, None, Some(BuildDenial::InsufficientResources), "insufficient build materials");
            }
        }
        let mut paid_cost = BTreeMap::new();
        let pinv = eco.players.entry(req.player_id.clone()).or_default();
        for &(item, need) in def.cost {
            let cur = pinv[item];
            if cur == need { pinv.remove(item); } else { pinv.insert(item.to_string(), cur - need); }
            *eco.sink_debits.entry(item.to_string()).or_insert(0) += need;
            paid_cost.insert(item.to_string(), need);
        }

        let eid = format!("{}:{:04}", def.id, self.next_entity_seq);
        self.next_entity_seq += 1;
        self.entities.insert(
            eid.clone(),
            PlacedEntity {
                entity_id: eid.clone(),
                build_id: def.id.to_string(),
                owner_player_id: req.player_id.clone(),
                x_mm: req.x_mm,
                y_mm: req.y_mm,
                z_mm: req.z_mm,
                yaw_deg: req.yaw_deg.rem_euclid(360),
                snap_mode: req.snap_mode,
                bounds,
                supported_by,
                paid_cost,
                stored_contents: BTreeMap::new(),
                pending_reservations: BTreeMap::new(),
            },
        );
        self.finish(&req.request_id, fp, true, Some(eid), None, "PLACED")
    }

    pub fn seed_entity_contents_and_reservation(&mut self, entity_id: &str, item: &str, stored: u64, reserved: u64) {
        if let Some(e) = self.entities.get_mut(entity_id) {
            if stored > 0 { *e.stored_contents.entry(item.to_string()).or_insert(0) += stored; }
            if reserved > 0 { *e.pending_reservations.entry(item.to_string()).or_insert(0) += reserved; }
        }
    }

    /// Deterministic dismantle: blocks if dependents rest on top (no unrestricted collapse),
    /// refunds 100% of exact paid_cost ONCE, preserves stored_contents, cancels pending_reservations.
    pub fn dismantle(&mut self, eco: &mut InventoryEconomy, req_id: &str, player_id: &str, entity_id: &str) -> ConstructionReceipt {
        let fp = format!("dismantle|{}|{}", player_id, entity_id);
        if let Some((prior_fp, prior)) = self.processed.get(req_id) {
            if prior_fp == &fp {
                let mut rep = prior.clone();
                rep.idempotent_replay = true;
                return rep;
            }
            return ConstructionReceipt {
                request_id: req_id.to_string(),
                accepted: false,
                idempotent_replay: false,
                entity_id: None,
                denial: Some(BuildDenial::IdempotencyConflict),
                detail: "IDEMPOTENCY_CONFLICT".to_string(),
                world_sha256: self.world_sha256(),
            };
        }

        if !self.permissions.check(player_id, Capability::StructureModify) {
            return self.finish(req_id, fp, false, None, Some(BuildDenial::PermissionDenied), "permission denied");
        }
        if !self.entities.contains_key(entity_id) {
            return self.finish(req_id, fp, false, None, Some(BuildDenial::AlreadyDismantledOrMissing), "already dismantled");
        }
        if self.entities.values().any(|e| e.supported_by.as_deref() == Some(entity_id)) {
            return self.finish(req_id, fp, false, None, Some(BuildDenial::DependentsPresentBlockDismantle), "remove supported upper pieces first");
        }

        let removed = self.entities.remove(entity_id).unwrap();
        let pinv = eco.players.entry(player_id.to_string()).or_default();
        // Exact 100% paid-cost refund ONCE
        for (item, qty) in removed.paid_cost {
            *pinv.entry(item.clone()).or_insert(0) += qty;
            *eco.source_credits.entry(item).or_insert(0) += qty;
        }
        // Preserve stored contents & cancel uncommitted reservations back to owner
        for (item, qty) in removed.stored_contents {
            *pinv.entry(item.clone()).or_insert(0) += qty;
            *eco.source_credits.entry(item).or_insert(0) += qty;
        }
        for (item, qty) in removed.pending_reservations {
            *pinv.entry(item.clone()).or_insert(0) += qty;
            *eco.source_credits.entry(item).or_insert(0) += qty;
        }
        self.total_dismantles_committed += 1;
        self.finish(req_id, fp, true, Some(entity_id.to_string()), None, "DISMANTLED_EXACT_REFUND_AND_CONTENTS_PRESERVED")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wf_authority_core::permissions::RoleTier;

    #[test]
    fn yaw_rotated_overlap_idempotency_conflict_and_blueprint_roundtrip() {
        let mut perms = PermissionRegistry::default();
        perms.set_role("p1", RoleTier::Owner);
        let mut eco = InventoryEconomy::new(perms.clone());
        eco.credit_from_gather("p1", "resource.wood", 40).unwrap();
        eco.credit_from_gather("p1", "resource.stone", 20).unwrap();
        eco.credit_from_gather("p1", "resource.scrap", 20).unwrap();

        let mut cw = ConstructionWorld::new(perms, 10_000);
        // Bare-ground placement of a requires_support build must be rejected
        let r_ground_wall = cw.place(&mut eco, &PlaceRequest {
            request_id: "wall-ground".to_string(), player_id: "p1".to_string(),
            player_x_mm: 100_000, player_y_mm: 100_000, build_id: "build.wall".to_string(),
            x_mm: 100_000, y_mm: 100_000, z_mm: 10_000, yaw_deg: 0, snap_mode: SnapMode::GridSnap,
        });
        assert_eq!(r_ground_wall.denial, Some(BuildDenial::SupportFailureRejected));

        // Place foundation then workbench rotated 90 deg (2000x1000 becomes 1000x2000!)
        let r_f = cw.place(&mut eco, &PlaceRequest {
            request_id: "f1".to_string(), player_id: "p1".to_string(),
            player_x_mm: 100_000, player_y_mm: 100_000, build_id: "build.foundation".to_string(),
            x_mm: 100_000, y_mm: 100_000, z_mm: 10_000, yaw_deg: 0, snap_mode: SnapMode::GridSnap,
        });
        assert!(r_f.accepted);
        let r_wb = cw.place(&mut eco, &PlaceRequest {
            request_id: "wb1".to_string(), player_id: "p1".to_string(),
            player_x_mm: 100_000, player_y_mm: 100_000, build_id: "build.workbench".to_string(),
            x_mm: 100_000, y_mm: 100_000, z_mm: 10_420, yaw_deg: 90, snap_mode: SnapMode::HybridFine,
        });
        assert!(r_wb.accepted);

        // Strictly discriminating yaw-90 overlap probe:
        // Rotated workbench spans y in [99000, 101000]; if unrotated (0 deg) it would span [99500, 100500].
        // Placing workbench2 (yaw=0, depth=1000) at y=101000 spans y in [100500, 101500]:
        // overlaps rotated [99000, 101000] by 500 mm, whereas unrotated [99500, 100500] would NOT overlap!
        let r_ov = cw.place(&mut eco, &PlaceRequest {
            request_id: "wb-ov".to_string(), player_id: "p1".to_string(),
            player_x_mm: 100_000, player_y_mm: 100_000, build_id: "build.workbench".to_string(),
            x_mm: 100_000, y_mm: 101_000, z_mm: 10_420, yaw_deg: 0, snap_mode: SnapMode::HybridFine,
        });
        assert_eq!(r_ov.denial, Some(BuildDenial::OverlapRejected));

        // IDEMPOTENCY_CONFLICT test: coordinate change AND snap_mode change
        let r_conf = cw.place(&mut eco, &PlaceRequest {
            request_id: "f1".to_string(), player_id: "p1".to_string(),
            player_x_mm: 100_000, player_y_mm: 100_000, build_id: "build.foundation".to_string(),
            x_mm: 102_000, y_mm: 100_000, z_mm: 10_000, yaw_deg: 0, snap_mode: SnapMode::GridSnap,
        });
        assert_eq!(r_conf.denial, Some(BuildDenial::IdempotencyConflict));
        let r_conf_snap = cw.place(&mut eco, &PlaceRequest {
            request_id: "f1".to_string(), player_id: "p1".to_string(),
            player_x_mm: 100_000, player_y_mm: 100_000, build_id: "build.foundation".to_string(),
            x_mm: 100_000, y_mm: 100_000, z_mm: 10_000, yaw_deg: 0, snap_mode: SnapMode::HybridFine,
        });
        assert_eq!(r_conf_snap.denial, Some(BuildDenial::IdempotencyConflict));

        // Valid exported blueprint MUST pass verification before tampering!
        let bp = cw.export_blueprint();
        assert_eq!(ConstructionWorld::verify_blueprint_digest(&bp), Ok(()));

        // Mutating digest fails verification
        let mut bp_bad_digest = bp.clone();
        bp_bad_digest.digest_sha256 = "0".repeat(64);
        assert_eq!(ConstructionWorld::verify_blueprint_digest(&bp_bad_digest), Err(BuildDenial::BlueprintDigestMismatch));

        // Mutating entity payload while keeping original digest ALSO fails verification
        let mut bp_bad_entity = bp;
        bp_bad_entity.entities[0].x_mm += 250;
        assert_eq!(ConstructionWorld::verify_blueprint_digest(&bp_bad_entity), Err(BuildDenial::BlueprintDigestMismatch));
    }
}
