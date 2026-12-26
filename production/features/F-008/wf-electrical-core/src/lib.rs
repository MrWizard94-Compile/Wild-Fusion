use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use wf_architecture_contracts::CanonicalHasher;
use wf_authority_core::permissions::{Capability, PermissionRegistry};
use wf_power_core::{
    allocate_component, ComponentAllocation, FuelLedger, NodeAllocation, PowerGraph, PowerNode,
    PowerNodeKind, PowerReason, SheddingPolicy, COAL_ENERGY_MJ, COAL_RATED_POWER_W,
};

/// Exact M6 balance fixture constants (planning/first-playable-balance.v0.1.json).
pub const GENERATOR_KW: u64 = 10;
pub const COAL_CYCLE_SECONDS: u64 = 60;
pub const COAL_CYCLE_MS: u64 = 60_000;
pub const EXTRACTOR_KW: u64 = 2;
pub const ASSEMBLER_KW: u64 = 4;
pub const BELT_KW: u64 = 0;
pub const MAX_STARTER_LINK_RANGE_MM: i64 = 24_000;
pub const MIN_CONSUMER_KW: u64 = EXTRACTOR_KW;

pub const M6_ALLOWED_POWER_PIECES: &[&str] = &[
    "build.generator",
    "build.power_node",
    "build.extractor",
    "build.assembler",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElectricalError {
    pub code: String,
    pub message: String,
}

impl ElectricalError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StarterNodeRecord {
    pub node_id: String,
    pub build_id: String,
    pub x_mm: i64,
    pub y_mm: i64,
    pub spec: PowerNodeKind,
    pub breaker_closed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkSnapshot {
    pub schema_version: u32,
    pub topology_revision: u64,
    pub nodes: BTreeMap<String, StarterNodeRecord>,
    pub edges: BTreeSet<(String, String)>,
    pub fuel_ledgers: BTreeMap<String, FuelLedger>,
    pub initial_coal_by_gen: BTreeMap<String, u64>,
    pub digest_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridSolveSummary {
    pub topology_revision: u64,
    pub components: Vec<ComponentAllocation>,
    pub total_generation_kw: u64,
    pub total_demand_kw: u64,
    pub total_supplied_kw: u64,
    pub never_over_allocated: bool,
    pub priority_invariant_holds: bool,
    pub allocation_by_node: BTreeMap<String, NodeAllocation>,
}

/// Authoritative M6 Starter Electrical Network consuming IF-01 permissions and IF-04 wf-power-core.
/// Enforces M6 scope: one 10 kW coal generator per connected network component (docs/02 §8.3, M6-012),
/// 2 kW extractor, 4 kW assembler, power_node relay, zero gratuitous cable item prerequisite,
/// zero free power (including sub-ms residual fuel dust), and M7 feature guards.
#[derive(Debug)]
pub struct StarterElectricalNetwork {
    pub permissions: PermissionRegistry,
    pub topology_revision: u64,
    pub nodes: BTreeMap<String, StarterNodeRecord>,
    pub edges: BTreeSet<(String, String)>,
    pub fuel_ledgers: BTreeMap<String, FuelLedger>,
    pub initial_coal_by_gen: BTreeMap<String, u64>,
}

impl StarterElectricalNetwork {
    pub fn new(permissions: PermissionRegistry) -> Self {
        Self {
            permissions,
            topology_revision: 0,
            nodes: BTreeMap::new(),
            edges: BTreeSet::new(),
            fuel_ledgers: BTreeMap::new(),
            initial_coal_by_gen: BTreeMap::new(),
        }
    }

    pub fn canonical_edge(a: &str, b: &str) -> (String, String) {
        if a <= b {
            (a.to_string(), b.to_string())
        } else {
            (b.to_string(), a.to_string())
        }
    }

    fn validate_m6_node_spec(build_id: &str, spec: &PowerNodeKind) -> Result<(), ElectricalError> {
        if !M6_ALLOWED_POWER_PIECES.contains(&build_id) {
            return Err(ElectricalError::new(
                "M7_POWER_FEATURE_DISALLOWED_IN_M6",
                format!("power piece '{}' is disallowed in M6 starter topology", build_id),
            ));
        }
        match (spec, build_id) {
            (PowerNodeKind::Generator { capacity_kw }, "build.generator") => {
                if *capacity_kw != GENERATOR_KW {
                    return Err(ElectricalError::new("INVALID_M6_GENERATOR_KW", "M6 generator must be 10 kW"));
                }
            }
            (PowerNodeKind::Relay, "build.power_node") => {}
            (PowerNodeKind::Consumer { demand_kw, priority_tier }, "build.extractor") => {
                if *demand_kw != EXTRACTOR_KW || *priority_tier != 1 {
                    return Err(ElectricalError::new("INVALID_M6_EXTRACTOR_SPEC", "M6 extractor must be 2 kW tier 1"));
                }
            }
            (PowerNodeKind::Consumer { demand_kw, priority_tier }, "build.assembler") => {
                if *demand_kw != ASSEMBLER_KW || (*priority_tier != 2 && *priority_tier != 3) {
                    return Err(ElectricalError::new("INVALID_M6_ASSEMBLER_SPEC", "M6 assembler must be 4 kW tier 2/3"));
                }
            }
            _ => {
                return Err(ElectricalError::new("SPEC_BUILD_MISMATCH", "power node kind mismatches build_id"));
            }
        }
        Ok(())
    }

    /// Computes physical structural connected components (ignoring breaker open/closed state)
    /// to guarantee M6's single-generator-per-network invariant can never be bypassed by toggling a breaker.
    fn structural_component_of(
        nodes: &BTreeMap<String, StarterNodeRecord>,
        edges: &BTreeSet<(String, String)>,
        start: &str,
    ) -> BTreeSet<String> {
        let mut visited = BTreeSet::new();
        let mut queue = VecDeque::new();
        if nodes.contains_key(start) {
            visited.insert(start.to_string());
            queue.push_back(start.to_string());
        }
        while let Some(cur) = queue.pop_front() {
            for (u, v) in edges {
                let next = if u == &cur {
                    Some(v)
                } else if v == &cur {
                    Some(u)
                } else {
                    None
                };
                if let Some(nb) = next {
                    if nodes.contains_key(nb) && visited.insert(nb.clone()) {
                        queue.push_back(nb.clone());
                    }
                }
            }
        }
        visited
    }

    fn count_generators_in(nodes: &BTreeMap<String, StarterNodeRecord>, set: &BTreeSet<String>) -> usize {
        set.iter()
            .filter(|id| {
                matches!(
                    nodes.get(*id).map(|n| n.spec),
                    Some(PowerNodeKind::Generator { .. })
                )
            })
            .count()
    }

    pub fn add_node(
        &mut self,
        player_id: &str,
        node_id: &str,
        build_id: &str,
        x_mm: i64,
        y_mm: i64,
        spec: PowerNodeKind,
        initial_coal: u64,
    ) -> Result<(), ElectricalError> {
        if !self.permissions.check(player_id, Capability::StructureBuild) {
            return Err(ElectricalError::new("PERMISSION_DENIED", "player lacks StructureBuild"));
        }
        if node_id.trim().is_empty() {
            return Err(ElectricalError::new("INVALID_GRAPH", "empty node_id"));
        }
        Self::validate_m6_node_spec(build_id, &spec)?;
        if self.nodes.contains_key(node_id) {
            return Err(ElectricalError::new("DUPLICATE_NODE_ID", format!("node '{}' already exists", node_id)));
        }
        if matches!(spec, PowerNodeKind::Generator { .. }) {
            self.fuel_ledgers.insert(node_id.to_string(), FuelLedger::new(node_id, initial_coal));
            self.initial_coal_by_gen.insert(node_id.to_string(), initial_coal);
        }
        self.nodes.insert(
            node_id.to_string(),
            StarterNodeRecord {
                node_id: node_id.to_string(),
                build_id: build_id.to_string(),
                x_mm,
                y_mm,
                spec,
                breaker_closed: true,
            },
        );
        self.topology_revision = self.topology_revision.saturating_add(1);
        Ok(())
    }

    /// Rejects explicit M7 custom priority reassignment.
    pub fn set_custom_priority_m7_guard(
        &mut self,
        _node_id: &str,
        _custom_tier: u32,
    ) -> Result<(), ElectricalError> {
        Err(ElectricalError::new(
            "M7_POWER_FEATURE_DISALLOWED_IN_M6",
            "custom dynamic priority reassignment is deferred to M7",
        ))
    }

    /// Connects two M6 power nodes within starter radius (`<= 24_000 mm`) with ZERO gratuitous cable prerequisite.
    /// Enforces M6's single-generator-per-network boundary (rejects merging two generators into one component).
    pub fn connect_nodes(
        &mut self,
        player_id: &str,
        a: &str,
        b: &str,
        required_cable_item: Option<&str>,
    ) -> Result<(), ElectricalError> {
        if !self.permissions.check(player_id, Capability::StructureModify) {
            return Err(ElectricalError::new("PERMISSION_DENIED", "player lacks StructureModify"));
        }
        if let Some(cable) = required_cable_item {
            return Err(ElectricalError::new(
                "GRATUITOUS_CABLE_PREREQUISITE_REJECTED",
                format!("M6 starter topology forbids unsupported cable prerequisite '{}'", cable),
            ));
        }
        if a == b {
            return Err(ElectricalError::new("INVALID_GRAPH", "self-loop disallowed"));
        }
        let na = self.nodes.get(a).ok_or_else(|| ElectricalError::new("UNKNOWN_NODE", a))?;
        let nb = self.nodes.get(b).ok_or_else(|| ElectricalError::new("UNKNOWN_NODE", b))?;
        let dx = (na.x_mm as i128) - (nb.x_mm as i128);
        let dy = (na.y_mm as i128) - (nb.y_mm as i128);
        let max_r = MAX_STARTER_LINK_RANGE_MM as i128;
        if dx * dx + dy * dy > max_r * max_r {
            return Err(ElectricalError::new(
                "M7_REMOTE_NETWORK_DISALLOWED_IN_M6",
                "remote inter-zone power span exceeds M6 starter radius (deferred to M7)",
            ));
        }

        // Enforce single-generator-per-component scope in M6 (docs/02 §8.3, M6-012)
        let comp_a = Self::structural_component_of(&self.nodes, &self.edges, a);
        if !comp_a.contains(b) {
            let comp_b = Self::structural_component_of(&self.nodes, &self.edges, b);
            let total_gens = Self::count_generators_in(&self.nodes, &comp_a)
                + Self::count_generators_in(&self.nodes, &comp_b);
            if total_gens > 1 {
                return Err(ElectricalError::new(
                    "M7_MULTI_GENERATOR_COMPONENT_DISALLOWED_IN_M6",
                    "connecting multiple generators into one network component is deferred to M7",
                ));
            }
        }

        let edge = Self::canonical_edge(a, b);
        if self.edges.insert(edge) {
            self.topology_revision = self.topology_revision.saturating_add(1);
        }
        Ok(())
    }

    pub fn disconnect_nodes(&mut self, player_id: &str, a: &str, b: &str) -> Result<bool, ElectricalError> {
        if !self.permissions.check(player_id, Capability::StructureModify) {
            return Err(ElectricalError::new("PERMISSION_DENIED", "player lacks StructureModify"));
        }
        let edge = Self::canonical_edge(a, b);
        let removed = self.edges.remove(&edge);
        if removed {
            self.topology_revision = self.topology_revision.saturating_add(1);
        }
        Ok(removed)
    }

    /// Isolates or reconnects a node via its breaker without deleting structure ownership or fuel state.
    pub fn set_breaker(&mut self, player_id: &str, node_id: &str, closed: bool) -> Result<(), ElectricalError> {
        if !self.permissions.check(player_id, Capability::StructureModify) {
            return Err(ElectricalError::new("PERMISSION_DENIED", "player lacks StructureModify"));
        }
        let node = self
            .nodes
            .get_mut(node_id)
            .ok_or_else(|| ElectricalError::new("UNKNOWN_NODE", node_id))?;
        if node.breaker_closed != closed {
            node.breaker_closed = closed;
            self.topology_revision = self.topology_revision.saturating_add(1);
        }
        Ok(())
    }

    /// Computes exact burnable effective capacity in kW for a generator (ZERO free power, ZERO sub-ms deadlock):
    /// - If breaker is open -> `0 kW`.
    /// - If `remaining_fuel_mj > 0`: cap capacity to `min(capacity_kw, remaining_fuel_mj / 1_000)` so at least 1 ms
    ///   of load is always burnable down to 0 mJ (preventing residual dust from advertising infinite free power
    ///   or deadlocking coal rollover). Any unburnable dust `< MIN_CONSUMER_KW * 1_000 mJ` yields strictly `0 kW`.
    /// - If `remaining_fuel_mj == 0 && coal_stock > 0`: full `capacity_kw` (`10 kW`).
    /// - If `remaining_fuel_mj == 0 && coal_stock == 0`: strictly `0 kW`.
    pub fn effective_generator_kw(&self, gen_id: &str, rated_capacity_kw: u64) -> u64 {
        let breaker_closed = self.nodes.get(gen_id).map(|n| n.breaker_closed).unwrap_or(false);
        if !breaker_closed {
            return 0;
        }
        let Some(fl) = self.fuel_ledgers.get(gen_id) else {
            return 0;
        };
        if fl.generator.remaining_fuel_mj > 0 {
            let max_1ms_kw = (fl.generator.remaining_fuel_mj / 1_000).min(rated_capacity_kw as u128) as u64;
            if max_1ms_kw < MIN_CONSUMER_KW {
                0
            } else {
                max_1ms_kw
            }
        } else if fl.generator.coal_stock > 0 {
            rated_capacity_kw
        } else {
            0
        }
    }

    /// Builds an effective IF-04 `PowerGraph` where:
    /// - Open breakers disconnect a node's incident edges (true isolation).
    /// - Fuel-depleted / sub-minimum-dust / breaker-open generators map to `PowerNodeKind::Relay` (`0 kW`).
    fn build_effective_power_graph(&self) -> Result<PowerGraph, ElectricalError> {
        let mut g = PowerGraph::new();
        for rec in self.nodes.values() {
            let eff_spec = match rec.spec {
                PowerNodeKind::Generator { capacity_kw } => {
                    let eff_kw = self.effective_generator_kw(&rec.node_id, capacity_kw);
                    if eff_kw > 0 {
                        PowerNodeKind::Generator { capacity_kw: eff_kw }
                    } else {
                        PowerNodeKind::Relay
                    }
                }
                other => other,
            };
            g.add_node(PowerNode {
                id: rec.node_id.clone(),
                spec: eff_spec,
            })
            .map_err(|e| ElectricalError::new(&e.code, e.message))?;
        }
        for (a, b) in &self.edges {
            let a_closed = self.nodes.get(a).map(|n| n.breaker_closed).unwrap_or(false);
            let b_closed = self.nodes.get(b).map(|n| n.breaker_closed).unwrap_or(false);
            if a_closed && b_closed {
                g.add_edge(a, b)
                    .map_err(|e| ElectricalError::new(&e.code, e.message))?;
            }
        }
        Ok(g)
    }

    /// Verifies zero over-allocation, exact supplied sum, strict deterministic priority order, and PowerReason consistency.
    pub fn verify_no_priority_inversion(comp: &ComponentAllocation) -> bool {
        if comp.total_supplied_kw > comp.generation_kw {
            return false;
        }
        let sum_supplied: u64 = comp.consumers.iter().map(|c| c.supplied_kw).fold(0u64, u64::saturating_add);
        if sum_supplied != comp.total_supplied_kw {
            return false;
        }
        let mut sorted = comp.consumers.clone();
        sorted.sort_by(|a, b| a.priority_tier.cmp(&b.priority_tier).then_with(|| a.node_id.cmp(&b.node_id)));
        let mut remaining = comp.generation_kw;
        for c in &sorted {
            let (expected_kw, expected_reason) = if comp.generation_kw == 0 {
                (0, PowerReason::DisconnectedNoGenerator)
            } else if remaining >= c.demand_kw {
                remaining -= c.demand_kw;
                (c.demand_kw, PowerReason::SuppliedFull)
            } else {
                (0, PowerReason::StarvedPriorityShed)
            };
            if c.supplied_kw != expected_kw || c.reason != expected_reason {
                return false;
            }
        }
        true
    }

    /// Solves current electrical network deterministically via IF-04 `wf-power-core::allocate_component`.
    pub fn solve(&self) -> Result<GridSolveSummary, ElectricalError> {
        let mut g = self.build_effective_power_graph()?;
        let comps = g
            .ensure_components()
            .map_err(|e| ElectricalError::new(&e.code, e.message))?
            .to_vec();
        let mut out_comps = Vec::with_capacity(comps.len());
        let mut allocation_by_node = BTreeMap::new();
        let mut total_generation_kw = 0u64;
        let mut total_demand_kw = 0u64;
        let mut total_supplied_kw = 0u64;
        let mut never_over_allocated = true;
        let mut priority_invariant_holds = true;

        for comp in &comps {
            let alloc = allocate_component(&g, comp, SheddingPolicy::Priority);
            if alloc.total_supplied_kw > alloc.generation_kw {
                never_over_allocated = false;
            }
            if !Self::verify_no_priority_inversion(&alloc) {
                priority_invariant_holds = false;
            }
            total_generation_kw = total_generation_kw.saturating_add(alloc.generation_kw);
            total_demand_kw = total_demand_kw.saturating_add(alloc.total_demand_kw);
            total_supplied_kw = total_supplied_kw.saturating_add(alloc.total_supplied_kw);
            for c in &alloc.consumers {
                allocation_by_node.insert(c.node_id.clone(), c.clone());
            }
            out_comps.push(alloc);
        }

        Ok(GridSolveSummary {
            topology_revision: self.topology_revision,
            components: out_comps,
            total_generation_kw,
            total_demand_kw,
            total_supplied_kw,
            never_over_allocated,
            priority_invariant_holds,
            allocation_by_node,
        })
    }

    pub fn register_consumer_job(&mut self, gen_id: &str, consumer_id: &str) -> Result<(), ElectricalError> {
        let demand_kw = match self.nodes.get(consumer_id).map(|n| n.spec) {
            Some(PowerNodeKind::Consumer { demand_kw, .. }) => demand_kw,
            _ => return Err(ElectricalError::new("NOT_A_CONSUMER", consumer_id)),
        };
        let fl = self
            .fuel_ledgers
            .get_mut(gen_id)
            .ok_or_else(|| ElectricalError::new("UNKNOWN_GENERATOR", gen_id))?;
        fl.register_job(consumer_id, demand_kw);
        Ok(())
    }

    /// Steps generator `gen_id` by `dt_ms` against its currently connected component allocations.
    /// Zero free power: if effective capacity is 0 kW, returns `Ok(0)` with 0 job progress.
    /// Also guarantees `total_supplied_kw <= GENERATOR_KW` (enforced by single-generator-per-component invariant).
    pub fn step_generator_ms(
        &mut self,
        gen_id: &str,
        interval_id: u64,
        dt_ms: u64,
    ) -> Result<u128, ElectricalError> {
        let solve = self.solve()?;
        let mut g = self.build_effective_power_graph()?;
        let comps = g
            .ensure_components()
            .map_err(|e| ElectricalError::new(&e.code, e.message))?
            .to_vec();
        let Some(comp_nodes) = comps.iter().find(|c| c.iter().any(|id| id == gen_id)) else {
            return Err(ElectricalError::new("UNKNOWN_GENERATOR", gen_id));
        };
        let mut alloc_map: BTreeMap<String, u64> = BTreeMap::new();
        let mut sum_kw = 0u64;
        for nid in comp_nodes {
            if let Some(alloc) = solve.allocation_by_node.get(nid) {
                if alloc.supplied_kw > 0 {
                    sum_kw = sum_kw.saturating_add(alloc.supplied_kw);
                    alloc_map.insert(nid.clone(), alloc.supplied_kw);
                }
            }
        }
        if sum_kw > GENERATOR_KW {
            return Err(ElectricalError::new(
                "GENERATOR_RATED_CAP_EXCEEDED",
                format!("component load {} kW exceeds 10 kW generator cap", sum_kw),
            ));
        }
        let fl = self
            .fuel_ledgers
            .get_mut(gen_id)
            .ok_or_else(|| ElectricalError::new("UNKNOWN_GENERATOR", gen_id))?;
        fl.step_active_ms(interval_id, dt_ms, &alloc_map)
            .map_err(|e| ElectricalError::new(&e.code, e.message))
    }

    pub fn fuel_conserved_all(&self) -> bool {
        self.fuel_ledgers.iter().all(|(gid, fl)| {
            let init = *self.initial_coal_by_gen.get(gid).unwrap_or(&0);
            fl.invariant_conserved(init)
        })
    }

    /// Collision-free length-prefixed SHA-256 hashing EVERY map key, struct identity field,
    /// `schema_version`, `nodes`, `edges`, `fuel_ledgers`, and `initial_coal_by_gen`.
    pub fn compute_state_digest(
        schema_version: u32,
        topology_revision: u64,
        nodes: &BTreeMap<String, StarterNodeRecord>,
        edges: &BTreeSet<(String, String)>,
        fuel_ledgers: &BTreeMap<String, FuelLedger>,
        initial_coal_by_gen: &BTreeMap<String, u64>,
    ) -> String {
        let mut h = CanonicalHasher::new("wf-f008-electrical/1.1");
        h.write_u32(schema_version);
        h.write_u64(topology_revision);

        h.write_str("nodes");
        h.write_u64(nodes.len() as u64);
        for (map_key, rec) in nodes {
            h.write_str(map_key);
            h.write_str(&rec.node_id);
            h.write_str(&rec.build_id);
            h.write_i64(rec.x_mm);
            h.write_i64(rec.y_mm);
            h.write_bool(rec.breaker_closed);
            match rec.spec {
                PowerNodeKind::Generator { capacity_kw } => {
                    h.write_u32(1);
                    h.write_u64(capacity_kw);
                }
                PowerNodeKind::Relay => {
                    h.write_u32(2);
                }
                PowerNodeKind::Consumer { demand_kw, priority_tier } => {
                    h.write_u32(3);
                    h.write_u64(demand_kw);
                    h.write_u32(priority_tier);
                }
            }
        }

        h.write_str("edges");
        h.write_u64(edges.len() as u64);
        for (a, b) in edges {
            h.write_str(a);
            h.write_str(b);
        }

        h.write_str("initial_coal_by_gen");
        h.write_u64(initial_coal_by_gen.len() as u64);
        for (gid, init_coal) in initial_coal_by_gen {
            h.write_str(gid);
            h.write_u64(*init_coal);
        }

        h.write_str("fuel_ledgers");
        h.write_u64(fuel_ledgers.len() as u64);
        for (gid, fl) in fuel_ledgers {
            h.write_str(gid);
            h.write_str(&fl.generator.generator_id);
            h.write_u64(fl.generator.coal_stock);
            h.write_u64(fl.generator.coal_consumed_total);
            h.write_str(&fl.generator.remaining_fuel_mj.to_string());
            h.write_str(&fl.generator.total_energy_delivered_mj.to_string());
            h.write_u64(fl.elapsed_active_ms);
            h.write_u64(fl.generator.debited_intervals.len() as u64);
            for iv in &fl.generator.debited_intervals {
                h.write_u64(*iv);
            }
            h.write_u64(fl.jobs.len() as u64);
            for (jid, job) in &fl.jobs {
                h.write_str(jid);
                h.write_str(&job.job_id);
                h.write_u64(job.demand_kw);
                h.write_str(&job.progress_ms_scaled_num.to_string());
                h.write_u64(job.progress_ms_whole);
            }
        }
        h.finalize_hex()
    }

    pub fn electrical_sha256(&self) -> String {
        Self::compute_state_digest(
            1,
            self.topology_revision,
            &self.nodes,
            &self.edges,
            &self.fuel_ledgers,
            &self.initial_coal_by_gen,
        )
    }

    pub fn export_snapshot(&self) -> NetworkSnapshot {
        let digest_sha256 = self.electrical_sha256();
        NetworkSnapshot {
            schema_version: 1,
            topology_revision: self.topology_revision,
            nodes: self.nodes.clone(),
            edges: self.edges.clone(),
            fuel_ledgers: self.fuel_ledgers.clone(),
            initial_coal_by_gen: self.initial_coal_by_gen.clone(),
            digest_sha256,
        }
    }

    /// Strict fail-closed snapshot restoration: verifies schema, digest, map-key identity parity,
    /// generator/ledger/initial_coal key parity, M6 piece/span/single-generator invariants, and fuel conservation.
    pub fn restore_snapshot(
        permissions: PermissionRegistry,
        snap: &NetworkSnapshot,
    ) -> Result<Self, ElectricalError> {
        if snap.schema_version != 1 {
            return Err(ElectricalError::new("UNSUPPORTED_SCHEMA", "expected schema_version 1"));
        }
        let computed = Self::compute_state_digest(
            snap.schema_version,
            snap.topology_revision,
            &snap.nodes,
            &snap.edges,
            &snap.fuel_ledgers,
            &snap.initial_coal_by_gen,
        );
        if computed != snap.digest_sha256 {
            return Err(ElectricalError::new(
                "SNAPSHOT_DIGEST_MISMATCH",
                "persisted electrical snapshot failed digest verification",
            ));
        }

        // Structural & identity consistency checks
        let mut gen_ids = BTreeSet::new();
        for (k, rec) in &snap.nodes {
            if k != &rec.node_id || k.trim().is_empty() {
                return Err(ElectricalError::new("CORRUPT_NODE_KEY", "node map key does not match node_id"));
            }
            Self::validate_m6_node_spec(&rec.build_id, &rec.spec)?;
            if matches!(rec.spec, PowerNodeKind::Generator { .. }) {
                gen_ids.insert(k.clone());
            }
        }
        let ledger_ids: BTreeSet<String> = snap.fuel_ledgers.keys().cloned().collect();
        let init_ids: BTreeSet<String> = snap.initial_coal_by_gen.keys().cloned().collect();
        if gen_ids != ledger_ids || gen_ids != init_ids {
            return Err(ElectricalError::new(
                "CORRUPT_GENERATOR_LEDGER_SET",
                "generator node set, fuel_ledgers keys, and initial_coal_by_gen keys must match exactly",
            ));
        }
        for (gid, fl) in &snap.fuel_ledgers {
            if gid != &fl.generator.generator_id {
                return Err(ElectricalError::new("CORRUPT_GENERATOR_ID", "fuel ledger key != generator_id"));
            }
            for (jid, job) in &fl.jobs {
                if jid != &job.job_id {
                    return Err(ElectricalError::new("CORRUPT_JOB_ID", "job map key != job_id"));
                }
            }
        }
        let max_r = MAX_STARTER_LINK_RANGE_MM as i128;
        for (a, b) in &snap.edges {
            if a >= b {
                return Err(ElectricalError::new("NON_CANONICAL_EDGE", "edge must be canonical a < b"));
            }
            let na = snap.nodes.get(a).ok_or_else(|| ElectricalError::new("UNKNOWN_NODE", a))?;
            let nb = snap.nodes.get(b).ok_or_else(|| ElectricalError::new("UNKNOWN_NODE", b))?;
            let dx = (na.x_mm as i128) - (nb.x_mm as i128);
            let dy = (na.y_mm as i128) - (nb.y_mm as i128);
            if dx * dx + dy * dy > max_r * max_r {
                return Err(ElectricalError::new("M7_REMOTE_NETWORK_DISALLOWED_IN_M6", "snapshot edge exceeds starter radius"));
            }
        }
        for gid in &gen_ids {
            let comp = Self::structural_component_of(&snap.nodes, &snap.edges, gid);
            if Self::count_generators_in(&snap.nodes, &comp) > 1 {
                return Err(ElectricalError::new(
                    "M7_MULTI_GENERATOR_COMPONENT_DISALLOWED_IN_M6",
                    "snapshot contains multiple generators in one component",
                ));
            }
        }

        let restored = Self {
            permissions,
            topology_revision: snap.topology_revision,
            nodes: snap.nodes.clone(),
            edges: snap.edges.clone(),
            fuel_ledgers: snap.fuel_ledgers.clone(),
            initial_coal_by_gen: snap.initial_coal_by_gen.clone(),
        };
        if !restored.fuel_conserved_all() {
            return Err(ElectricalError::new(
                "FUEL_CONSERVATION_VIOLATION",
                "restored snapshot violates fuel conservation",
            ));
        }
        Ok(restored)
    }
}

pub fn coal_energy_mj_fixture() -> u128 {
    assert_eq!(COAL_RATED_POWER_W, GENERATOR_KW * 1_000);
    assert_eq!(COAL_ENERGY_MJ, (COAL_RATED_POWER_W as u128) * (COAL_CYCLE_MS as u128));
    COAL_ENERGY_MJ
}

pub fn is_priority_shed(reason: PowerReason) -> bool {
    reason == PowerReason::StarvedPriorityShed
}

#[cfg(test)]
mod tests {
    use super::*;
    use wf_authority_core::permissions::RoleTier;

    fn make_perms() -> PermissionRegistry {
        let mut p = PermissionRegistry::default();
        p.set_role("owner_1", RoleTier::Owner);
        p.set_role("intruder_1", RoleTier::Unauthorized);
        p
    }

    #[test]
    fn overload_priority_breaker_restart_and_snapshot_key_tamper_rejected() {
        let perms = make_perms();
        let mut net = StarterElectricalNetwork::new(perms.clone());
        net.add_node("owner_1", "gen.01", "build.generator", 0, 0, PowerNodeKind::Generator { capacity_kw: 10 }, 1).unwrap();
        net.add_node("owner_1", "node.01", "build.power_node", 4_000, 0, PowerNodeKind::Relay, 0).unwrap();
        net.add_node("owner_1", "ext.01", "build.extractor", 8_000, 0, PowerNodeKind::Consumer { demand_kw: 2, priority_tier: 1 }, 0).unwrap();
        net.add_node("owner_1", "asm.a", "build.assembler", 8_000, 2_000, PowerNodeKind::Consumer { demand_kw: 4, priority_tier: 2 }, 0).unwrap();
        net.add_node("owner_1", "asm.b", "build.assembler", 8_000, 4_000, PowerNodeKind::Consumer { demand_kw: 4, priority_tier: 2 }, 0).unwrap();
        net.add_node("owner_1", "asm.c", "build.assembler", 8_000, 6_000, PowerNodeKind::Consumer { demand_kw: 4, priority_tier: 3 }, 0).unwrap();

        // Gratuitous cable prerequisite rejected; M6 direct link succeeds without cable item!
        assert_eq!(
            net.connect_nodes("owner_1", "gen.01", "node.01", Some("item.insulated_hv_cable")).unwrap_err().code,
            "GRATUITOUS_CABLE_PREREQUISITE_REJECTED"
        );
        net.connect_nodes("owner_1", "gen.01", "node.01", None).unwrap();
        net.connect_nodes("owner_1", "node.01", "ext.01", None).unwrap();
        net.connect_nodes("owner_1", "node.01", "asm.a", None).unwrap();
        net.connect_nodes("owner_1", "node.01", "asm.b", None).unwrap();
        net.connect_nodes("owner_1", "node.01", "asm.c", None).unwrap();

        // Multi-generator component rejection (M7 deferred)
        net.add_node("owner_1", "gen.02", "build.generator", 2_000, 2_000, PowerNodeKind::Generator { capacity_kw: 10 }, 1).unwrap();
        assert_eq!(
            net.connect_nodes("owner_1", "gen.02", "node.01", None).unwrap_err().code,
            "M7_MULTI_GENERATOR_COMPONENT_DISALLOWED_IN_M6"
        );

        let s1 = net.solve().unwrap();
        assert!(s1.never_over_allocated && s1.priority_invariant_holds);
        assert_eq!(s1.allocation_by_node["asm.c"].reason, PowerReason::StarvedPriorityShed);

        // Burn 30s -> snapshot -> test key-rename & extra initial_coal_by_gen tamper rejection!
        net.register_consumer_job("gen.01", "ext.01").unwrap();
        assert_eq!(net.step_generator_ms("gen.01", 1, 30_000).unwrap(), 300_000_000);

        let snap = net.export_snapshot();
        // Tamper 1: rename node map key "asm.b" -> "asm.b_tampered" (preserving sort order and rec.node_id)
        let mut bad_key_snap = snap.clone();
        let rec_b = bad_key_snap.nodes.remove("asm.b").unwrap();
        bad_key_snap.nodes.insert("asm.b_tampered".to_string(), rec_b);
        assert_eq!(
            StarterElectricalNetwork::restore_snapshot(perms.clone(), &bad_key_snap).unwrap_err().code,
            "SNAPSHOT_DIGEST_MISMATCH"
        );
        // Even if an attacker recomputes digest with mismatched key != node_id, structural guard rejects CORRUPT_NODE_KEY!
        bad_key_snap.digest_sha256 = StarterElectricalNetwork::compute_state_digest(
            bad_key_snap.schema_version,
            bad_key_snap.topology_revision,
            &bad_key_snap.nodes,
            &bad_key_snap.edges,
            &bad_key_snap.fuel_ledgers,
            &bad_key_snap.initial_coal_by_gen,
        );
        assert_eq!(
            StarterElectricalNetwork::restore_snapshot(perms.clone(), &bad_key_snap).unwrap_err().code,
            "CORRUPT_NODE_KEY"
        );

        // Tamper 2: inject extra entry in initial_coal_by_gen -> SNAPSHOT_DIGEST_MISMATCH!
        let mut bad_init = snap.clone();
        bad_init.initial_coal_by_gen.insert("ghost.gen".to_string(), 99);
        assert_eq!(
            StarterElectricalNetwork::restore_snapshot(perms.clone(), &bad_init).unwrap_err().code,
            "SNAPSHOT_DIGEST_MISMATCH"
        );

        let restored = StarterElectricalNetwork::restore_snapshot(perms, &snap).unwrap();
        assert_eq!(restored.electrical_sha256(), net.electrical_sha256());
    }

    #[test]
    fn mixed_load_residual_fuel_drains_cleanly_zero_free_power_and_zero_coal_deadlock() {
        let perms = make_perms();
        let mut net = StarterElectricalNetwork::new(perms);
        net.add_node("owner_1", "gen.01", "build.generator", 0, 0, PowerNodeKind::Generator { capacity_kw: 10 }, 1).unwrap();
        net.add_node("owner_1", "ext.01", "build.extractor", 2_000, 0, PowerNodeKind::Consumer { demand_kw: 2, priority_tier: 1 }, 0).unwrap();
        net.add_node("owner_1", "asm.a", "build.assembler", 4_000, 0, PowerNodeKind::Consumer { demand_kw: 4, priority_tier: 2 }, 0).unwrap();
        net.add_node("owner_1", "asm.b", "build.assembler", 6_000, 0, PowerNodeKind::Consumer { demand_kw: 4, priority_tier: 2 }, 0).unwrap();
        net.connect_nodes("owner_1", "gen.01", "ext.01", None).unwrap();
        net.connect_nodes("owner_1", "gen.01", "asm.a", None).unwrap();
        net.register_consumer_job("gen.01", "ext.01").unwrap();
        net.register_consumer_job("gen.01", "asm.a").unwrap();
        net.register_consumer_job("gen.01", "asm.b").unwrap();

        // Exact auditor counterexample: 1 ms at 6 kW leaves 599_994_000 mJ; then 60_000 ms at 10 kW leaves 4_000 mJ!
        assert_eq!(net.step_generator_ms("gen.01", 1, 1).unwrap(), 6_000);
        net.connect_nodes("owner_1", "gen.01", "asm.b", None).unwrap();
        assert_eq!(net.step_generator_ms("gen.01", 2, 60_000).unwrap(), 599_990_000);
        assert_eq!(net.fuel_ledgers["gen.01"].generator.remaining_fuel_mj, 4_000);

        // Effective capacity caps at 4 kW (NOT 10 kW!) -> drains remaining 4_000 mJ cleanly in 2 ms at 2 kW (ext.01)!
        let s_tail = net.solve().unwrap();
        assert_eq!(s_tail.total_generation_kw, 4);
        assert_eq!(s_tail.total_supplied_kw, 2); // ext.01 (2 kW); asm.a (4 kW) cannot fit in remaining 2 kW
        assert_eq!(net.step_generator_ms("gen.01", 3, 2).unwrap(), 4_000);
        assert_eq!(net.fuel_ledgers["gen.01"].generator.remaining_fuel_mj, 0);

        // Once depleted -> strictly 0 kW and 0 mJ (ZERO free power!)
        let s_empty = net.solve().unwrap();
        assert_eq!(s_empty.total_generation_kw, 0);
        assert_eq!(s_empty.total_supplied_kw, 0);
        assert_eq!(net.step_generator_ms("gen.01", 4, 10_000).unwrap(), 0);
        assert!(net.fuel_conserved_all());

        // Sub-minimum dust (< 2_000 mJ, e.g., 1_000 mJ) also yields strictly 0 kW in solve()!
        net.fuel_ledgers.get_mut("gen.01").unwrap().generator.remaining_fuel_mj = 1_000;
        let s_dust = net.solve().unwrap();
        assert_eq!(s_dust.total_generation_kw, 0);
        assert_eq!(s_dust.total_supplied_kw, 0);
    }
}
