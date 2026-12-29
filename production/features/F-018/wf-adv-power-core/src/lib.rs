use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub const BATTERY_CAPACITY_WS: u64 = 36_000_000; // 10 kWh = 10_000 Wh * 3600 s
pub const BATTERY_MAX_RATE_W: u64 = 4_000;       // 4 kW charge or discharge max
pub const WIND_MAX_OUTPUT_W: u64 = 12_000;       // 0..=12 kW
pub const ROUND_TRIP_EFFICIENCY_PCT: u64 = 90;   // 90% round-trip (10% explicit loss on charge)
pub const MAX_LIGHT_DEMAND_W: u64 = 4_000;
pub const MAX_CONSUMER_DEMAND_W: u64 = 100_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum PowerMedium {
    ElectricalWire,
    SolidItem,
    FluidPipe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum LoadPriority {
    Critical = 1,
    Standard = 2,
    Optional = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum BatteryMode {
    Idle,
    Charging,
    Discharging,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum PowerNodeKind {
    Substation,
    Battery,
    WindGenerator,
    Switch,
    Light,
    ConsumerLoad,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PowerNode {
    pub node_id: u64,
    pub spec_id: String,
    pub kind: PowerNodeKind,
    pub owner_id: String,
    pub priority: LoadPriority,
    pub rated_demand_w: u64,
    pub allocated_w: u64,
    pub switch_closed: bool,
    pub stored_ws: u64,
    pub battery_mode: BatteryMode,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdempotencyEntry {
    pub payload_fingerprint: String,
    pub result_code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PowerGridWorld {
    pub schema_version: u32,
    pub topology_revision: u64,
    pub tick_s: u64,
    pub next_node_id: u64,
    pub wind_output_w: u64,
    pub nodes: BTreeMap<u64, PowerNode>,
    pub removed_node_ids: BTreeSet<u64>,
    pub edges: BTreeSet<(u64, u64)>,
    pub applied_requests: BTreeMap<String, IdempotencyEntry>,
    pub total_generated_ws: u128,
    pub total_consumed_ws: u128,
    pub total_round_trip_loss_ws: u128,
    pub simultaneous_charge_discharge_violations: u64,
    pub over_allocation_violations: u64,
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
    pub fn push_u128(&mut self, v: u128) {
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

/// Canonical F-018 item build costs mirrored verbatim from `planning/industrial-catalog.v0.1.json`.
pub fn f018_catalog_costs() -> BTreeMap<&'static str, BTreeMap<&'static str, u64>> {
    let mut m: BTreeMap<&'static str, BTreeMap<&'static str, u64>> = BTreeMap::new();
    m.insert(
        "machine.substation",
        BTreeMap::from([
            ("material.steel_ingot", 4),
            ("component.wire", 8),
            ("component.basic_circuit", 2),
        ]),
    );
    m.insert(
        "machine.battery",
        BTreeMap::from([
            ("material.steel_ingot", 4),
            ("material.copper_ingot", 4),
            ("component.basic_circuit", 2),
            ("component.wire", 4),
        ]),
    );
    m.insert(
        "machine.wind_generator",
        BTreeMap::from([
            ("material.steel_ingot", 10),
            ("component.motor", 2),
            ("component.wire", 6),
            ("component.machine_frame", 2),
        ]),
    );
    m.insert(
        "build.switch",
        BTreeMap::from([("material.steel_ingot", 1), ("component.wire", 2)]),
    );
    m.insert(
        "build.light",
        BTreeMap::from([("material.glass", 1), ("component.wire", 2)]),
    );
    m
}

/// Canonical F-018 machine `(max_demand_kw, max_generation_kw)` ratings from `industrial-catalog.v0.1.json`.
pub fn f018_machine_power_ratings_kw() -> BTreeMap<&'static str, (u64, u64)> {
    BTreeMap::from([
        ("machine.substation", (0, 0)),
        ("machine.battery", (0, 0)),
        ("machine.wind_generator", (0, 12)),
    ])
}

fn is_trimmed_non_empty(s: &str) -> bool {
    !s.is_empty() && s == s.trim()
}

pub fn validate_node_spec(spec_id: &str, kind: PowerNodeKind, rated_demand_w: u64) -> Result<(), String> {
    if !is_trimmed_non_empty(spec_id) {
        return Err("EMPTY_SPEC_ID".to_string());
    }
    if spec_id == "machine.rail_station"
        || spec_id == "machine.controller"
        || spec_id == "build.alarm"
        || spec_id == "build.claim_marker"
        || spec_id == "build.sensor_block"
        || spec_id.starts_with("rail.")
        || spec_id.contains("rail")
        || spec_id.contains("claim")
        || spec_id.contains("alarm")
        || spec_id.contains("siege")
    {
        return Err("OUT_OF_M7_SCOPE".to_string());
    }
    match kind {
        PowerNodeKind::Substation => {
            if spec_id != "machine.substation" || rated_demand_w != 0 {
                return Err("SPEC_KIND_OR_DEMAND_MISMATCH".to_string());
            }
        }
        PowerNodeKind::Battery => {
            if spec_id != "machine.battery" || rated_demand_w != 0 {
                return Err("SPEC_KIND_OR_DEMAND_MISMATCH".to_string());
            }
        }
        PowerNodeKind::WindGenerator => {
            if spec_id != "machine.wind_generator" || rated_demand_w != 0 {
                return Err("SPEC_KIND_OR_DEMAND_MISMATCH".to_string());
            }
        }
        PowerNodeKind::Switch => {
            if spec_id != "build.switch" || rated_demand_w != 0 {
                return Err("SPEC_KIND_OR_DEMAND_MISMATCH".to_string());
            }
        }
        PowerNodeKind::Light => {
            if spec_id != "build.light" || rated_demand_w == 0 || rated_demand_w > MAX_LIGHT_DEMAND_W {
                return Err("SPEC_KIND_OR_DEMAND_MISMATCH".to_string());
            }
        }
        PowerNodeKind::ConsumerLoad => {
            let reserved_f018 = matches!(
                spec_id,
                "machine.substation" | "machine.battery" | "machine.wind_generator" | "build.switch" | "build.light"
            );
            let valid_suffix = spec_id
                .strip_prefix("machine.")
                .map(|suf| !suf.is_empty() && suf.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
                .unwrap_or(false);
            if reserved_f018 || !valid_suffix || rated_demand_w == 0 || rated_demand_w > MAX_CONSUMER_DEMAND_W {
                return Err("SPEC_KIND_OR_DEMAND_MISMATCH".to_string());
            }
        }
    }
    Ok(())
}

impl PowerGridWorld {
    pub fn new() -> Self {
        Self {
            schema_version: 1,
            topology_revision: 1,
            tick_s: 0,
            next_node_id: 1,
            wind_output_w: 0,
            nodes: BTreeMap::new(),
            removed_node_ids: BTreeSet::new(),
            edges: BTreeSet::new(),
            applied_requests: BTreeMap::new(),
            total_generated_ws: 0,
            total_consumed_ws: 0,
            total_round_trip_loss_ws: 0,
            simultaneous_charge_discharge_violations: 0,
            over_allocation_violations: 0,
        }
    }

    /// Clears transient per-step allocations on topology or generation changes (R-079 recompute semantics)
    /// so merged or isolated islands never carry stale phantom power or conflicting charge/discharge states.
    fn clear_transient_allocations(&mut self) {
        for n in self.nodes.values_mut() {
            n.allocated_w = 0;
            n.battery_mode = BatteryMode::Idle;
        }
    }

    pub fn add_node(
        &mut self,
        actor: &str,
        spec_id: &str,
        kind: PowerNodeKind,
        priority: LoadPriority,
        rated_demand_w: u64,
    ) -> Result<u64, String> {
        if !is_trimmed_non_empty(actor) {
            return Err("EMPTY_ACTOR".to_string());
        }
        validate_node_spec(spec_id, kind, rated_demand_w)?;
        let nid = self.next_node_id;
        let next_nid = self.next_node_id.checked_add(1).ok_or_else(|| "NODE_ID_OVERFLOW".to_string())?;
        let next_rev = self.topology_revision.checked_add(1).ok_or_else(|| "REVISION_OVERFLOW".to_string())?;
        self.next_node_id = next_nid;
        self.topology_revision = next_rev;
        self.nodes.insert(
            nid,
            PowerNode {
                node_id: nid,
                spec_id: spec_id.to_string(),
                kind,
                owner_id: actor.to_string(),
                priority,
                rated_demand_w,
                allocated_w: 0,
                switch_closed: true,
                stored_ws: 0,
                battery_mode: BatteryMode::Idle,
            },
        );
        Ok(nid)
    }

    pub fn connect(&mut self, actor: &str, a: u64, b: u64, med_a: PowerMedium, med_b: PowerMedium) -> Result<(), String> {
        if !is_trimmed_non_empty(actor) {
            return Err("EMPTY_ACTOR".to_string());
        }
        if med_a != PowerMedium::ElectricalWire || med_b != PowerMedium::ElectricalWire {
            return Err("INCOMPATIBLE_PORT_TYPE".to_string());
        }
        if a == b {
            return Err("INVALID_POWER_EDGE".to_string());
        }
        let na = self.nodes.get(&a).ok_or_else(|| "INVALID_POWER_EDGE".to_string())?;
        let nb = self.nodes.get(&b).ok_or_else(|| "INVALID_POWER_EDGE".to_string())?;
        if na.owner_id != actor || nb.owner_id != actor {
            return Err("UNAUTHORIZED_CONNECT".to_string());
        }
        let edge = if a < b { (a, b) } else { (b, a) };
        if self.edges.contains(&edge) {
            return Ok(());
        }
        let next_rev = self.topology_revision.checked_add(1).ok_or_else(|| "REVISION_OVERFLOW".to_string())?;
        self.edges.insert(edge);
        self.topology_revision = next_rev;
        self.clear_transient_allocations();
        Ok(())
    }

    /// Idempotent authorized node removal (e.g., `build.switch/remove`, `build.light/remove`, battery dismantle).
    /// Explicitly accounts any remaining stored battery energy as safe discharge loss to preserve exact conservation.
    pub fn remove_node(&mut self, request_id: &str, actor: &str, node_id: u64) -> Result<(), String> {
        if !is_trimmed_non_empty(request_id) {
            return Err("EMPTY_REQUEST_ID".to_string());
        }
        if !is_trimmed_non_empty(actor) {
            return Err("EMPTY_ACTOR".to_string());
        }
        let mut h = CanonicalHasher::new("remove_power_node");
        h.push_str(actor);
        h.push_u64(node_id);
        let fp = h.finish_hex();
        if let Some(prev) = self.applied_requests.get(request_id) {
            if prev.payload_fingerprint == fp {
                return Ok(());
            }
            return Err("IDEMPOTENCY_CONFLICT".to_string());
        }
        if self.removed_node_ids.contains(&node_id) {
            return Err("NODE_ALREADY_REMOVED".to_string());
        }
        let node = self.nodes.get(&node_id).ok_or_else(|| "UNKNOWN_NODE".to_string())?.clone();
        if node.owner_id != actor {
            return Err("UNAUTHORIZED_REMOVE".to_string());
        }
        let next_loss = self
            .total_round_trip_loss_ws
            .checked_add(node.stored_ws as u128)
            .ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
        let next_rev = self.topology_revision.checked_add(1).ok_or_else(|| "REVISION_OVERFLOW".to_string())?;
        self.nodes.remove(&node_id);
        self.removed_node_ids.insert(node_id);
        self.edges.retain(|&(u, v)| u != node_id && v != node_id);
        self.total_round_trip_loss_ws = next_loss;
        self.topology_revision = next_rev;
        self.clear_transient_allocations();
        self.applied_requests.insert(
            request_id.to_string(),
            IdempotencyEntry {
                payload_fingerprint: fp,
                result_code: "REMOVED".to_string(),
            },
        );
        Ok(())
    }

    pub fn set_switch(&mut self, actor: &str, switch_id: u64, closed: bool) -> Result<(), String> {
        if !is_trimmed_non_empty(actor) {
            return Err("EMPTY_ACTOR".to_string());
        }
        let (kind, owner_id, cur_closed) = {
            let n = self.nodes.get(&switch_id).ok_or_else(|| "UNKNOWN_SWITCH".to_string())?;
            (n.kind, n.owner_id.clone(), n.switch_closed)
        };
        if kind != PowerNodeKind::Switch {
            return Err("NOT_A_SWITCH".to_string());
        }
        if owner_id != actor {
            return Err("UNAUTHORIZED_SWITCH".to_string());
        }
        if cur_closed != closed {
            let next_rev = self.topology_revision.checked_add(1).ok_or_else(|| "REVISION_OVERFLOW".to_string())?;
            if let Some(n) = self.nodes.get_mut(&switch_id) {
                n.switch_closed = closed;
            }
            self.topology_revision = next_rev;
            self.clear_transient_allocations();
        }
        Ok(())
    }

    pub fn set_wind_output_w(&mut self, watts: u64) -> Result<(), String> {
        if watts > WIND_MAX_OUTPUT_W {
            return Err("WIND_EXCEEDS_12KW_CAP".to_string());
        }
        if self.wind_output_w != watts {
            self.wind_output_w = watts;
            self.clear_transient_allocations();
        }
        Ok(())
    }

    fn connected_islands(&self) -> Vec<Vec<u64>> {
        let mut visited = BTreeSet::new();
        let mut islands = Vec::new();
        let all_ids: Vec<u64> = self.nodes.keys().copied().collect();
        for start in all_ids {
            if visited.contains(&start) {
                continue;
            }
            let Some(sn) = self.nodes.get(&start) else { continue };
            if sn.kind == PowerNodeKind::Switch && !sn.switch_closed {
                visited.insert(start);
                islands.push(vec![start]);
                continue;
            }
            let mut q = VecDeque::new();
            let mut comp = Vec::new();
            visited.insert(start);
            q.push_back(start);
            while let Some(curr) = q.pop_front() {
                comp.push(curr);
                for &(u, v) in &self.edges {
                    let nbr = if u == curr {
                        Some(v)
                    } else if v == curr {
                        Some(u)
                    } else {
                        None
                    };
                    if let Some(nb) = nbr {
                        if let Some(nb_node) = self.nodes.get(&nb) {
                            if nb_node.kind == PowerNodeKind::Switch && !nb_node.switch_closed {
                                continue;
                            }
                            if visited.insert(nb) {
                                q.push_back(nb);
                            }
                        }
                    }
                }
            }
            comp.sort();
            islands.push(comp);
        }
        islands
    }

    /// Deterministic integer solver over each isolated electrical island for `dt_s` seconds.
    /// Executes atomically on a staged clone so any arithmetic overflow leaves `self` untouched.
    pub fn step_seconds(&mut self, dt_s: u64) -> Result<(), String> {
        if dt_s == 0 {
            return Ok(());
        }
        let mut trial = self.clone();
        trial.tick_s = trial.tick_s.checked_add(dt_s).ok_or_else(|| "TICK_OVERFLOW".to_string())?;
        trial.clear_transient_allocations();
        let dt_u128 = dt_s as u128;
        let islands = trial.connected_islands();
        for comp in islands {
            let mut gen_w: u128 = 0;
            let mut batteries: Vec<u64> = Vec::new();
            let mut loads: Vec<(LoadPriority, u64, u64)> = Vec::new();
            for &nid in &comp {
                if let Some(n) = trial.nodes.get(&nid) {
                    match n.kind {
                        PowerNodeKind::WindGenerator => {
                            gen_w = gen_w
                                .checked_add(trial.wind_output_w as u128)
                                .ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
                        }
                        PowerNodeKind::Battery => batteries.push(nid),
                        PowerNodeKind::ConsumerLoad | PowerNodeKind::Light => {
                            if n.rated_demand_w > 0 {
                                loads.push((n.priority, nid, n.rated_demand_w));
                            }
                        }
                        _ => {}
                    }
                }
            }
            loads.sort();

            let total_demand_w: u128 = loads
                .iter()
                .try_fold(0u128, |acc, x| acc.checked_add(x.2 as u128))
                .ok_or_else(|| "DEMAND_OVERFLOW".to_string())?;

            if gen_w >= total_demand_w {
                for &(_, nid, dem) in &loads {
                    if let Some(n) = trial.nodes.get_mut(&nid) {
                        n.allocated_w = dem;
                    }
                }
                let mut surplus_w = gen_w - total_demand_w;
                let mut used_charge_w: u128 = 0;
                for &bid in &batteries {
                    if surplus_w == 0 {
                        break;
                    }
                    if let Some(b) = trial.nodes.get_mut(&bid) {
                        let headroom_ws = BATTERY_CAPACITY_WS.saturating_sub(b.stored_ws);
                        let denom_u128 = (ROUND_TRIP_EFFICIENCY_PCT as u128)
                            .checked_mul(dt_u128)
                            .ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
                        let numer_u128 = (headroom_ws as u128)
                            .checked_mul(100)
                            .ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
                        let max_in_by_cap_w = (numer_u128 / denom_u128).min(BATTERY_MAX_RATE_W as u128);
                        let charge_w_u128 = surplus_w.min(BATTERY_MAX_RATE_W as u128).min(max_in_by_cap_w);
                        if charge_w_u128 > 0 {
                            let in_ws = charge_w_u128
                                .checked_mul(dt_u128)
                                .ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
                            let stored_add_ws = in_ws
                                .checked_mul(ROUND_TRIP_EFFICIENCY_PCT as u128)
                                .ok_or_else(|| "ENERGY_OVERFLOW".to_string())?
                                / 100;
                            if stored_add_ws > 0 {
                                let stored_add_u64 = u64::try_from(stored_add_ws).map_err(|_| "ENERGY_OVERFLOW".to_string())?;
                                let new_stored = b.stored_ws.checked_add(stored_add_u64).ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
                                if new_stored > BATTERY_CAPACITY_WS {
                                    return Err("BATTERY_OVERCHARGE_GUARD".to_string());
                                }
                                let loss_ws = in_ws - stored_add_ws;
                                let next_loss = trial
                                    .total_round_trip_loss_ws
                                    .checked_add(loss_ws)
                                    .ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
                                b.stored_ws = new_stored;
                                b.battery_mode = BatteryMode::Charging;
                                b.allocated_w = charge_w_u128 as u64;
                                trial.total_round_trip_loss_ws = next_loss;
                                surplus_w -= charge_w_u128;
                                used_charge_w = used_charge_w
                                    .checked_add(charge_w_u128)
                                    .ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
                            }
                        }
                    }
                }
                let actual_gen_used_w = total_demand_w
                    .checked_add(used_charge_w)
                    .ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
                let gen_ws = actual_gen_used_w
                    .checked_mul(dt_u128)
                    .ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
                let cons_ws = total_demand_w
                    .checked_mul(dt_u128)
                    .ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
                trial.total_generated_ws = trial
                    .total_generated_ws
                    .checked_add(gen_ws)
                    .ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
                trial.total_consumed_ws = trial
                    .total_consumed_ws
                    .checked_add(cons_ws)
                    .ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
            } else {
                let mut deficit_w = total_demand_w - gen_w;
                let mut discharged_total_w: u128 = 0;
                for &bid in &batteries {
                    if deficit_w == 0 {
                        break;
                    }
                    if let Some(b) = trial.nodes.get_mut(&bid) {
                        let max_by_stored_w = (b.stored_ws / dt_s) as u128;
                        let dis_w_u128 = deficit_w.min(BATTERY_MAX_RATE_W as u128).min(max_by_stored_w);
                        if dis_w_u128 > 0 {
                            let dis_ws = dis_w_u128
                                .checked_mul(dt_u128)
                                .ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
                            let dis_ws_u64 = u64::try_from(dis_ws).map_err(|_| "ENERGY_OVERFLOW".to_string())?;
                            b.stored_ws = b.stored_ws.checked_sub(dis_ws_u64).ok_or_else(|| "NEGATIVE_BATTERY_ENERGY".to_string())?;
                            b.battery_mode = BatteryMode::Discharging;
                            b.allocated_w = dis_w_u128 as u64;
                            deficit_w -= dis_w_u128;
                            discharged_total_w = discharged_total_w
                                .checked_add(dis_w_u128)
                                .ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
                        }
                    }
                }
                let available_w = gen_w
                    .checked_add(discharged_total_w)
                    .ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
                let mut rem_w = available_w;
                let mut served_w: u128 = 0;
                let mut shed_tier: Option<LoadPriority> = None;
                for &(prio, nid, dem) in &loads {
                    if let Some(st) = shed_tier {
                        if prio > st {
                            continue;
                        }
                    }
                    let dem_u128 = dem as u128;
                    if rem_w >= dem_u128 {
                        if let Some(n) = trial.nodes.get_mut(&nid) {
                            n.allocated_w = dem;
                        }
                        rem_w -= dem_u128;
                        served_w = served_w.checked_add(dem_u128).ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
                    } else if shed_tier.is_none() {
                        shed_tier = Some(prio);
                    }
                }
                if served_w > available_w {
                    trial.over_allocation_violations = trial.over_allocation_violations.saturating_add(1);
                }
                let mut rem_refund = (available_w - served_w).min(discharged_total_w);
                if rem_refund > 0 {
                    for &nid in &comp {
                        if rem_refund == 0 {
                            break;
                        }
                        if let Some(b) = trial.nodes.get_mut(&nid) {
                            if b.kind == PowerNodeKind::Battery && b.battery_mode == BatteryMode::Discharging && b.allocated_w > 0 {
                                let take = rem_refund.min(b.allocated_w as u128);
                                let take_ws = take
                                    .checked_mul(dt_u128)
                                    .ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
                                let take_ws_u64 = u64::try_from(take_ws).map_err(|_| "ENERGY_OVERFLOW".to_string())?;
                                let refunded = b.stored_ws.checked_add(take_ws_u64).ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
                                if refunded > BATTERY_CAPACITY_WS {
                                    return Err("BATTERY_OVERCHARGE_GUARD".to_string());
                                }
                                b.stored_ws = refunded;
                                b.allocated_w -= take as u64;
                                if b.allocated_w == 0 {
                                    b.battery_mode = BatteryMode::Idle;
                                }
                                rem_refund -= take;
                            }
                        }
                    }
                }
                let gen_used_ws = gen_w
                    .min(served_w)
                    .checked_mul(dt_u128)
                    .ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
                let cons_ws = served_w
                    .checked_mul(dt_u128)
                    .ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
                trial.total_generated_ws = trial
                    .total_generated_ws
                    .checked_add(gen_used_ws)
                    .ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
                trial.total_consumed_ws = trial
                    .total_consumed_ws
                    .checked_add(cons_ws)
                    .ok_or_else(|| "ENERGY_OVERFLOW".to_string())?;
            }

            let mut has_charging = false;
            let mut has_discharging = false;
            for &bid in &batteries {
                if let Some(b) = trial.nodes.get(&bid) {
                    if b.battery_mode == BatteryMode::Charging {
                        has_charging = true;
                    } else if b.battery_mode == BatteryMode::Discharging {
                        has_discharging = true;
                    }
                }
            }
            if has_charging && has_discharging {
                trial.simultaneous_charge_discharge_violations = trial.simultaneous_charge_discharge_violations.saturating_add(1);
            }
        }
        *self = trial;
        Ok(())
    }

    pub fn try_total_battery_stored_ws(&self) -> Option<u128> {
        self.nodes
            .values()
            .filter(|n| n.kind == PowerNodeKind::Battery)
            .try_fold(0u128, |acc, n| acc.checked_add(n.stored_ws as u128))
    }

    pub fn total_battery_stored_ws(&self) -> u128 {
        self.try_total_battery_stored_ws().unwrap_or(u128::MAX)
    }

    pub fn energy_conserved(&self) -> bool {
        let Some(stored) = self.try_total_battery_stored_ws() else {
            return false;
        };
        let Some(rhs) = self
            .total_consumed_ws
            .checked_add(stored)
            .and_then(|v| v.checked_add(self.total_round_trip_loss_ws))
        else {
            return false;
        };
        self.total_generated_ws == rhs
    }

    pub fn canonical_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-adv-power-core:v1");
        h.push_u64(self.schema_version as u64);
        h.push_u64(self.topology_revision);
        h.push_u64(self.tick_s);
        h.push_u64(self.next_node_id);
        h.push_u64(self.wind_output_w);
        h.push_u128(self.total_generated_ws);
        h.push_u128(self.total_consumed_ws);
        h.push_u128(self.total_round_trip_loss_ws);
        h.push_u64(self.simultaneous_charge_discharge_violations);
        h.push_u64(self.over_allocation_violations);
        h.push_u64(self.nodes.len() as u64);
        for (&nid, n) in &self.nodes {
            h.push_u64(nid);
            h.push_u64(n.node_id);
            h.push_str(&n.spec_id);
            h.push_u64(match n.kind {
                PowerNodeKind::Substation => 1,
                PowerNodeKind::Battery => 2,
                PowerNodeKind::WindGenerator => 3,
                PowerNodeKind::Switch => 4,
                PowerNodeKind::Light => 5,
                PowerNodeKind::ConsumerLoad => 6,
            });
            h.push_str(&n.owner_id);
            h.push_u64(n.priority as u64);
            h.push_u64(n.rated_demand_w);
            h.push_u64(n.allocated_w);
            h.push_bool(n.switch_closed);
            h.push_u64(n.stored_ws);
            h.push_u64(match n.battery_mode {
                BatteryMode::Idle => 0,
                BatteryMode::Charging => 1,
                BatteryMode::Discharging => 2,
            });
        }
        h.push_u64(self.removed_node_ids.len() as u64);
        for &rid in &self.removed_node_ids {
            h.push_u64(rid);
        }
        h.push_u64(self.edges.len() as u64);
        for &(a, b) in &self.edges {
            h.push_u64(a);
            h.push_u64(b);
        }
        h.push_u64(self.applied_requests.len() as u64);
        for (req_id, ie) in &self.applied_requests {
            h.push_str(req_id);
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
        if w.topology_revision == 0 {
            return Err("CORRUPT_TOPOLOGY_REVISION".to_string());
        }
        if w.next_node_id == 0 || w.wind_output_w > WIND_MAX_OUTPUT_W {
            return Err("CORRUPT_POWER_WORLD".to_string());
        }
        if w.simultaneous_charge_discharge_violations > 0 || w.over_allocation_violations > 0 {
            return Err("CORRUPT_VIOLATION_COUNTERS".to_string());
        }
        for (&nid, n) in &w.nodes {
            if nid == 0
                || n.node_id != nid
                || nid >= w.next_node_id
                || !is_trimmed_non_empty(&n.owner_id)
                || n.stored_ws > BATTERY_CAPACITY_WS
            {
                return Err(format!("CORRUPT_POWER_NODE:{nid}"));
            }
            validate_node_spec(&n.spec_id, n.kind, n.rated_demand_w)?;
            if n.kind != PowerNodeKind::Switch && !n.switch_closed {
                return Err(format!("CORRUPT_NON_SWITCH_STATE:{nid}"));
            }
            if n.kind != PowerNodeKind::Battery && (n.stored_ws > 0 || n.battery_mode != BatteryMode::Idle) {
                return Err(format!("CORRUPT_NON_BATTERY_STATE:{nid}"));
            }
            match n.kind {
                PowerNodeKind::Substation | PowerNodeKind::WindGenerator | PowerNodeKind::Switch => {
                    if n.allocated_w > 0 {
                        return Err(format!("CORRUPT_NON_CONSUMER_ALLOCATION:{nid}"));
                    }
                }
                PowerNodeKind::Battery => {
                    if n.allocated_w > BATTERY_MAX_RATE_W {
                        return Err(format!("CORRUPT_BATTERY_RATE:{nid}"));
                    }
                    if (n.battery_mode == BatteryMode::Idle && n.allocated_w > 0)
                        || (n.battery_mode != BatteryMode::Idle && n.allocated_w == 0)
                    {
                        return Err(format!("CORRUPT_BATTERY_MODE:{nid}"));
                    }
                }
                PowerNodeKind::ConsumerLoad | PowerNodeKind::Light => {
                    if n.allocated_w > n.rated_demand_w {
                        return Err(format!("CORRUPT_OVER_ALLOCATION:{nid}"));
                    }
                }
            }
        }
        for &rid in &w.removed_node_ids {
            if rid == 0 || rid >= w.next_node_id || w.nodes.contains_key(&rid) {
                return Err(format!("CORRUPT_REMOVED_NODE:{rid}"));
            }
        }
        for &(a, b) in &w.edges {
            if a >= b {
                return Err("CORRUPT_POWER_EDGE".to_string());
            }
            let Some(na) = w.nodes.get(&a) else {
                return Err("CORRUPT_POWER_EDGE".to_string());
            };
            let Some(nb) = w.nodes.get(&b) else {
                return Err("CORRUPT_POWER_EDGE".to_string());
            };
            if na.owner_id != nb.owner_id {
                return Err("CORRUPT_POWER_EDGE_OWNER".to_string());
            }
        }
        for (req_id, ie) in &w.applied_requests {
            if !is_trimmed_non_empty(req_id) || !is_trimmed_non_empty(&ie.payload_fingerprint) || !is_trimmed_non_empty(&ie.result_code) {
                return Err("CORRUPT_APPLIED_REQUEST".to_string());
            }
        }
        // Per-island invariants: no simultaneous charge/discharge AND instantaneous power allocation <= island supply
        for comp in w.connected_islands() {
            let mut has_chg = false;
            let mut has_dis = false;
            let mut island_supply_w: u128 = 0;
            let mut island_alloc_w: u128 = 0;
            for nid in comp {
                if let Some(n) = w.nodes.get(&nid) {
                    match n.kind {
                        PowerNodeKind::WindGenerator => {
                            island_supply_w = island_supply_w
                                .checked_add(w.wind_output_w as u128)
                                .ok_or_else(|| "OVER_ALLOCATION_ON_LOAD".to_string())?;
                        }
                        PowerNodeKind::Battery => {
                            if n.battery_mode == BatteryMode::Charging {
                                has_chg = true;
                                island_alloc_w = island_alloc_w
                                    .checked_add(n.allocated_w as u128)
                                    .ok_or_else(|| "OVER_ALLOCATION_ON_LOAD".to_string())?;
                            } else if n.battery_mode == BatteryMode::Discharging {
                                has_dis = true;
                                island_supply_w = island_supply_w
                                    .checked_add(n.allocated_w as u128)
                                    .ok_or_else(|| "OVER_ALLOCATION_ON_LOAD".to_string())?;
                            }
                        }
                        PowerNodeKind::ConsumerLoad | PowerNodeKind::Light => {
                            island_alloc_w = island_alloc_w
                                .checked_add(n.allocated_w as u128)
                                .ok_or_else(|| "OVER_ALLOCATION_ON_LOAD".to_string())?;
                        }
                        _ => {}
                    }
                }
            }
            if has_chg && has_dis {
                return Err("SIMULTANEOUS_CHARGE_DISCHARGE_ON_LOAD".to_string());
            }
            if island_alloc_w > island_supply_w {
                return Err("OVER_ALLOCATION_ON_LOAD".to_string());
            }
        }
        if !w.energy_conserved() {
            return Err("ENERGY_CONSERVATION_MISMATCH_ON_LOAD".to_string());
        }
        Ok(w)
    }
}

impl Default for PowerGridWorld {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_m7_005_battery_clamp_full_cap_depletion_vampire_guard_and_removal() {
        let mut w = PowerGridWorld::new();
        // Scope & input validation checks
        assert_eq!(w.add_node("", "machine.battery", PowerNodeKind::Battery, LoadPriority::Critical, 0).err().as_deref(), Some("EMPTY_ACTOR"));
        assert_eq!(w.add_node("   ", "machine.battery", PowerNodeKind::Battery, LoadPriority::Critical, 0).err().as_deref(), Some("EMPTY_ACTOR"));
        assert_eq!(w.add_node("alice", "", PowerNodeKind::Battery, LoadPriority::Critical, 0).err().as_deref(), Some("EMPTY_SPEC_ID"));
        assert_eq!(w.add_node("alice", "machine.", PowerNodeKind::ConsumerLoad, LoadPriority::Standard, 4_000).err().as_deref(), Some("SPEC_KIND_OR_DEMAND_MISMATCH"));
        assert_eq!(w.add_node("alice", "machine.rail_station", PowerNodeKind::ConsumerLoad, LoadPriority::Standard, 4_000).err().as_deref(), Some("OUT_OF_M7_SCOPE"));
        assert_eq!(w.add_node("alice", "build.claim_marker", PowerNodeKind::Switch, LoadPriority::Critical, 0).err().as_deref(), Some("OUT_OF_M7_SCOPE"));
        assert_eq!(w.add_node("alice", "build.sensor_block", PowerNodeKind::Switch, LoadPriority::Critical, 0).err().as_deref(), Some("OUT_OF_M7_SCOPE"));
        assert_eq!(w.add_node("alice", "machine.wind_generator", PowerNodeKind::Battery, LoadPriority::Critical, 0).err().as_deref(), Some("SPEC_KIND_OR_DEMAND_MISMATCH"));
        assert_eq!(w.add_node("alice", "machine.substation", PowerNodeKind::Substation, LoadPriority::Critical, 500).err().as_deref(), Some("SPEC_KIND_OR_DEMAND_MISMATCH"));

        let wind = w.add_node("alice", "machine.wind_generator", PowerNodeKind::WindGenerator, LoadPriority::Critical, 0).ok().unwrap_or(0);
        let sub = w.add_node("alice", "machine.substation", PowerNodeKind::Substation, LoadPriority::Critical, 0).ok().unwrap_or(0);
        let bat = w.add_node("alice", "machine.battery", PowerNodeKind::Battery, LoadPriority::Critical, 0).ok().unwrap_or(0);
        let sw = w.add_node("alice", "build.switch", PowerNodeKind::Switch, LoadPriority::Critical, 0).ok().unwrap_or(0);
        let crit = w.add_node("alice", "machine.precision_assembler", PowerNodeKind::ConsumerLoad, LoadPriority::Critical, 4_000).ok().unwrap_or(0);
        let opt = w.add_node("alice", "build.light", PowerNodeKind::Light, LoadPriority::Optional, 4_000).ok().unwrap_or(0);

        // Cross-type port rejections & unauthorized connect/switch
        assert_eq!(w.connect("alice", wind, sub, PowerMedium::ElectricalWire, PowerMedium::FluidPipe).err().as_deref(), Some("INCOMPATIBLE_PORT_TYPE"));
        assert_eq!(w.connect("alice", wind, sub, PowerMedium::ElectricalWire, PowerMedium::SolidItem).err().as_deref(), Some("INCOMPATIBLE_PORT_TYPE"));
        assert_eq!(w.connect("stranger", wind, sub, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire).err().as_deref(), Some("UNAUTHORIZED_CONNECT"));
        assert_eq!(w.set_switch("stranger", sw, false).err().as_deref(), Some("UNAUTHORIZED_SWITCH"));

        assert!(w.connect("alice", wind, sub, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire).is_ok());
        let rev_after = w.topology_revision;
        assert!(w.connect("alice", wind, sub, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire).is_ok());
        assert_eq!(w.topology_revision, rev_after);
        assert!(w.connect("alice", sub, bat, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire).is_ok());
        assert!(w.connect("alice", sub, sw, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire).is_ok());
        assert!(w.connect("alice", sw, crit, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire).is_ok());
        assert!(w.connect("alice", sw, opt, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire).is_ok());

        // 4 kW charge clamp under 12 kW surplus
        assert!(w.set_switch("alice", sw, false).is_ok());
        assert!(w.set_wind_output_w(12_000).is_ok());
        assert!(w.step_seconds(100).is_ok());
        assert_eq!(w.nodes[&bat].battery_mode, BatteryMode::Charging);
        assert_eq!(w.nodes[&bat].allocated_w, 4_000);
        assert_eq!(w.nodes[&bat].stored_ws, 360_000);
        assert_eq!(w.total_round_trip_loss_ws, 40_000);
        assert!(w.energy_conserved());

        // Charge to exact 10 kWh (36_000_000 Ws) full capacity ceiling and verify zero overcharge
        assert!(w.step_seconds(10_000).is_ok());
        assert_eq!(w.nodes[&bat].stored_ws, BATTERY_CAPACITY_WS);
        assert!(w.energy_conserved());
        let loss_at_full = w.total_round_trip_loss_ws;
        assert!(w.step_seconds(10).is_ok());
        assert_eq!(w.nodes[&bat].battery_mode, BatteryMode::Idle);
        assert_eq!(w.nodes[&bat].allocated_w, 0);
        assert_eq!(w.total_round_trip_loss_ws, loss_at_full);

        // Near-full vampire drain guard at stored_ws = 35_999_999, dt_s = 1
        let mut w_vamp = PowerGridWorld::new();
        let vw = w_vamp.add_node("alice", "machine.wind_generator", PowerNodeKind::WindGenerator, LoadPriority::Critical, 0).ok().unwrap_or(0);
        let vb = w_vamp.add_node("alice", "machine.battery", PowerNodeKind::Battery, LoadPriority::Critical, 0).ok().unwrap_or(0);
        assert!(w_vamp.connect("alice", vw, vb, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire).is_ok());
        if let Some(n) = w_vamp.nodes.get_mut(&vb) {
            n.stored_ws = BATTERY_CAPACITY_WS - 1;
        }
        w_vamp.total_generated_ws = (BATTERY_CAPACITY_WS - 1) as u128;
        assert!(w_vamp.set_wind_output_w(12_000).is_ok());
        assert!(w_vamp.step_seconds(1).is_ok());
        assert_eq!(w_vamp.nodes[&vb].stored_ws, BATTERY_CAPACITY_WS - 1);
        assert_eq!(w_vamp.nodes[&vb].battery_mode, BatteryMode::Idle);
        assert_eq!(w_vamp.nodes[&vb].allocated_w, 0);
        assert_eq!(w_vamp.total_round_trip_loss_ws, 0);
        assert!(w_vamp.energy_conserved());

        // Removing a CHARGED battery dissipates residual stored_ws into total_round_trip_loss_ws preserving exact conservation!
        let mut w_rm_bat = w_vamp.clone();
        let loss_pre = w_rm_bat.total_round_trip_loss_ws;
        let stored_pre = w_rm_bat.nodes[&vb].stored_ws as u128;
        assert_eq!(w_rm_bat.remove_node("", "alice", vb).err().as_deref(), Some("EMPTY_REQUEST_ID"));
        assert!(w_rm_bat.remove_node("rm_bat_1", "alice", vb).is_ok());
        assert!(w_rm_bat.remove_node("rm_bat_1", "alice", vb).is_ok()); // idempotent replay
        assert_eq!(w_rm_bat.remove_node("rm_bat_1", "alice", vw).err().as_deref(), Some("IDEMPOTENCY_CONFLICT"));
        assert_eq!(w_rm_bat.total_round_trip_loss_ws, loss_pre + stored_pre);
        assert!(w_rm_bat.energy_conserved());
        let snap_rm = w_rm_bat.save_snapshot().ok().unwrap_or_default();
        assert!(PowerGridWorld::load_snapshot(&snap_rm).is_ok());

        // Close switch, wind = 0 -> discharge all 36_000_000 Ws across 9_000 s to exact 0 Ws depletion
        assert!(w.set_switch("alice", sw, true).is_ok());
        assert!(w.set_wind_output_w(0).is_ok());
        assert!(w.step_seconds(9_000).is_ok());
        assert_eq!(w.nodes[&bat].stored_ws, 0);
        assert_eq!(w.nodes[&crit].allocated_w, 4_000);
        assert_eq!(w.nodes[&opt].allocated_w, 0);
        assert!(w.energy_conserved());
        assert!(w.step_seconds(10).is_ok());
        assert_eq!(w.nodes[&crit].allocated_w, 0);
        assert_eq!(w.nodes[&opt].allocated_w, 0);
        assert_eq!(w.nodes[&bat].battery_mode, BatteryMode::Idle);
        assert!(w.energy_conserved());

        // Authorized idempotent removal of light & switch; unauthorized rejected
        assert_eq!(w.remove_node("rm_bad", "stranger", opt).err().as_deref(), Some("UNAUTHORIZED_REMOVE"));
        assert!(w.remove_node("rm_opt", "alice", opt).is_ok());
        assert!(w.remove_node("rm_opt", "alice", opt).is_ok());
        assert_eq!(w.remove_node("rm_opt2", "alice", opt).err().as_deref(), Some("NODE_ALREADY_REMOVED"));
        assert!(w.energy_conserved());
    }

    #[test]
    fn test_topology_merge_split_rejoin_roundtrip_and_set_switch_noop_at_max_rev() {
        // Exact v2 audit counterexample: wind -- bat1 -- sw -- bat2 -- load(4_000 W)
        let mut w = PowerGridWorld::new();
        let wind = w.add_node("alice", "machine.wind_generator", PowerNodeKind::WindGenerator, LoadPriority::Critical, 0).ok().unwrap_or(0);
        let bat1 = w.add_node("alice", "machine.battery", PowerNodeKind::Battery, LoadPriority::Critical, 0).ok().unwrap_or(0);
        let sw = w.add_node("alice", "build.switch", PowerNodeKind::Switch, LoadPriority::Critical, 0).ok().unwrap_or(0);
        let bat2 = w.add_node("alice", "machine.battery", PowerNodeKind::Battery, LoadPriority::Critical, 0).ok().unwrap_or(0);
        let load = w.add_node("alice", "machine.precision_assembler", PowerNodeKind::ConsumerLoad, LoadPriority::Critical, 4_000).ok().unwrap_or(0);
        assert!(w.connect("alice", wind, bat1, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire).is_ok());
        assert!(w.connect("alice", bat1, sw, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire).is_ok());
        assert!(w.connect("alice", sw, bat2, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire).is_ok());
        assert!(w.connect("alice", bat2, load, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire).is_ok());
        assert!(w.set_wind_output_w(12_000).is_ok());
        assert!(w.step_seconds(10).is_ok()); // charges both bat1 and bat2!
        assert!(w.set_switch("alice", sw, false).is_ok());
        assert!(w.step_seconds(5).is_ok());
        assert_eq!(w.nodes[&bat1].battery_mode, BatteryMode::Charging);
        assert_eq!(w.nodes[&bat2].battery_mode, BatteryMode::Discharging);
        // Rejoin via set_switch(true) -> clears stale per-step allocations so save/load succeeds cleanly!
        assert!(w.set_switch("alice", sw, true).is_ok());
        assert_eq!(w.nodes[&bat1].battery_mode, BatteryMode::Idle);
        assert_eq!(w.nodes[&bat2].battery_mode, BatteryMode::Idle);
        assert_eq!(w.nodes[&load].allocated_w, 0);
        let snap = w.save_snapshot().ok().unwrap_or_default();
        let reloaded = PowerGridWorld::load_snapshot(&snap).ok().unwrap();
        assert_eq!(reloaded.canonical_sha256(), w.canonical_sha256());

        // set_switch no-op & unauthorized at topology_revision == u64::MAX must NOT falsely return REVISION_OVERFLOW!
        let mut w_max = w.clone();
        w_max.topology_revision = u64::MAX;
        assert_eq!(w_max.set_switch("stranger", sw, false).err().as_deref(), Some("UNAUTHORIZED_SWITCH"));
        assert!(w_max.set_switch("alice", sw, true).is_ok()); // no-op when already closed!
        assert_eq!(w_max.set_switch("alice", sw, false).err().as_deref(), Some("REVISION_OVERFLOW"));
    }

    #[test]
    fn test_overflow_guards_and_exact_error_code_snapshot_tamper_rejection() {
        let mut w = PowerGridWorld::new();
        let wind = w.add_node("alice", "machine.wind_generator", PowerNodeKind::WindGenerator, LoadPriority::Critical, 0).ok().unwrap_or(0);
        let bat1 = w.add_node("alice", "machine.battery", PowerNodeKind::Battery, LoadPriority::Critical, 0).ok().unwrap_or(0);
        let bat2 = w.add_node("alice", "machine.battery", PowerNodeKind::Battery, LoadPriority::Critical, 0).ok().unwrap_or(0);
        let sub = w.add_node("alice", "machine.substation", PowerNodeKind::Substation, LoadPriority::Critical, 0).ok().unwrap_or(0);
        let sw = w.add_node("alice", "build.switch", PowerNodeKind::Switch, LoadPriority::Critical, 0).ok().unwrap_or(0);
        let bob_sub = w.add_node("bob", "machine.substation", PowerNodeKind::Substation, LoadPriority::Critical, 0).ok().unwrap_or(0);
        let solo_load = w.add_node("bob", "machine.kiln", PowerNodeKind::ConsumerLoad, LoadPriority::Standard, 4_000).ok().unwrap_or(0);
        assert!(w.connect("alice", wind, sub, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire).is_ok());
        assert!(w.connect("alice", sub, bat1, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire).is_ok());
        assert!(w.connect("alice", sub, bat2, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire).is_ok());
        assert!(w.connect("alice", sub, sw, PowerMedium::ElectricalWire, PowerMedium::ElectricalWire).is_ok());

        // 1. Overflow in u128 energy_conserved() rejected cleanly on load without debug panic or release wraparound
        let raw_wrap = r#"{"schema_version":1,"topology_revision":1,"tick_s":0,"next_node_id":1,"wind_output_w":0,"nodes":{},"removed_node_ids":[],"edges":[],"applied_requests":{},"total_generated_ws":0,"total_consumed_ws":340282366920938463463374607431768211455,"total_round_trip_loss_ws":1,"simultaneous_charge_discharge_violations":0,"over_allocation_violations":0}"#;
        assert_eq!(PowerGridWorld::load_snapshot(raw_wrap).err().as_deref(), Some("ENERGY_CONSERVATION_MISMATCH_ON_LOAD"));

        // 2. Step overflow rollback: both TICK_OVERFLOW and mid-step ENERGY_OVERFLOW leave state byte-identical!
        let mut w_ov = w.clone();
        w_ov.tick_s = u64::MAX;
        let h_before = w_ov.canonical_sha256();
        assert_eq!(w_ov.step_seconds(1).err().as_deref(), Some("TICK_OVERFLOW"));
        assert_eq!(w_ov.canonical_sha256(), h_before);

        let mut w_mid_ov = w.clone();
        assert!(w_mid_ov.set_wind_output_w(12_000).is_ok());
        w_mid_ov.total_generated_ws = u128::MAX;
        let h_mid_before = w_mid_ov.canonical_sha256();
        assert_eq!(w_mid_ov.step_seconds(10).err().as_deref(), Some("ENERGY_OVERFLOW"));
        assert_eq!(w_mid_ov.canonical_sha256(), h_mid_before);

        // 3. Tamper tests for every load_snapshot guard with exact error codes
        let mut s_rev = w.clone();
        s_rev.topology_revision = 0;
        assert_eq!(PowerGridWorld::load_snapshot(&s_rev.save_snapshot().ok().unwrap_or_default()).err().as_deref(), Some("CORRUPT_TOPOLOGY_REVISION"));

        let mut s_viol = w.clone();
        s_viol.over_allocation_violations = 1;
        assert_eq!(PowerGridWorld::load_snapshot(&s_viol.save_snapshot().ok().unwrap_or_default()).err().as_deref(), Some("CORRUPT_VIOLATION_COUNTERS"));

        let mut s_sub_alloc = w.clone();
        if let Some(n) = s_sub_alloc.nodes.get_mut(&sub) { n.allocated_w = 100; }
        assert!(PowerGridWorld::load_snapshot(&s_sub_alloc.save_snapshot().ok().unwrap_or_default()).err().unwrap_or_default().starts_with("CORRUPT_NON_CONSUMER_ALLOCATION"));

        let mut s_bat_mode = w.clone();
        if let Some(n) = s_bat_mode.nodes.get_mut(&bat1) { n.battery_mode = BatteryMode::Charging; n.allocated_w = 0; }
        assert!(PowerGridWorld::load_snapshot(&s_bat_mode.save_snapshot().ok().unwrap_or_default()).err().unwrap_or_default().starts_with("CORRUPT_BATTERY_MODE"));

        let mut s_sim = w.clone();
        if let Some(n) = s_sim.nodes.get_mut(&bat1) { n.battery_mode = BatteryMode::Charging; n.allocated_w = 1_000; }
        if let Some(n) = s_sim.nodes.get_mut(&bat2) { n.battery_mode = BatteryMode::Discharging; n.allocated_w = 1_000; }
        assert_eq!(PowerGridWorld::load_snapshot(&s_sim.save_snapshot().ok().unwrap_or_default()).err().as_deref(), Some("SIMULTANEOUS_CHARGE_DISCHARGE_ON_LOAD"));

        let mut s_owner = w.clone();
        s_owner.edges.insert((sub, bob_sub));
        assert_eq!(PowerGridWorld::load_snapshot(&s_owner.save_snapshot().ok().unwrap_or_default()).err().as_deref(), Some("CORRUPT_POWER_EDGE_OWNER"));

        let mut s_phantom = w.clone();
        if let Some(n) = s_phantom.nodes.get_mut(&solo_load) { n.allocated_w = 4_000; }
        assert_eq!(PowerGridWorld::load_snapshot(&s_phantom.save_snapshot().ok().unwrap_or_default()).err().as_deref(), Some("OVER_ALLOCATION_ON_LOAD"));

        let mut s_sw = w.clone();
        if let Some(n) = s_sw.nodes.get_mut(&sub) { n.switch_closed = false; }
        assert!(PowerGridWorld::load_snapshot(&s_sw.save_snapshot().ok().unwrap_or_default()).err().unwrap_or_default().starts_with("CORRUPT_NON_SWITCH_STATE"));

        let mut s_m9 = w.clone();
        if let Some(n) = s_m9.nodes.get_mut(&sub) { n.spec_id = "machine.rail_station".to_string(); }
        assert_eq!(PowerGridWorld::load_snapshot(&s_m9.save_snapshot().ok().unwrap_or_default()).err().as_deref(), Some("OUT_OF_M7_SCOPE"));

        let mut s_ws = w.clone();
        if let Some(n) = s_ws.nodes.get_mut(&sub) { n.owner_id = "   ".to_string(); }
        assert!(PowerGridWorld::load_snapshot(&s_ws.save_snapshot().ok().unwrap_or_default()).err().unwrap_or_default().starts_with("CORRUPT_POWER_NODE"));

        let mut s_cons = w.clone();
        s_cons.total_generated_ws += 1;
        assert_eq!(PowerGridWorld::load_snapshot(&s_cons.save_snapshot().ok().unwrap_or_default()).err().as_deref(), Some("ENERGY_CONSERVATION_MISMATCH_ON_LOAD"));
    }
}
