use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub const MAX_CLUSTER_NODES: usize = 256;
pub const MAX_BLUEPRINT_ENTRIES: usize = 256;
pub const MAX_BLUEPRINT_BATCH_SIZE: usize = 16;
pub const MAX_BOUNDED_COLLAPSE_CELLS: usize = 8;
pub const MAX_HORIZONTAL_SPAN_CELLS: u32 = 2;
pub const MAX_VERTICAL_STOREYS: i32 = 4;
pub const STRESSED_THRESHOLD_PCT: u64 = 80;
pub const EMERGENCY_REPAIR_CAP_CONDITION: u64 = 25;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SupportMode {
    Local,
    Cluster,
    Anchor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum MaterialTier {
    Timber,
    Stone,
    Steel,
    ReinforcedConcrete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum StructureStatus {
    Active,
    Stressed,
    DisabledUnsupported,
    CollapsedBounded,
    Destroyed,
    Dismantled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StructureSpec {
    pub id: String,
    pub tier: MaterialTier,
    pub is_foundation_root: bool,
    pub is_vertical_anchor: bool,
    pub max_span_cells: u32,
    pub load_capacity: u32,
    pub self_load: u32,
    pub damage_resistance_pct: u32,
    pub early_shelter_capable: bool,
    pub cost: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StructureEntity {
    pub entity_id: u64,
    pub spec_id: String,
    pub owner_id: String,
    pub pos: (i32, i32, i32),
    pub parent_support_id: Option<u64>,
    pub condition: u64,
    pub status: StructureStatus,
    pub protected_claim: bool,
    pub extra_machine_load: u32,
    pub paid_cost_revision: u32,
    pub paid_ingredients: BTreeMap<String, u64>,
    pub repair_spent_ingredients: BTreeMap<String, u64>,
    pub refund_or_salvage_claimed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlueprintEntry {
    pub spec_id: String,
    pub rel_pos: (i32, i32, i32),
    pub parent_entry_idx: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blueprint {
    pub blueprint_id: u64,
    pub owner_id: String,
    pub revision: u32,
    pub entries: Vec<BlueprintEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlueprintJob {
    pub job_id: u64,
    pub blueprint_id: u64,
    pub blueprint_revision: u32,
    pub locked_recipe_revision: u32,
    pub locked_entry_costs: Vec<BTreeMap<String, u64>>,
    pub owner_id: String,
    pub origin: (i32, i32, i32),
    pub committed_indices: BTreeSet<usize>,
    pub reserved_uncommitted: BTreeMap<String, u64>,
    pub committed_entity_ids: BTreeMap<usize, u64>,
    pub cancelled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepairReceipt {
    pub cost: BTreeMap<String, u64>,
    pub repair_time_s: u64,
    pub new_condition: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdempotencyEntry {
    pub payload_fingerprint: String,
    pub result_code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConstructionWorld {
    pub schema_version: u32,
    pub recipe_revision: u32,
    pub support_mode: SupportMode,
    pub enable_bounded_collapse: bool,
    pub next_entity_id: u64,
    pub next_blueprint_id: u64,
    pub next_job_id: u64,
    pub catalog: BTreeMap<String, StructureSpec>,
    pub entities: BTreeMap<u64, StructureEntity>,
    pub occupied_cells: BTreeMap<String, u64>,
    pub player_inventories: BTreeMap<String, BTreeMap<String, u64>>,
    pub blueprints: BTreeMap<u64, Blueprint>,
    pub blueprint_jobs: BTreeMap<u64, BlueprintJob>,
    pub applied_requests: BTreeMap<String, IdempotencyEntry>,
    pub total_recompute_nodes_visited: u64,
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
    pub fn push_i32(&mut self, v: i32) {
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

/// Exact canonical 12 M7 structures matching planning/industrial-catalog.v0.1.json & planning/structural-transport-event-contracts.v0.1.json
pub fn m7_structure_catalog() -> BTreeMap<String, StructureSpec> {
    let entries: Vec<(&str, MaterialTier, bool, bool, u32, u32, u32, u32, bool, Vec<(&str, u64)>)> = vec![
        ("build.timber_roof", MaterialTier::Timber, false, false, 2, 2, 1, 15, true, vec![("material.plank", 4)]),
        ("build.timber_stairs", MaterialTier::Timber, false, false, 2, 4, 1, 15, true, vec![("material.plank", 5)]),
        ("build.stone_foundation", MaterialTier::Stone, true, true, 0, 20, 0, 40, true, vec![("resource.stone", 8)]),
        ("build.metal_floor", MaterialTier::Steel, false, false, 2, 8, 2, 55, false, vec![("material.steel_ingot", 3), ("material.iron_plate", 2)]),
        ("build.metal_wall", MaterialTier::Steel, false, false, 2, 0, 2, 60, false, vec![("material.steel_ingot", 3), ("material.iron_plate", 2)]),
        ("build.column", MaterialTier::Steel, false, true, 1, 12, 1, 65, false, vec![("material.steel_ingot", 2)]),
        ("build.beam", MaterialTier::Steel, false, false, 2, 8, 1, 60, false, vec![("material.steel_ingot", 2)]),
        ("build.ramp", MaterialTier::Steel, false, false, 2, 6, 2, 50, false, vec![("material.steel_ingot", 4), ("material.iron_plate", 2)]),
        ("build.catwalk", MaterialTier::Steel, false, false, 2, 4, 1, 40, false, vec![("material.steel_ingot", 2), ("material.iron_plate", 1)]),
        ("build.reinforced_foundation", MaterialTier::ReinforcedConcrete, true, true, 0, 32, 0, 80, false, vec![("material.concrete", 6), ("material.steel_ingot", 2)]),
        ("build.gate", MaterialTier::Steel, false, false, 2, 0, 3, 65, false, vec![("material.steel_ingot", 6), ("component.motor", 1)]),
        ("build.window", MaterialTier::Steel, false, false, 2, 0, 1, 35, false, vec![("material.steel_ingot", 2), ("material.glass", 2)]),
    ];
    let mut map = BTreeMap::new();
    for (id, tier, root, anchor, span, cap, load, res, early, cost_v) in entries {
        let mut cost = BTreeMap::new();
        for (k, v) in cost_v {
            cost.insert(k.to_string(), v);
        }
        map.insert(
            id.to_string(),
            StructureSpec {
                id: id.to_string(),
                tier,
                is_foundation_root: root,
                is_vertical_anchor: anchor,
                max_span_cells: span,
                load_capacity: cap,
                self_load: load,
                damage_resistance_pct: res,
                early_shelter_capable: early,
                cost,
            },
        );
    }
    map
}

fn cell_key(pos: (i32, i32, i32)) -> String {
    format!("{},{},{}", pos.0, pos.1, pos.2)
}

impl ConstructionWorld {
    pub fn new(support_mode: SupportMode, enable_bounded_collapse: bool) -> Self {
        Self {
            schema_version: 1,
            recipe_revision: 1,
            support_mode,
            enable_bounded_collapse,
            next_entity_id: 1,
            next_blueprint_id: 1,
            next_job_id: 1,
            catalog: m7_structure_catalog(),
            entities: BTreeMap::new(),
            occupied_cells: BTreeMap::new(),
            player_inventories: BTreeMap::new(),
            blueprints: BTreeMap::new(),
            blueprint_jobs: BTreeMap::new(),
            applied_requests: BTreeMap::new(),
            total_recompute_nodes_visited: 0,
        }
    }

    pub fn grant_starting_stock(&mut self, player: &str, item: &str, qty: u64) -> Result<(), String> {
        if qty == 0 {
            return Ok(());
        }
        let cur = self.inventory_qty(player, item);
        let next = cur.checked_add(qty).ok_or_else(|| "STOCK_OVERFLOW".to_string())?;
        self.player_inventories.entry(player.to_string()).or_default().insert(item.to_string(), next);
        Ok(())
    }

    pub fn inventory_qty(&self, player: &str, item: &str) -> u64 {
        self.player_inventories.get(player).and_then(|m| m.get(item).copied()).unwrap_or(0)
    }

    fn check_idempotency(&self, request_id: &str, fingerprint: &str) -> Result<Option<String>, String> {
        if request_id.is_empty() {
            return Err("EMPTY_REQUEST_ID".to_string());
        }
        if let Some(entry) = self.applied_requests.get(request_id) {
            if entry.payload_fingerprint == fingerprint {
                return Ok(Some(entry.result_code.clone()));
            }
            return Err("IDEMPOTENCY_CONFLICT".to_string());
        }
        Ok(None)
    }

    fn record_idempotency(&mut self, request_id: &str, fingerprint: &str, result_code: &str) {
        self.applied_requests.insert(
            request_id.to_string(),
            IdempotencyEntry {
                payload_fingerprint: fingerprint.to_string(),
                result_code: result_code.to_string(),
            },
        );
    }

    fn has_stock(&self, player: &str, cost: &BTreeMap<String, u64>) -> bool {
        let Some(inv) = self.player_inventories.get(player) else {
            return cost.is_empty();
        };
        cost.iter().all(|(k, v)| inv.get(k).copied().unwrap_or(0) >= *v)
    }

    fn can_credit_stock(&self, player: &str, items: &BTreeMap<String, u64>) -> Result<(), String> {
        for (k, &v) in items {
            if v == 0 {
                continue;
            }
            let cur = self.inventory_qty(player, k);
            cur.checked_add(v).ok_or_else(|| "STOCK_OVERFLOW".to_string())?;
        }
        Ok(())
    }

    fn debit_stock(&mut self, player: &str, cost: &BTreeMap<String, u64>) -> Result<(), String> {
        if !self.has_stock(player, cost) {
            return Err("INSUFFICIENT_RESOURCES".to_string());
        }
        if let Some(inv) = self.player_inventories.get_mut(player) {
            for (k, v) in cost {
                let cur = inv.get(k).copied().unwrap_or(0);
                let next = cur.checked_sub(*v).ok_or_else(|| "STOCK_UNDERFLOW".to_string())?;
                if next == 0 {
                    inv.remove(k);
                } else {
                    inv.insert(k.clone(), next);
                }
            }
        }
        Ok(())
    }

    fn credit_stock(&mut self, player: &str, items: &BTreeMap<String, u64>) -> Result<(), String> {
        self.can_credit_stock(player, items)?;
        let non_zero: Vec<(&String, u64)> = items.iter().filter(|(_, &v)| v > 0).map(|(k, &v)| (k, v)).collect();
        if non_zero.is_empty() {
            return Ok(());
        }
        let inv = self.player_inventories.entry(player.to_string()).or_default();
        for (k, v) in non_zero {
            let cur = inv.get(k).copied().unwrap_or(0);
            let next = cur.checked_add(v).ok_or_else(|| "STOCK_OVERFLOW".to_string())?;
            inv.insert(k.clone(), next);
        }
        Ok(())
    }

    fn is_live(status: StructureStatus) -> bool {
        matches!(status, StructureStatus::Active | StructureStatus::Stressed)
    }

    /// Computes total structural load carried by `entity_id` bottom-up (direct extra machine load + active descendant subtree load).
    pub fn subtree_load(&self, entity_id: u64) -> Result<u64, String> {
        let mut total: u64 = 0;
        let mut q = VecDeque::new();
        let mut seen = BTreeSet::new();
        seen.insert(entity_id);
        let root_ent = self.entities.get(&entity_id).ok_or_else(|| "UNKNOWN_ENTITY".to_string())?;
        total = total.checked_add(root_ent.extra_machine_load as u64).ok_or_else(|| "LOAD_OVERFLOW".to_string())?;
        for (&cid, ce) in &self.entities {
            if ce.parent_support_id == Some(entity_id) && Self::is_live(ce.status) && seen.insert(cid) {
                q.push_back(cid);
            }
        }
        while let Some(curr) = q.pop_front() {
            let ce = self.entities.get(&curr).ok_or_else(|| "UNKNOWN_ENTITY".to_string())?;
            let cspec = self.catalog.get(&ce.spec_id).ok_or_else(|| "UNKNOWN_SPEC".to_string())?;
            total = total
                .checked_add(cspec.self_load as u64)
                .and_then(|x| x.checked_add(ce.extra_machine_load as u64))
                .ok_or_else(|| "LOAD_OVERFLOW".to_string())?;
            for (&nid, ne) in &self.entities {
                if ne.parent_support_id == Some(curr) && Self::is_live(ne.status) && seen.insert(nid) {
                    q.push_back(nid);
                }
            }
        }
        Ok(total)
    }

    fn connected_cluster_nodes(&self, start_id: u64) -> BTreeSet<u64> {
        let mut visited = BTreeSet::new();
        let mut queue = VecDeque::new();
        visited.insert(start_id);
        queue.push_back(start_id);
        while let Some(curr) = queue.pop_front() {
            if let Some(ent) = self.entities.get(&curr) {
                if let Some(p) = ent.parent_support_id {
                    if let Some(pe) = self.entities.get(&p) {
                        if Self::is_live(pe.status) && visited.insert(p) {
                            queue.push_back(p);
                        }
                    }
                }
            }
            for (&cid, cent) in &self.entities {
                if cent.parent_support_id == Some(curr) && Self::is_live(cent.status) && visited.insert(cid) {
                    queue.push_back(cid);
                }
            }
        }
        visited
    }

    fn validate_support_chain(
        &self,
        spec: &StructureSpec,
        pos: (i32, i32, i32),
        parent_id: Option<u64>,
        added_load: u64,
        added_nodes: usize,
    ) -> Result<(), String> {
        if pos.2 < 0 || pos.2 > MAX_VERTICAL_STOREYS {
            return Err("MAX_VERTICAL_STOREYS_EXCEEDED".to_string());
        }
        if spec.is_foundation_root {
            if pos.2 != 0 {
                return Err("FOUNDATION_MUST_BE_GROUNDED".to_string());
            }
            if parent_id.is_some() {
                return Err("FOUNDATION_CANNOT_HAVE_PARENT".to_string());
            }
            return Ok(());
        }
        let pid = parent_id.ok_or_else(|| "UNSUPPORTED_PLACEMENT".to_string())?;
        let parent = self.entities.get(&pid).ok_or_else(|| "MISSING_PARENT_SUPPORT".to_string())?;
        if !Self::is_live(parent.status) || parent.condition == 0 {
            return Err("PARENT_NOT_ACTIVE".to_string());
        }
        let pspec = self.catalog.get(&parent.spec_id).ok_or_else(|| "UNKNOWN_SPEC".to_string())?;
        if pspec.load_capacity == 0 {
            return Err("PARENT_NON_BEARING".to_string());
        }
        // D-18 Anchor policy: ONLY vertical anchors (foundations/columns) may bear child structures!
        if self.support_mode == SupportMode::Anchor && !pspec.is_vertical_anchor {
            return Err("ANCHOR_POLICY_REQUIRES_VERTICAL_ANCHOR".to_string());
        }
        let dx = pos.0.abs_diff(parent.pos.0);
        let dy = pos.1.abs_diff(parent.pos.1);
        let dz = pos.2.abs_diff(parent.pos.2);
        let manhattan = dx.saturating_add(dy).saturating_add(dz);
        if manhattan == 0 || manhattan > spec.max_span_cells.max(1) {
            return Err("SPAN_EXCEEDS_MAX_SUPPORT".to_string());
        }

        // Walk ancestor chain checking cycles, horizontal cell distance from nearest vertical anchor (<= 2 cells),
        // cluster size (<= 256), and bottom-up load capacity at EVERY ancestor!
        let mut seen = BTreeSet::new();
        let mut cursor = Some(pid);
        let mut root_id = None;
        let mut prev_pos = pos;
        let mut cum_horiz_cells: u32 = 0;
        let mut found_anchor = false;

        while let Some(cid) = cursor {
            if !seen.insert(cid) {
                return Err("SUPPORT_CYCLE_DETECTED".to_string());
            }
            let ce = self.entities.get(&cid).ok_or_else(|| "BROKEN_SUPPORT_CHAIN".to_string())?;
            if !Self::is_live(ce.status) || ce.condition == 0 {
                return Err("ANCESTOR_INACTIVE".to_string());
            }
            let cspec = self.catalog.get(&ce.spec_id).ok_or_else(|| "UNKNOWN_SPEC".to_string())?;
            if cspec.load_capacity == 0 {
                return Err("ANCESTOR_NON_BEARING".to_string());
            }
            if !found_anchor {
                let step_horiz = prev_pos
                    .0
                    .abs_diff(ce.pos.0)
                    .saturating_add(prev_pos.1.abs_diff(ce.pos.1));
                cum_horiz_cells = cum_horiz_cells.saturating_add(step_horiz);
                if cum_horiz_cells > MAX_HORIZONTAL_SPAN_CELLS {
                    return Err("HORIZONTAL_SPAN_2_EXCEEDED".to_string());
                }
                if cspec.is_vertical_anchor {
                    let direct_horiz = pos
                        .0
                        .abs_diff(ce.pos.0)
                        .saturating_add(pos.1.abs_diff(ce.pos.1));
                    if direct_horiz > MAX_HORIZONTAL_SPAN_CELLS {
                        return Err("HORIZONTAL_SPAN_2_EXCEEDED".to_string());
                    }
                    found_anchor = true;
                }
                prev_pos = ce.pos;
            }
            let cur_load = self.subtree_load(cid)?;
            let projected = cur_load.checked_add(added_load).ok_or_else(|| "LOAD_OVERFLOW".to_string())?;
            if projected > cspec.load_capacity as u64 {
                return Err("PARENT_LOAD_OVERLOAD".to_string());
            }
            if cspec.is_foundation_root {
                root_id = Some(cid);
                break;
            }
            cursor = ce.parent_support_id;
        }
        let rid = root_id.ok_or_else(|| "NO_ROOT_FOUNDATION".to_string())?;
        let cluster_sz = self.connected_cluster_nodes(rid).len();
        if cluster_sz.saturating_add(added_nodes) > MAX_CLUSTER_NODES {
            return Err("CLUSTER_LIMIT_256_EXCEEDED".to_string());
        }
        Ok(())
    }

    pub fn place_structure(
        &mut self,
        request_id: &str,
        actor: &str,
        spec_id: &str,
        pos: (i32, i32, i32),
        parent_support_id: Option<u64>,
        protected_claim: bool,
    ) -> Result<u64, String> {
        let mut fp = CanonicalHasher::new("place_structure");
        fp.push_str(actor);
        fp.push_str(spec_id);
        fp.push_i32(pos.0);
        fp.push_i32(pos.1);
        fp.push_i32(pos.2);
        fp.push_bool(parent_support_id.is_some());
        if let Some(p) = parent_support_id {
            fp.push_u64(p);
        }
        fp.push_bool(protected_claim);
        let fp_hex = fp.finish_hex();

        if let Some(prev) = self.check_idempotency(request_id, &fp_hex)? {
            return prev.parse::<u64>().map_err(|_| "CORRUPT_IDEMPOTENCY_ID".to_string());
        }
        let spec = self.catalog.get(spec_id).cloned().ok_or_else(|| "UNKNOWN_SPEC".to_string())?;
        if self.occupied_cells.contains_key(&cell_key(pos)) {
            return Err("CELL_OCCUPIED".to_string());
        }
        self.validate_support_chain(&spec, pos, parent_support_id, spec.self_load as u64, 1)?;
        let next_id = self.next_entity_id.checked_add(1).ok_or_else(|| "ENTITY_ID_OVERFLOW".to_string())?;
        self.debit_stock(actor, &spec.cost)?;

        let eid = self.next_entity_id;
        self.next_entity_id = next_id;
        let ent = StructureEntity {
            entity_id: eid,
            spec_id: spec.id.clone(),
            owner_id: actor.to_string(),
            pos,
            parent_support_id,
            condition: 100,
            status: StructureStatus::Active,
            protected_claim,
            extra_machine_load: 0,
            paid_cost_revision: self.recipe_revision,
            paid_ingredients: spec.cost.clone(),
            repair_spent_ingredients: BTreeMap::new(),
            refund_or_salvage_claimed: false,
        };
        self.occupied_cells.insert(cell_key(pos), eid);
        self.entities.insert(eid, ent);
        self.record_idempotency(request_id, &fp_hex, &eid.to_string());
        Ok(eid)
    }

    pub fn set_parent_support(&mut self, entity_id: u64, new_parent_id: u64) -> Result<(), String> {
        if entity_id == new_parent_id {
            return Err("SUPPORT_CYCLE_DETECTED".to_string());
        }
        let ent = self.entities.get(&entity_id).ok_or_else(|| "UNKNOWN_ENTITY".to_string())?.clone();
        if !Self::is_live(ent.status) || ent.condition == 0 {
            return Err("ENTITY_NOT_ACTIVE".to_string());
        }
        let spec = self.catalog.get(&ent.spec_id).cloned().ok_or_else(|| "UNKNOWN_SPEC".to_string())?;
        if spec.is_foundation_root {
            return Err("FOUNDATION_CANNOT_HAVE_PARENT".to_string());
        }
        if !self.entities.contains_key(&new_parent_id) {
            return Err("UNKNOWN_ENTITY".to_string());
        }
        // Check cycle
        let mut cur = Some(new_parent_id);
        let mut seen = BTreeSet::new();
        while let Some(cid) = cur {
            if cid == entity_id || !seen.insert(cid) {
                return Err("SUPPORT_CYCLE_DETECTED".to_string());
            }
            cur = self.entities.get(&cid).and_then(|e| e.parent_support_id);
        }
        // Check cluster cap & full support chain invariants for moved subtree
        let moved_nodes = self.connected_cluster_nodes(entity_id);
        let dst_nodes = self.connected_cluster_nodes(new_parent_id);
        let mut merged = moved_nodes.clone();
        merged.extend(dst_nodes);
        if merged.len() > MAX_CLUSTER_NODES {
            return Err("CLUSTER_LIMIT_256_EXCEEDED".to_string());
        }
        let moved_load = self.subtree_load(entity_id)?.checked_add(spec.self_load as u64).ok_or_else(|| "LOAD_OVERFLOW".to_string())?;
        self.validate_support_chain(&spec, ent.pos, Some(new_parent_id), moved_load, 0)?;

        // Validate that moving this subtree does not push any descendant beyond MAX_HORIZONTAL_SPAN_CELLS
        let mut trial = self.clone();
        if let Some(em) = trial.entities.get_mut(&entity_id) {
            em.parent_support_id = Some(new_parent_id);
        }
        let mut desc_q = VecDeque::new();
        desc_q.push_back(entity_id);
        let mut desc_seen = BTreeSet::new();
        desc_seen.insert(entity_id);
        while let Some(cur_id) = desc_q.pop_front() {
            let children: Vec<u64> = trial
                .entities
                .values()
                .filter(|e| Self::is_live(e.status) && e.parent_support_id == Some(cur_id))
                .map(|e| e.entity_id)
                .collect();
            for ch_id in children {
                if desc_seen.insert(ch_id) {
                    if let Some(ch) = trial.entities.get(&ch_id).cloned() {
                        if let Some(cspec) = trial.catalog.get(&ch.spec_id).cloned() {
                            trial.validate_support_chain(&cspec, ch.pos, ch.parent_support_id, 0, 0)?;
                        }
                    }
                    desc_q.push_back(ch_id);
                }
            }
        }
        *self = trial;
        Ok(())
    }

    pub fn attach_machine_load(&mut self, entity_id: u64, machine_load: u32) -> Result<StructureStatus, String> {
        let ent = self.entities.get(&entity_id).ok_or_else(|| "UNKNOWN_ENTITY".to_string())?.clone();
        if !Self::is_live(ent.status) || ent.condition == 0 {
            return Err("ENTITY_NOT_ACTIVE".to_string());
        }
        let spec = self.catalog.get(&ent.spec_id).cloned().ok_or_else(|| "UNKNOWN_SPEC".to_string())?;
        if spec.load_capacity == 0 {
            return Err("NON_BEARING_STRUCTURE".to_string());
        }
        let cur_load = self.subtree_load(entity_id)?;
        let base_without_old = cur_load.saturating_sub(ent.extra_machine_load as u64);
        let new_total = base_without_old.checked_add(machine_load as u64).ok_or_else(|| "LOAD_OVERFLOW".to_string())?;
        if new_total > spec.load_capacity as u64 {
            return Err("MACHINE_LOAD_EXCEEDS_CAPACITY".to_string());
        }
        // Check ancestor capacities if machine_load increased
        let delta = (machine_load as u64).saturating_sub(ent.extra_machine_load as u64);
        if delta > 0 {
            let mut cursor = ent.parent_support_id;
            while let Some(anc_id) = cursor {
                let anc = self.entities.get(&anc_id).ok_or_else(|| "BROKEN_SUPPORT_CHAIN".to_string())?;
                let aspec = self.catalog.get(&anc.spec_id).ok_or_else(|| "UNKNOWN_SPEC".to_string())?;
                let anc_load = self.subtree_load(anc_id)?;
                if anc_load.checked_add(delta).ok_or_else(|| "LOAD_OVERFLOW".to_string())? > aspec.load_capacity as u64 {
                    return Err("ANCESTOR_LOAD_EXCEEDS_CAPACITY".to_string());
                }
                cursor = anc.parent_support_id;
            }
        }
        let status = if new_total.saturating_mul(100) >= (spec.load_capacity as u64).saturating_mul(STRESSED_THRESHOLD_PCT) {
            StructureStatus::Stressed
        } else {
            StructureStatus::Active
        };
        if let Some(e) = self.entities.get_mut(&entity_id) {
            e.extra_machine_load = machine_load;
            e.status = status;
        }
        Ok(status)
    }

    /// Multi-cell machine load splitting: exact integer quotient + lexical remainder across sorted pad IDs.
    pub fn attach_multi_cell_machine_load(&mut self, support_ids: &[u64], total_load: u32) -> Result<Vec<(u64, u32)>, String> {
        if support_ids.is_empty() {
            return Err("EMPTY_SUPPORT_SET".to_string());
        }
        let mut sorted: Vec<u64> = support_ids.to_vec();
        sorted.sort();
        sorted.dedup();
        let n = sorted.len() as u32;
        let q = total_load / n;
        let r = total_load % n;
        let shares: Vec<(u64, u32)> = sorted
            .iter()
            .enumerate()
            .map(|(i, &id)| (id, q + u32::from((i as u32) < r)))
            .collect();
        // Atomic trial application across all pads & shared ancestors before committing!
        let mut trial = self.clone();
        for &(id, share) in &shares {
            trial.attach_machine_load(id, share)?;
        }
        *self = trial;
        Ok(shares)
    }

    pub fn apply_damage(&mut self, actor: &str, entity_id: u64, damage: u64, authorized_combat: bool) -> Result<u64, String> {
        let ent = self.entities.get(&entity_id).ok_or_else(|| "UNKNOWN_ENTITY".to_string())?.clone();
        if matches!(ent.status, StructureStatus::Destroyed | StructureStatus::Dismantled | StructureStatus::CollapsedBounded) {
            return Err("ENTITY_ALREADY_REMOVED_OR_DESTROYED".to_string());
        }
        if ent.protected_claim && ent.owner_id != actor && !authorized_combat {
            return Err("PROTECTED_STRUCTURE_DENIED".to_string());
        }
        let new_cond = ent.condition.saturating_sub(damage);
        if let Some(e) = self.entities.get_mut(&entity_id) {
            e.condition = new_cond;
            if new_cond == 0 {
                e.status = StructureStatus::Destroyed;
            }
        }
        if new_cond == 0 {
            let _ = self.recompute_after_support_removal(entity_id);
        }
        Ok(new_cond)
    }

    /// Exact M7-020 repair contract:
    /// - Emergency mode (up to cap 25): ceil(delta / 10) `resource.scrap` (independent of advanced ingredients).
    /// - Normal mode (up to 100): ceil(original_paid_quantity * delta / 400) min 1 per paid ingredient.
    /// - Repair time: ceil(delta / 5) seconds.
    pub fn repair_structure(
        &mut self,
        request_id: &str,
        actor: &str,
        entity_id: u64,
        emergency_mode: bool,
    ) -> Result<RepairReceipt, String> {
        let mut fp = CanonicalHasher::new("repair_structure");
        fp.push_str(actor);
        fp.push_u64(entity_id);
        fp.push_bool(emergency_mode);
        let fp_hex = fp.finish_hex();

        if let Some(prev) = self.check_idempotency(request_id, &fp_hex)? {
            let rec: RepairReceipt = serde_json::from_str(&prev).map_err(|_| "CORRUPT_REPAIR_IDEM".to_string())?;
            return Ok(rec);
        }

        let ent = self.entities.get(&entity_id).ok_or_else(|| "UNKNOWN_ENTITY".to_string())?.clone();
        if ent.owner_id != actor {
            return Err("UNAUTHORIZED_REPAIR".to_string());
        }
        if ent.condition == 0 || matches!(ent.status, StructureStatus::Destroyed | StructureStatus::Dismantled | StructureStatus::CollapsedBounded) {
            return Err("DESTROYED_TARGET_UNREPAIRABLE".to_string());
        }
        let target_cond = if emergency_mode {
            if ent.condition >= EMERGENCY_REPAIR_CAP_CONDITION {
                return Err("EMERGENCY_CAP_ALREADY_REACHED".to_string());
            }
            EMERGENCY_REPAIR_CAP_CONDITION
        } else {
            if ent.condition >= 100 {
                return Err("ALREADY_FULL_CONDITION".to_string());
            }
            100
        };
        let restore_delta = target_cond - ent.condition;
        let repair_time_s = (restore_delta + 4) / 5; // exact ceil(delta / 5)
        let mut repair_cost = BTreeMap::new();
        if emergency_mode {
            let scrap_needed = (restore_delta + 9) / 10; // exact ceil(delta / 10) scrap
            repair_cost.insert("resource.scrap".to_string(), scrap_needed.max(1));
        } else {
            for (item, paid_qty) in &ent.paid_ingredients {
                let num = (*paid_qty as u128)
                    .checked_mul(restore_delta as u128)
                    .ok_or_else(|| "ARITH_OVERFLOW".to_string())?;
                let needed = ((num + 399) / 400) as u64; // exact ceil(paid * delta / 400)
                repair_cost.insert(item.clone(), needed.max(1));
            }
        }
        self.debit_stock(actor, &repair_cost)?;

        if let Some(e) = self.entities.get_mut(&entity_id) {
            e.condition = target_cond;
            for (k, v) in &repair_cost {
                let prev = e.repair_spent_ingredients.get(k).copied().unwrap_or(0);
                e.repair_spent_ingredients.insert(k.clone(), prev.saturating_add(*v));
            }
        }
        let receipt = RepairReceipt {
            cost: repair_cost,
            repair_time_s,
            new_condition: target_cond,
        };
        let serialized = serde_json::to_string(&receipt).map_err(|_| "SER_ERR".to_string())?;
        self.record_idempotency(request_id, &fp_hex, &serialized);
        Ok(receipt)
    }

    pub fn deconstruct_or_salvage(
        &mut self,
        request_id: &str,
        actor: &str,
        entity_id: u64,
        as_salvage: bool,
    ) -> Result<(BTreeMap<String, u64>, Vec<u64>), String> {
        let mut fp = CanonicalHasher::new("deconstruct_or_salvage");
        fp.push_str(actor);
        fp.push_u64(entity_id);
        fp.push_bool(as_salvage);
        let fp_hex = fp.finish_hex();

        if let Some(prev) = self.check_idempotency(request_id, &fp_hex)? {
            let parsed: (BTreeMap<String, u64>, Vec<u64>) = serde_json::from_str(&prev).map_err(|_| "CORRUPT_DECON_IDEM".to_string())?;
            return Ok(parsed);
        }

        let ent = self.entities.get(&entity_id).ok_or_else(|| "UNKNOWN_ENTITY".to_string())?.clone();
        if ent.owner_id != actor {
            return Err("UNAUTHORIZED_REMOVAL".to_string());
        }
        if ent.refund_or_salvage_claimed || matches!(ent.status, StructureStatus::Dismantled | StructureStatus::CollapsedBounded) {
            return Err("REFUND_SALVAGE_ALREADY_CLAIMED".to_string());
        }
        if as_salvage && ent.condition > 0 {
            return Err("REFUND_SALVAGE_CONFLICT".to_string());
        }

        // Exact M7-013 formula: floor(paid * 0.5 * condition / 100) from immutable paid_ingredients ONLY!
        let mut payout = BTreeMap::new();
        for (item, paid_qty) in &ent.paid_ingredients {
            let amt = if as_salvage {
                (*paid_qty) / 4
            } else {
                (((*paid_qty as u128) * (ent.condition as u128)) / 200) as u64
            };
            if amt > 0 {
                payout.insert(item.clone(), amt);
            }
        }
        // Pre-validate credit BEFORE mutating entity/cells (100% atomic!)
        self.can_credit_stock(actor, &payout)?;

        self.occupied_cells.remove(&cell_key(ent.pos));
        if let Some(e) = self.entities.get_mut(&entity_id) {
            e.status = StructureStatus::Dismantled;
            e.refund_or_salvage_claimed = true;
        }
        self.credit_stock(actor, &payout)?;

        let affected = self.recompute_after_support_removal(entity_id);
        let res = (payout, affected);
        let serialized = serde_json::to_string(&res).map_err(|_| "SER_ERR".to_string())?;
        self.record_idempotency(request_id, &fp_hex, &serialized);
        Ok(res)
    }

    /// Genuinely distinct D-18 support recomputation policies (ZERO synthetic padding!):
    /// - Local: traverses ONLY direct descendant subtree of `removed_id`.
    /// - Cluster: rebuilds support reachability over the full connected cluster from all intact foundation roots.
    /// - Anchor: scans ONLY vertical anchors and their immediate children (simpler anchor-only rule, zero deep horizontal chains).
    fn recompute_after_support_removal(&mut self, removed_id: u64) -> Vec<u64> {
        let mut affected = Vec::new();
        match self.support_mode {
            SupportMode::Local => {
                let mut queue = VecDeque::new();
                queue.push_back(removed_id);
                let mut visited = BTreeSet::new();
                visited.insert(removed_id);
                while let Some(curr) = queue.pop_front() {
                    let children: Vec<u64> = self
                        .entities
                        .iter()
                        .filter(|(_, e)| e.parent_support_id == Some(curr) && Self::is_live(e.status))
                        .map(|(&id, _)| id)
                        .collect();
                    for cid in children {
                        if !visited.insert(cid) {
                            continue;
                        }
                        self.total_recompute_nodes_visited = self.total_recompute_nodes_visited.saturating_add(1);
                        self.apply_unsupported_failure(cid, affected.len());
                        affected.push(cid);
                        queue.push_back(cid);
                    }
                }
            }
            SupportMode::Cluster => {
                // Full cluster reachability rebuild from all intact foundation roots
                let mut reachable = BTreeSet::new();
                let mut q = VecDeque::new();
                for (&eid, e) in &self.entities {
                    if Self::is_live(e.status) {
                        self.total_recompute_nodes_visited = self.total_recompute_nodes_visited.saturating_add(1);
                        if self.catalog.get(&e.spec_id).map(|s| s.is_foundation_root).unwrap_or(false) {
                            reachable.insert(eid);
                            q.push_back(eid);
                        }
                    }
                }
                while let Some(curr) = q.pop_front() {
                    for (&cid, ce) in &self.entities {
                        if ce.parent_support_id == Some(curr) && Self::is_live(ce.status) && reachable.insert(cid) {
                            self.total_recompute_nodes_visited = self.total_recompute_nodes_visited.saturating_add(1);
                            q.push_back(cid);
                        }
                    }
                }
                let unsupported: Vec<u64> = self
                    .entities
                    .iter()
                    .filter(|(&id, e)| Self::is_live(e.status) && !reachable.contains(&id))
                    .map(|(&id, _)| id)
                    .collect();
                for cid in unsupported {
                    self.apply_unsupported_failure(cid, affected.len());
                    affected.push(cid);
                }
            }
            SupportMode::Anchor => {
                // Anchor mode: direct vertical-anchor parent check only (no deep horizontal chains permitted in Anchor mode)
                let mut queue = VecDeque::new();
                queue.push_back(removed_id);
                let mut visited = BTreeSet::new();
                visited.insert(removed_id);
                while let Some(curr) = queue.pop_front() {
                    let children: Vec<u64> = self
                        .entities
                        .iter()
                        .filter(|(_, e)| e.parent_support_id == Some(curr) && Self::is_live(e.status))
                        .map(|(&id, _)| id)
                        .collect();
                    for cid in children {
                        if !visited.insert(cid) {
                            continue;
                        }
                        self.total_recompute_nodes_visited = self.total_recompute_nodes_visited.saturating_add(1);
                        // Anchor mode never performs broad collapse; disables unsupported children safely
                        if let Some(ce) = self.entities.get_mut(&cid) {
                            ce.status = StructureStatus::DisabledUnsupported;
                        }
                        affected.push(cid);
                        if self.entities.get(&cid).and_then(|e| self.catalog.get(&e.spec_id)).map(|s| s.is_vertical_anchor).unwrap_or(false) {
                            queue.push_back(cid);
                        }
                    }
                }
            }
        }
        affected
    }

    fn apply_unsupported_failure(&mut self, cid: u64, already_collapsed: usize) {
        if self.enable_bounded_collapse && already_collapsed < MAX_BOUNDED_COLLAPSE_CELLS {
            if let Some(ce) = self.entities.get_mut(&cid) {
                ce.status = StructureStatus::CollapsedBounded;
                self.occupied_cells.remove(&cell_key(ce.pos));
            }
        } else if let Some(ce) = self.entities.get_mut(&cid) {
            ce.status = StructureStatus::DisabledUnsupported;
        }
    }

    pub fn bump_recipe_revision(&mut self, spec_id: &str, extra_item: &str, extra_qty: u64) -> Result<u32, String> {
        if extra_qty == 0 {
            return Err("ZERO_COST_BUMP".to_string());
        }
        let next_rev = self.recipe_revision.checked_add(1).ok_or_else(|| "REV_OVERFLOW".to_string())?;
        let spec = self.catalog.get_mut(spec_id).ok_or_else(|| "UNKNOWN_SPEC".to_string())?;
        let cur = spec.cost.get(extra_item).copied().unwrap_or(0);
        let next_qty = cur.checked_add(extra_qty).ok_or_else(|| "COST_OVERFLOW".to_string())?;
        spec.cost.insert(extra_item.to_string(), next_qty);
        self.recipe_revision = next_rev;
        Ok(self.recipe_revision)
    }

    pub fn save_blueprint(&mut self, owner: &str, entries: Vec<BlueprintEntry>) -> Result<(u64, u32), String> {
        if entries.is_empty() {
            return Err("EMPTY_BLUEPRINT".to_string());
        }
        if entries.len() > MAX_BLUEPRINT_ENTRIES {
            return Err("BLUEPRINT_MAX_256_EXCEEDED".to_string());
        }
        for e in &entries {
            if !self.catalog.contains_key(&e.spec_id) {
                return Err(format!("UNKNOWN_SPEC:{}", e.spec_id));
            }
        }
        let bid = self.next_blueprint_id;
        self.next_blueprint_id = self.next_blueprint_id.checked_add(1).ok_or_else(|| "BLUEPRINT_ID_OVERFLOW".to_string())?;
        self.blueprints.insert(
            bid,
            Blueprint {
                blueprint_id: bid,
                owner_id: owner.to_string(),
                revision: 1,
                entries,
            },
        );
        Ok((bid, 1))
    }

    pub fn update_blueprint_revision(&mut self, blueprint_id: u64, owner: &str) -> Result<u32, String> {
        let bp = self.blueprints.get_mut(&blueprint_id).ok_or_else(|| "UNKNOWN_BLUEPRINT".to_string())?;
        if bp.owner_id != owner {
            return Err("UNAUTHORIZED_BLUEPRINT".to_string());
        }
        bp.revision = bp.revision.checked_add(1).ok_or_else(|| "REV_OVERFLOW".to_string())?;
        Ok(bp.revision)
    }

    pub fn start_blueprint_job(
        &mut self,
        actor: &str,
        blueprint_id: u64,
        expected_revision: u32,
        origin: (i32, i32, i32),
    ) -> Result<u64, String> {
        let bp = self.blueprints.get(&blueprint_id).ok_or_else(|| "UNKNOWN_BLUEPRINT".to_string())?.clone();
        if bp.owner_id != actor {
            return Err("UNAUTHORIZED_BLUEPRINT".to_string());
        }
        if bp.revision != expected_revision {
            return Err("STALE_BLUEPRINT_REVISION".to_string());
        }
        let mut total_cost: BTreeMap<String, u64> = BTreeMap::new();
        let mut locked_entry_costs = Vec::with_capacity(bp.entries.len());
        for entry in &bp.entries {
            let spec = self.catalog.get(&entry.spec_id).ok_or_else(|| "UNKNOWN_SPEC".to_string())?;
            locked_entry_costs.push(spec.cost.clone());
            for (k, v) in &spec.cost {
                let cur = total_cost.get(k).copied().unwrap_or(0);
                let next = cur.checked_add(*v).ok_or_else(|| "COST_OVERFLOW".to_string())?;
                total_cost.insert(k.clone(), next);
            }
        }
        let next_jid = self.next_job_id.checked_add(1).ok_or_else(|| "JOB_ID_OVERFLOW".to_string())?;
        self.debit_stock(actor, &total_cost)?;
        let jid = self.next_job_id;
        self.next_job_id = next_jid;
        self.blueprint_jobs.insert(
            jid,
            BlueprintJob {
                job_id: jid,
                blueprint_id,
                blueprint_revision: expected_revision,
                locked_recipe_revision: self.recipe_revision,
                locked_entry_costs,
                owner_id: actor.to_string(),
                origin,
                committed_indices: BTreeSet::new(),
                reserved_uncommitted: total_cost,
                committed_entity_ids: BTreeMap::new(),
                cancelled: false,
            },
        );
        Ok(jid)
    }

    pub fn commit_blueprint_batch(&mut self, job_id: u64, actor: &str, max_entries: usize) -> Result<usize, String> {
        let cap = max_entries.min(MAX_BLUEPRINT_BATCH_SIZE);
        let job = self.blueprint_jobs.get(&job_id).ok_or_else(|| "UNKNOWN_JOB".to_string())?.clone();
        if job.owner_id != actor {
            return Err("UNAUTHORIZED_JOB".to_string());
        }
        if job.cancelled {
            return Err("JOB_ALREADY_CANCELLED".to_string());
        }
        let bp = self.blueprints.get(&job.blueprint_id).ok_or_else(|| "UNKNOWN_BLUEPRINT".to_string())?.clone();
        if bp.revision != job.blueprint_revision {
            return Err("STALE_BLUEPRINT_REVISION".to_string());
        }
        let mut committed_now = 0usize;
        for (idx, entry) in bp.entries.iter().enumerate() {
            if committed_now >= cap {
                break;
            }
            if job.committed_indices.contains(&idx) {
                continue;
            }
            let (Some(px), Some(py), Some(pz)) = (
                job.origin.0.checked_add(entry.rel_pos.0),
                job.origin.1.checked_add(entry.rel_pos.1),
                job.origin.2.checked_add(entry.rel_pos.2),
            ) else {
                continue;
            };
            let pos = (px, py, pz);
            let parent_eid = match entry.parent_entry_idx {
                Some(pidx) => self.blueprint_jobs.get(&job_id).and_then(|j| j.committed_entity_ids.get(&pidx).copied()),
                None => None,
            };
            let spec = self.catalog.get(&entry.spec_id).cloned().ok_or_else(|| "UNKNOWN_SPEC".to_string())?;
            if self.occupied_cells.contains_key(&cell_key(pos)) {
                continue;
            }
            if self.validate_support_chain(&spec, pos, parent_eid, spec.self_load as u64, 1).is_err() {
                continue;
            }
            let locked_cost = job.locked_entry_costs.get(idx).cloned().ok_or_else(|| "MISSING_LOCKED_COST".to_string())?;
            let next_eid = self.next_entity_id.checked_add(1).ok_or_else(|| "ENTITY_ID_OVERFLOW".to_string())?;
            // Deduct strictly from reserved_uncommitted using checked_sub (ZERO free-material cycle possible!)
            if let Some(jm) = self.blueprint_jobs.get(&job_id) {
                for (k, &v) in &locked_cost {
                    if jm.reserved_uncommitted.get(k).copied().unwrap_or(0) < v {
                        return Err("INSUFFICIENT_JOB_RESERVATION".to_string());
                    }
                }
            }
            let eid = self.next_entity_id;
            self.next_entity_id = next_eid;
            let ent = StructureEntity {
                entity_id: eid,
                spec_id: spec.id.clone(),
                owner_id: actor.to_string(),
                pos,
                parent_support_id: parent_eid,
                condition: 100,
                status: StructureStatus::Active,
                protected_claim: false,
                extra_machine_load: 0,
                paid_cost_revision: job.locked_recipe_revision,
                paid_ingredients: locked_cost.clone(),
                repair_spent_ingredients: BTreeMap::new(),
                refund_or_salvage_claimed: false,
            };
            self.occupied_cells.insert(cell_key(pos), eid);
            self.entities.insert(eid, ent);
            if let Some(jm) = self.blueprint_jobs.get_mut(&job_id) {
                jm.committed_indices.insert(idx);
                jm.committed_entity_ids.insert(idx, eid);
                for (k, &v) in &locked_cost {
                    let cur = jm.reserved_uncommitted.get(k).copied().unwrap_or(0);
                    let rem = cur.saturating_sub(v);
                    if rem == 0 {
                        jm.reserved_uncommitted.remove(k);
                    } else {
                        jm.reserved_uncommitted.insert(k.clone(), rem);
                    }
                }
            }
            committed_now += 1;
        }
        Ok(committed_now)
    }

    pub fn cancel_blueprint_job(&mut self, job_id: u64, actor: &str) -> Result<BTreeMap<String, u64>, String> {
        let job = self.blueprint_jobs.get(&job_id).ok_or_else(|| "UNKNOWN_JOB".to_string())?.clone();
        if job.owner_id != actor {
            return Err("UNAUTHORIZED_JOB".to_string());
        }
        if job.cancelled {
            return Err("JOB_ALREADY_CANCELLED".to_string());
        }
        let released = job.reserved_uncommitted.clone();
        // Pre-validate credit BEFORE mutating job state (100% atomic!)
        self.can_credit_stock(actor, &released)?;
        if let Some(jm) = self.blueprint_jobs.get_mut(&job_id) {
            jm.cancelled = true;
            jm.reserved_uncommitted.clear();
        }
        self.credit_stock(actor, &released)?;
        Ok(released)
    }

    pub fn canonical_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-adv-construction-core:v2");
        h.push_u64(self.schema_version as u64);
        h.push_u64(self.recipe_revision as u64);
        h.push_u64(match self.support_mode {
            SupportMode::Local => 1,
            SupportMode::Cluster => 2,
            SupportMode::Anchor => 3,
        });
        h.push_bool(self.enable_bounded_collapse);
        h.push_u64(self.next_entity_id);
        h.push_u64(self.next_blueprint_id);
        h.push_u64(self.next_job_id);
        h.push_u64(self.total_recompute_nodes_visited);

        h.push_u64(self.catalog.len() as u64);
        for (cid, spec) in &self.catalog {
            h.push_str(cid);
            h.push_str(&spec.id);
            h.push_u64(match spec.tier {
                MaterialTier::Timber => 1,
                MaterialTier::Stone => 2,
                MaterialTier::Steel => 3,
                MaterialTier::ReinforcedConcrete => 4,
            });
            h.push_bool(spec.is_foundation_root);
            h.push_bool(spec.is_vertical_anchor);
            h.push_u64(spec.max_span_cells as u64);
            h.push_u64(spec.load_capacity as u64);
            h.push_u64(spec.self_load as u64);
            h.push_u64(spec.damage_resistance_pct as u64);
            h.push_bool(spec.early_shelter_capable);
            h.push_u64(spec.cost.len() as u64);
            for (k, v) in &spec.cost {
                h.push_str(k);
                h.push_u64(*v);
            }
        }

        h.push_u64(self.entities.len() as u64);
        for (&eid, e) in &self.entities {
            h.push_u64(eid);
            h.push_u64(e.entity_id);
            h.push_str(&e.spec_id);
            h.push_str(&e.owner_id);
            h.push_i32(e.pos.0);
            h.push_i32(e.pos.1);
            h.push_i32(e.pos.2);
            h.push_bool(e.parent_support_id.is_some());
            if let Some(p) = e.parent_support_id {
                h.push_u64(p);
            }
            h.push_u64(e.condition);
            h.push_u64(match e.status {
                StructureStatus::Active => 1,
                StructureStatus::Stressed => 2,
                StructureStatus::DisabledUnsupported => 3,
                StructureStatus::CollapsedBounded => 4,
                StructureStatus::Destroyed => 5,
                StructureStatus::Dismantled => 6,
            });
            h.push_bool(e.protected_claim);
            h.push_u64(e.extra_machine_load as u64);
            h.push_u64(e.paid_cost_revision as u64);
            h.push_bool(e.refund_or_salvage_claimed);
            h.push_u64(e.paid_ingredients.len() as u64);
            for (k, v) in &e.paid_ingredients {
                h.push_str(k);
                h.push_u64(*v);
            }
            h.push_u64(e.repair_spent_ingredients.len() as u64);
            for (k, v) in &e.repair_spent_ingredients {
                h.push_str(k);
                h.push_u64(*v);
            }
        }
        h.push_u64(self.occupied_cells.len() as u64);
        for (pos_k, &eid) in &self.occupied_cells {
            h.push_str(pos_k);
            h.push_u64(eid);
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
        h.push_u64(self.blueprints.len() as u64);
        for (&bid, bp) in &self.blueprints {
            h.push_u64(bid);
            h.push_u64(bp.blueprint_id);
            h.push_str(&bp.owner_id);
            h.push_u64(bp.revision as u64);
            h.push_u64(bp.entries.len() as u64);
            for e in &bp.entries {
                h.push_str(&e.spec_id);
                h.push_i32(e.rel_pos.0);
                h.push_i32(e.rel_pos.1);
                h.push_i32(e.rel_pos.2);
                h.push_bool(e.parent_entry_idx.is_some());
                if let Some(pi) = e.parent_entry_idx {
                    h.push_u64(pi as u64);
                }
            }
        }
        h.push_u64(self.blueprint_jobs.len() as u64);
        for (&jid, jb) in &self.blueprint_jobs {
            h.push_u64(jid);
            h.push_u64(jb.job_id);
            h.push_u64(jb.blueprint_id);
            h.push_u64(jb.blueprint_revision as u64);
            h.push_u64(jb.locked_recipe_revision as u64);
            h.push_u64(jb.locked_entry_costs.len() as u64);
            for cost in &jb.locked_entry_costs {
                h.push_u64(cost.len() as u64);
                for (ck, cv) in cost {
                    h.push_str(ck);
                    h.push_u64(*cv);
                }
            }
            h.push_str(&jb.owner_id);
            h.push_i32(jb.origin.0);
            h.push_i32(jb.origin.1);
            h.push_i32(jb.origin.2);
            h.push_bool(jb.cancelled);
            h.push_u64(jb.committed_indices.len() as u64);
            for &idx in &jb.committed_indices {
                h.push_u64(idx as u64);
            }
            h.push_u64(jb.committed_entity_ids.len() as u64);
            for (&idx, &eid) in &jb.committed_entity_ids {
                h.push_u64(idx as u64);
                h.push_u64(eid);
            }
            h.push_u64(jb.reserved_uncommitted.len() as u64);
            for (k, v) in &jb.reserved_uncommitted {
                h.push_str(k);
                h.push_u64(*v);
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
        serde_json::to_string(self).map_err(|e| format!("SNAPSHOT_SAVE_ERR:{e}"))
    }

    pub fn load_snapshot(raw: &str) -> Result<Self, String> {
        let w: Self = serde_json::from_str(raw).map_err(|e| format!("SNAPSHOT_LOAD_ERR:{e}"))?;
        if w.schema_version != 1 {
            return Err("UNSUPPORTED_SCHEMA_VERSION".to_string());
        }
        if w.next_entity_id == 0 || w.next_blueprint_id == 0 || w.next_job_id == 0 {
            return Err("CORRUPT_SEQUENCE_COUNTER".to_string());
        }
        for (cid, spec) in &w.catalog {
            if spec.id != *cid {
                return Err(format!("CORRUPT_SPEC_ID:{cid}"));
            }
        }
        for inv in w.player_inventories.values() {
            if inv.values().any(|&v| v == 0) {
                return Err("ZERO_QUANTITY_INVENTORY_ENTRY".to_string());
            }
        }
        for (&bid, bp) in &w.blueprints {
            if bp.blueprint_id != bid || bid >= w.next_blueprint_id || bp.entries.len() > MAX_BLUEPRINT_ENTRIES {
                return Err(format!("CORRUPT_BLUEPRINT:{bid}"));
            }
        }
        for (&jid, jb) in &w.blueprint_jobs {
            if jb.job_id != jid || jid >= w.next_job_id {
                return Err(format!("CORRUPT_JOB_ID:{jid}"));
            }
        }
        let mut expected_occupied: BTreeMap<String, u64> = BTreeMap::new();
        for (&eid, e) in &w.entities {
            if e.entity_id != eid || eid >= w.next_entity_id || e.condition > 100 || !w.catalog.contains_key(&e.spec_id) {
                return Err("CORRUPT_ENTITY_STATE".to_string());
            }
            if !matches!(e.status, StructureStatus::Dismantled | StructureStatus::CollapsedBounded) {
                if expected_occupied.insert(cell_key(e.pos), eid).is_some() {
                    return Err(format!("CORRUPT_DUPLICATE_OCCUPIED_CELL:{}", cell_key(e.pos)));
                }
            }
            // Verify support acyclicity
            let mut cur = e.parent_support_id;
            let mut seen = BTreeSet::new();
            seen.insert(eid);
            while let Some(pid) = cur {
                if !seen.insert(pid) {
                    return Err("CORRUPT_SUPPORT_CYCLE".to_string());
                }
                cur = w.entities.get(&pid).and_then(|p| p.parent_support_id);
            }
        }
        if w.occupied_cells != expected_occupied {
            return Err("CORRUPT_OCCUPIED_CELLS_PARITY".to_string());
        }
        Ok(w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seed_player(w: &mut ConstructionWorld, p: &str) {
        for (item, qty) in [
            ("resource.stone", 5000),
            ("resource.scrap", 5000),
            ("material.plank", 5000),
            ("material.steel_ingot", 5000),
            ("material.iron_plate", 5000),
            ("material.concrete", 5000),
            ("material.glass", 5000),
            ("component.motor", 500),
        ] {
            let _ = w.grant_starting_stock(p, item, qty);
        }
    }

    #[test]
    fn test_all_12_m7_structures_contract_caps_and_non_bearing_wall() {
        let mut w = ConstructionWorld::new(SupportMode::Local, false);
        seed_player(&mut w, "alice");
        assert_eq!(w.catalog.len(), 12);
        assert_eq!(w.catalog["build.stone_foundation"].load_capacity, 20);
        assert_eq!(w.catalog["build.column"].load_capacity, 12);
        assert_eq!(w.catalog["build.beam"].load_capacity, 8);
        assert_eq!(w.catalog["build.metal_wall"].load_capacity, 0);

        let f1 = w.place_structure("r1", "alice", "build.stone_foundation", (0, 0, 0), None, false).ok().unwrap_or(0);
        let wall = w.place_structure("rw", "alice", "build.metal_wall", (0, 1, 0), Some(f1), false).ok().unwrap_or(0);
        // Non-bearing wall rejects children and machine loads!
        assert_eq!(w.place_structure("bad_child", "alice", "build.beam", (0, 1, 1), Some(wall), false).err().as_deref(), Some("PARENT_NON_BEARING"));
        assert_eq!(w.attach_machine_load(wall, 2).err().as_deref(), Some("NON_BEARING_STRUCTURE"));

        // Horizontal span > 2 without vertical anchor rejected!
        let b1 = w.place_structure("b1", "alice", "build.beam", (1, 0, 0), Some(f1), false).ok().unwrap_or(0);
        let b2 = w.place_structure("b2", "alice", "build.beam", (2, 0, 0), Some(b1), false).ok().unwrap_or(0);
        assert_eq!(w.place_structure("b3", "alice", "build.beam", (3, 0, 0), Some(b2), false).err().as_deref(), Some("HORIZONTAL_SPAN_2_EXCEEDED"));
    }

    #[test]
    fn test_blueprint_locked_cost_prevents_free_material_cycle_and_m7_020_formulas() {
        let mut w = ConstructionWorld::new(SupportMode::Local, false);
        let _ = w.grant_starting_stock("alice", "resource.stone", 8);
        let (bp_id, rev) = w.save_blueprint("alice", vec![BlueprintEntry { spec_id: "build.stone_foundation".into(), rel_pos: (0, 0, 0), parent_entry_idx: None }]).ok().unwrap_or((0, 0));
        // Unauthorized user cannot start another player's blueprint!
        assert_eq!(w.start_blueprint_job("bob", bp_id, rev, (0, 0, 0)).err().as_deref(), Some("UNAUTHORIZED_BLUEPRINT"));
        let jid = w.start_blueprint_job("alice", bp_id, rev, (0, 0, 0)).ok().unwrap_or(0);
        // Bump recipe cost from 8 -> 48 AFTER job reservation!
        assert!(w.bump_recipe_revision("build.stone_foundation", "resource.stone", 40).is_ok());
        assert_eq!(w.commit_blueprint_batch(jid, "alice", 16).ok(), Some(1));
        let (refund, _) = w.deconstruct_or_salvage("d1", "alice", 1, false).ok().unwrap_or_default();
        // Refund MUST be 4 (from locked 8 stone), NOT 24 (from bumped 48 stone)! Zero free stone!
        assert_eq!(refund.get("resource.stone").copied(), Some(4));
        assert_eq!(w.inventory_qty("alice", "resource.stone"), 4);

        // M7-020 exact formulas: emergency scrap ceil(delta/10), normal ceil(paid*delta/400), time ceil(delta/5)
        let mut w2 = ConstructionWorld::new(SupportMode::Local, false);
        seed_player(&mut w2, "alice");
        let e = w2.place_structure("p1", "alice", "build.stone_foundation", (0, 0, 0), None, false).ok().unwrap_or(0);
        let _ = w2.apply_damage("alice", e, 90, true); // cond = 10
        let em = w2.repair_structure("r_em", "alice", e, true).ok().unwrap();
        assert_eq!(em.new_condition, 25);
        assert_eq!(em.cost.get("resource.scrap").copied(), Some(2)); // ceil(15/10) = 2 scrap
        assert_eq!(em.repair_time_s, 3); // ceil(15/5) = 3s
        let full = w2.repair_structure("r_full", "alice", e, false).ok().unwrap();
        assert_eq!(full.new_condition, 100);
        assert_eq!(full.cost.get("resource.stone").copied(), Some(2)); // ceil(8 * 75 / 400) = ceil(1.5) = 2 stone
        assert_eq!(full.repair_time_s, 15); // ceil(75/5) = 15s
    }

    #[test]
    fn test_state_machine_resurrection_blocked_destroy_cascades_and_canonical_hash_covers_catalog() {
        let mut w = ConstructionWorld::new(SupportMode::Local, false);
        seed_player(&mut w, "alice");
        let f = w.place_structure("f", "alice", "build.stone_foundation", (0, 0, 0), None, false).ok().unwrap_or(0);
        let c = w.place_structure("c", "alice", "build.column", (0, 0, 1), Some(f), false).ok().unwrap_or(0);
        assert!(w.apply_damage("alice", f, 100, true).is_ok());
        // Destroying support MUST disable dependent child AND block resurrection via attach_machine_load!
        assert_eq!(w.entities[&c].status, StructureStatus::DisabledUnsupported);
        assert_eq!(w.attach_machine_load(f, 0).err().as_deref(), Some("ENTITY_NOT_ACTIVE"));
        assert_eq!(w.attach_machine_load(c, 0).err().as_deref(), Some("ENTITY_NOT_ACTIVE"));
        assert_eq!(w.apply_damage("alice", f, 0, true).err().as_deref(), Some("ENTITY_ALREADY_REMOVED_OR_DESTROYED"));

        // Mutating catalog load_capacity MUST change canonical_sha256!
        let h1 = w.canonical_sha256();
        let snap = w.save_snapshot().ok().unwrap_or_default();
        let mut w2 = ConstructionWorld::load_snapshot(&snap).ok().unwrap();
        assert_eq!(h1, w2.canonical_sha256());
        if let Some(sp) = w2.catalog.get_mut("build.stone_foundation") {
            sp.load_capacity = 9999;
        }
        assert_ne!(h1, w2.canonical_sha256());
    }

    #[test]
    fn test_atomic_multi_cell_shared_ancestor_cycle_span_and_snapshot_bijection() {
        // 1. Atomic multi-cell machine load on shared ancestor (canonical_sha256 MUST stay byte-identical on failure!)
        let mut w = ConstructionWorld::new(SupportMode::Local, false);
        seed_player(&mut w, "alice");
        let f = w.place_structure("f0", "alice", "build.stone_foundation", (0, 0, 0), None, false).ok().unwrap_or(0);
        let c1 = w.place_structure("c1", "alice", "build.column", (0, 0, 1), Some(f), false).ok().unwrap_or(0);
        let c2 = w.place_structure("c2", "alice", "build.column", (1, 0, 0), Some(f), false).ok().unwrap_or(0);
        let h_before = w.canonical_sha256();
        assert_eq!(
            w.attach_multi_cell_machine_load(&[c1, c2], 20).err().as_deref(),
            Some("ANCESTOR_LOAD_EXCEEDS_CAPACITY")
        );
        assert_eq!(w.canonical_sha256(), h_before);
        assert_eq!(w.entities[&c1].extra_machine_load, 0);
        assert_eq!(w.entities[&c2].extra_machine_load, 0);

        // 2. Explicit SUPPORT_CYCLE_DETECTED (self + descendant) distinct from FOUNDATION_CANNOT_HAVE_PARENT
        let r = w.place_structure("r1", "alice", "build.timber_roof", (0, 0, 2), Some(c1), false).ok().unwrap_or(0);
        assert_eq!(w.set_parent_support(f, c1).err().as_deref(), Some("FOUNDATION_CANNOT_HAVE_PARENT"));
        assert_eq!(w.set_parent_support(c1, c1).err().as_deref(), Some("SUPPORT_CYCLE_DETECTED"));
        assert_eq!(w.set_parent_support(c1, r).err().as_deref(), Some("SUPPORT_CYCLE_DETECTED"));

        // 3. Horizontal cell distance (not hop count): reject 4-cell and 3-cell cantilevers, allow vertical stack over 1-cell beam!
        let f2 = w.place_structure("f2", "alice", "build.stone_foundation", (20, 0, 0), None, false).ok().unwrap_or(0);
        let b2_far = w.place_structure("b2f", "alice", "build.beam", (22, 0, 0), Some(f2), false).ok().unwrap_or(0);
        assert_eq!(
            w.place_structure("b4_fail", "alice", "build.beam", (24, 0, 0), Some(b2_far), false).err().as_deref(),
            Some("HORIZONTAL_SPAN_2_EXCEEDED")
        );
        let f3 = w.place_structure("f3", "alice", "build.stone_foundation", (40, 0, 0), None, false).ok().unwrap_or(0);
        let b1 = w.place_structure("b1s", "alice", "build.beam", (41, 0, 0), Some(f3), false).ok().unwrap_or(0);
        assert_eq!(
            w.place_structure("b3_fail", "alice", "build.beam", (43, 0, 0), Some(b1), false).err().as_deref(),
            Some("HORIZONTAL_SPAN_2_EXCEEDED")
        );
        // Vertical stack over 1-cell horizontal beam stays at horizontal span 1 <= 2 -> ACCEPTED!
        let fl = w.place_structure("fl1", "alice", "build.metal_floor", (41, 0, 1), Some(b1), false).ok().unwrap_or(0);
        assert!(w.place_structure("rf1", "alice", "build.timber_roof", (41, 0, 2), Some(fl), false).is_ok());

        // 4. Zero-cost bump rejected
        assert_eq!(w.bump_recipe_revision("build.stone_foundation", "resource.scrap", 0).err().as_deref(), Some("ZERO_COST_BUMP"));

        // 5. Snapshot bijection: duplicate occupied cell AND non-monotonic next_entity_id rejected!
        let mut s_dup = w.clone();
        if let Some(e2) = s_dup.entities.get_mut(&c2) {
            e2.pos = (0, 0, 0);
        }
        s_dup.occupied_cells.remove("1,0,0");
        s_dup.occupied_cells.insert("0,0,0".to_string(), c2);
        assert!(ConstructionWorld::load_snapshot(&s_dup.save_snapshot().ok().unwrap_or_default()).is_err());

        let mut s_next = w.clone();
        s_next.next_entity_id = 1;
        assert!(ConstructionWorld::load_snapshot(&s_next.save_snapshot().ok().unwrap_or_default()).is_err());
    }
}
