use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum QuantityUnit {
    Item,
    Liter,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemDef {
    pub id: String,
    pub unit: QuantityUnit,
    pub scope: String,
    pub asset_ref: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MachineDef {
    pub id: String,
    pub scope: String,
    pub tech_required: String,
    pub demand_kw: u64,
    pub output_capacity: u64,
    pub asset_ref: String,
    pub build_cost: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeDef {
    pub id: String,
    pub scope: String,
    pub station: String,
    pub tech_required: String,
    pub duration_s: u64,
    pub inputs: BTreeMap<String, i64>,
    pub outputs: BTreeMap<String, i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentBundle {
    pub bundle_version: u32,
    pub milestone: String,
    pub items: BTreeMap<String, ItemDef>,
    pub machines: BTreeMap<String, MachineDef>,
    pub recipes: BTreeMap<String, RecipeDef>,
    pub tech_prereqs: BTreeMap<String, Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MachineJob {
    pub job_id: u64,
    pub station_id: String,
    pub recipe_id: String,
    pub owner_id: String,
    pub remaining_s: u64,
    pub reserved_inputs: BTreeMap<String, u64>,
    pub powered: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdempotencyEntry {
    pub payload_fingerprint: String,
    pub result_code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManufacturingWorld {
    pub schema_version: u32,
    pub bundle: ContentBundle,
    pub next_job_id: u64,
    pub unlocked_techs: BTreeMap<String, BTreeSet<String>>,
    pub player_inventories: BTreeMap<String, BTreeMap<String, u64>>,
    pub station_outputs: BTreeMap<String, BTreeMap<String, u64>>,
    pub active_jobs: BTreeMap<u64, MachineJob>,
    pub completed_recipes: BTreeSet<String>,
    pub residue_produced: u64,
    pub residue_reprocessed: u64,
    pub applied_requests: BTreeMap<String, IdempotencyEntry>,
}

pub struct CanonicalHasher {
    data: Vec<u8>,
}

impl CanonicalHasher {
    pub fn new(domain: &str) -> Self {
        let mut h = Self { data: Vec::new() };
        h.push_str(domain);
        h
    }
    pub fn push_u64(&mut self, v: u64) {
        self.data.extend_from_slice(&v.to_le_bytes());
    }
    pub fn push_i64(&mut self, v: i64) {
        self.data.extend_from_slice(&v.to_le_bytes());
    }
    pub fn push_bool(&mut self, v: bool) {
        self.data.push(u8::from(v));
    }
    pub fn push_str(&mut self, s: &str) {
        self.push_u64(s.len() as u64);
        self.data.extend_from_slice(s.as_bytes());
    }
    pub fn finish_hex(&self) -> String {
        let digest = Sha256::digest(&self.data);
        let mut out = String::with_capacity(64);
        for b in digest {
            use std::fmt::Write;
            let _ = write!(&mut out, "{:02x}", b);
        }
        out
    }
}

fn is_forbidden_m9_id(id: &str) -> bool {
    matches!(
        id,
        "machine.rail_station"
            | "machine.controller"
            | "component.sensor"
            | "recipe.sensor"
            | "technology.rail"
            | "technology.control"
            | "technology.civilization"
    ) || id.contains("rail")
}

fn checked_sum_u64<'a>(iter: impl IntoIterator<Item = &'a u64>) -> Result<u64, String> {
    iter.into_iter()
        .try_fold(0u64, |acc, &v| acc.checked_add(v))
        .ok_or_else(|| "QUANTITY_OVERFLOW".to_string())
}

fn checked_sum_i64_pos<'a>(iter: impl IntoIterator<Item = &'a i64>) -> Result<u64, String> {
    iter.into_iter().try_fold(0u64, |acc, &v| {
        if v <= 0 {
            return Err("INVALID_QUANTITY".to_string());
        }
        let u = u64::try_from(v).map_err(|_| "INVALID_QUANTITY".to_string())?;
        acc.checked_add(u).ok_or_else(|| "QUANTITY_OVERFLOW".to_string())
    })
}

pub fn build_canonical_m7_bundle() -> ContentBundle {
    let mut items = BTreeMap::new();
    for (id, u) in [
        ("resource.wood", QuantityUnit::Item),
        ("resource.stone", QuantityUnit::Item),
        ("resource.iron_ore", QuantityUnit::Item),
        ("resource.copper_ore", QuantityUnit::Item),
        ("resource.coal", QuantityUnit::Item),
        ("resource.scrap", QuantityUnit::Item),
        ("material.iron_ingot", QuantityUnit::Item),
        ("material.copper_ingot", QuantityUnit::Item),
        ("component.mechanical_parts", QuantityUnit::Item),
        ("component.wire", QuantityUnit::Item),
        ("component.basic_circuit", QuantityUnit::Item),
    ] {
        items.insert(id.to_string(), ItemDef { id: id.to_string(), unit: u, scope: "M6".to_string(), asset_ref: format!("asset.icon.{id}") });
    }
    let m7_items = [
        ("resource.water", QuantityUnit::Liter),
        ("resource.silica", QuantityUnit::Item),
        ("resource.limestone", QuantityUnit::Item),
        ("resource.sulfur", QuantityUnit::Item),
        ("resource.crude_oil", QuantityUnit::Liter),
        ("resource.biomass", QuantityUnit::Item),
        ("resource.bauxite", QuantityUnit::Item),
        ("resource.rare_earth_ore", QuantityUnit::Item),
        ("material.iron_plate", QuantityUnit::Item),
        ("material.iron_rod", QuantityUnit::Item),
        ("material.plank", QuantityUnit::Item),
        ("material.steel_ingot", QuantityUnit::Item),
        ("material.glass", QuantityUnit::Item),
        ("material.concrete", QuantityUnit::Item),
        ("material.rubber", QuantityUnit::Item),
        ("material.plastic", QuantityUnit::Item),
        ("material.aluminum_ingot", QuantityUnit::Item),
        ("material.rare_earth_concentrate", QuantityUnit::Item),
        ("material.cement", QuantityUnit::Item),
        ("material.refinery_residue", QuantityUnit::Item),
        ("component.gear", QuantityUnit::Item),
        ("component.cable", QuantityUnit::Item),
        ("component.motor", QuantityUnit::Item),
        ("component.machine_frame", QuantityUnit::Item),
        ("component.pipe", QuantityUnit::Item),
        ("component.advanced_circuit", QuantityUnit::Item),
        ("component.servo", QuantityUnit::Item),
    ];
    for (id, u) in m7_items {
        items.insert(id.to_string(), ItemDef { id: id.to_string(), unit: u, scope: "M7".to_string(), asset_ref: format!("asset.icon.{id}") });
    }

    // Exact canonical machine costs & max_demand_kw matching planning/industrial-catalog.v0.1.json
    let mut machines = BTreeMap::new();
    for (id, scope, tech, kw, cost_v) in [
        ("machine.assembler", "M6", "technology.starter", 4u64, vec![("material.iron_ingot", 8), ("component.wire", 4), ("resource.scrap", 4)]),
        ("machine.press", "M7", "technology.fabrication", 5, vec![("material.iron_ingot", 8), ("component.mechanical_parts", 3), ("component.wire", 2)]),
        ("machine.lathe", "M7", "technology.fabrication", 4, vec![("material.iron_ingot", 8), ("component.mechanical_parts", 3), ("component.wire", 2)]),
        ("machine.sawmill", "M7", "technology.fabrication", 3, vec![("material.iron_ingot", 4), ("component.mechanical_parts", 2), ("resource.wood", 8)]),
        ("machine.alloy_furnace", "M7", "technology.metallurgy", 8, vec![("material.iron_plate", 8), ("material.iron_rod", 4), ("component.mechanical_parts", 4), ("component.wire", 4)]),
        ("machine.kiln", "M7", "technology.metallurgy", 6, vec![("material.iron_plate", 6), ("resource.stone", 12), ("component.mechanical_parts", 3), ("component.wire", 2)]),
        ("machine.concrete_mixer", "M7", "technology.metallurgy", 3, vec![("material.iron_plate", 6), ("component.mechanical_parts", 3), ("component.wire", 2)]),
        ("machine.electric_furnace", "M7", "technology.metallurgy", 6, vec![("material.steel_ingot", 6), ("material.iron_plate", 4), ("component.wire", 4), ("component.mechanical_parts", 3)]),
        ("machine.quarry", "M7", "technology.metallurgy", 8, vec![("material.steel_ingot", 8), ("component.machine_frame", 2), ("component.motor", 2), ("component.wire", 4)]),
        ("machine.deep_drill", "M7", "technology.metallurgy", 8, vec![("material.steel_ingot", 8), ("component.machine_frame", 2), ("component.motor", 2), ("component.wire", 4)]),
        ("machine.refinery", "M7", "technology.chemistry", 10, vec![("material.steel_ingot", 12), ("component.machine_frame", 4), ("component.motor", 2), ("component.pipe", 6), ("component.basic_circuit", 2)]),
        ("machine.chemical_plant", "M7", "technology.chemistry", 8, vec![("material.steel_ingot", 8), ("component.machine_frame", 2), ("component.pipe", 4), ("component.basic_circuit", 2)]),
        ("machine.precision_assembler", "M7", "technology.precision", 10, vec![("material.steel_ingot", 8), ("component.machine_frame", 3), ("component.motor", 2), ("component.basic_circuit", 4), ("material.plastic", 4)]),
    ] {
        let mut cost = BTreeMap::new();
        for (k, v) in cost_v {
            cost.insert(k.to_string(), v);
        }
        machines.insert(
            id.to_string(),
            MachineDef {
                id: id.to_string(),
                scope: scope.to_string(),
                tech_required: tech.to_string(),
                demand_kw: kw,
                output_capacity: 20,
                asset_ref: format!("asset.mesh.{id}"),
                build_cost: cost,
            },
        );
    }

    // All 22 M7 recipes matching planning/industrial-catalog.v0.1.json byte-for-byte
    let recipe_rows: Vec<(&str, &str, &str, u64, Vec<(&str, i64)>, Vec<(&str, i64)>)> = vec![
        ("recipe.plank", "machine.sawmill", "technology.fabrication", 8, vec![("resource.wood", 2)], vec![("material.plank", 4)]),
        ("recipe.iron_plate", "machine.press", "technology.fabrication", 6, vec![("material.iron_ingot", 2)], vec![("material.iron_plate", 2)]),
        ("recipe.iron_rod", "machine.lathe", "technology.fabrication", 6, vec![("material.iron_ingot", 1)], vec![("material.iron_rod", 2)]),
        ("recipe.gear", "machine.lathe", "technology.fabrication", 8, vec![("material.iron_rod", 2), ("material.iron_plate", 1)], vec![("component.gear", 1)]),
        ("recipe.mechanical_parts_advanced", "machine.assembler", "technology.fabrication", 8, vec![("material.iron_plate", 1), ("material.iron_rod", 1)], vec![("component.mechanical_parts", 2)]),
        ("recipe.machine_frame", "machine.assembler", "technology.fabrication", 10, vec![("material.iron_plate", 4), ("component.mechanical_parts", 2)], vec![("component.machine_frame", 1)]),
        ("recipe.steel_ingot", "machine.alloy_furnace", "technology.metallurgy", 30, vec![("material.iron_ingot", 4), ("resource.coal", 2)], vec![("material.steel_ingot", 4)]),
        ("recipe.motor", "machine.assembler", "technology.metallurgy", 12, vec![("material.steel_ingot", 2), ("component.wire", 4), ("component.gear", 1)], vec![("component.motor", 1)]),
        ("recipe.pipe", "machine.press", "technology.metallurgy", 8, vec![("material.steel_ingot", 2)], vec![("component.pipe", 3)]),
        ("recipe.glass", "machine.kiln", "technology.metallurgy", 24, vec![("resource.silica", 4)], vec![("material.glass", 4)]),
        ("recipe.cement", "machine.kiln", "technology.metallurgy", 24, vec![("resource.limestone", 4)], vec![("material.cement", 3)]),
        ("recipe.concrete", "machine.concrete_mixer", "technology.metallurgy", 15, vec![("resource.stone", 3), ("material.cement", 1), ("resource.water", 2)], vec![("material.concrete", 4)]),
        ("recipe.iron_ingot_electric", "machine.electric_furnace", "technology.metallurgy", 15, vec![("resource.iron_ore", 4)], vec![("material.iron_ingot", 4)]),
        ("recipe.copper_ingot_electric", "machine.electric_furnace", "technology.metallurgy", 15, vec![("resource.copper_ore", 4)], vec![("material.copper_ingot", 4)]),
        ("recipe.plastic", "machine.refinery", "technology.chemistry", 25, vec![("resource.crude_oil", 6)], vec![("material.plastic", 4), ("material.refinery_residue", 1)]),
        ("recipe.rubber", "machine.chemical_plant", "technology.chemistry", 25, vec![("resource.crude_oil", 3), ("resource.sulfur", 1), ("resource.biomass", 2)], vec![("material.rubber", 3), ("material.refinery_residue", 1)]),
        ("recipe.cable", "machine.assembler", "technology.chemistry", 8, vec![("component.wire", 4), ("material.rubber", 1)], vec![("component.cable", 4)]),
        ("recipe.residue_reprocess", "machine.chemical_plant", "technology.chemistry", 30, vec![("material.refinery_residue", 4), ("resource.biomass", 2)], vec![("material.plastic", 1)]),
        ("recipe.aluminum_ingot", "machine.electric_furnace", "technology.precision", 30, vec![("resource.bauxite", 4), ("resource.coal", 1)], vec![("material.aluminum_ingot", 2)]),
        ("recipe.rare_earth_concentrate", "machine.chemical_plant", "technology.precision", 30, vec![("resource.rare_earth_ore", 4), ("resource.water", 2)], vec![("material.rare_earth_concentrate", 2), ("material.refinery_residue", 1)]),
        ("recipe.advanced_circuit", "machine.precision_assembler", "technology.precision", 20, vec![("component.basic_circuit", 2), ("material.glass", 1), ("material.plastic", 2), ("material.rare_earth_concentrate", 1)], vec![("component.advanced_circuit", 1)]),
        ("recipe.servo", "machine.precision_assembler", "technology.precision", 20, vec![("component.motor", 1), ("material.aluminum_ingot", 2), ("component.advanced_circuit", 1)], vec![("component.servo", 1)]),
    ];
    let mut recipes = BTreeMap::new();
    for (id, st, tech, dur, ins, outs) in recipe_rows {
        let mut imap = BTreeMap::new();
        for (k, v) in ins {
            imap.insert(k.to_string(), v);
        }
        let mut omap = BTreeMap::new();
        for (k, v) in outs {
            omap.insert(k.to_string(), v);
        }
        recipes.insert(
            id.to_string(),
            RecipeDef {
                id: id.to_string(),
                scope: "M7".to_string(),
                station: st.to_string(),
                tech_required: tech.to_string(),
                duration_s: dur,
                inputs: imap,
                outputs: omap,
            },
        );
    }

    let mut tech_prereqs = BTreeMap::new();
    tech_prereqs.insert("technology.starter".into(), vec![]);
    tech_prereqs.insert("technology.fabrication".into(), vec!["technology.starter".into()]);
    tech_prereqs.insert("technology.survey".into(), vec!["technology.starter".into()]);
    tech_prereqs.insert("technology.metallurgy".into(), vec!["technology.fabrication".into()]);
    tech_prereqs.insert("technology.grid".into(), vec!["technology.metallurgy".into()]);
    tech_prereqs.insert("technology.freight".into(), vec!["technology.metallurgy".into(), "technology.survey".into()]);
    tech_prereqs.insert("technology.fluids".into(), vec!["technology.metallurgy".into(), "technology.grid".into()]);
    tech_prereqs.insert("technology.chemistry".into(), vec!["technology.fluids".into()]);
    tech_prereqs.insert("technology.precision".into(), vec!["technology.chemistry".into(), "technology.grid".into()]);

    ContentBundle {
        bundle_version: 1,
        milestone: "M7".to_string(),
        items,
        machines,
        recipes,
        tech_prereqs,
    }
}

impl ContentBundle {
    pub fn validate(&self) -> Result<(), String> {
        if self.bundle_version == 0 || self.bundle_version > 2 {
            return Err("UNSUPPORTED_BUNDLE_VERSION".to_string());
        }
        if self.milestone != "M7" {
            return Err(format!("OUT_OF_SCOPE_LEAK:{}", self.milestone));
        }
        let allowed_scopes = ["M6", "M7"];
        for (k, item) in &self.items {
            if k.is_empty() || item.id.is_empty() || k != &item.id {
                return Err("MISSING_ID".to_string());
            }
            if !allowed_scopes.contains(&item.scope.as_str()) || is_forbidden_m9_id(&item.id) {
                return Err(format!("OUT_OF_SCOPE_LEAK:{}", item.id));
            }
            if item.asset_ref.is_empty() {
                return Err("MISSING_ASSET_REF".to_string());
            }
        }
        for (tk, pres) in &self.tech_prereqs {
            if tk.is_empty() {
                return Err("MISSING_ID".to_string());
            }
            if is_forbidden_m9_id(tk) {
                return Err(format!("OUT_OF_SCOPE_LEAK:{tk}"));
            }
            for p in pres {
                if !self.tech_prereqs.contains_key(p) {
                    return Err(format!("UNKNOWN_TECH_PREREQ:{p}"));
                }
            }
        }
        for (k, m) in &self.machines {
            if k.is_empty() || m.id.is_empty() || k != &m.id {
                return Err("MISSING_ID".to_string());
            }
            if !allowed_scopes.contains(&m.scope.as_str()) || is_forbidden_m9_id(&m.id) {
                return Err(format!("OUT_OF_SCOPE_LEAK:{}", m.id));
            }
            if !self.tech_prereqs.contains_key(&m.tech_required) {
                return Err(format!("UNKNOWN_TECH:{}", m.tech_required));
            }
            if m.output_capacity == 0 {
                return Err("INVALID_OUTPUT_CAPACITY".to_string());
            }
            if m.asset_ref.is_empty() {
                return Err("MISSING_ASSET_REF".to_string());
            }
            for (ck, &cv) in &m.build_cost {
                if cv == 0 || !self.items.contains_key(ck) {
                    return Err("INVALID_BUILD_COST".to_string());
                }
            }
        }
        for (k, r) in &self.recipes {
            if k.is_empty() || r.id.is_empty() || k != &r.id {
                return Err("MISSING_ID".to_string());
            }
            if !allowed_scopes.contains(&r.scope.as_str()) || is_forbidden_m9_id(&r.id) {
                return Err(format!("OUT_OF_SCOPE_LEAK:{}", r.id));
            }
            if r.duration_s == 0 {
                return Err("INVALID_DURATION".to_string());
            }
            if !self.machines.contains_key(&r.station) {
                return Err(format!("INVALID_STATION:{}", r.station));
            }
            if !self.tech_prereqs.contains_key(&r.tech_required) {
                return Err(format!("UNKNOWN_TECH:{}", r.tech_required));
            }
            if r.inputs.is_empty() || r.outputs.is_empty() {
                return Err("INVALID_QUANTITY".to_string());
            }
            for (ik, &iv) in &r.inputs {
                if iv <= 0 || !self.items.contains_key(ik) {
                    return Err("INVALID_QUANTITY".to_string());
                }
            }
            for (ok, &ov) in &r.outputs {
                if ov <= 0 || !self.items.contains_key(ok) {
                    return Err("INVALID_QUANTITY".to_string());
                }
            }
            let _ = checked_sum_i64_pos(r.inputs.values())?;
            let _ = checked_sum_i64_pos(r.outputs.values())?;
        }
        // Check tech graph acyclicity
        let mut color: BTreeMap<&str, u8> = BTreeMap::new();
        fn dfs<'a>(id: &'a str, g: &'a BTreeMap<String, Vec<String>>, col: &mut BTreeMap<&'a str, u8>) -> Result<(), String> {
            col.insert(id, 1);
            if let Some(pres) = g.get(id) {
                for p in pres {
                    match col.get(p.as_str()).copied().unwrap_or(0) {
                        1 => return Err("CYCLIC_UNLOCK".to_string()),
                        0 => dfs(p.as_str(), g, col)?,
                        _ => {}
                    }
                }
            }
            col.insert(id, 2);
            Ok(())
        }
        for id in self.tech_prereqs.keys() {
            if color.get(id.as_str()).copied().unwrap_or(0) == 0 {
                dfs(id.as_str(), &self.tech_prereqs, &mut color)?;
            }
        }
        Ok(())
    }

    pub fn migrate_v1_to_v2(&self) -> Result<Self, String> {
        self.validate()?;
        if self.bundle_version != 1 {
            return Err("UNSUPPORTED_MIGRATION_SOURCE".to_string());
        }
        let mut next = self.clone();
        next.bundle_version = 2;
        next.validate()?;
        Ok(next)
    }

    pub fn canonical_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-m7-content-bundle:v2");
        h.push_u64(self.bundle_version as u64);
        h.push_str(&self.milestone);
        h.push_u64(self.items.len() as u64);
        for (k, i) in &self.items {
            h.push_str(k);
            h.push_str(&i.id);
            h.push_u64(match i.unit { QuantityUnit::Item => 1, QuantityUnit::Liter => 2 });
            h.push_str(&i.scope);
            h.push_str(&i.asset_ref);
        }
        h.push_u64(self.machines.len() as u64);
        for (k, m) in &self.machines {
            h.push_str(k);
            h.push_str(&m.id);
            h.push_str(&m.scope);
            h.push_str(&m.tech_required);
            h.push_u64(m.demand_kw);
            h.push_u64(m.output_capacity);
            h.push_str(&m.asset_ref);
            h.push_u64(m.build_cost.len() as u64);
            for (ck, cv) in &m.build_cost {
                h.push_str(ck);
                h.push_u64(*cv);
            }
        }
        h.push_u64(self.recipes.len() as u64);
        for (k, r) in &self.recipes {
            h.push_str(k);
            h.push_str(&r.id);
            h.push_str(&r.scope);
            h.push_str(&r.station);
            h.push_str(&r.tech_required);
            h.push_u64(r.duration_s);
            h.push_u64(r.inputs.len() as u64);
            for (ik, iv) in &r.inputs {
                h.push_str(ik);
                h.push_i64(*iv);
            }
            h.push_u64(r.outputs.len() as u64);
            for (ok, ov) in &r.outputs {
                h.push_str(ok);
                h.push_i64(*ov);
            }
        }
        h.push_u64(self.tech_prereqs.len() as u64);
        for (tk, pres) in &self.tech_prereqs {
            h.push_str(tk);
            h.push_u64(pres.len() as u64);
            for p in pres {
                h.push_str(p);
            }
        }
        h.finish_hex()
    }
}

impl ManufacturingWorld {
    pub fn new() -> Result<Self, String> {
        let bundle = build_canonical_m7_bundle();
        bundle.validate()?;
        Ok(Self {
            schema_version: 1,
            bundle,
            next_job_id: 1,
            unlocked_techs: BTreeMap::new(),
            player_inventories: BTreeMap::new(),
            station_outputs: BTreeMap::new(),
            active_jobs: BTreeMap::new(),
            completed_recipes: BTreeSet::new(),
            residue_produced: 0,
            residue_reprocessed: 0,
            applied_requests: BTreeMap::new(),
        })
    }

    pub fn grant_tech(&mut self, player: &str, tech: &str) {
        if self.bundle.tech_prereqs.contains_key(tech) && !player.is_empty() {
            self.unlocked_techs.entry(player.to_string()).or_default().insert(tech.to_string());
        }
    }

    pub fn grant_stock(&mut self, player: &str, item: &str, qty: u64) -> Result<(), String> {
        if player.is_empty() {
            return Err("EMPTY_ACTOR".to_string());
        }
        if !self.bundle.items.contains_key(item) {
            return Err(format!("UNKNOWN_ITEM:{item}"));
        }
        if qty == 0 {
            return Ok(());
        }
        let cur = self.player_inventories.get(player).and_then(|m| m.get(item)).copied().unwrap_or(0);
        let next = cur.checked_add(qty).ok_or_else(|| "OVERFLOW".to_string())?;
        self.player_inventories.entry(player.to_string()).or_default().insert(item.to_string(), next);
        Ok(())
    }

    fn station_projected_output_units(&self, station_id: &str) -> Result<u64, String> {
        let stored = match self.station_outputs.get(station_id) {
            Some(m) => checked_sum_u64(m.values())?,
            None => 0,
        };
        let mut inflight = 0u64;
        for job in self.active_jobs.values() {
            if job.station_id == station_id {
                if let Some(r) = self.bundle.recipes.get(&job.recipe_id) {
                    let add = checked_sum_i64_pos(r.outputs.values())?;
                    inflight = inflight.checked_add(add).ok_or_else(|| "QUANTITY_OVERFLOW".to_string())?;
                }
            }
        }
        stored.checked_add(inflight).ok_or_else(|| "QUANTITY_OVERFLOW".to_string())
    }

    pub fn start_job(
        &mut self,
        request_id: &str,
        actor: &str,
        station_id: &str,
        recipe_id: &str,
        powered: bool,
    ) -> Result<u64, String> {
        if request_id.is_empty() {
            return Err("EMPTY_REQUEST_ID".to_string());
        }
        if actor.is_empty() {
            return Err("EMPTY_ACTOR".to_string());
        }
        let mut fph = CanonicalHasher::new("start_mfg_job");
        fph.push_str(actor);
        fph.push_str(station_id);
        fph.push_str(recipe_id);
        fph.push_bool(powered);
        let fp = fph.finish_hex();
        if let Some(prev) = self.applied_requests.get(request_id) {
            if prev.payload_fingerprint == fp {
                return prev.result_code.parse::<u64>().map_err(|_| "CORRUPT_IDEM".to_string());
            }
            return Err("IDEMPOTENCY_CONFLICT".to_string());
        }
        if is_forbidden_m9_id(station_id) || is_forbidden_m9_id(recipe_id) {
            return Err("M9_SCOPE_EXCLUDED".to_string());
        }
        let r = self.bundle.recipes.get(recipe_id).cloned().ok_or_else(|| "UNKNOWN_RECIPE".to_string())?;
        if r.station != station_id {
            return Err("WRONG_STATION".to_string());
        }
        let mdef = self.bundle.machines.get(station_id).ok_or_else(|| "UNKNOWN_STATION".to_string())?;
        let has_recipe_tech = self.unlocked_techs.get(actor).map(|s| s.contains(&r.tech_required)).unwrap_or(false);
        let has_machine_tech = self.unlocked_techs.get(actor).map(|s| s.contains(&mdef.tech_required)).unwrap_or(false);
        if !has_recipe_tech || !has_machine_tech {
            return Err("MISSING_TECH_UNLOCK".to_string());
        }
        if !powered {
            return Err("NO_POWER".to_string());
        }
        // Check live station_outputs + in-flight active job outputs against output_capacity using checked arithmetic!
        let projected = self.station_projected_output_units(station_id)?;
        let prod_total = checked_sum_i64_pos(r.outputs.values())?;
        let after = projected.checked_add(prod_total).ok_or_else(|| "QUANTITY_OVERFLOW".to_string())?;
        if after > mdef.output_capacity {
            return Err("OUTPUT_BUFFER_FULL".to_string());
        }
        let next_jid = self.next_job_id.checked_add(1).ok_or_else(|| "JOB_ID_OVERFLOW".to_string())?;
        // Validate and debit inputs atomically
        let Some(inv) = self.player_inventories.get(actor) else {
            return Err("INSUFFICIENT_INPUTS".to_string());
        };
        let mut req_u64 = BTreeMap::new();
        for (ik, &iv) in &r.inputs {
            let u = u64::try_from(iv).map_err(|_| "INVALID_QUANTITY".to_string())?;
            if inv.get(ik).copied().unwrap_or(0) < u {
                return Err("INSUFFICIENT_INPUTS".to_string());
            }
            req_u64.insert(ik.clone(), u);
        }
        if let Some(im) = self.player_inventories.get_mut(actor) {
            for (ik, &u) in &req_u64 {
                let next = im.get(ik).copied().unwrap_or(0).saturating_sub(u);
                if next == 0 {
                    im.remove(ik);
                } else {
                    im.insert(ik.clone(), next);
                }
            }
        }
        let jid = self.next_job_id;
        self.next_job_id = next_jid;
        self.active_jobs.insert(
            jid,
            MachineJob {
                job_id: jid,
                station_id: station_id.to_string(),
                recipe_id: recipe_id.to_string(),
                owner_id: actor.to_string(),
                remaining_s: r.duration_s,
                reserved_inputs: req_u64,
                powered,
            },
        );
        self.applied_requests.insert(
            request_id.to_string(),
            IdempotencyEntry {
                payload_fingerprint: fp,
                result_code: jid.to_string(),
            },
        );
        Ok(jid)
    }

    pub fn cancel_job(&mut self, actor: &str, job_id: u64) -> Result<(), String> {
        let job = self.active_jobs.get(&job_id).ok_or_else(|| "UNKNOWN_JOB".to_string())?.clone();
        if job.owner_id != actor {
            return Err("UNAUTHORIZED_CANCEL".to_string());
        }
        let inv_ref = self.player_inventories.get(actor);
        for (k, &v) in &job.reserved_inputs {
            let cur = inv_ref.and_then(|m| m.get(k)).copied().unwrap_or(0);
            cur.checked_add(v).ok_or_else(|| "OVERFLOW".to_string())?;
        }
        self.active_jobs.remove(&job_id);
        let inv = self.player_inventories.entry(actor.to_string()).or_default();
        for (k, v) in job.reserved_inputs {
            if v == 0 {
                continue;
            }
            let cur = inv.get(&k).copied().unwrap_or(0);
            inv.insert(k, cur.saturating_add(v));
        }
        Ok(())
    }

    /// Collects all items from a station's output buffer into the actor's inventory atomically.
    pub fn collect_all_station_outputs(&mut self, actor: &str, station_id: &str) -> Result<BTreeMap<String, u64>, String> {
        if actor.is_empty() {
            return Err("EMPTY_ACTOR".to_string());
        }
        let Some(buf) = self.station_outputs.get(station_id).cloned() else {
            return Ok(BTreeMap::new());
        };
        if buf.is_empty() {
            return Ok(BTreeMap::new());
        }
        let inv_ref = self.player_inventories.get(actor);
        for (k, &v) in &buf {
            let cur = inv_ref.and_then(|m| m.get(k)).copied().unwrap_or(0);
            cur.checked_add(v).ok_or_else(|| "OVERFLOW".to_string())?;
        }
        self.station_outputs.remove(station_id);
        let inv = self.player_inventories.entry(actor.to_string()).or_default();
        for (k, &v) in &buf {
            if v == 0 {
                continue;
            }
            let cur = inv.get(k).copied().unwrap_or(0);
            inv.insert(k.clone(), cur.saturating_add(v));
        }
        Ok(buf)
    }

    /// Advances powered jobs by `dt_s` seconds and commits finished outputs into `station_outputs` using checked arithmetic!
    pub fn advance_seconds(&mut self, dt_s: u64) -> Vec<String> {
        let mut finished_ids = Vec::new();
        let mut done_recipes = Vec::new();
        for (&jid, job) in &mut self.active_jobs {
            if !job.powered {
                continue;
            }
            if dt_s >= job.remaining_s {
                job.remaining_s = 0;
                finished_ids.push(jid);
            } else {
                job.remaining_s -= dt_s;
            }
        }
        for jid in finished_ids {
            let Some(job) = self.active_jobs.get(&jid).cloned() else { continue };
            let Some(r) = self.bundle.recipes.get(&job.recipe_id).cloned() else { continue };
            let Some(mdef) = self.bundle.machines.get(&job.station_id).cloned() else { continue };

            // Checked pre-validation of station output buffer capacity & u64 overflow before removing active job!
            let cur_stored = match self.station_outputs.get(&job.station_id) {
                Some(m) => match checked_sum_u64(m.values()) {
                    Ok(v) => v,
                    Err(_) => continue,
                },
                None => 0,
            };
            let prod_sum = match checked_sum_i64_pos(r.outputs.values()) {
                Ok(v) => v,
                Err(_) => continue,
            };
            let Some(new_stored) = cur_stored.checked_add(prod_sum) else { continue };
            if new_stored > mdef.output_capacity {
                continue;
            }
            let mut next_reproc = self.residue_reprocessed;
            if let Some(&res_in) = r.inputs.get("material.refinery_residue") {
                if let Ok(u) = u64::try_from(res_in) {
                    let Some(nr) = next_reproc.checked_add(u) else { continue };
                    next_reproc = nr;
                }
            }
            let mut next_prod = self.residue_produced;
            let mut can_add = true;
            for (ok, &ov) in &r.outputs {
                let Ok(u) = u64::try_from(ov) else { can_add = false; break };
                if ok == "material.refinery_residue" {
                    let Some(np) = next_prod.checked_add(u) else { can_add = false; break };
                    next_prod = np;
                }
                let cur = self.station_outputs.get(&job.station_id).and_then(|m| m.get(ok)).copied().unwrap_or(0);
                if cur.checked_add(u).is_none() {
                    can_add = false;
                    break;
                }
            }
            if !can_add {
                continue;
            }
            // All checked pre-validations passed -> commit atomically into station_outputs!
            self.active_jobs.remove(&jid);
            self.residue_reprocessed = next_reproc;
            self.residue_produced = next_prod;
            let st_buf = self.station_outputs.entry(job.station_id.clone()).or_default();
            for (ok, &ov) in &r.outputs {
                if let Ok(u) = u64::try_from(ov) {
                    let cur = st_buf.get(ok).copied().unwrap_or(0);
                    st_buf.insert(ok.clone(), cur + u);
                }
            }
            self.completed_recipes.insert(job.recipe_id.clone());
            done_recipes.push(job.recipe_id);
        }
        done_recipes
    }

    /// Exact live inventory + station_outputs + active_jobs reserved residue count for conservation oracle!
    pub fn total_held_residue(&self) -> Result<u64, String> {
        let mut total = 0u64;
        for inv in self.player_inventories.values() {
            if let Some(&q) = inv.get("material.refinery_residue") {
                total = total.checked_add(q).ok_or_else(|| "QUANTITY_OVERFLOW".to_string())?;
            }
        }
        for buf in self.station_outputs.values() {
            if let Some(&q) = buf.get("material.refinery_residue") {
                total = total.checked_add(q).ok_or_else(|| "QUANTITY_OVERFLOW".to_string())?;
            }
        }
        for job in self.active_jobs.values() {
            if let Some(&q) = job.reserved_inputs.get("material.refinery_residue") {
                total = total.checked_add(q).ok_or_else(|| "QUANTITY_OVERFLOW".to_string())?;
            }
        }
        Ok(total)
    }

    pub fn canonical_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-adv-manufacturing-core:v2");
        h.push_u64(self.schema_version as u64);
        h.push_str(&self.bundle.canonical_sha256());
        h.push_u64(self.next_job_id);
        h.push_u64(self.residue_produced);
        h.push_u64(self.residue_reprocessed);
        h.push_u64(self.completed_recipes.len() as u64);
        for r in &self.completed_recipes {
            h.push_str(r);
        }
        h.push_u64(self.unlocked_techs.len() as u64);
        for (p, techs) in &self.unlocked_techs {
            h.push_str(p);
            h.push_u64(techs.len() as u64);
            for t in techs {
                h.push_str(t);
            }
        }
        h.push_u64(self.player_inventories.len() as u64);
        for (p, inv) in &self.player_inventories {
            h.push_str(p);
            h.push_u64(inv.len() as u64);
            for (k, v) in inv {
                h.push_str(k);
                h.push_u64(*v);
            }
        }
        h.push_u64(self.station_outputs.len() as u64);
        for (st, outs) in &self.station_outputs {
            h.push_str(st);
            h.push_u64(outs.len() as u64);
            for (k, v) in outs {
                h.push_str(k);
                h.push_u64(*v);
            }
        }
        h.push_u64(self.active_jobs.len() as u64);
        for (&jid, job) in &self.active_jobs {
            h.push_u64(jid);
            h.push_u64(job.job_id);
            h.push_str(&job.station_id);
            h.push_str(&job.recipe_id);
            h.push_str(&job.owner_id);
            h.push_u64(job.remaining_s);
            h.push_bool(job.powered);
            h.push_u64(job.reserved_inputs.len() as u64);
            for (rk, rv) in &job.reserved_inputs {
                h.push_str(rk);
                h.push_u64(*rv);
            }
        }
        h.push_u64(self.applied_requests.len() as u64);
        for (rid, ie) in &self.applied_requests {
            h.push_str(rid);
            h.push_str(&ie.payload_fingerprint);
            h.push_str(&ie.result_code);
        }
        h.finish_hex()
    }

    pub fn save_snapshot(&self) -> Result<String, String> {
        serde_json::to_string(self).map_err(|e| format!("SAVE_ERR:{e}"))
    }

    pub fn load_snapshot(raw: &str) -> Result<Self, String> {
        let w: Self = serde_json::from_str(raw).map_err(|e| format!("LOAD_ERR:{e}"))?;
        if w.schema_version != 1 {
            return Err("UNSUPPORTED_SCHEMA".to_string());
        }
        if w.next_job_id == 0 {
            return Err("CORRUPT_JOB_SEQ".to_string());
        }
        if w.residue_reprocessed > w.residue_produced {
            return Err("CORRUPT_RESIDUE_LEDGER".to_string());
        }
        w.bundle.validate()?;
        for r in &w.completed_recipes {
            if !w.bundle.recipes.contains_key(r) {
                return Err(format!("UNKNOWN_COMPLETED_RECIPE:{r}"));
            }
        }
        for (p, techs) in &w.unlocked_techs {
            if p.is_empty() {
                return Err("EMPTY_ACTOR_IN_TECHS".to_string());
            }
            for t in techs {
                if !w.bundle.tech_prereqs.contains_key(t) {
                    return Err(format!("UNKNOWN_UNLOCKED_TECH:{t}"));
                }
            }
        }
        for (p, inv) in &w.player_inventories {
            if p.is_empty() {
                return Err("EMPTY_ACTOR_IN_INV".to_string());
            }
            for (item, &qty) in inv {
                if qty == 0 || !w.bundle.items.contains_key(item) {
                    return Err(format!("CORRUPT_INVENTORY_ITEM:{item}"));
                }
            }
        }
        for (st, outs) in &w.station_outputs {
            let mdef = w.bundle.machines.get(st).ok_or_else(|| format!("UNKNOWN_OUTPUT_STATION:{st}"))?;
            for (item, &qty) in outs {
                if qty == 0 || !w.bundle.items.contains_key(item) {
                    return Err(format!("CORRUPT_STATION_OUTPUT_ITEM:{item}"));
                }
            }
            let st_sum = checked_sum_u64(outs.values())?;
            if st_sum > mdef.output_capacity {
                return Err(format!("STATION_OUTPUT_OVER_CAPACITY:{st}"));
            }
        }
        for (&jid, job) in &w.active_jobs {
            if jid == 0 || job.job_id != jid || jid >= w.next_job_id || job.owner_id.is_empty() {
                return Err(format!("CORRUPT_JOB_ID:{jid}"));
            }
            let rec = w.bundle.recipes.get(&job.recipe_id).ok_or_else(|| format!("CORRUPT_JOB_RECIPE:{jid}"))?;
            if job.station_id != rec.station || !w.bundle.machines.contains_key(&job.station_id) {
                return Err(format!("CORRUPT_JOB_STATION:{jid}"));
            }
            if job.remaining_s > rec.duration_s {
                return Err(format!("CORRUPT_JOB_REMAINING:{jid}"));
            }
            // Exact reserved_inputs parity with recipe.inputs prevents forged free-item cancel exploits!
            let mut expected_inputs = BTreeMap::new();
            for (ik, &iv) in &rec.inputs {
                let u = u64::try_from(iv).map_err(|_| "INVALID_QUANTITY".to_string())?;
                expected_inputs.insert(ik.clone(), u);
            }
            if job.reserved_inputs != expected_inputs {
                return Err(format!("FORGED_RESERVED_INPUTS:{jid}"));
            }
        }
        for (st, mdef) in &w.bundle.machines {
            let proj = w.station_projected_output_units(st)?;
            if proj > mdef.output_capacity {
                return Err(format!("PROJECTED_OUTPUT_OVER_CAPACITY:{st}"));
            }
        }
        for (rid, ie) in &w.applied_requests {
            if rid.is_empty() || ie.payload_fingerprint.is_empty() {
                return Err("CORRUPT_IDEMPOTENCY_RECORD".to_string());
            }
            let parsed = ie.result_code.parse::<u64>().map_err(|_| "CORRUPT_IDEMPOTENCY_CODE".to_string())?;
            if parsed == 0 || parsed >= w.next_job_id {
                return Err("CORRUPT_IDEMPOTENCY_JOB_ID".to_string());
            }
        }
        Ok(w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_m7_003_all_7_malformed_mutations_canonical_catalog_and_backpressure() {
        let b1 = build_canonical_m7_bundle();
        let b2 = build_canonical_m7_bundle();
        assert!(b1.validate().is_ok());
        assert_eq!(b1.canonical_sha256(), b2.canonical_sha256());
        assert_eq!(b1.recipes.len(), 22);
        // Canonical recipe.servo (3 inputs, no gear!) and machine.assembler cost
        assert_eq!(b1.recipes["recipe.servo"].inputs.len(), 3);
        assert!(!b1.recipes["recipe.servo"].inputs.contains_key("component.gear"));
        assert_eq!(b1.recipes["recipe.servo"].duration_s, 20);
        assert_eq!(b1.recipes["recipe.advanced_circuit"].duration_s, 20);
        assert_eq!(b1.machines["machine.assembler"].build_cost.get("material.iron_ingot").copied(), Some(8));
        assert_eq!(b1.machines["machine.assembler"].build_cost.get("component.wire").copied(), Some(4));
        assert_eq!(b1.machines["machine.assembler"].build_cost.get("resource.scrap").copied(), Some(4));

        // All 7 malformed mutations rejected with distinct codes
        let mut m1 = b1.clone();
        m1.items.insert(String::new(), ItemDef { id: String::new(), unit: QuantityUnit::Item, scope: "M7".into(), asset_ref: "x".into() });
        assert_eq!(m1.validate().err().as_deref(), Some("MISSING_ID"));

        let mut m2 = b1.clone();
        if let Some(r) = m2.recipes.get_mut("recipe.steel_ingot") { r.inputs.insert("resource.coal".into(), -2); }
        assert_eq!(m2.validate().err().as_deref(), Some("INVALID_QUANTITY"));

        let mut m3 = b1.clone();
        if let Some(r) = m3.recipes.get_mut("recipe.steel_ingot") { r.station = "machine.nonexistent".into(); }
        assert!(m3.validate().err().unwrap_or_default().starts_with("INVALID_STATION"));

        let mut m4 = b1.clone();
        m4.tech_prereqs.insert("technology.starter".into(), vec!["technology.precision".into()]);
        assert_eq!(m4.validate().err().as_deref(), Some("CYCLIC_UNLOCK"));

        let mut m5 = b1.clone();
        m5.machines.insert("machine.rail_station".into(), MachineDef { id: "machine.rail_station".into(), scope: "M9".into(), tech_required: "technology.freight".into(), demand_kw: 10, output_capacity: 20, asset_ref: "a".into(), build_cost: BTreeMap::new() });
        assert!(m5.validate().err().unwrap_or_default().starts_with("OUT_OF_SCOPE_LEAK"));

        let mut m6 = b1.clone();
        if let Some(i) = m6.items.get_mut("material.steel_ingot") { i.asset_ref.clear(); }
        assert_eq!(m6.validate().err().as_deref(), Some("MISSING_ASSET_REF"));

        let mut m7 = b1.clone();
        m7.bundle_version = 99;
        assert_eq!(m7.validate().err().as_deref(), Some("UNSUPPORTED_BUNDLE_VERSION"));
        assert!(b1.migrate_v1_to_v2().is_ok());

        // Live station_outputs + OUTPUT_BUFFER_FULL backpressure + exact collect + forged-snapshot tamper rejection!
        let mut w = ManufacturingWorld::new().ok().unwrap();
        w.grant_tech("alice", "technology.fabrication");
        assert!(w.grant_stock("alice", "resource.wood", 40).is_ok());
        // Sawmill output_capacity = 20, recipe.plank outputs 4 -> 5 jobs fill 20/20, 6th job hits OUTPUT_BUFFER_FULL!
        for i in 0..5 {
            assert!(w.start_job(&format!("pl_{i}"), "alice", "machine.sawmill", "recipe.plank", true).is_ok());
        }
        assert_eq!(w.start_job("pl_over", "alice", "machine.sawmill", "recipe.plank", true).err().as_deref(), Some("OUTPUT_BUFFER_FULL"));
        assert_eq!(w.advance_seconds(7).len(), 0); // 7s < 8s duration -> NOT done yet!
        assert_eq!(w.advance_seconds(1).len(), 5); // 8s -> all 5 complete into station_outputs!
        assert_eq!(w.station_outputs["machine.sawmill"]["material.plank"], 20);
        // Still blocked until collected!
        assert_eq!(w.start_job("pl_over2", "alice", "machine.sawmill", "recipe.plank", true).err().as_deref(), Some("OUTPUT_BUFFER_FULL"));
        let collected = w.collect_all_station_outputs("alice", "machine.sawmill").ok().unwrap_or_default();
        assert_eq!(collected.get("material.plank").copied(), Some(20));
        assert_eq!(w.player_inventories["alice"]["material.plank"], 20);

        // Forged reserved_inputs snapshot exploit MUST be rejected on load!
        let jid = w.start_job("forged_base", "alice", "machine.sawmill", "recipe.plank", true).ok().unwrap_or(0);
        let mut s_forged = w.clone();
        if let Some(j) = s_forged.active_jobs.get_mut(&jid) {
            j.reserved_inputs.insert("material.steel_ingot".into(), 999_999);
        }
        assert!(ManufacturingWorld::load_snapshot(&s_forged.save_snapshot().ok().unwrap_or_default()).is_err());

        // Station output u64 overflow JSON MUST be rejected cleanly without panic!
        let mut s_ov = w.clone();
        s_ov.station_outputs.insert("machine.sawmill".into(), BTreeMap::from([("material.plank".into(), u64::MAX), ("resource.wood".into(), 1)]));
        assert!(ManufacturingWorld::load_snapshot(&s_ov.save_snapshot().ok().unwrap_or_default()).is_err());
    }
}
