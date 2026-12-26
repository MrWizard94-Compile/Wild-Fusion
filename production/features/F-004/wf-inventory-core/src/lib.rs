use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use wf_architecture_contracts::CanonicalHasher;
use wf_authority_core::permissions::{Capability, PermissionRegistry};

pub const STACK_LIMIT: u64 = 100;
pub const PLAYER_MAX_SLOTS: usize = 24;
pub const STORAGE_MAX_SLOTS: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemClass {
    RawResource,
    RefinedMaterial,
    Component,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogItem {
    pub id: &'static str,
    pub display_name: &'static str,
    pub class: ItemClass,
    pub stack_limit: u64,
}

pub const M6_ITEMS: &[CatalogItem] = &[
    CatalogItem { id: "resource.wood", display_name: "Timber", class: ItemClass::RawResource, stack_limit: STACK_LIMIT },
    CatalogItem { id: "resource.stone", display_name: "Stone", class: ItemClass::RawResource, stack_limit: STACK_LIMIT },
    CatalogItem { id: "resource.iron_ore", display_name: "Iron ore", class: ItemClass::RawResource, stack_limit: STACK_LIMIT },
    CatalogItem { id: "resource.copper_ore", display_name: "Copper ore", class: ItemClass::RawResource, stack_limit: STACK_LIMIT },
    CatalogItem { id: "resource.coal", display_name: "Coal", class: ItemClass::RawResource, stack_limit: STACK_LIMIT },
    CatalogItem { id: "resource.scrap", display_name: "Scrap", class: ItemClass::RawResource, stack_limit: STACK_LIMIT },
    CatalogItem { id: "material.iron_ingot", display_name: "Iron ingot", class: ItemClass::RefinedMaterial, stack_limit: STACK_LIMIT },
    CatalogItem { id: "material.copper_ingot", display_name: "Copper ingot", class: ItemClass::RefinedMaterial, stack_limit: STACK_LIMIT },
    CatalogItem { id: "component.mechanical_parts", display_name: "Mechanical parts", class: ItemClass::Component, stack_limit: STACK_LIMIT },
    CatalogItem { id: "component.wire", display_name: "Wire", class: ItemClass::Component, stack_limit: STACK_LIMIT },
    CatalogItem { id: "component.basic_circuit", display_name: "Basic circuit", class: ItemClass::Component, stack_limit: STACK_LIMIT },
    CatalogItem { id: "component.conveyor_segment", display_name: "Conveyor segment", class: ItemClass::Component, stack_limit: STACK_LIMIT },
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeDef {
    pub id: &'static str,
    pub station: &'static str,
    pub inputs: &'static [(&'static str, u64)],
    pub outputs: &'static [(&'static str, u64)],
    pub seconds: u64,
    pub kw: u64,
}

pub const M6_RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: "recipe.iron_ingot",
        station: "machine.smelter",
        inputs: &[("resource.iron_ore", 4), ("resource.coal", 1)],
        outputs: &[("material.iron_ingot", 4)],
        seconds: 20,
        kw: 0,
    },
    RecipeDef {
        id: "recipe.copper_ingot",
        station: "machine.smelter",
        inputs: &[("resource.copper_ore", 4), ("resource.coal", 1)],
        outputs: &[("material.copper_ingot", 4)],
        seconds: 20,
        kw: 0,
    },
    RecipeDef {
        id: "recipe.wire",
        station: "machine.workbench",
        inputs: &[("material.copper_ingot", 1)],
        outputs: &[("component.wire", 2)],
        seconds: 3,
        kw: 0,
    },
    RecipeDef {
        id: "recipe.mechanical_parts_manual",
        station: "machine.workbench",
        inputs: &[("material.iron_ingot", 2), ("resource.scrap", 1)],
        outputs: &[("component.mechanical_parts", 1)],
        seconds: 12,
        kw: 0,
    },
    RecipeDef {
        id: "recipe.mechanical_parts",
        station: "machine.assembler",
        inputs: &[("material.iron_ingot", 2)],
        outputs: &[("component.mechanical_parts", 1)],
        seconds: 6,
        kw: 4,
    },
    RecipeDef {
        id: "recipe.basic_circuit",
        station: "machine.assembler",
        inputs: &[("material.iron_ingot", 1), ("component.wire", 2)],
        outputs: &[("component.basic_circuit", 1)],
        seconds: 8,
        kw: 4,
    },
    RecipeDef {
        id: "recipe.conveyor_segment",
        station: "machine.workbench",
        inputs: &[("material.iron_ingot", 1), ("component.mechanical_parts", 1)],
        outputs: &[("component.conveyor_segment", 2)],
        seconds: 5,
        kw: 0,
    },
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum InventoryDenial {
    InvalidQuantity,
    UnapprovedCatalogItem(String),
    AliasCollisionRejected(String),
    WrongResourceClass(String),
    PermissionDenied,
    ContainerNotFound,
    InsufficientStock,
    CapacityExceeded,
    InvalidRecipe(String),
    WrongStation { expected: String, provided: String },
    OutputBufferFull,
    DuplicateRequestConflict,
}

