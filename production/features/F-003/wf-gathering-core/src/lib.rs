use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use wf_architecture_contracts::CanonicalHasher;
use wf_authority_core::permissions::{Capability, PermissionRegistry};
use wf_character_core::{PosMm, INTERACTION_RANGE_MM};

pub const M6_DEPOSIT_CATALOG: &[(&str, &str)] = &[
    ("deposit.wood", "resource.wood"),
    ("deposit.stone", "resource.stone"),
    ("deposit.iron_ore", "resource.iron_ore"),
    ("deposit.copper_ore", "resource.copper_ore"),
    ("deposit.coal", "resource.coal"),
    ("deposit.scrap", "resource.scrap"),
];

pub const HAND_GATHER_YIELD: u64 = 1;
pub const TOOL_GATHER_YIELD: u64 = 2;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GatherDenial {
    OutOfScopeDepositRejected(String),
    DepositNotFound,
    DepositDepleted,
    OutOfRange,
    PermissionDenied,
    ToolDepletedUseHand,
    DuplicateRequestConflict,
    ReserveRenewalForbiddenInM6,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceDeposit {
    pub deposit_id: String,
    pub deposit_kind: String,
    pub item_id: String,
    pub region_id: String,
    pub pos_mm: PosMm,
    pub initial_qty: u64,
    pub remaining_qty: u64,
    pub discovered: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GatherRequest {
    pub request_id: String,
    pub player_id: String,
    pub player_pos_mm: PosMm,
    pub deposit_id: String,
    pub use_tool: bool,
    pub tool_condition: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GatherReceipt {
    pub request_id: String,
    pub accepted: bool,
    pub idempotent_replay: bool,
    pub denial: Option<GatherDenial>,
    pub item_id: String,
    pub yield_granted: u64,
    pub deposit_remaining_after: u64,
    pub feedback: String,
    pub world_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveryProjection {
    pub item_id: String,
    pub nearest_active_deposit_id: Option<String>,
    pub total_remaining_qty: u64,
    pub depleted_count: usize,
    pub active_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistentGatheringSnapshot {
    pub schema_version: u32,
    pub deposits: BTreeMap<String, ResourceDeposit>,
    pub player_inventories: BTreeMap<String, BTreeMap<String, u64>>,
    pub state_sha256: String,
}

pub struct GatheringWorld {
    pub permissions: PermissionRegistry,
    pub deposits: BTreeMap<String, ResourceDeposit>,
    pub player_inventories: BTreeMap<String, BTreeMap<String, u64>>,
    processed: BTreeMap<String, (String, GatherReceipt)>,
    pub total_gathers_committed: u64,
}

impl GatheringWorld {
    pub fn new(permissions: PermissionRegistry) -> Self {
        Self {
            permissions,
            deposits: BTreeMap::new(),
            player_inventories: BTreeMap::new(),
            processed: BTreeMap::new(),
            total_gathers_committed: 0,
        }
    }

    pub fn add_deposit(
        &mut self,
        deposit_id: &str,
        deposit_kind: &str,
        region_id: &str,
        pos_mm: PosMm,
        initial_qty: u64,
    ) -> Result<(), GatherDenial> {
        let Some(&(_, item_id)) = M6_DEPOSIT_CATALOG
            .iter()
            .find(|&&(k, _)| k == deposit_kind)
        else {
            return Err(GatherDenial::OutOfScopeDepositRejected(
                deposit_kind.to_string(),
            ));
        };
        self.deposits.insert(
            deposit_id.to_string(),
            ResourceDeposit {
                deposit_id: deposit_id.to_string(),
                deposit_kind: deposit_kind.to_string(),
                item_id: item_id.to_string(),
                region_id: region_id.to_string(),
                pos_mm,
                initial_qty,
                remaining_qty: initial_qty,
                discovered: false,
            },
        );
        Ok(())
    }

    pub fn discover_near(&mut self, player_pos_mm: PosMm, radius_mm: i64) -> usize {
        let r2 = (radius_mm as i128) * (radius_mm as i128);
        let mut count = 0usize;
        for d in self.deposits.values_mut() {
            if !d.discovered && player_pos_mm.dist_sq_mm(d.pos_mm) <= r2 {
                d.discovered = true;
                count += 1;
            }
        }
        count
    }

    pub fn reject_reserve_renewal(&self) -> Result<(), GatherDenial> {
        Err(GatherDenial::ReserveRenewalForbiddenInM6)
    }

    pub fn world_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-f003-gathering/1.0");
        h.write_u64(self.total_gathers_committed);
        for d in self.deposits.values() {
            h.write_str(&d.deposit_id);
            h.write_str(&d.item_id);
            h.write_u64(d.initial_qty);
            h.write_u64(d.remaining_qty);
            h.write_bool(d.discovered);
        }
        for (pid, inv) in &self.player_inventories {
            h.write_str(pid);
            for (item, &qty) in inv {
                h.write_str(item);
                h.write_u64(qty);
            }
        }
        h.finalize_hex()
    }

    pub fn total_conserved(&self, item_id: &str) -> u64 {
        let rem: u64 = self
            .deposits
            .values()
            .filter(|d| d.item_id == item_id)
            .map(|d| d.remaining_qty)
            .sum();
        let inv: u64 = self
            .player_inventories
            .values()
            .map(|m| m.get(item_id).copied().unwrap_or(0))
            .sum();
        rem + inv
    }

    pub fn initial_total(&self, item_id: &str) -> u64 {
        self.deposits
            .values()
            .filter(|d| d.item_id == item_id)
            .map(|d| d.initial_qty)
            .sum()
    }

    fn req_fp(req: &GatherRequest) -> String {
        let mut h = CanonicalHasher::new("wf-f003-gather-req/1.0");
        h.write_str(&req.request_id);
        h.write_str(&req.player_id);
        h.write_str(&req.deposit_id);
        h.write_bool(req.use_tool);
        h.finalize_hex()
    }

    pub fn gather(&mut self, req: &GatherRequest) -> GatherReceipt {
        let fp = Self::req_fp(req);
        if let Some((prior_fp, prior)) = self.processed.get(&req.request_id) {
            if prior_fp == &fp {
                let mut rep = prior.clone();
                rep.idempotent_replay = true;
                return rep;
            }
            return GatherReceipt {
                request_id: req.request_id.clone(),
                accepted: false,
                idempotent_replay: false,
                denial: Some(GatherDenial::DuplicateRequestConflict),
                item_id: String::new(),
                yield_granted: 0,
                deposit_remaining_after: 0,
                feedback: "CONFLICT: request_id reused with different payload".to_string(),
                world_sha256: self.world_sha256(),
            };
        }
        let receipt = self.gather_inner(req);
        self.processed
            .insert(req.request_id.clone(), (fp, receipt.clone()));
        receipt
    }

    fn deny(&self, req: &GatherRequest, denial: GatherDenial, item: &str, rem: u64, msg: &str) -> GatherReceipt {
        GatherReceipt {
            request_id: req.request_id.clone(),
            accepted: false,
            idempotent_replay: false,
            denial: Some(denial),
            item_id: item.to_string(),
            yield_granted: 0,
            deposit_remaining_after: rem,
            feedback: msg.to_string(),
            world_sha256: self.world_sha256(),
        }
    }

    fn gather_inner(&mut self, req: &GatherRequest) -> GatherReceipt {
        if !self.permissions.check(&req.player_id, Capability::InventoryDeposit) {
            return self.deny(req, GatherDenial::PermissionDenied, "", 0, "PERMISSION_DENIED");
        }
        let Some(dep_snap) = self.deposits.get(&req.deposit_id).cloned() else {
            return self.deny(req, GatherDenial::DepositNotFound, "", 0, "DEPOSIT_NOT_FOUND");
        };
        let dist_sq = req.player_pos_mm.dist_sq_mm(dep_snap.pos_mm);
        let max_sq = (INTERACTION_RANGE_MM as i128) * (INTERACTION_RANGE_MM as i128);
        if dist_sq > max_sq {
            return self.deny(
                req,
                GatherDenial::OutOfRange,
                &dep_snap.item_id,
                dep_snap.remaining_qty,
                "OUT_OF_RANGE: move within 3.0 m of deposit",
            );
        }
        if req.use_tool && req.tool_condition == 0 {
            return self.deny(
                req,
                GatherDenial::ToolDepletedUseHand,
                &dep_snap.item_id,
                dep_snap.remaining_qty,
                "TOOL_DEPLETED: switch to hand gather",
            );
        }
        if dep_snap.remaining_qty == 0 {
            return self.deny(
                req,
                GatherDenial::DepositDepleted,
                &dep_snap.item_id,
                0,
                "DEPOSIT_DEPLETED: zero remaining stock",
            );
        }

        let desired = if req.use_tool { TOOL_GATHER_YIELD } else { HAND_GATHER_YIELD };
        let actual = desired.min(dep_snap.remaining_qty);
        let dep = self.deposits.get_mut(&req.deposit_id).unwrap();
        dep.remaining_qty -= actual;
        dep.discovered = true;
        let rem_after = dep.remaining_qty;
        let item_id = dep.item_id.clone();

        let inv = self.player_inventories.entry(req.player_id.clone()).or_default();
        *inv.entry(item_id.clone()).or_insert(0) += actual;
        self.total_gathers_committed += 1;

        GatherReceipt {
            request_id: req.request_id.clone(),
            accepted: true,
            idempotent_replay: false,
            denial: None,
            item_id: item_id.clone(),
            yield_granted: actual,
            deposit_remaining_after: rem_after,
            feedback: if rem_after == 0 {
                format!("GATHERED +{} {} (DEPOSIT DEPLETED)", actual, item_id)
            } else {
                format!("GATHERED +{} {} ({} remaining)", actual, item_id, rem_after)
            },
            world_sha256: self.world_sha256(),
        }
    }

    pub fn project_discovery(&self, from_pos: PosMm) -> Vec<DiscoveryProjection> {
        M6_DEPOSIT_CATALOG
            .iter()
            .map(|&(_, item_id)| {
                let matching: Vec<&ResourceDeposit> = self
                    .deposits
                    .values()
                    .filter(|d| d.item_id == item_id && d.discovered)
                    .collect();
                let active_count = matching.iter().filter(|d| d.remaining_qty > 0).count();
                let depleted_count = matching.iter().filter(|d| d.remaining_qty == 0).count();
                let total_remaining_qty = matching.iter().map(|d| d.remaining_qty).sum();
                let nearest = matching
                    .iter()
                    .filter(|d| d.remaining_qty > 0)
                    .min_by_key(|d| from_pos.dist_sq_mm(d.pos_mm))
                    .map(|d| d.deposit_id.clone());
                DiscoveryProjection {
                    item_id: item_id.to_string(),
                    nearest_active_deposit_id: nearest,
                    total_remaining_qty,
                    depleted_count,
                    active_count,
                }
            })
            .collect()
    }

    /// Persist region deltas & reload cleanly — guarantees ZERO hidden deposit reset on region reload!
    pub fn snapshot(&self) -> PersistentGatheringSnapshot {
        PersistentGatheringSnapshot {
            schema_version: 1,
            deposits: self.deposits.clone(),
            player_inventories: self.player_inventories.clone(),
            state_sha256: self.world_sha256(),
        }
    }

    pub fn restore_from_snapshot(
        snap: PersistentGatheringSnapshot,
        permissions: PermissionRegistry,
        total_gathers_committed: u64,
    ) -> Self {
        Self {
            permissions,
            deposits: snap.deposits,
            player_inventories: snap.player_inventories,
            processed: BTreeMap::new(),
            total_gathers_committed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wf_authority_core::permissions::RoleTier;

    #[test]
    fn simultaneous_final_node_contention_and_reload_persistence() {
        let mut perms = PermissionRegistry::default();
        perms.set_role("p1", RoleTier::Owner);
        perms.set_role("p2", RoleTier::GroupMember);
        perms.set_role("p3", RoleTier::Unauthorized);

        let mut w = GatheringWorld::new(perms.clone());
        let p = PosMm { x_mm: 100_000, y_mm: 100_000, z_mm: 10_000 };
        w.add_deposit("dep-iron-last", "deposit.iron_ore", "R(0,0)", p, 1).unwrap();
        assert_eq!(
            w.add_deposit("dep-oil", "deposit.crude_oil", "R(0,0)", p, 50),
            Err(GatherDenial::OutOfScopeDepositRejected("deposit.crude_oil".to_string()))
        );

        let r1 = w.gather(&GatherRequest {
            request_id: "race-p1".to_string(),
            player_id: "p1".to_string(),
            player_pos_mm: p,
            deposit_id: "dep-iron-last".to_string(),
            use_tool: true,
            tool_condition: 50,
        });
        let r2 = w.gather(&GatherRequest {
            request_id: "race-p2".to_string(),
            player_id: "p2".to_string(),
            player_pos_mm: p,
            deposit_id: "dep-iron-last".to_string(),
            use_tool: true,
            tool_condition: 50,
        });
        assert!(r1.accepted && r1.yield_granted == 1 && r1.deposit_remaining_after == 0);
        assert!(!r2.accepted && r2.denial == Some(GatherDenial::DepositDepleted));
        assert_eq!(w.total_conserved("resource.iron_ore"), 1);

        // Reload preserves depletion with zero hidden reset
        let snap = w.snapshot();
        let reloaded = GatheringWorld::restore_from_snapshot(snap, perms, w.total_gathers_committed);
        assert_eq!(reloaded.deposits["dep-iron-last"].remaining_qty, 0);
        assert_eq!(reloaded.world_sha256(), w.world_sha256());
    }
}
