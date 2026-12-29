use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub const RESEARCH_LAB_REQUIRED_KW: u64 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum OwnershipPolicy {
    Personal,
    Group,
    Settlement,
    Server,
    PersonalShared,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum UnlockOwnerScope {
    Personal,
    Group,
    Settlement,
    Server,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TechNode {
    pub id: String,
    pub scope: String,
    pub prerequisites: Vec<String>,
    pub cost: BTreeMap<String, u64>,
    pub requires_survey_data: bool,
    pub lab_duration_ticks: u64,
    pub manual_labor_ticks: u64,
    pub requires_pvp_or_rare_loot: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResearchLab {
    pub lab_id: u64,
    pub owner_id: String,
    pub group_id: Option<String>,
    pub pos: (i32, i32),
    pub shared_facility: bool,
    pub powered_kw: u64,
    pub active_job_tech: Option<String>,
    pub active_job_actor: Option<String>,
    pub active_job_scope: Option<UnlockOwnerScope>,
    pub active_job_remaining_ticks: u64,
    pub reserved_inputs: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupState {
    pub group_id: String,
    pub owner_id: String,
    pub members: BTreeSet<String>,
    pub shared_unlocks: BTreeSet<String>,
    pub settlement_charter_unlocks: BTreeSet<String>,
    pub private_intel_notes: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdempotencyEntry {
    pub payload_fingerprint: String,
    pub result_code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResearchWorld {
    pub schema_version: u32,
    pub policy: OwnershipPolicy,
    pub tick_ms: u64,
    pub next_lab_id: u64,
    pub tech_catalog: BTreeMap<String, TechNode>,
    pub player_inventories: BTreeMap<String, BTreeMap<String, u64>>,
    pub player_survey_records: BTreeMap<String, BTreeSet<String>>,
    pub personal_unlocks: BTreeMap<String, BTreeSet<String>>,
    pub server_unlocks: BTreeSet<String>,
    pub groups: BTreeMap<String, GroupState>,
    pub labs: BTreeMap<u64, ResearchLab>,
    pub applied_requests: BTreeMap<String, IdempotencyEntry>,
    pub total_manual_labor_ticks: u64,
    pub total_elapsed_ticks: u64,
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

pub fn m7_tech_catalog() -> BTreeMap<String, TechNode> {
    // Exact durations matching planning/industrial-catalog.v0.1.json & planning/catalog-assertions.v0.2.json
    let rows: Vec<(&str, &str, Vec<&str>, Vec<(&str, u64)>, bool, u64, u64)> = vec![
        ("technology.starter", "M6", vec![], vec![], false, 0, 0),
        ("technology.fabrication", "M7", vec!["technology.starter"], vec![("component.mechanical_parts", 6), ("component.basic_circuit", 2)], false, 30, 12),
        ("technology.survey", "M7", vec!["technology.starter"], vec![("component.basic_circuit", 2), ("component.wire", 4)], true, 25, 14),
        ("technology.metallurgy", "M7", vec!["technology.fabrication"], vec![("material.iron_plate", 4), ("material.iron_rod", 4)], false, 45, 16),
        ("technology.grid", "M7", vec!["technology.metallurgy"], vec![("material.steel_ingot", 4), ("component.wire", 8)], false, 45, 18),
        ("technology.freight", "M7", vec!["technology.metallurgy", "technology.survey"], vec![("component.motor", 2), ("component.machine_frame", 2)], true, 60, 20),
        ("technology.fluids", "M7", vec!["technology.metallurgy", "technology.grid"], vec![("component.pipe", 4), ("component.motor", 1)], false, 50, 22),
        ("technology.chemistry", "M7", vec!["technology.fluids"], vec![("resource.crude_oil", 4), ("resource.sulfur", 2), ("material.glass", 2)], false, 75, 24),
        ("technology.precision", "M7", vec!["technology.chemistry", "technology.grid"], vec![("component.basic_circuit", 4), ("material.plastic", 4), ("material.glass", 4)], false, 90, 28),
    ];
    let mut map = BTreeMap::new();
    for (id, scope, prereqs, cost_v, survey, dur, labor) in rows {
        let mut cost = BTreeMap::new();
        for (k, v) in cost_v {
            cost.insert(k.to_string(), v);
        }
        map.insert(
            id.to_string(),
            TechNode {
                id: id.to_string(),
                scope: scope.to_string(),
                prerequisites: prereqs.into_iter().map(String::from).collect(),
                cost,
                requires_survey_data: survey,
                lab_duration_ticks: dur,
                manual_labor_ticks: labor,
                requires_pvp_or_rare_loot: false,
            },
        );
    }
    map
}

/// Exact canonical machine.research_lab build cost (planning/industrial-catalog.v0.1.json & catalog-assertions.v0.2.json)
pub fn lab_build_cost() -> BTreeMap<String, u64> {
    let mut m = BTreeMap::new();
    m.insert("material.iron_ingot".to_string(), 8);
    m.insert("component.wire".to_string(), 4);
    m.insert("component.basic_circuit".to_string(), 2);
    m.insert("resource.scrap".to_string(), 4);
    m
}

pub fn validate_tech_dag(catalog: &BTreeMap<String, TechNode>) -> Result<(), String> {
    let mut state: BTreeMap<&str, u8> = BTreeMap::new();
    fn dfs<'a>(
        id: &'a str,
        cat: &'a BTreeMap<String, TechNode>,
        st: &mut BTreeMap<&'a str, u8>,
    ) -> Result<(), String> {
        st.insert(id, 1);
        let node = cat.get(id).ok_or_else(|| format!("UNKNOWN_TECH:{id}"))?;
        if node.id != id {
            return Err(format!("TECH_KEY_ID_MISMATCH:{id}"));
        }
        if node.scope != "M6" && node.scope != "M7" {
            return Err(format!("M9_SCOPE_EXCLUDED:{id}"));
        }
        if node.requires_pvp_or_rare_loot {
            return Err("FORBIDDEN_PVP_OR_RARE_LOOT_GATE".to_string());
        }
        for p in &node.prerequisites {
            match st.get(p.as_str()).copied().unwrap_or(0) {
                1 => return Err(format!("CYCLIC_TECH_DEPENDENCY:{id}->{p}")),
                0 => dfs(p.as_str(), cat, st)?,
                _ => {}
            }
        }
        st.insert(id, 2);
        Ok(())
    }
    for id in catalog.keys() {
        if state.get(id.as_str()).copied().unwrap_or(0) == 0 {
            dfs(id.as_str(), catalog, &mut state)?;
        }
    }
    Ok(())
}

impl ResearchWorld {
    pub fn new(policy: OwnershipPolicy) -> Self {
        Self {
            schema_version: 1,
            policy,
            tick_ms: 0,
            next_lab_id: 1,
            tech_catalog: m7_tech_catalog(),
            player_inventories: BTreeMap::new(),
            player_survey_records: BTreeMap::new(),
            personal_unlocks: BTreeMap::new(),
            server_unlocks: BTreeSet::new(),
            groups: BTreeMap::new(),
            labs: BTreeMap::new(),
            applied_requests: BTreeMap::new(),
            total_manual_labor_ticks: 0,
            total_elapsed_ticks: 0,
        }
    }

    pub fn register_player(&mut self, player: &str) {
        self.personal_unlocks
            .entry(player.to_string())
            .or_default()
            .insert("technology.starter".to_string());
        self.server_unlocks.insert("technology.starter".to_string());
    }

    pub fn grant_stock(&mut self, player: &str, item: &str, qty: u64) -> Result<(), String> {
        if qty == 0 {
            return Ok(());
        }
        let inv = self.player_inventories.entry(player.to_string()).or_default();
        let next = inv.get(item).copied().unwrap_or(0).checked_add(qty).ok_or_else(|| "OVERFLOW".to_string())?;
        inv.insert(item.to_string(), next);
        Ok(())
    }

    fn can_credit_map(&self, player: &str, items: &BTreeMap<String, u64>) -> Result<(), String> {
        let inv = self.player_inventories.get(player);
        for (k, &v) in items {
            if v == 0 {
                continue;
            }
            let cur = inv.and_then(|m| m.get(k)).copied().unwrap_or(0);
            cur.checked_add(v).ok_or_else(|| "OVERFLOW".to_string())?;
        }
        Ok(())
    }

    fn credit_map(&mut self, player: &str, items: &BTreeMap<String, u64>) -> Result<(), String> {
        self.can_credit_map(player, items)?;
        for (k, &v) in items {
            if v == 0 {
                continue;
            }
            let inv = self.player_inventories.entry(player.to_string()).or_default();
            let next = inv.get(k).copied().unwrap_or(0).saturating_add(v);
            inv.insert(k.clone(), next);
        }
        Ok(())
    }

    pub fn record_survey_data(&mut self, player: &str, site_id: &str) {
        self.player_survey_records
            .entry(player.to_string())
            .or_default()
            .insert(site_id.to_string());
    }

    pub fn create_group(&mut self, group_id: &str, owner: &str) -> Result<(), String> {
        if self.groups.contains_key(group_id) {
            return Err("GROUP_EXISTS".to_string());
        }
        let mut members = BTreeSet::new();
        members.insert(owner.to_string());
        let mut shared_unlocks = BTreeSet::new();
        shared_unlocks.insert("technology.starter".to_string());
        let mut settlement_charter_unlocks = BTreeSet::new();
        settlement_charter_unlocks.insert("technology.starter".to_string());
        self.groups.insert(
            group_id.to_string(),
            GroupState {
                group_id: group_id.to_string(),
                owner_id: owner.to_string(),
                members,
                shared_unlocks,
                settlement_charter_unlocks,
                private_intel_notes: BTreeMap::new(),
            },
        );
        Ok(())
    }

    pub fn join_group(&mut self, group_id: &str, player: &str) -> Result<(), String> {
        let g = self.groups.get_mut(group_id).ok_or_else(|| "UNKNOWN_GROUP".to_string())?;
        g.members.insert(player.to_string());
        Ok(())
    }

    /// Pre-validates that refunding all revoked jobs for `group_id` will not overflow any payer inventory.
    fn collect_revoked_jobs(&self, group_id: &str, only_actor: Option<&str>) -> Result<Vec<(u64, String, BTreeMap<String, u64>)>, String> {
        let mut jobs = Vec::new();
        let mut agg: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
        for (&lid, l) in &self.labs {
            let in_group = l.group_id.as_deref() == Some(group_id);
            let scoped_to_group = matches!(l.active_job_scope, Some(UnlockOwnerScope::Group | UnlockOwnerScope::Settlement));
            let actor_match = match only_actor {
                Some(a) => l.active_job_actor.as_deref() == Some(a),
                None => true,
            };
            if in_group && scoped_to_group && actor_match && l.active_job_tech.is_some() {
                let payer = l.active_job_actor.clone().unwrap_or_else(|| l.owner_id.clone());
                let entry = agg.entry(payer.clone()).or_default();
                for (k, &v) in &l.reserved_inputs {
                    let cur = entry.get(k).copied().unwrap_or(0);
                    let sum = cur.checked_add(v).ok_or_else(|| "OVERFLOW".to_string())?;
                    entry.insert(k.clone(), sum);
                }
                jobs.push((lid, payer, l.reserved_inputs.clone()));
            }
        }
        for (payer, totals) in &agg {
            self.can_credit_map(payer, totals)?;
        }
        Ok(jobs)
    }

    /// Cancels active group/settlement-scoped jobs belonging to a revoked actor or deleted group and returns unconsumed inputs atomically.
    fn refund_revoked_jobs(&mut self, group_id: &str, only_actor: Option<&str>) -> Result<(), String> {
        let jobs = self.collect_revoked_jobs(group_id, only_actor)?;
        for (lid, payer, reserved) in jobs {
            if let Some(lm) = self.labs.get_mut(&lid) {
                lm.reserved_inputs.clear();
                lm.active_job_tech = None;
                lm.active_job_actor = None;
                lm.active_job_scope = None;
                lm.active_job_remaining_ticks = 0;
            }
            self.credit_map(&payer, &reserved)?;
        }
        Ok(())
    }

    pub fn leave_group(&mut self, group_id: &str, player: &str) -> Result<(), String> {
        {
            let g = self.groups.get(group_id).ok_or_else(|| "UNKNOWN_GROUP".to_string())?;
            if !g.members.contains(player) {
                return Err("NOT_A_MEMBER".to_string());
            }
        }
        // Validate all revoked job refunds BEFORE mutating group membership!
        let _ = self.collect_revoked_jobs(group_id, Some(player))?;
        self.refund_revoked_jobs(group_id, Some(player))?;
        let remove_empty = {
            let g = self.groups.get_mut(group_id).ok_or_else(|| "UNKNOWN_GROUP".to_string())?;
            g.members.remove(player);
            if g.members.is_empty() {
                true
            } else {
                if g.owner_id == player {
                    if let Some(next_owner) = g.members.iter().next().cloned() {
                        g.owner_id = next_owner;
                    }
                }
                false
            }
        };
        if remove_empty {
            self.groups.remove(group_id);
            for lab in self.labs.values_mut() {
                if lab.group_id.as_deref() == Some(group_id) {
                    lab.group_id = None;
                }
            }
        }
        Ok(())
    }

    pub fn delete_group(&mut self, group_id: &str, actor: &str) -> Result<(), String> {
        let g = self.groups.get(group_id).ok_or_else(|| "UNKNOWN_GROUP".to_string())?;
        if g.owner_id != actor || !g.members.contains(actor) {
            return Err("UNAUTHORIZED_GROUP_DELETE".to_string());
        }
        let _ = self.collect_revoked_jobs(group_id, None)?;
        self.refund_revoked_jobs(group_id, None)?;
        self.groups.remove(group_id);
        for lab in self.labs.values_mut() {
            if lab.group_id.as_deref() == Some(group_id) {
                lab.group_id = None;
            }
        }
        Ok(())
    }

    pub fn set_group_intel(&mut self, group_id: &str, actor: &str, key: &str, val: &str) -> Result<(), String> {
        let g = self.groups.get_mut(group_id).ok_or_else(|| "UNKNOWN_GROUP".to_string())?;
        if !g.members.contains(actor) {
            return Err("UNAUTHORIZED_INTEL_WRITE".to_string());
        }
        g.private_intel_notes.insert(key.to_string(), val.to_string());
        Ok(())
    }

    pub fn read_group_intel(&self, group_id: &str, actor: &str) -> Result<BTreeMap<String, String>, String> {
        let g = self.groups.get(group_id).ok_or_else(|| "UNKNOWN_GROUP".to_string())?;
        if !g.members.contains(actor) {
            return Err("PRIVATE_INTEL_DENIED".to_string());
        }
        Ok(g.private_intel_notes.clone())
    }

    pub fn effective_unlocks(&self, player: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        out.insert("technology.starter".to_string());
        match self.policy {
            OwnershipPolicy::Personal => {
                if let Some(s) = self.personal_unlocks.get(player) {
                    out.extend(s.iter().cloned());
                }
            }
            OwnershipPolicy::Group => {
                for g in self.groups.values() {
                    if g.members.contains(player) {
                        out.extend(g.shared_unlocks.iter().cloned());
                    }
                }
            }
            OwnershipPolicy::Settlement => {
                // Settlement policy binds unlocks strictly to active settlement charter ledgers
                for g in self.groups.values() {
                    if g.members.contains(player) {
                        out.extend(g.settlement_charter_unlocks.iter().cloned());
                    }
                }
            }
            OwnershipPolicy::Server => {
                out.extend(self.server_unlocks.iter().cloned());
            }
            OwnershipPolicy::PersonalShared => {
                if let Some(s) = self.personal_unlocks.get(player) {
                    out.extend(s.iter().cloned());
                }
                for g in self.groups.values() {
                    if g.members.contains(player) {
                        out.extend(g.shared_unlocks.iter().cloned());
                    }
                }
            }
        }
        out
    }

    fn check_idempotency(&self, req_id: &str, fp: &str) -> Result<Option<String>, String> {
        if req_id.is_empty() {
            return Err("EMPTY_REQUEST_ID".to_string());
        }
        if let Some(e) = self.applied_requests.get(req_id) {
            if e.payload_fingerprint == fp {
                return Ok(Some(e.result_code.clone()));
            }
            return Err("IDEMPOTENCY_CONFLICT".to_string());
        }
        Ok(None)
    }

    fn debit_stock(&mut self, player: &str, cost: &BTreeMap<String, u64>) -> Result<(), String> {
        let Some(inv) = self.player_inventories.get(player) else {
            return Err("INSUFFICIENT_RESOURCES".to_string());
        };
        if !cost.iter().all(|(k, v)| inv.get(k).copied().unwrap_or(0) >= *v) {
            return Err("INSUFFICIENT_RESOURCES".to_string());
        }
        if let Some(im) = self.player_inventories.get_mut(player) {
            for (k, v) in cost {
                let next = im.get(k).copied().unwrap_or(0).saturating_sub(*v);
                if next == 0 {
                    im.remove(k);
                } else {
                    im.insert(k.clone(), next);
                }
            }
        }
        Ok(())
    }

    pub fn place_research_lab(
        &mut self,
        request_id: &str,
        actor: &str,
        pos: (i32, i32),
        group_id: Option<&str>,
        shared_facility: bool,
    ) -> Result<u64, String> {
        let mut h = CanonicalHasher::new("place_lab");
        h.push_str(actor);
        h.push_i32(pos.0);
        h.push_i32(pos.1);
        h.push_bool(group_id.is_some());
        if let Some(g) = group_id {
            h.push_str(g);
        }
        h.push_bool(shared_facility);
        let fp = h.finish_hex();

        if let Some(prev) = self.check_idempotency(request_id, &fp)? {
            return prev.parse::<u64>().map_err(|_| "CORRUPT_IDEM".to_string());
        }
        if let Some(gid) = group_id {
            let g = self.groups.get(gid).ok_or_else(|| "UNKNOWN_GROUP".to_string())?;
            if !g.members.contains(actor) {
                return Err("UNAUTHORIZED_GROUP_LAB".to_string());
            }
        }
        // Safe overflow-free clearance check (2x2 footprint + 1m clearance -> >= 3m axis separation)
        for existing in self.labs.values() {
            if existing.pos.0.abs_diff(pos.0) < 3 && existing.pos.1.abs_diff(pos.1) < 3 {
                return Err("LAB_CLEARANCE_CONFLICT".to_string());
            }
        }
        let lid = self.next_lab_id;
        let next_id = self.next_lab_id.checked_add(1).ok_or_else(|| "LAB_ID_OVERFLOW".to_string())?;
        let cost = lab_build_cost();
        self.debit_stock(actor, &cost)?;
        self.next_lab_id = next_id;
        self.labs.insert(
            lid,
            ResearchLab {
                lab_id: lid,
                owner_id: actor.to_string(),
                group_id: group_id.map(String::from),
                pos,
                shared_facility,
                powered_kw: RESEARCH_LAB_REQUIRED_KW,
                active_job_tech: None,
                active_job_actor: None,
                active_job_scope: None,
                active_job_remaining_ticks: 0,
                reserved_inputs: BTreeMap::new(),
            },
        );
        self.applied_requests.insert(
            request_id.to_string(),
            IdempotencyEntry {
                payload_fingerprint: fp,
                result_code: lid.to_string(),
            },
        );
        Ok(lid)
    }

    pub fn set_lab_power_kw(&mut self, actor: &str, lab_id: u64, kw: u64) -> Result<(), String> {
        let lab = self.labs.get_mut(&lab_id).ok_or_else(|| "UNKNOWN_LAB".to_string())?;
        if lab.owner_id != actor {
            return Err("UNAUTHORIZED_LAB_ACCESS".to_string());
        }
        lab.powered_kw = kw;
        Ok(())
    }

    pub fn cancel_research_job(&mut self, actor: &str, lab_id: u64) -> Result<BTreeMap<String, u64>, String> {
        let lab = self.labs.get(&lab_id).ok_or_else(|| "UNKNOWN_LAB".to_string())?.clone();
        if lab.owner_id != actor && lab.active_job_actor.as_deref() != Some(actor) {
            return Err("UNAUTHORIZED_LAB_ACCESS".to_string());
        }
        if lab.active_job_tech.is_none() {
            return Err("NO_ACTIVE_JOB".to_string());
        }
        let payer = lab.active_job_actor.unwrap_or_else(|| lab.owner_id.clone());
        // Pre-validate atomic refund BEFORE mutating lab state!
        self.can_credit_map(&payer, &lab.reserved_inputs)?;
        let returned = if let Some(lm) = self.labs.get_mut(&lab_id) {
            lm.active_job_tech = None;
            lm.active_job_actor = None;
            lm.active_job_scope = None;
            lm.active_job_remaining_ticks = 0;
            std::mem::take(&mut lm.reserved_inputs)
        } else {
            BTreeMap::new()
        };
        self.credit_map(&payer, &returned)?;
        Ok(returned)
    }

    pub fn remove_research_lab(&mut self, actor: &str, lab_id: u64) -> Result<BTreeMap<String, u64>, String> {
        let lab = self.labs.get(&lab_id).ok_or_else(|| "UNKNOWN_LAB".to_string())?.clone();
        if lab.owner_id != actor {
            return Err("UNAUTHORIZED_LAB_ACCESS".to_string());
        }
        let returned = if lab.active_job_tech.is_some() {
            self.cancel_research_job(actor, lab_id)?
        } else {
            BTreeMap::new()
        };
        self.labs.remove(&lab_id);
        Ok(returned)
    }

    /// Resolves the single authoritative owner ledger scope for a job before reserving inputs (zero dual-ledger duplication!).
    fn resolve_owner_scope(
        &self,
        actor: &str,
        lab: &ResearchLab,
        requested_scope: Option<UnlockOwnerScope>,
    ) -> Result<UnlockOwnerScope, String> {
        let in_lab_group = lab
            .group_id
            .as_deref()
            .and_then(|gid| self.groups.get(gid))
            .map(|g| g.members.contains(actor))
            .unwrap_or(false);
        match self.policy {
            OwnershipPolicy::Personal => {
                if let Some(s) = requested_scope {
                    if s != UnlockOwnerScope::Personal {
                        return Err("POLICY_SCOPE_MISMATCH".to_string());
                    }
                }
                Ok(UnlockOwnerScope::Personal)
            }
            OwnershipPolicy::Group => {
                if let Some(s) = requested_scope {
                    if s != UnlockOwnerScope::Group {
                        return Err("POLICY_SCOPE_MISMATCH".to_string());
                    }
                }
                if !in_lab_group {
                    return Err("GROUP_MEMBERSHIP_REQUIRED".to_string());
                }
                Ok(UnlockOwnerScope::Group)
            }
            OwnershipPolicy::Settlement => {
                if let Some(s) = requested_scope {
                    if s != UnlockOwnerScope::Settlement {
                        return Err("POLICY_SCOPE_MISMATCH".to_string());
                    }
                }
                if !in_lab_group {
                    return Err("SETTLEMENT_CHARTER_REQUIRED".to_string());
                }
                Ok(UnlockOwnerScope::Settlement)
            }
            OwnershipPolicy::Server => {
                if let Some(s) = requested_scope {
                    if s != UnlockOwnerScope::Server {
                        return Err("POLICY_SCOPE_MISMATCH".to_string());
                    }
                }
                Ok(UnlockOwnerScope::Server)
            }
            OwnershipPolicy::PersonalShared => {
                // Single-scope choice: explicit Group shared facility OR Personal baseline (NEVER both!)
                let chosen = requested_scope.unwrap_or(if lab.shared_facility && in_lab_group {
                    UnlockOwnerScope::Group
                } else {
                    UnlockOwnerScope::Personal
                });
                match chosen {
                    UnlockOwnerScope::Personal => Ok(UnlockOwnerScope::Personal),
                    UnlockOwnerScope::Group => {
                        if !lab.shared_facility || !in_lab_group {
                            return Err("SHARED_FACILITY_MEMBERSHIP_REQUIRED".to_string());
                        }
                        Ok(UnlockOwnerScope::Group)
                    }
                    _ => Err("POLICY_SCOPE_MISMATCH".to_string()),
                }
            }
        }
    }

    fn target_ledger_has_unlock(
        &self,
        actor: &str,
        group_id: Option<&str>,
        scope: UnlockOwnerScope,
        tech_id: &str,
    ) -> bool {
        if tech_id == "technology.starter" {
            return true;
        }
        match scope {
            UnlockOwnerScope::Personal => self
                .personal_unlocks
                .get(actor)
                .map(|s| s.contains(tech_id))
                .unwrap_or(false),
            UnlockOwnerScope::Group => group_id
                .and_then(|gid| self.groups.get(gid))
                .map(|g| g.shared_unlocks.contains(tech_id))
                .unwrap_or(false),
            UnlockOwnerScope::Settlement => group_id
                .and_then(|gid| self.groups.get(gid))
                .map(|g| g.settlement_charter_unlocks.contains(tech_id))
                .unwrap_or(false),
            UnlockOwnerScope::Server => self.server_unlocks.contains(tech_id),
        }
    }

    fn has_inflight_duplicate(
        &self,
        actor: &str,
        group_id: Option<&str>,
        scope: UnlockOwnerScope,
        tech_id: &str,
    ) -> bool {
        for other in self.labs.values() {
            if other.active_job_tech.as_deref() == Some(tech_id) && other.active_job_scope == Some(scope) {
                let same_target = match scope {
                    UnlockOwnerScope::Personal => other.active_job_actor.as_deref() == Some(actor),
                    UnlockOwnerScope::Group | UnlockOwnerScope::Settlement => other.group_id.as_deref() == group_id,
                    UnlockOwnerScope::Server => true,
                };
                if same_target {
                    return true;
                }
            }
        }
        false
    }

    pub fn start_research_job(
        &mut self,
        request_id: &str,
        actor: &str,
        lab_id: u64,
        tech_id: &str,
    ) -> Result<(), String> {
        self.start_research_job_with_scope(request_id, actor, lab_id, tech_id, None)
    }

    pub fn start_research_job_with_scope(
        &mut self,
        request_id: &str,
        actor: &str,
        lab_id: u64,
        tech_id: &str,
        requested_scope: Option<UnlockOwnerScope>,
    ) -> Result<(), String> {
        let mut h = CanonicalHasher::new("start_research_job");
        h.push_str(actor);
        h.push_u64(lab_id);
        h.push_str(tech_id);
        h.push_bool(requested_scope.is_some());
        if let Some(sc) = requested_scope {
            h.push_u64(match sc {
                UnlockOwnerScope::Personal => 1,
                UnlockOwnerScope::Group => 2,
                UnlockOwnerScope::Settlement => 3,
                UnlockOwnerScope::Server => 4,
            });
        }
        let fp = h.finish_hex();

        if self.check_idempotency(request_id, &fp)?.is_some() {
            return Ok(());
        }
        if matches!(tech_id, "technology.rail" | "technology.control" | "technology.civilization") {
            return Err("M9_SCOPE_EXCLUDED".to_string());
        }
        let lab = self.labs.get(&lab_id).ok_or_else(|| "UNKNOWN_LAB".to_string())?.clone();
        let in_group = lab
            .group_id
            .as_deref()
            .and_then(|gid| self.groups.get(gid))
            .map(|g| g.members.contains(actor))
            .unwrap_or(false);
        let authorized = lab.owner_id == actor || (lab.shared_facility && in_group);
        if !authorized {
            return Err("UNAUTHORIZED_LAB_ACCESS".to_string());
        }
        if lab.active_job_tech.is_some() {
            return Err("LAB_BUSY".to_string());
        }
        let owner_scope = self.resolve_owner_scope(actor, &lab, requested_scope)?;
        let node = self.tech_catalog.get(tech_id).cloned().ok_or_else(|| "UNKNOWN_TECH".to_string())?;
        if node.scope != "M6" && node.scope != "M7" {
            return Err("M9_SCOPE_EXCLUDED".to_string());
        }
        if self.target_ledger_has_unlock(actor, lab.group_id.as_deref(), owner_scope, tech_id) {
            return Err("ALREADY_UNLOCKED".to_string());
        }
        if self.has_inflight_duplicate(actor, lab.group_id.as_deref(), owner_scope, tech_id) {
            return Err("DUPLICATE_INFLIGHT_RESEARCH".to_string());
        }
        let unlocked = self.effective_unlocks(actor);
        for pre in &node.prerequisites {
            if !unlocked.contains(pre) {
                return Err(format!("MISSING_PREREQUISITE:{pre}"));
            }
        }
        if node.requires_survey_data {
            let has_survey = self
                .player_survey_records
                .get(actor)
                .map(|s| !s.is_empty())
                .unwrap_or(false);
            if !has_survey {
                return Err("MISSING_SURVEY_DATA".to_string());
            }
        }
        self.debit_stock(actor, &node.cost)?;
        if let Some(lm) = self.labs.get_mut(&lab_id) {
            lm.active_job_tech = Some(tech_id.to_string());
            lm.active_job_actor = Some(actor.to_string());
            lm.active_job_scope = Some(owner_scope);
            lm.active_job_remaining_ticks = node.lab_duration_ticks;
            lm.reserved_inputs = node.cost.clone();
        }
        self.total_manual_labor_ticks = self.total_manual_labor_ticks.saturating_add(node.manual_labor_ticks);
        self.applied_requests.insert(
            request_id.to_string(),
            IdempotencyEntry {
                payload_fingerprint: fp,
                result_code: "STARTED".to_string(),
            },
        );
        Ok(())
    }

    pub fn advance_ticks(&mut self, ticks: u64) -> Vec<(u64, String)> {
        self.total_elapsed_ticks = self.total_elapsed_ticks.saturating_add(ticks);
        self.tick_ms = self.tick_ms.saturating_add(ticks.saturating_mul(1000));
        let mut completed = Vec::new();
        let lab_ids: Vec<u64> = self.labs.keys().copied().collect();
        for lid in lab_ids {
            let Some(snapshot_lab) = self.labs.get(&lid).cloned() else { continue };
            // Power gate: machine.research_lab requires >= 2 kW to progress!
            if snapshot_lab.powered_kw < RESEARCH_LAB_REQUIRED_KW {
                continue;
            }
            if let Some(tech) = snapshot_lab.active_job_tech.clone() {
                if ticks >= snapshot_lab.active_job_remaining_ticks {
                    let actor = snapshot_lab.active_job_actor.clone().unwrap_or_else(|| snapshot_lab.owner_id.clone());
                    let gid = snapshot_lab.group_id.clone();
                    let scope = snapshot_lab.active_job_scope.unwrap_or(UnlockOwnerScope::Personal);

                    // Pre-check target ledger authorization & non-duplicate commit BEFORE clearing lab!
                    let can_commit = !self.target_ledger_has_unlock(&actor, gid.as_deref(), scope, &tech)
                        && match scope {
                            UnlockOwnerScope::Personal | UnlockOwnerScope::Server => true,
                            UnlockOwnerScope::Group | UnlockOwnerScope::Settlement => gid
                                .as_deref()
                                .and_then(|id| self.groups.get(id))
                                .map(|g| g.members.contains(&actor))
                                .unwrap_or(false),
                        };

                    if !can_commit {
                        // Verify atomic refund succeeds before clearing lab so zero inputs are ever lost!
                        if self.can_credit_map(&actor, &snapshot_lab.reserved_inputs).is_err() {
                            if let Some(lm) = self.labs.get_mut(&lid) {
                                lm.active_job_remaining_ticks = 0;
                            }
                            continue;
                        }
                        let reserved = if let Some(lm) = self.labs.get_mut(&lid) {
                            lm.active_job_tech = None;
                            lm.active_job_actor = None;
                            lm.active_job_scope = None;
                            lm.active_job_remaining_ticks = 0;
                            std::mem::take(&mut lm.reserved_inputs)
                        } else {
                            BTreeMap::new()
                        };
                        let _ = self.credit_map(&actor, &reserved);
                        continue;
                    }

                    if let Some(lm) = self.labs.get_mut(&lid) {
                        lm.active_job_tech = None;
                        lm.active_job_actor = None;
                        lm.active_job_scope = None;
                        lm.active_job_remaining_ticks = 0;
                        lm.reserved_inputs.clear();
                    }
                    match scope {
                        UnlockOwnerScope::Personal => {
                            self.personal_unlocks.entry(actor).or_default().insert(tech.clone());
                        }
                        UnlockOwnerScope::Group => {
                            if let Some(g) = gid.as_deref().and_then(|id| self.groups.get_mut(id)) {
                                g.shared_unlocks.insert(tech.clone());
                            }
                        }
                        UnlockOwnerScope::Settlement => {
                            if let Some(g) = gid.as_deref().and_then(|id| self.groups.get_mut(id)) {
                                g.settlement_charter_unlocks.insert(tech.clone());
                            }
                        }
                        UnlockOwnerScope::Server => {
                            self.server_unlocks.insert(tech.clone());
                        }
                    }
                    completed.push((lid, tech));
                } else if let Some(lm) = self.labs.get_mut(&lid) {
                    lm.active_job_remaining_ticks -= ticks;
                }
            }
        }
        completed
    }

    pub fn canonical_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-research-core:v2");
        h.push_u64(self.schema_version as u64);
        h.push_u64(match self.policy {
            OwnershipPolicy::Personal => 1,
            OwnershipPolicy::Group => 2,
            OwnershipPolicy::Settlement => 3,
            OwnershipPolicy::Server => 4,
            OwnershipPolicy::PersonalShared => 5,
        });
        h.push_u64(self.tick_ms);
        h.push_u64(self.next_lab_id);
        h.push_u64(self.total_manual_labor_ticks);
        h.push_u64(self.total_elapsed_ticks);
        h.push_u64(self.tech_catalog.len() as u64);
        for (tid, tn) in &self.tech_catalog {
            h.push_str(tid);
            h.push_str(&tn.id);
            h.push_str(&tn.scope);
            h.push_u64(tn.prerequisites.len() as u64);
            for p in &tn.prerequisites {
                h.push_str(p);
            }
            h.push_u64(tn.cost.len() as u64);
            for (ck, cv) in &tn.cost {
                h.push_str(ck);
                h.push_u64(*cv);
            }
            h.push_bool(tn.requires_survey_data);
            h.push_u64(tn.lab_duration_ticks);
            h.push_u64(tn.manual_labor_ticks);
            h.push_bool(tn.requires_pvp_or_rare_loot);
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
        h.push_u64(self.player_survey_records.len() as u64);
        for (p, recs) in &self.player_survey_records {
            h.push_str(p);
            h.push_u64(recs.len() as u64);
            for r in recs {
                h.push_str(r);
            }
        }
        h.push_u64(self.personal_unlocks.len() as u64);
        for (p, set) in &self.personal_unlocks {
            h.push_str(p);
            h.push_u64(set.len() as u64);
            for t in set {
                h.push_str(t);
            }
        }
        h.push_u64(self.server_unlocks.len() as u64);
        for t in &self.server_unlocks {
            h.push_str(t);
        }
        h.push_u64(self.groups.len() as u64);
        for (gid, g) in &self.groups {
            h.push_str(gid);
            h.push_str(&g.group_id);
            h.push_str(&g.owner_id);
            h.push_u64(g.members.len() as u64);
            for m in &g.members {
                h.push_str(m);
            }
            h.push_u64(g.shared_unlocks.len() as u64);
            for u in &g.shared_unlocks {
                h.push_str(u);
            }
            h.push_u64(g.settlement_charter_unlocks.len() as u64);
            for u in &g.settlement_charter_unlocks {
                h.push_str(u);
            }
            h.push_u64(g.private_intel_notes.len() as u64);
            for (k, v) in &g.private_intel_notes {
                h.push_str(k);
                h.push_str(v);
            }
        }
        h.push_u64(self.labs.len() as u64);
        for (&lid, lab) in &self.labs {
            h.push_u64(lid);
            h.push_u64(lab.lab_id);
            h.push_str(&lab.owner_id);
            h.push_bool(lab.group_id.is_some());
            if let Some(g) = &lab.group_id {
                h.push_str(g);
            }
            h.push_i32(lab.pos.0);
            h.push_i32(lab.pos.1);
            h.push_bool(lab.shared_facility);
            h.push_u64(lab.powered_kw);
            h.push_bool(lab.active_job_tech.is_some());
            if let Some(t) = &lab.active_job_tech {
                h.push_str(t);
            }
            h.push_bool(lab.active_job_actor.is_some());
            if let Some(a) = &lab.active_job_actor {
                h.push_str(a);
            }
            h.push_bool(lab.active_job_scope.is_some());
            if let Some(sc) = lab.active_job_scope {
                h.push_u64(match sc {
                    UnlockOwnerScope::Personal => 1,
                    UnlockOwnerScope::Group => 2,
                    UnlockOwnerScope::Settlement => 3,
                    UnlockOwnerScope::Server => 4,
                });
            }
            h.push_u64(lab.active_job_remaining_ticks);
            h.push_u64(lab.reserved_inputs.len() as u64);
            for (k, v) in &lab.reserved_inputs {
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
        serde_json::to_string(self).map_err(|e| format!("SAVE_ERR:{e}"))
    }

    pub fn load_snapshot(raw: &str) -> Result<Self, String> {
        let w: Self = serde_json::from_str(raw).map_err(|e| format!("LOAD_ERR:{e}"))?;
        if w.schema_version != 1 {
            return Err("UNSUPPORTED_SCHEMA".to_string());
        }
        if w.next_lab_id == 0 {
            return Err("CORRUPT_NEXT_LAB_ID".to_string());
        }
        validate_tech_dag(&w.tech_catalog)?;
        for (gid, g) in &w.groups {
            if g.group_id != *gid || g.members.is_empty() || !g.members.contains(&g.owner_id) {
                return Err(format!("CORRUPT_GROUP_STATE:{gid}"));
            }
        }
        let mut active_keys: BTreeSet<(UnlockOwnerScope, String, String)> = BTreeSet::new();
        for (&lid, lab) in &w.labs {
            if lab.lab_id != lid || w.next_lab_id <= lid {
                return Err(format!("CORRUPT_LAB_ID:{lid}"));
            }
            if lab.reserved_inputs.values().any(|&v| v == 0) {
                return Err(format!("ZERO_QUANTITY_RESERVED_INPUT:{lid}"));
            }
            match (&lab.active_job_tech, &lab.active_job_actor, lab.active_job_scope) {
                (Some(tech), Some(actor), Some(scope)) => {
                    if !w.tech_catalog.contains_key(tech) {
                        return Err(format!("UNKNOWN_ACTIVE_JOB_TECH:{lid}"));
                    }
                    let target = match scope {
                        UnlockOwnerScope::Personal => actor.clone(),
                        UnlockOwnerScope::Group | UnlockOwnerScope::Settlement => {
                            lab.group_id.clone().ok_or_else(|| format!("MISSING_GROUP_FOR_SCOPED_JOB:{lid}"))?
                        }
                        UnlockOwnerScope::Server => "SERVER".to_string(),
                    };
                    if !active_keys.insert((scope, target, tech.clone())) {
                        return Err(format!("DUPLICATE_INFLIGHT_JOB_IN_SNAPSHOT:{lid}"));
                    }
                }
                (None, None, None) => {
                    if lab.active_job_remaining_ticks != 0 || !lab.reserved_inputs.is_empty() {
                        return Err(format!("CORRUPT_IDLE_LAB_STATE:{lid}"));
                    }
                }
                _ => return Err(format!("INCONSISTENT_ACTIVE_JOB_FIELDS:{lid}")),
            }
        }
        for inv in w.player_inventories.values() {
            if inv.values().any(|&v| v == 0) {
                return Err("ZERO_QUANTITY_INVENTORY_ENTRY".to_string());
            }
        }
        Ok(w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seed_player(w: &mut ResearchWorld, player: &str) {
        for (k, v) in [
            ("material.iron_ingot", 50),
            ("component.wire", 50),
            ("component.basic_circuit", 50),
            ("resource.scrap", 50),
            ("component.mechanical_parts", 50),
            ("material.iron_plate", 50),
            ("material.iron_rod", 50),
            ("material.steel_ingot", 50),
            ("component.motor", 50),
            ("component.machine_frame", 50),
            ("component.pipe", 50),
            ("resource.crude_oil", 50),
            ("resource.sulfur", 50),
            ("material.glass", 50),
            ("material.plastic", 50),
        ] {
            let _ = w.grant_stock(player, k, v);
        }
    }

    #[test]
    fn test_catalog_durations_survey_gate_power_gate_cancel_and_snapshot_tamper() {
        let mut bad_cycle = m7_tech_catalog();
        if let Some(n) = bad_cycle.get_mut("technology.starter") {
            n.prerequisites.push("technology.precision".to_string());
        }
        assert!(validate_tech_dag(&bad_cycle).is_err());

        let mut bad_pvp = m7_tech_catalog();
        if let Some(n) = bad_pvp.get_mut("technology.grid") {
            n.requires_pvp_or_rare_loot = true;
        }
        assert_eq!(validate_tech_dag(&bad_pvp).err().as_deref(), Some("FORBIDDEN_PVP_OR_RARE_LOOT_GATE"));

        let mut w = ResearchWorld::new(OwnershipPolicy::PersonalShared);
        assert_eq!(w.tech_catalog["technology.survey"].lab_duration_ticks, 25);
        assert_eq!(w.tech_catalog["technology.fluids"].lab_duration_ticks, 50);
        assert_eq!(lab_build_cost().get("resource.scrap").copied(), Some(4));

        w.register_player("solo");
        seed_player(&mut w, "solo");
        let lid = w.place_research_lab("lab1", "solo", (0, 0), None, false).ok().unwrap_or(0);
        // Safe abs_diff handles i32::MIN without overflow/panic!
        assert!(w.place_research_lab("lab_far", "solo", (i32::MIN, 0), None, false).is_ok());

        // M9 excluded & missing survey rejected without idempotency leak
        assert_eq!(w.start_research_job("m9_rail", "solo", lid, "technology.rail").err().as_deref(), Some("M9_SCOPE_EXCLUDED"));
        assert!(!w.applied_requests.contains_key("m9_rail"));
        assert_eq!(w.start_research_job("no_surv", "solo", lid, "technology.survey").err().as_deref(), Some("MISSING_SURVEY_DATA"));
        assert!(!w.applied_requests.contains_key("no_surv"));
        assert_eq!(w.start_research_job("unauth", "stranger", lid, "technology.fabrication").err().as_deref(), Some("UNAUTHORIZED_LAB_ACCESS"));
        assert!(!w.player_inventories.contains_key("stranger"));
        assert_eq!(w.start_research_job("", "solo", lid, "technology.fabrication").err().as_deref(), Some("EMPTY_REQUEST_ID"));

        // Power gating: 0 kW stalls progress; cancel restores reserved_inputs
        assert!(w.set_lab_power_kw("solo", lid, 0).is_ok());
        assert!(w.start_research_job("fab_cancel", "solo", lid, "technology.fabrication").is_ok());
        assert!(w.advance_ticks(50).is_empty());
        assert_eq!(w.labs[&lid].active_job_remaining_ticks, 30);
        assert_eq!(w.start_research_job("fab_cancel", "solo", lid, "technology.survey").err().as_deref(), Some("IDEMPOTENCY_CONFLICT"));
        let ret = w.cancel_research_job("solo", lid).ok().unwrap_or_default();
        assert_eq!(ret.get("component.mechanical_parts").copied(), Some(6));
        assert!(w.set_lab_power_kw("solo", lid, RESEARCH_LAB_REQUIRED_KW).is_ok());

        // Complete full solo chain
        w.record_survey_data("solo", "site.uplands_iron_01");
        let order = [
            "technology.fabrication", "technology.survey", "technology.metallurgy", "technology.grid",
            "technology.freight", "technology.fluids", "technology.chemistry", "technology.precision",
        ];
        for (i, tech) in order.iter().enumerate() {
            assert!(w.start_research_job(&format!("t{i}"), "solo", lid, tech).is_ok());
            assert_eq!(w.advance_ticks(100).len(), 1);
        }
        assert_eq!(w.start_research_job("dup", "solo", lid, "technology.precision").err().as_deref(), Some("ALREADY_UNLOCKED"));
        assert!(!w.applied_requests.contains_key("dup"));

        // Snapshot tamper detection: altering tech_catalog changes canonical_sha256 & bad lab_id rejected on load!
        let h1 = w.canonical_sha256();
        let snap = w.save_snapshot().ok().unwrap_or_default();
        let mut w2 = ResearchWorld::load_snapshot(&snap).ok().unwrap();
        assert_eq!(h1, w2.canonical_sha256());
        if let Some(n) = w2.tech_catalog.get_mut("technology.precision") {
            n.lab_duration_ticks = 999;
        }
        assert_ne!(h1, w2.canonical_sha256());
        let bad_snap = snap.replace("\"lab_id\":1", "\"lab_id\":999");
        assert!(ResearchWorld::load_snapshot(&bad_snap).is_err());
    }

    #[test]
    fn test_personal_shared_single_ledger_no_duplication_and_leave_revocation() {
        let mut w = ResearchWorld::new(OwnershipPolicy::PersonalShared);
        w.register_player("alice");
        w.register_player("bob");
        seed_player(&mut w, "alice");
        assert!(w.create_group("guild_a", "alice").is_ok());
        assert!(w.join_group("guild_a", "bob").is_ok());
        assert!(w.set_group_intel("guild_a", "alice", "oil_coord", "x=120,y=340").is_ok());
        let lid = w.place_research_lab("l1", "alice", (0, 0), Some("guild_a"), true).ok().unwrap_or(0);

        // 1. Personal-scoped job grants ONLY personal_unlocks[alice] (not group!)
        assert!(w.start_research_job_with_scope("j_pers", "alice", lid, "technology.fabrication", Some(UnlockOwnerScope::Personal)).is_ok());
        let _ = w.advance_ticks(40);
        assert!(w.personal_unlocks["alice"].contains("technology.fabrication"));
        assert!(!w.groups["guild_a"].shared_unlocks.contains("technology.fabrication"));

        // 2. Group-scoped job grants ONLY groups[guild_a].shared_unlocks (zero dual-ledger duplication!)
        assert!(w.start_research_job_with_scope("j_grp", "alice", lid, "technology.metallurgy", Some(UnlockOwnerScope::Group)).is_ok());
        let _ = w.advance_ticks(60);
        assert!(w.groups["guild_a"].shared_unlocks.contains("technology.metallurgy"));
        assert!(!w.personal_unlocks["alice"].contains("technology.metallurgy"));
        assert!(w.effective_unlocks("bob").contains("technology.metallurgy"));

        // 3. Leaving group retains personal fabrication, drops group-only metallurgy & private intel!
        assert!(w.leave_group("guild_a", "alice").is_ok());
        assert!(w.effective_unlocks("alice").contains("technology.fabrication"));
        assert!(!w.effective_unlocks("alice").contains("technology.metallurgy"));
        assert_eq!(w.read_group_intel("guild_a", "alice").err().as_deref(), Some("PRIVATE_INTEL_DENIED"));
    }

    #[test]
    fn test_atomic_overflow_cross_ledger_concurrent_and_revocation_edges() {
        // A. place_research_lab LAB_ID_OVERFLOW must NOT mutate actor inventory
        let mut w_ov = ResearchWorld::new(OwnershipPolicy::Personal);
        w_ov.register_player("alice");
        seed_player(&mut w_ov, "alice");
        w_ov.next_lab_id = u64::MAX;
        let inv_before = w_ov.player_inventories["alice"].clone();
        assert_eq!(w_ov.place_research_lab("ov1", "alice", (0, 0), None, false).err().as_deref(), Some("LAB_ID_OVERFLOW"));
        assert_eq!(w_ov.player_inventories["alice"], inv_before);
        assert!(w_ov.labs.is_empty());

        // B. Non-atomic refund overflow rejected atomically without clearing active job or group
        let mut w_ref = ResearchWorld::new(OwnershipPolicy::Group);
        w_ref.register_player("alice");
        seed_player(&mut w_ref, "alice");
        assert!(w_ref.create_group("g_ov", "alice").is_ok());
        let lid_ref = w_ref.place_research_lab("lr1", "alice", (0, 0), Some("g_ov"), true).ok().unwrap_or(0);
        assert!(w_ref.start_research_job("j_ref", "alice", lid_ref, "technology.fabrication").is_ok());
        // Push second cost item close to u64::MAX so refund would overflow
        if let Some(inv) = w_ref.player_inventories.get_mut("alice") {
            inv.insert("component.mechanical_parts".to_string(), u64::MAX - 1);
        }
        let inv_snap = w_ref.player_inventories["alice"].clone();
        assert_eq!(w_ref.cancel_research_job("alice", lid_ref).err().as_deref(), Some("OVERFLOW"));
        assert_eq!(w_ref.player_inventories["alice"], inv_snap);
        assert!(w_ref.labs[&lid_ref].active_job_tech.is_some());
        assert_eq!(w_ref.leave_group("g_ov", "alice").err().as_deref(), Some("OVERFLOW"));
        assert!(w_ref.groups["g_ov"].members.contains("alice"));
        assert_eq!(w_ref.delete_group("g_ov", "alice").err().as_deref(), Some("OVERFLOW"));
        assert!(w_ref.groups.contains_key("g_ov"));

        // C. remove_research_lab on an ACTIVE job returns exact reserved inputs
        let mut w_rem = ResearchWorld::new(OwnershipPolicy::Personal);
        w_rem.register_player("alice");
        seed_player(&mut w_rem, "alice");
        let l_rem = w_rem.place_research_lab("l_rem", "alice", (0, 0), None, false).ok().unwrap_or(0);
        let pre_job_parts = w_rem.player_inventories["alice"]["component.mechanical_parts"];
        assert!(w_rem.start_research_job("j_rem", "alice", l_rem, "technology.fabrication").is_ok());
        assert_eq!(w_rem.player_inventories["alice"]["component.mechanical_parts"], pre_job_parts - 6);
        let returned = w_rem.remove_research_lab("alice", l_rem).ok().unwrap_or_default();
        assert_eq!(returned.get("component.mechanical_parts").copied(), Some(6));
        assert_eq!(w_rem.player_inventories["alice"]["component.mechanical_parts"], pre_job_parts);
        assert!(!w_rem.labs.contains_key(&l_rem));

        // D. Cross-ledger PersonalShared + concurrent duplicate rejection + POLICY_SCOPE_MISMATCH
        let mut w_ps = ResearchWorld::new(OwnershipPolicy::PersonalShared);
        w_ps.register_player("alice");
        w_ps.register_player("bob");
        seed_player(&mut w_ps, "alice");
        seed_player(&mut w_ps, "bob");
        assert!(w_ps.create_group("guild_x", "alice").is_ok());
        assert!(w_ps.join_group("guild_x", "bob").is_ok());
        let l1 = w_ps.place_research_lab("lx1", "alice", (0, 0), Some("guild_x"), true).ok().unwrap_or(0);
        let l2 = w_ps.place_research_lab("lx2", "bob", (10, 0), Some("guild_x"), true).ok().unwrap_or(0);
        // Concurrent duplicate on same (Group, guild_x, fabrication) rejected!
        assert!(w_ps.start_research_job_with_scope("cg1", "alice", l1, "technology.fabrication", Some(UnlockOwnerScope::Group)).is_ok());
        assert_eq!(
            w_ps.start_research_job_with_scope("cg2", "bob", l2, "technology.fabrication", Some(UnlockOwnerScope::Group)).err().as_deref(),
            Some("DUPLICATE_INFLIGHT_RESEARCH")
        );
        // Meanwhile, bob CAN concurrently earn Personal fabrication!
        assert!(w_ps.start_research_job_with_scope("cp_bob", "bob", l2, "technology.fabrication", Some(UnlockOwnerScope::Personal)).is_ok());
        assert_eq!(w_ps.advance_ticks(40).len(), 2);
        // Even though guild_x already has fabrication in Group, alice can still earn Personal fabrication!
        assert!(w_ps.start_research_job_with_scope("cp_alice", "alice", l1, "technology.fabrication", Some(UnlockOwnerScope::Personal)).is_ok());
        assert_eq!(w_ps.advance_ticks(40).len(), 1);
        assert!(w_ps.personal_unlocks["alice"].contains("technology.fabrication"));
        assert!(w_ps.groups["guild_x"].shared_unlocks.contains("technology.fabrication"));

        // Policy scope mismatch rejected across Group, Settlement, Server
        let mut w_grp = ResearchWorld::new(OwnershipPolicy::Group);
        w_grp.register_player("alice");
        seed_player(&mut w_grp, "alice");
        assert!(w_grp.create_group("g1", "alice").is_ok());
        let lg1 = w_grp.place_research_lab("lg1", "alice", (0, 0), Some("g1"), true).ok().unwrap_or(0);
        assert_eq!(w_grp.start_research_job_with_scope("bad_sc", "alice", lg1, "technology.fabrication", Some(UnlockOwnerScope::Personal)).err().as_deref(), Some("POLICY_SCOPE_MISMATCH"));
        // In-flight group job refunded on leave_group + empty group removed cleanly when last member leaves!
        let parts_before_inflight = w_grp.player_inventories["alice"]["component.mechanical_parts"];
        assert!(w_grp.start_research_job("inf1", "alice", lg1, "technology.fabrication").is_ok());
        assert!(w_grp.leave_group("g1", "alice").is_ok());
        assert_eq!(w_grp.player_inventories["alice"]["component.mechanical_parts"], parts_before_inflight);
        assert!(!w_grp.groups.contains_key("g1"));
        assert!(w_grp.labs[&lg1].group_id.is_none());

        // In-flight group job refunded on delete_group + commit-time membership re-check in advance_ticks
        let mut w_set = ResearchWorld::new(OwnershipPolicy::Settlement);
        w_set.register_player("alice");
        seed_player(&mut w_set, "alice");
        assert!(w_set.create_group("s1", "alice").is_ok());
        let ls1 = w_set.place_research_lab("ls1", "alice", (0, 0), Some("s1"), true).ok().unwrap_or(0);
        assert_eq!(w_set.start_research_job_with_scope("bad_ss", "alice", ls1, "technology.fabrication", Some(UnlockOwnerScope::Group)).err().as_deref(), Some("POLICY_SCOPE_MISMATCH"));
        let set_parts_before = w_set.player_inventories["alice"]["component.mechanical_parts"];
        assert!(w_set.start_research_job("del_inf", "alice", ls1, "technology.fabrication").is_ok());
        assert!(w_set.delete_group("s1", "alice").is_ok());
        assert_eq!(w_set.player_inventories["alice"]["component.mechanical_parts"], set_parts_before);
        // Commit-time membership revocation test in advance_ticks:
        assert!(w_set.create_group("s2", "alice").is_ok());
        assert!(w_set.join_group("s2", "bob").is_ok());
        let ls2 = w_set.place_research_lab("ls2", "alice", (10, 0), Some("s2"), true).ok().unwrap_or(0);
        let p2_before = w_set.player_inventories["alice"]["component.mechanical_parts"];
        assert!(w_set.start_research_job("rev_commit", "alice", ls2, "technology.fabrication").is_ok());
        // Simulate external membership revocation prior to commit tick:
        if let Some(g) = w_set.groups.get_mut("s2") {
            g.members.remove("alice");
        }
        assert!(w_set.advance_ticks(40).is_empty());
        assert!(!w_set.groups["s2"].settlement_charter_unlocks.contains("technology.fabrication"));
        assert_eq!(w_set.player_inventories["alice"]["component.mechanical_parts"], p2_before);

        // Server policy scope mismatch check
        let mut w_srv = ResearchWorld::new(OwnershipPolicy::Server);
        w_srv.register_player("alice");
        seed_player(&mut w_srv, "alice");
        let lsrv = w_srv.place_research_lab("lsrv", "alice", (0, 0), None, false).ok().unwrap_or(0);
        assert_eq!(w_srv.start_research_job_with_scope("bad_srv", "alice", lsrv, "technology.fabrication", Some(UnlockOwnerScope::Personal)).err().as_deref(), Some("POLICY_SCOPE_MISMATCH"));

        // E. Comprehensive load_snapshot tamper rejection (all 7 corruption classes)
        let mut w_ok = ResearchWorld::new(OwnershipPolicy::Group);
        w_ok.register_player("alice");
        seed_player(&mut w_ok, "alice");
        assert!(w_ok.create_group("g_snap", "alice").is_ok());
        let _ = w_ok.place_research_lab("lsn", "alice", (0, 0), Some("g_snap"), true);
        let valid_snap = w_ok.save_snapshot().ok().unwrap_or_default();
        assert!(ResearchWorld::load_snapshot(&valid_snap).is_ok());
        // 1) next_lab_id <= lid
        let mut s_next = w_ok.clone();
        s_next.next_lab_id = 1;
        assert!(ResearchWorld::load_snapshot(&s_next.save_snapshot().ok().unwrap_or_default()).is_err());
        // 2) lab_id != lid
        let mut s_lid = w_ok.clone();
        if let Some(l) = s_lid.labs.get_mut(&1) { l.lab_id = 99; }
        assert!(ResearchWorld::load_snapshot(&s_lid.save_snapshot().ok().unwrap_or_default()).is_err());
        // 3) node.id != key
        let mut s_node = w_ok.clone();
        if let Some(n) = s_node.tech_catalog.get_mut("technology.survey") { n.id = "wrong".to_string(); }
        assert!(ResearchWorld::load_snapshot(&s_node.save_snapshot().ok().unwrap_or_default()).is_err());
        // 4) group.group_id != gid
        let mut s_gid = w_ok.clone();
        if let Some(g) = s_gid.groups.get_mut("g_snap") { g.group_id = "other".to_string(); }
        assert!(ResearchWorld::load_snapshot(&s_gid.save_snapshot().ok().unwrap_or_default()).is_err());
        // 5) empty / orphan owner group
        let mut s_empty = w_ok.clone();
        if let Some(g) = s_empty.groups.get_mut("g_snap") { g.members.clear(); }
        assert!(ResearchWorld::load_snapshot(&s_empty.save_snapshot().ok().unwrap_or_default()).is_err());
        // 6) qty == 0 inventory entry
        let mut s_zero = w_ok.clone();
        if let Some(inv) = s_zero.player_inventories.get_mut("alice") { inv.insert("resource.scrap".to_string(), 0); }
        assert!(ResearchWorld::load_snapshot(&s_zero.save_snapshot().ok().unwrap_or_default()).is_err());
        // 7) inconsistent active job fields
        let mut s_job = w_ok.clone();
        if let Some(l) = s_job.labs.get_mut(&1) { l.active_job_remaining_ticks = 10; }
        assert!(ResearchWorld::load_snapshot(&s_job.save_snapshot().ok().unwrap_or_default()).is_err());
    }
}