pub fn resolve_canonical_item(raw_id: &str) -> Result<&'static CatalogItem, InventoryDenial> {
    let canonical = match raw_id {
        "resource.timber" => "resource.wood",
        other => other,
    };
    M6_ITEMS
        .iter()
        .find(|i| i.id == canonical)
        .ok_or_else(|| InventoryDenial::UnapprovedCatalogItem(raw_id.to_string()))
}

pub fn validate_alias_registration(alias: &str, target: &str) -> Result<&'static str, InventoryDenial> {
    if M6_ITEMS.iter().any(|i| i.id == alias) {
        return Err(InventoryDenial::AliasCollisionRejected(alias.to_string()));
    }
    let resolved = resolve_canonical_item(target)?;
    Ok(resolved.id)
}

pub fn verify_raw_deposit_parity() -> bool {
    wf_gathering_core::M6_DEPOSIT_CATALOG
        .iter()
        .all(|&(_, item_id)| M6_ITEMS.iter().any(|i| i.id == item_id && i.class == ItemClass::RawResource))
}

pub fn validate_item_class(item_id: &str, expected: ItemClass) -> Result<(), InventoryDenial> {
    let item = resolve_canonical_item(item_id)?;
    if item.class != expected {
        return Err(InventoryDenial::WrongResourceClass(item_id.to_string()));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageContainer {
    pub container_id: String,
    pub owner_player_id: String,
    pub max_capacity_units: u64,
    pub revision: u64,
    pub items: BTreeMap<String, u64>,
}

impl StorageContainer {
    pub fn total_units(&self) -> u64 {
        self.items.values().copied().sum()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryReceipt {
    pub request_id: String,
    pub accepted: bool,
    pub idempotent_replay: bool,
    pub denial: Option<InventoryDenial>,
    pub detail: String,
    pub ledger_sha256: String,
}

pub struct InventoryEconomy {
    pub permissions: PermissionRegistry,
    pub players: BTreeMap<String, BTreeMap<String, u64>>,
    pub storages: BTreeMap<String, StorageContainer>,
    /// Declared external source/sink accounting for strict M6-026 conservation auditing
    pub source_credits: BTreeMap<String, u64>,
    pub sink_debits: BTreeMap<String, u64>,
    processed: BTreeMap<String, (String, InventoryReceipt)>,
    pub committed_ops: u64,
}

impl InventoryEconomy {
    pub fn new(permissions: PermissionRegistry) -> Self {
        Self {
            permissions,
            players: BTreeMap::new(),
            storages: BTreeMap::new(),
            source_credits: BTreeMap::new(),
            sink_debits: BTreeMap::new(),
            processed: BTreeMap::new(),
            committed_ops: 0,
        }
    }

    pub fn register_player(&mut self, player_id: &str) {
        self.players.entry(player_id.to_string()).or_default();
    }

    pub fn register_storage(&mut self, container_id: &str, owner: &str, max_capacity_units: u64) {
        self.storages.insert(
            container_id.to_string(),
            StorageContainer {
                container_id: container_id.to_string(),
                owner_player_id: owner.to_string(),
                max_capacity_units,
                revision: 1,
                items: BTreeMap::new(),
            },
        );
    }

    /// Declared source grant (simulating gathered stock from WP-F-003).
    pub fn credit_from_gather(&mut self, player_id: &str, raw_item_id: &str, qty: u64) -> Result<(), InventoryDenial> {
        if qty == 0 || qty > 10_000 {
            return Err(InventoryDenial::InvalidQuantity);
        }
        let item = resolve_canonical_item(raw_item_id)?;
        let inv = self.players.entry(player_id.to_string()).or_default();
        *inv.entry(item.id.to_string()).or_insert(0) += qty;
        *self.source_credits.entry(item.id.to_string()).or_insert(0) += qty;
        Ok(())
    }

    pub fn player_qty(&self, player_id: &str, item_id: &str) -> u64 {
        self.players
            .get(player_id)
            .and_then(|m| m.get(item_id))
            .copied()
            .unwrap_or(0)
    }

    pub fn storage_qty(&self, container_id: &str, item_id: &str) -> u64 {
        self.storages
            .get(container_id)
            .and_then(|s| s.items.get(item_id))
            .copied()
            .unwrap_or(0)
    }

    /// Checks strict conservation invariant across ALL players, ALL storages, and ALL declared sources/sinks!
    pub fn check_conservation(&self) -> Result<(), String> {
        let mut all_items: BTreeSet<&str> = BTreeSet::new();
        for it in M6_ITEMS {
            all_items.insert(it.id);
        }
        for item_id in all_items {
            let held_players: u64 = self
                .players
                .values()
                .map(|m| m.get(item_id).copied().unwrap_or(0))
                .sum();
            let held_storage: u64 = self
                .storages
                .values()
                .map(|s| s.items.get(item_id).copied().unwrap_or(0))
                .sum();
            let credits = self.source_credits.get(item_id).copied().unwrap_or(0);
            let debits = self.sink_debits.get(item_id).copied().unwrap_or(0);
            let expected = credits.checked_sub(debits).ok_or_else(|| {
                format!("negative net accounting for {}: credits={} debits={}", item_id, credits, debits)
            })?;
            let actual = held_players + held_storage;
            if actual != expected {
                return Err(format!(
                    "conservation mismatch for {}: actual={} expected={} (credits={} debits={})",
                    item_id, actual, expected, credits, debits
                ));
            }
        }
        Ok(())
    }

    pub fn ledger_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-f004-inventory/1.0");
        h.write_u64(self.committed_ops);
        for (pid, inv) in &self.players {
            h.write_str(pid);
            for (k, &v) in inv {
                h.write_str(k);
                h.write_u64(v);
            }
        }
        for s in self.storages.values() {
            h.write_str(&s.container_id);
            h.write_u64(s.revision);
            for (k, &v) in &s.items {
                h.write_str(k);
                h.write_u64(v);
            }
        }
        for (k, &v) in &self.source_credits {
            h.write_str(k);
            h.write_u64(v);
        }
        for (k, &v) in &self.sink_debits {
            h.write_str(k);
            h.write_u64(v);
        }
        h.finalize_hex()
    }

    fn finish(&mut self, req_id: &str, fp: String, accepted: bool, denial: Option<InventoryDenial>, detail: &str) -> InventoryReceipt {
        let r = InventoryReceipt {
            request_id: req_id.to_string(),
            accepted,
            idempotent_replay: false,
            denial,
            detail: detail.to_string(),
            ledger_sha256: self.ledger_sha256(),
        };
        self.processed.insert(req_id.to_string(), (fp, r.clone()));
        r
    }

    fn check_replay(&self, req_id: &str, fp: &str) -> Option<InventoryReceipt> {
        if let Some((prior_fp, prior)) = self.processed.get(req_id) {
            if prior_fp == fp {
                let mut rep = prior.clone();
                rep.idempotent_replay = true;
                return Some(rep);
            }
            return Some(InventoryReceipt {
                request_id: req_id.to_string(),
                accepted: false,
                idempotent_replay: false,
                denial: Some(InventoryDenial::DuplicateRequestConflict),
                detail: "request_id conflict".to_string(),
                ledger_sha256: self.ledger_sha256(),
            });
        }
        None
    }

    pub fn deposit_to_storage(
        &mut self,
        req_id: &str,
        player_id: &str,
        container_id: &str,
        raw_item_id: &str,
        qty: u64,
    ) -> InventoryReceipt {
        let fp = format!("dep|{}|{}|{}|{}", player_id, container_id, raw_item_id, qty);
        if let Some(rep) = self.check_replay(req_id, &fp) {
            return rep;
        }
        if qty == 0 || qty > 10_000 {
            return self.finish(req_id, fp, false, Some(InventoryDenial::InvalidQuantity), "invalid qty");
        }
        let item = match resolve_canonical_item(raw_item_id) {
            Ok(i) => i,
            Err(e) => return self.finish(req_id, fp, false, Some(e), "unapproved item"),
        };
        if !self.permissions.check(player_id, Capability::InventoryDeposit) {
            return self.finish(req_id, fp, false, Some(InventoryDenial::PermissionDenied), "denied");
        }
        let Some(cap_ok) = self.storages.get(container_id).map(|s| s.total_units() + qty <= s.max_capacity_units) else {
            return self.finish(req_id, fp, false, Some(InventoryDenial::ContainerNotFound), "missing");
        };
        if !cap_ok {
            return self.finish(req_id, fp, false, Some(InventoryDenial::CapacityExceeded), "storage full");
        }
        let bal = self.player_qty(player_id, item.id);
        if bal < qty {
            return self.finish(req_id, fp, false, Some(InventoryDenial::InsufficientStock), "insufficient player stock");
        }
        let pinv = self.players.get_mut(player_id).unwrap();
        if bal == qty { pinv.remove(item.id); } else { pinv.insert(item.id.to_string(), bal - qty); }
        let st = self.storages.get_mut(container_id).unwrap();
        *st.items.entry(item.id.to_string()).or_insert(0) += qty;
        st.revision += 1;
        self.committed_ops += 1;
        self.finish(req_id, fp, true, None, "DEPOSITED")
    }

    pub fn take_from_storage(
        &mut self,
        req_id: &str,
        player_id: &str,
        container_id: &str,
        raw_item_id: &str,
        qty: u64,
    ) -> InventoryReceipt {
        let fp = format!("take|{}|{}|{}|{}", player_id, container_id, raw_item_id, qty);
        if let Some(rep) = self.check_replay(req_id, &fp) {
            return rep;
        }
        if qty == 0 || qty > 10_000 {
            return self.finish(req_id, fp, false, Some(InventoryDenial::InvalidQuantity), "invalid qty");
        }
        let item = match resolve_canonical_item(raw_item_id) {
            Ok(i) => i,
            Err(e) => return self.finish(req_id, fp, false, Some(e), "unapproved item"),
        };
        if !self.permissions.check(player_id, Capability::InventoryWithdraw) {
            return self.finish(req_id, fp, false, Some(InventoryDenial::PermissionDenied), "denied");
        }
        let Some(bal) = self.storages.get(container_id).map(|s| s.items.get(item.id).copied().unwrap_or(0)) else {
            return self.finish(req_id, fp, false, Some(InventoryDenial::ContainerNotFound), "missing");
        };
        if bal < qty {
            return self.finish(req_id, fp, false, Some(InventoryDenial::InsufficientStock), "insufficient storage stock");
        }
        let st = self.storages.get_mut(container_id).unwrap();
        if bal == qty { st.items.remove(item.id); } else { st.items.insert(item.id.to_string(), bal - qty); }
        st.revision += 1;
        let pinv = self.players.entry(player_id.to_string()).or_default();
        *pinv.entry(item.id.to_string()).or_insert(0) += qty;
        self.committed_ops += 1;
        self.finish(req_id, fp, true, None, "TAKEN")
    }

    /// M6-006: Craft any of the 7 starter M6 recipes atomically with exact station & output-cap validation.
    pub fn craft_recipe(
        &mut self,
        req_id: &str,
        player_id: &str,
        station: &str,
        recipe_id: &str,
        output_buffer_full: bool,
    ) -> InventoryReceipt {
        let fp = format!("craft|{}|{}|{}|{}", player_id, station, recipe_id, output_buffer_full);
        if let Some(rep) = self.check_replay(req_id, &fp) {
            return rep;
        }
        if !self.permissions.check(player_id, Capability::MachineOperate) {
            return self.finish(req_id, fp, false, Some(InventoryDenial::PermissionDenied), "denied");
        }
        let Some(rec) = M6_RECIPES.iter().find(|r| r.id == recipe_id) else {
            return self.finish(req_id, fp, false, Some(InventoryDenial::InvalidRecipe(recipe_id.to_string())), "unknown or M7+ recipe");
        };
        if rec.station != station {
            return self.finish(
                req_id,
                fp,
                false,
                Some(InventoryDenial::WrongStation {
                    expected: rec.station.to_string(),
                    provided: station.to_string(),
                }),
                "wrong station",
            );
        }
        if output_buffer_full {
            return self.finish(req_id, fp, false, Some(InventoryDenial::OutputBufferFull), "output buffer full");
        }
        for &(inp_id, need) in rec.inputs {
            if self.player_qty(player_id, inp_id) < need {
                return self.finish(req_id, fp, false, Some(InventoryDenial::InsufficientStock), "missing craft input");
            }
        }
        // Atomic debit + credit + exact declared recipe transformation sink/source journal
        let pinv = self.players.entry(player_id.to_string()).or_default();
        for &(inp_id, need) in rec.inputs {
            let cur = pinv[inp_id];
            if cur == need { pinv.remove(inp_id); } else { pinv.insert(inp_id.to_string(), cur - need); }
            *self.sink_debits.entry(inp_id.to_string()).or_insert(0) += need;
        }
        for &(out_id, grant) in rec.outputs {
            *pinv.entry(out_id.to_string()).or_insert(0) += grant;
            *self.source_credits.entry(out_id.to_string()).or_insert(0) += grant;
        }
        self.committed_ops += 1;
        self.finish(req_id, fp, true, None, "CRAFTED")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wf_authority_core::permissions::RoleTier;

    #[test]
    fn m6_005_last_item_contention_and_m6_006_bootstrap_craft() {
        let mut perms = PermissionRegistry::default();
        perms.set_role("p1", RoleTier::Owner);
        perms.set_role("p2", RoleTier::GroupMember);
        let mut eco = InventoryEconomy::new(perms);
        eco.register_player("p1");
        eco.register_player("p2");
        eco.register_storage("crate-1", "p1", 200);

        eco.credit_from_gather("p1", "resource.timber", 1).unwrap();
        assert_eq!(eco.player_qty("p1", "resource.wood"), 1);
        assert!(eco.deposit_to_storage("dep-1", "p1", "crate-1", "resource.wood", 1).accepted);

        // Concurrent last-item contention
        let t1 = eco.take_from_storage("take-p1", "p1", "crate-1", "resource.wood", 1);
        let t2 = eco.take_from_storage("take-p2", "p2", "crate-1", "resource.wood", 1);
        assert!(t1.accepted);
        assert_eq!(t2.denial, Some(InventoryDenial::InsufficientStock));
        // Idempotent replay
        let t1_rep = eco.take_from_storage("take-p1", "p1", "crate-1", "resource.wood", 1);
        assert!(t1_rep.accepted && t1_rep.idempotent_replay);
        assert_eq!(eco.player_qty("p1", "resource.wood"), 1);
        assert!(eco.check_conservation().is_ok());

        // Bootstrap craft chain from empty stock -> smelt -> wire -> manual parts -> conveyor segment
        eco.credit_from_gather("p1", "resource.iron_ore", 8).unwrap();
        eco.credit_from_gather("p1", "resource.copper_ore", 4).unwrap();
        eco.credit_from_gather("p1", "resource.coal", 3).unwrap();
        eco.credit_from_gather("p1", "resource.scrap", 2).unwrap();
        assert!(eco.craft_recipe("c1", "p1", "machine.smelter", "recipe.iron_ingot", false).accepted);
        assert!(eco.craft_recipe("c2", "p1", "machine.smelter", "recipe.copper_ingot", false).accepted);
        assert!(eco.craft_recipe("c3", "p1", "machine.workbench", "recipe.wire", false).accepted);
        assert!(eco.craft_recipe("c4", "p1", "machine.workbench", "recipe.mechanical_parts_manual", false).accepted);
        assert!(eco.craft_recipe("c5", "p1", "machine.workbench", "recipe.conveyor_segment", false).accepted);
        assert_eq!(eco.player_qty("p1", "component.conveyor_segment"), 2);
        assert!(eco.check_conservation().is_ok());
    }
}
