use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum NodeKind {
    BulkStorage,
    BeltSplitter,
    BeltMerger,
    BeltFilter,
    BeltLift,
    BeltSupport,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum PortMedium {
    SolidItem,
    FluidVolume,
    PowerWire,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum FaultState {
    Healthy,
    NoInput,
    OutputBlocked,
    NoPower,
    Disabled,
    Faulted,
    RouteDisconnected,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogisticsNode {
    pub node_id: u64,
    pub spec_id: String,
    pub kind: NodeKind,
    pub owner_id: String,
    pub region_id: (i32, i32),
    pub capacity: u64,
    pub buffer: VecDeque<String>,
    pub filter_item_id: Option<String>,
    pub priority_output_id: Option<u64>,
    pub outputs: Vec<u64>,
    pub rr_cursor: usize,
    pub fault_state: FaultState,
    pub paid_cost: BTreeMap<String, u64>,
    pub removed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoundaryEscrow {
    pub tx_id: String,
    pub src_node: u64,
    pub dst_node: u64,
    pub item_id: String,
    pub owner_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticView {
    pub node_id: u64,
    pub fault_state: FaultState,
    pub recovery_hint: String,
    pub visible_occupancy: u64,
    pub visible_capacity: u64,
    pub topology_revision: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdempotencyEntry {
    pub payload_fingerprint: String,
    pub result_code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdvLogisticsWorld {
    pub schema_version: u32,
    pub topology_revision: u64,
    pub next_node_id: u64,
    pub next_tx_seq: u64,
    pub nodes: BTreeMap<u64, LogisticsNode>,
    pub unloaded_regions: BTreeMap<String, BTreeMap<u64, LogisticsNode>>,
    pub boundary_escrows: BTreeMap<String, BoundaryEscrow>,
    pub player_inventories: BTreeMap<String, BTreeMap<String, u64>>,
    pub applied_requests: BTreeMap<String, IdempotencyEntry>,
    pub blocked_events: u64,
    pub routed_operations: u64,
    pub total_minted_items: u64,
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

pub fn spec_cost_and_kind(spec_id: &str) -> Result<(NodeKind, u64, BTreeMap<String, u64>), String> {
    if spec_id == "machine.rail_station" || spec_id.starts_with("rail.") {
        return Err("M9_SCOPE_EXCLUDED".to_string());
    }
    let (kind, cap, pairs): (NodeKind, u64, Vec<(&str, u64)>) = match spec_id {
        "build.bulk_storage" => (NodeKind::BulkStorage, 200, vec![("material.iron_plate", 6), ("component.machine_frame", 1)]),
        "build.belt_splitter" => (NodeKind::BeltSplitter, 16, vec![("material.iron_plate", 2), ("component.mechanical_parts", 2)]),
        "build.belt_merger" => (NodeKind::BeltMerger, 16, vec![("material.iron_plate", 2), ("component.mechanical_parts", 2)]),
        "build.belt_filter" => (NodeKind::BeltFilter, 16, vec![("material.iron_plate", 2), ("component.mechanical_parts", 1), ("component.basic_circuit", 1)]),
        "build.belt_lift" => (NodeKind::BeltLift, 16, vec![("material.iron_plate", 4), ("component.mechanical_parts", 2)]),
        "build.belt_support" => (NodeKind::BeltSupport, 0, vec![("material.iron_rod", 2)]),
        _ => return Err(format!("UNKNOWN_LOGISTICS_SPEC:{spec_id}")),
    };
    let mut m = BTreeMap::new();
    for (k, v) in pairs {
        m.insert(k.to_string(), v);
    }
    Ok((kind, cap, m))
}

impl AdvLogisticsWorld {
    pub fn new() -> Self {
        Self {
            schema_version: 1,
            topology_revision: 1,
            next_node_id: 1,
            next_tx_seq: 1,
            nodes: BTreeMap::new(),
            unloaded_regions: BTreeMap::new(),
            boundary_escrows: BTreeMap::new(),
            player_inventories: BTreeMap::new(),
            applied_requests: BTreeMap::new(),
            blocked_events: 0,
            routed_operations: 0,
            total_minted_items: 0,
        }
    }

    pub fn grant_stock(&mut self, player: &str, item: &str, qty: u64) -> Result<(), String> {
        if qty == 0 {
            return Ok(());
        }
        let next_total = self.total_minted_items.checked_add(qty).ok_or_else(|| "OVERFLOW".to_string())?;
        let cur = self
            .player_inventories
            .get(player)
            .and_then(|m| m.get(item))
            .copied()
            .unwrap_or(0);
        let next = cur.checked_add(qty).ok_or_else(|| "OVERFLOW".to_string())?;
        self.player_inventories
            .entry(player.to_string())
            .or_default()
            .insert(item.to_string(), next);
        self.total_minted_items = next_total;
        Ok(())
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

    pub fn place_node(
        &mut self,
        request_id: &str,
        actor: &str,
        spec_id: &str,
        region_id: (i32, i32),
    ) -> Result<u64, String> {
        let mut h = CanonicalHasher::new("place_logistics_node");
        h.push_str(actor);
        h.push_str(spec_id);
        h.push_i32(region_id.0);
        h.push_i32(region_id.1);
        let fp = h.finish_hex();

        if let Some(prev) = self.check_idempotency(request_id, &fp)? {
            return prev.parse::<u64>().map_err(|_| "CORRUPT_IDEM".to_string());
        }
        let (kind, capacity, cost) = spec_cost_and_kind(spec_id)?;
        let next_nid = self.next_node_id.checked_add(1).ok_or_else(|| "NODE_ID_OVERFLOW".to_string())?;
        self.debit_stock(actor, &cost)?;
        let nid = self.next_node_id;
        self.next_node_id = next_nid;
        self.topology_revision = self.topology_revision.saturating_add(1);
        self.nodes.insert(
            nid,
            LogisticsNode {
                node_id: nid,
                spec_id: spec_id.to_string(),
                kind,
                owner_id: actor.to_string(),
                region_id,
                capacity,
                buffer: VecDeque::new(),
                filter_item_id: None,
                priority_output_id: None,
                outputs: Vec::new(),
                rr_cursor: 0,
                fault_state: FaultState::Healthy,
                paid_cost: cost,
                removed: false,
            },
        );
        self.applied_requests.insert(
            request_id.to_string(),
            IdempotencyEntry {
                payload_fingerprint: fp,
                result_code: nid.to_string(),
            },
        );
        Ok(nid)
    }

    pub fn connect_ports(
        &mut self,
        actor: &str,
        src_id: u64,
        dst_id: u64,
        src_medium: PortMedium,
        dst_medium: PortMedium,
    ) -> Result<(), String> {
        if src_medium != PortMedium::SolidItem || dst_medium != PortMedium::SolidItem {
            return Err("INCOMPATIBLE_PORT_TYPE".to_string());
        }
        if src_id == dst_id {
            return Err("SELF_LOOP_ROUTE_REJECTED".to_string());
        }
        let src = self.nodes.get(&src_id).ok_or_else(|| "UNKNOWN_SRC".to_string())?;
        let dst = self.nodes.get(&dst_id).ok_or_else(|| "UNKNOWN_DST".to_string())?;
        if src.owner_id != actor || dst.owner_id != actor {
            return Err("UNAUTHORIZED_ROUTE".to_string());
        }
        if src.removed || dst.removed || src.kind == NodeKind::BeltSupport || dst.kind == NodeKind::BeltSupport {
            return Err("INVALID_ROUTE_ENDPOINT".to_string());
        }
        if let Some(sm) = self.nodes.get_mut(&src_id) {
            if !sm.outputs.contains(&dst_id) {
                sm.outputs.push(dst_id);
                self.topology_revision = self.topology_revision.saturating_add(1);
            }
        }
        Ok(())
    }

    pub fn configure_filter(&mut self, actor: &str, node_id: u64, item_id: Option<&str>, priority_out: Option<u64>) -> Result<(), String> {
        let node = self.nodes.get_mut(&node_id).ok_or_else(|| "UNKNOWN_NODE".to_string())?;
        if node.owner_id != actor {
            return Err("UNAUTHORIZED_CONFIG".to_string());
        }
        if node.removed {
            return Err("NODE_REMOVED".to_string());
        }
        node.filter_item_id = item_id.map(String::from);
        node.priority_output_id = priority_out;
        self.topology_revision = self.topology_revision.saturating_add(1);
        Ok(())
    }

    pub fn deposit_item(&mut self, actor: &str, node_id: u64, item_id: &str) -> Result<(), String> {
        let node = self.nodes.get(&node_id).ok_or_else(|| "UNKNOWN_NODE".to_string())?;
        if node.owner_id != actor {
            return Err("UNAUTHORIZED_DEPOSIT".to_string());
        }
        if node.removed || node.capacity == 0 {
            return Err("NODE_UNAVAILABLE".to_string());
        }
        // Check actor inventory AND capacity BEFORE any mutation (strictly atomic on Err!)
        let have = self
            .player_inventories
            .get(actor)
            .and_then(|m| m.get(item_id))
            .copied()
            .unwrap_or(0);
        if have == 0 {
            return Err("INSUFFICIENT_RESOURCES".to_string());
        }
        let pending_in = self.boundary_escrows.values().filter(|e| e.dst_node == node_id).count() as u64;
        if (node.buffer.len() as u64).saturating_add(pending_in) >= node.capacity {
            return Err("DESTINATION_FULL".to_string());
        }
        let mut cost = BTreeMap::new();
        cost.insert(item_id.to_string(), 1);
        self.debit_stock(actor, &cost)?;
        if let Some(nm) = self.nodes.get_mut(&node_id) {
            nm.buffer.push_back(item_id.to_string());
        }
        Ok(())
    }

    pub fn step_node(&mut self, node_id: u64) -> Result<bool, String> {
        let node = self.nodes.get(&node_id).ok_or_else(|| "UNKNOWN_NODE".to_string())?.clone();
        if node.removed {
            return Err("NODE_REMOVED".to_string());
        }
        if matches!(node.fault_state, FaultState::NoPower | FaultState::Disabled | FaultState::Faulted) {
            return Ok(false);
        }
        let Some(front_item) = node.buffer.front().cloned() else {
            if let Some(nm) = self.nodes.get_mut(&node_id) {
                nm.fault_state = FaultState::NoInput;
            }
            return Ok(false);
        };
        if node.outputs.is_empty() {
            if let Some(nm) = self.nodes.get_mut(&node_id) {
                nm.fault_state = FaultState::RouteDisconnected;
            }
            self.blocked_events = self.blocked_events.saturating_add(1);
            return Ok(false);
        }

        // Build deterministic candidate output order: filter (strict, never bypasses on 1-output!), then priority/round-robin
        let mut candidates = Vec::new();
        let mut filter_handled = false;
        if node.kind == NodeKind::BeltFilter {
            if let Some(ref flt) = node.filter_item_id {
                filter_handled = true;
                if &front_item == flt {
                    if let Some(&first_out) = node.outputs.first() {
                        candidates.push(first_out);
                    }
                } else if node.outputs.len() > 1 {
                    candidates.push(node.outputs[1]);
                }
            }
        }
        if !filter_handled && candidates.is_empty() {
            if let Some(po) = node.priority_output_id {
                if node.outputs.contains(&po) {
                    candidates.push(po);
                }
            }
            let n = node.outputs.len();
            if n > 0 {
                let base = node.rr_cursor % n;
                for off in 0..n {
                    let idx = (((base as u128) + (off as u128)) % (n as u128)) as usize;
                    let target = node.outputs[idx];
                    if !candidates.contains(&target) {
                        candidates.push(target);
                    }
                }
            }
        }

        for dst_id in candidates {
            if let Some(dst) = self.nodes.get(&dst_id) {
                let pending_to_dst = self
                    .boundary_escrows
                    .values()
                    .filter(|e| e.dst_node == dst_id)
                    .count() as u64;
                if !dst.removed && (dst.buffer.len() as u64).saturating_add(pending_to_dst) < dst.capacity {
                    let cross_region = dst.region_id != node.region_id;
                    let next_seq = if cross_region {
                        Some(self.next_tx_seq.checked_add(1).ok_or_else(|| "TX_SEQ_OVERFLOW".to_string())?)
                    } else {
                        None
                    };
                    if let Some(sm) = self.nodes.get_mut(&node_id) {
                        let _ = sm.buffer.pop_front();
                        let len = sm.outputs.len();
                        sm.rr_cursor = if len == 0 {
                            0
                        } else {
                            (((sm.rr_cursor % len) as u128 + 1) % (len as u128)) as usize
                        };
                        sm.fault_state = FaultState::Healthy;
                    }
                    if let Some(ns) = next_seq {
                        let tx_id = format!("tx-{:020}", self.next_tx_seq);
                        self.next_tx_seq = ns;
                        self.boundary_escrows.insert(
                            tx_id.clone(),
                            BoundaryEscrow {
                                tx_id,
                                src_node: node_id,
                                dst_node: dst_id,
                                item_id: front_item,
                                owner_id: node.owner_id.clone(),
                            },
                        );
                    } else if let Some(dm) = self.nodes.get_mut(&dst_id) {
                        dm.buffer.push_back(front_item);
                    }
                    self.routed_operations = self.routed_operations.saturating_add(1);
                    return Ok(true);
                }
            }
        }

        self.blocked_events = self.blocked_events.saturating_add(1);
        if let Some(nm) = self.nodes.get_mut(&node_id) {
            nm.fault_state = FaultState::OutputBlocked;
        }
        Ok(false)
    }

    pub fn settle_boundary_escrows(&mut self) -> usize {
        let keys: Vec<String> = self.boundary_escrows.keys().cloned().collect();
        let mut settled = 0usize;
        for k in keys {
            let Some(esc) = self.boundary_escrows.get(&k).cloned() else { continue };
            let can_deliver = self
                .nodes
                .get(&esc.dst_node)
                .map(|d| !d.removed && (d.buffer.len() as u64) < d.capacity)
                .unwrap_or(false);
            if can_deliver {
                self.boundary_escrows.remove(&k);
                if let Some(dm) = self.nodes.get_mut(&esc.dst_node) {
                    dm.buffer.push_back(esc.item_id);
                }
                settled += 1;
            }
        }
        settled
    }

    pub fn unload_region(&mut self, region: (i32, i32)) -> usize {
        let ids: Vec<u64> = self
            .nodes
            .iter()
            .filter(|(_, n)| n.region_id == region && !n.removed)
            .map(|(&id, _)| id)
            .collect();
        if ids.is_empty() {
            return 0;
        }
        let key = format!("{},{}", region.0, region.1);
        let bucket = self.unloaded_regions.entry(key).or_default();
        let mut cnt = 0usize;
        for id in ids {
            if let Some(node) = self.nodes.remove(&id) {
                bucket.insert(id, node);
                cnt += 1;
            }
        }
        self.topology_revision = self.topology_revision.saturating_add(1);
        cnt
    }

    pub fn restore_region(&mut self, region: (i32, i32)) -> usize {
        let Some(bucket) = self.unloaded_regions.remove(&format!("{},{}", region.0, region.1)) else { return 0 };
        let cnt = bucket.len();
        for (id, node) in bucket {
            self.nodes.insert(id, node);
        }
        self.topology_revision = self.topology_revision.saturating_add(1);
        cnt
    }

    pub fn remove_node(&mut self, request_id: &str, actor: &str, node_id: u64) -> Result<u64, String> {
        let mut h = CanonicalHasher::new("remove_logistics_node");
        h.push_str(actor);
        h.push_u64(node_id);
        let fp = h.finish_hex();

        if let Some(prev) = self.check_idempotency(request_id, &fp)? {
            return prev.parse::<u64>().map_err(|_| "CORRUPT_IDEM".to_string());
        }
        let node = self.nodes.get(&node_id).ok_or_else(|| "UNKNOWN_NODE".to_string())?.clone();
        if node.owner_id != actor {
            return Err("UNAUTHORIZED_REMOVAL".to_string());
        }
        if node.removed {
            return Err("ALREADY_REMOVED".to_string());
        }
        // Pre-aggregate buffered + escrowed items by owner and check overflow BEFORE mutating state!
        let mut refunds: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
        let mut returned = 0u64;
        for item in &node.buffer {
            let entry = refunds.entry(actor.to_string()).or_default();
            let cur = entry.get(item).copied().unwrap_or(0);
            entry.insert(item.clone(), cur.checked_add(1).ok_or_else(|| "OVERFLOW".to_string())?);
            returned = returned.checked_add(1).ok_or_else(|| "OVERFLOW".to_string())?;
        }
        let esc_keys: Vec<String> = self
            .boundary_escrows
            .iter()
            .filter(|(_, e)| e.src_node == node_id || e.dst_node == node_id)
            .map(|(k, _)| k.clone())
            .collect();
        for ek in &esc_keys {
            if let Some(e) = self.boundary_escrows.get(ek) {
                let entry = refunds.entry(e.owner_id.clone()).or_default();
                let cur = entry.get(&e.item_id).copied().unwrap_or(0);
                entry.insert(e.item_id.clone(), cur.checked_add(1).ok_or_else(|| "OVERFLOW".to_string())?);
                returned = returned.checked_add(1).ok_or_else(|| "OVERFLOW".to_string())?;
            }
        }
        for (owner, items) in &refunds {
            let inv = self.player_inventories.get(owner);
            for (k, &v) in items {
                let cur = inv.and_then(|m| m.get(k)).copied().unwrap_or(0);
                cur.checked_add(v).ok_or_else(|| "OVERFLOW".to_string())?;
            }
        }
        if let Some(nm) = self.nodes.get_mut(&node_id) {
            nm.buffer.clear();
            nm.removed = true;
            nm.outputs.clear();
        }
        for ek in esc_keys {
            let _ = self.boundary_escrows.remove(&ek);
        }
        for (owner, items) in refunds {
            let inv = self.player_inventories.entry(owner).or_default();
            for (item, qty) in items {
                let c = inv.get(&item).copied().unwrap_or(0);
                inv.insert(item, c.saturating_add(qty));
            }
        }
        for other in self.nodes.values_mut() {
            other.outputs.retain(|&x| x != node_id);
            if other.outputs.is_empty() {
                other.rr_cursor = 0;
            } else {
                other.rr_cursor %= other.outputs.len();
            }
        }
        for bucket in self.unloaded_regions.values_mut() {
            for other in bucket.values_mut() {
                other.outputs.retain(|&x| x != node_id);
                if other.outputs.is_empty() {
                    other.rr_cursor = 0;
                } else {
                    other.rr_cursor %= other.outputs.len();
                }
            }
        }
        self.topology_revision = self.topology_revision.saturating_add(1);
        self.applied_requests.insert(
            request_id.to_string(),
            IdempotencyEntry {
                payload_fingerprint: fp,
                result_code: returned.to_string(),
            },
        );
        Ok(returned)
    }

    pub fn inject_fault(&mut self, actor: &str, node_id: u64, fault: FaultState) -> Result<(), String> {
        let node = self.nodes.get_mut(&node_id).ok_or_else(|| "UNKNOWN_NODE".to_string())?;
        if node.owner_id != actor {
            return Err("UNAUTHORIZED_FAULT_INJECT".to_string());
        }
        if node.removed {
            return Err("NODE_REMOVED".to_string());
        }
        node.fault_state = fault;
        Ok(())
    }

    pub fn inspect_diagnostics(&self, actor: &str, node_id: u64) -> Result<DiagnosticView, String> {
        let node = self.nodes.get(&node_id).ok_or_else(|| "UNKNOWN_NODE".to_string())?;
        if node.owner_id != actor {
            return Err("UNAUTHORIZED_INSPECTION".to_string());
        }
        let hint = match node.fault_state {
            FaultState::Healthy => "Operating normally",
            FaultState::NoInput => "Supply upstream input belt or storage",
            FaultState::OutputBlocked => "Clear full downstream output or add buffer",
            FaultState::NoPower => "Reconnect electrical substation or restore generation",
            FaultState::Disabled => "Enable machine/route from authorized inspector",
            FaultState::Faulted => "Repair structural/route fault and reset node",
            FaultState::RouteDisconnected => "Connect compatible solid-item output port",
        };
        Ok(DiagnosticView {
            node_id,
            fault_state: node.fault_state,
            recovery_hint: hint.to_string(),
            visible_occupancy: node.buffer.len() as u64,
            visible_capacity: node.capacity,
            topology_revision: self.topology_revision,
        })
    }

    pub fn checked_total_tracked_items(&self) -> Option<u64> {
        let mut total: u64 = 0;
        for m in self.player_inventories.values() {
            for &v in m.values() {
                total = total.checked_add(v)?;
            }
        }
        for n in self.nodes.values() {
            total = total.checked_add(n.buffer.len() as u64)?;
            for &v in n.paid_cost.values() {
                total = total.checked_add(v)?;
            }
        }
        for bucket in self.unloaded_regions.values() {
            for n in bucket.values() {
                total = total.checked_add(n.buffer.len() as u64)?;
                for &v in n.paid_cost.values() {
                    total = total.checked_add(v)?;
                }
            }
        }
        total = total.checked_add(self.boundary_escrows.len() as u64)?;
        Some(total)
    }

    pub fn total_tracked_items(&self) -> u64 {
        self.checked_total_tracked_items().unwrap_or(u64::MAX)
    }

    fn hash_node(h: &mut CanonicalHasher, nid: u64, n: &LogisticsNode) {
        h.push_u64(nid);
        h.push_u64(n.node_id);
        h.push_str(&n.spec_id);
        h.push_u64(match n.kind {
            NodeKind::BulkStorage => 1,
            NodeKind::BeltSplitter => 2,
            NodeKind::BeltMerger => 3,
            NodeKind::BeltFilter => 4,
            NodeKind::BeltLift => 5,
            NodeKind::BeltSupport => 6,
        });
        h.push_str(&n.owner_id);
        h.push_i32(n.region_id.0);
        h.push_i32(n.region_id.1);
        h.push_u64(n.capacity);
        h.push_u64(n.rr_cursor as u64);
        h.push_bool(n.removed);
        h.push_u64(match n.fault_state {
            FaultState::Healthy => 0,
            FaultState::NoInput => 1,
            FaultState::OutputBlocked => 2,
            FaultState::NoPower => 3,
            FaultState::Disabled => 4,
            FaultState::Faulted => 5,
            FaultState::RouteDisconnected => 6,
        });
        h.push_bool(n.filter_item_id.is_some());
        if let Some(f) = &n.filter_item_id {
            h.push_str(f);
        }
        h.push_bool(n.priority_output_id.is_some());
        if let Some(p) = n.priority_output_id {
            h.push_u64(p);
        }
        h.push_u64(n.outputs.len() as u64);
        for &o in &n.outputs {
            h.push_u64(o);
        }
        h.push_u64(n.buffer.len() as u64);
        for it in &n.buffer {
            h.push_str(it);
        }
        h.push_u64(n.paid_cost.len() as u64);
        for (pk, pv) in &n.paid_cost {
            h.push_str(pk);
            h.push_u64(*pv);
        }
    }

    pub fn canonical_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-adv-logistics-core:v1");
        h.push_u64(self.schema_version as u64);
        h.push_u64(self.topology_revision);
        h.push_u64(self.next_node_id);
        h.push_u64(self.next_tx_seq);
        h.push_u64(self.blocked_events);
        h.push_u64(self.routed_operations);
        h.push_u64(self.total_minted_items);
        h.push_u64(self.nodes.len() as u64);
        for (&nid, n) in &self.nodes {
            Self::hash_node(&mut h, nid, n);
        }
        h.push_u64(self.unloaded_regions.len() as u64);
        for (rk, bucket) in &self.unloaded_regions {
            h.push_str(rk);
            h.push_u64(bucket.len() as u64);
            for (&nid, n) in bucket {
                Self::hash_node(&mut h, nid, n);
            }
        }
        h.push_u64(self.boundary_escrows.len() as u64);
        for (k, e) in &self.boundary_escrows {
            h.push_str(k);
            h.push_str(&e.tx_id);
            h.push_u64(e.src_node);
            h.push_u64(e.dst_node);
            h.push_str(&e.item_id);
            h.push_str(&e.owner_id);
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
        h.push_u64(self.applied_requests.len() as u64);
        for (k, ie) in &self.applied_requests {
            h.push_str(k);
            h.push_str(&ie.payload_fingerprint);
            h.push_str(&ie.result_code);
        }
        h.finish_hex()
    }

    pub fn save_snapshot(&self) -> Result<String, String> {
        serde_json::to_string(self).map_err(|e| format!("SAVE_ERR:{e}"))
    }

    fn validate_loaded_node(nid: u64, n: &LogisticsNode, next_node_id: u64, allow_removed: bool) -> Result<(), String> {
        if nid == 0 || n.node_id != nid || next_node_id <= nid {
            return Err(format!("CORRUPT_NODE_ID:{nid}"));
        }
        let (exp_kind, exp_cap, exp_cost) = spec_cost_and_kind(&n.spec_id)?;
        if n.kind != exp_kind || n.capacity != exp_cap || n.paid_cost != exp_cost {
            return Err(format!("CORRUPT_NODE_SPEC_PARITY:{nid}"));
        }
        if (n.buffer.len() as u64) > n.capacity {
            return Err(format!("BUFFER_OVER_CAPACITY:{nid}"));
        }
        if n.removed {
            if !allow_removed || !n.buffer.is_empty() || !n.outputs.is_empty() {
                return Err(format!("CORRUPT_REMOVED_NODE:{nid}"));
            }
        }
        if n.kind == NodeKind::BeltSupport && !n.outputs.is_empty() {
            return Err(format!("CORRUPT_SUPPORT_OUTPUTS:{nid}"));
        }
        if (n.outputs.is_empty() && n.rr_cursor != 0) || (!n.outputs.is_empty() && n.rr_cursor >= n.outputs.len()) {
            return Err(format!("CORRUPT_RR_CURSOR:{nid}"));
        }
        if n.paid_cost.values().any(|&v| v == 0) {
            return Err(format!("ZERO_PAID_COST:{nid}"));
        }
        Ok(())
    }

    pub fn load_snapshot(raw: &str) -> Result<Self, String> {
        let w: Self = serde_json::from_str(raw).map_err(|e| format!("LOAD_ERR:{e}"))?;
        if w.schema_version != 1 {
            return Err("UNSUPPORTED_SCHEMA".to_string());
        }
        if w.next_node_id == 0 || w.next_tx_seq == 0 {
            return Err("CORRUPT_SEQUENCE_COUNTER".to_string());
        }
        let mut seen_ids = std::collections::BTreeSet::new();
        let mut active_routable_ids = std::collections::BTreeSet::new();
        let mut cap_by_id: BTreeMap<u64, (u64, u64)> = BTreeMap::new();
        for (&nid, n) in &w.nodes {
            Self::validate_loaded_node(nid, n, w.next_node_id, true)?;
            seen_ids.insert(nid);
            if !n.removed && n.kind != NodeKind::BeltSupport {
                active_routable_ids.insert(nid);
                cap_by_id.insert(nid, (n.buffer.len() as u64, n.capacity));
            }
        }
        for (rk, bucket) in &w.unloaded_regions {
            if bucket.is_empty() {
                return Err(format!("EMPTY_UNLOADED_REGION_BUCKET:{rk}"));
            }
            for (&nid, n) in bucket {
                let expected_rk = format!("{},{}", n.region_id.0, n.region_id.1);
                if *rk != expected_rk {
                    return Err(format!("CORRUPT_UNLOADED_REGION_KEY:{rk}!={expected_rk}"));
                }
                if !seen_ids.insert(nid) {
                    return Err(format!("DUPLICATE_UNLOADED_NODE:{nid}"));
                }
                Self::validate_loaded_node(nid, n, w.next_node_id, false)?;
                if n.kind != NodeKind::BeltSupport {
                    active_routable_ids.insert(nid);
                    cap_by_id.insert(nid, (n.buffer.len() as u64, n.capacity));
                }
            }
        }
        // Validate every node's outputs (no self-loops, no duplicates, all targets active & routable!)
        for (&nid, n) in w.nodes.iter().chain(w.unloaded_regions.values().flat_map(|b| b.iter())) {
            let mut seen_out = std::collections::BTreeSet::new();
            for &out_id in &n.outputs {
                if out_id == nid || !seen_out.insert(out_id) || !active_routable_ids.contains(&out_id) {
                    return Err(format!("CORRUPT_NODE_OUTPUT:{nid}->{out_id}"));
                }
            }
        }
        let mut escrow_counts_by_dst: BTreeMap<u64, u64> = BTreeMap::new();
        for (k, e) in &w.boundary_escrows {
            if e.tx_id != *k {
                return Err(format!("CORRUPT_ESCROW_TX_ID:{k}"));
            }
            let seq_str = k.strip_prefix("tx-").ok_or_else(|| format!("MALFORMED_ESCROW_TX_ID:{k}"))?;
            let seq = seq_str.parse::<u64>().map_err(|_| format!("MALFORMED_ESCROW_TX_SEQ:{k}"))?;
            if seq == 0 || seq >= w.next_tx_seq || *k != format!("tx-{:020}", seq) {
                return Err(format!("CORRUPT_ESCROW_TX_SEQ:{k}"));
            }
            if e.src_node == e.dst_node
                || !active_routable_ids.contains(&e.src_node)
                || !active_routable_ids.contains(&e.dst_node)
            {
                return Err(format!("ORPHAN_ESCROW_ENDPOINT:{k}"));
            }
            let c = escrow_counts_by_dst.entry(e.dst_node).or_insert(0);
            *c = c.checked_add(1).ok_or_else(|| "ESCROW_COUNT_OVERFLOW".to_string())?;
        }
        for (dst_id, esc_cnt) in escrow_counts_by_dst {
            if let Some(&(buf_len, cap)) = cap_by_id.get(&dst_id) {
                if buf_len.saturating_add(esc_cnt) > cap {
                    return Err(format!("UNBOUNDED_ESCROW_EXCEEDS_CAPACITY:{dst_id}"));
                }
            }
        }
        for k in w.applied_requests.keys() {
            if k.is_empty() {
                return Err("EMPTY_REQUEST_ID_IN_SNAPSHOT".to_string());
            }
        }
        for inv in w.player_inventories.values() {
            if inv.values().any(|&v| v == 0) {
                return Err("ZERO_QUANTITY_INVENTORY_ENTRY".to_string());
            }
        }
        let tracked = w.checked_total_tracked_items().ok_or_else(|| "TRACKED_ITEMS_OVERFLOW".to_string())?;
        if tracked != w.total_minted_items {
            return Err("CONSERVATION_MISMATCH_ON_LOAD".to_string());
        }
        Ok(w)
    }
}

impl Default for AdvLogisticsWorld {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1000_ops_conservation_and_m9_exclusion() {
        let mut w = AdvLogisticsWorld::new();
        for (item, qty) in [
            ("material.iron_plate", 500),
            ("component.mechanical_parts", 500),
            ("component.basic_circuit", 100),
            ("component.machine_frame", 100),
            ("material.iron_rod", 100),
            ("material.steel_ingot", 400),
            ("material.copper_ingot", 400),
        ] {
            let _ = w.grant_stock("alice", item, qty);
        }
        assert_eq!(w.place_node("bad_m9", "alice", "machine.rail_station", (0, 0)).err().as_deref(), Some("M9_SCOPE_EXCLUDED"));
        let spl = w.place_node("n1", "alice", "build.belt_splitter", (0, 0)).ok().unwrap_or(0);
        let flt = w.place_node("n2", "alice", "build.belt_filter", (0, 0)).ok().unwrap_or(0);
        let lft = w.place_node("n3", "alice", "build.belt_lift", (0, 0)).ok().unwrap_or(0);
        let mrg = w.place_node("n4", "alice", "build.belt_merger", (1, 0)).ok().unwrap_or(0);
        let sto = w.place_node("n5", "alice", "build.bulk_storage", (1, 0)).ok().unwrap_or(0);
        let sto2 = w.place_node("n5b", "alice", "build.bulk_storage", (1, 0)).ok().unwrap_or(0);
        let _sup = w.place_node("n6", "alice", "build.belt_support", (0, 0)).ok().unwrap_or(0);

        assert_eq!(w.connect_ports("alice", spl, flt, PortMedium::SolidItem, PortMedium::FluidVolume).err().as_deref(), Some("INCOMPATIBLE_PORT_TYPE"));
        assert!(w.connect_ports("alice", spl, flt, PortMedium::SolidItem, PortMedium::SolidItem).is_ok());
        assert!(w.connect_ports("alice", spl, lft, PortMedium::SolidItem, PortMedium::SolidItem).is_ok());
        assert!(w.connect_ports("alice", flt, mrg, PortMedium::SolidItem, PortMedium::SolidItem).is_ok());
        assert!(w.connect_ports("alice", lft, mrg, PortMedium::SolidItem, PortMedium::SolidItem).is_ok());
        assert!(w.connect_ports("alice", mrg, sto, PortMedium::SolidItem, PortMedium::SolidItem).is_ok());
        assert!(w.connect_ports("alice", mrg, sto2, PortMedium::SolidItem, PortMedium::SolidItem).is_ok());

        for i in 0..380 {
            let it = if i % 2 == 0 { "material.steel_ingot" } else { "material.copper_ingot" };
            let _ = w.deposit_item("alice", spl, it);
            let _ = w.step_node(spl);
            let _ = w.step_node(flt);
            let _ = w.step_node(lft);
            let _ = w.settle_boundary_escrows();
            let _ = w.step_node(mrg);
        }
        assert!(w.routed_operations >= 1000);
        assert_eq!(w.total_tracked_items(), w.total_minted_items);
        // Unload & restore region (1,0)
        assert_eq!(w.unload_region((1, 0)), 3);
        assert_eq!(w.total_tracked_items(), w.total_minted_items);
        assert_eq!(w.restore_region((1, 0)), 3);
        assert_eq!(w.total_tracked_items(), w.total_minted_items);
        // Remove segment with items returns exact contents once
        let _ = w.deposit_item("alice", spl, "material.steel_ingot");
        let ret = w.remove_node("rem_spl", "alice", spl).ok().unwrap_or(0);
        assert!(ret >= 1);
        assert_eq!(w.remove_node("rem_spl", "alice", spl).ok().unwrap_or(0), ret); // idempotent
        assert_eq!(w.total_tracked_items(), w.total_minted_items);
        // Repeat unload on already unloaded region must not overwrite!
        assert_eq!(w.unload_region((1, 0)), 3);
        assert_eq!(w.unload_region((1, 0)), 0);
        assert_eq!(w.total_tracked_items(), w.total_minted_items);
        assert_eq!(w.restore_region((1, 0)), 3);
        // Snapshot tamper rejection checks
        let snap = w.save_snapshot().ok().unwrap_or_default();
        assert!(AdvLogisticsWorld::load_snapshot(&snap).is_ok());
        let mut s_next = w.clone();
        s_next.next_node_id = 1;
        assert!(AdvLogisticsWorld::load_snapshot(&s_next.save_snapshot().ok().unwrap_or_default()).err().unwrap_or_default().starts_with("CORRUPT_NODE_ID"));
        let mut s_cons = w.clone();
        s_cons.total_minted_items += 1;
        assert_eq!(AdvLogisticsWorld::load_snapshot(&s_cons.save_snapshot().ok().unwrap_or_default()).err().as_deref(), Some("CONSERVATION_MISMATCH_ON_LOAD"));
    }

    #[test]
    fn test_audit_hardening_filter_bounds_atomic_deposit_and_snapshot_tamper() {
        let mut w = AdvLogisticsWorld::new();
        for (item, qty) in [
            ("material.iron_plate", 200),
            ("component.mechanical_parts", 200),
            ("component.basic_circuit", 50),
            ("component.machine_frame", 50),
            ("material.iron_rod", 50),
            ("material.steel_ingot", 100),
            ("material.copper_ingot", 100),
        ] {
            let _ = w.grant_stock("alice", item, qty);
        }
        // 1. 1-output BeltFilter MUST NOT bypass non-matching items!
        let flt1 = w.place_node("f1", "alice", "build.belt_filter", (0, 0)).ok().unwrap_or(0);
        let sto_only = w.place_node("s1", "alice", "build.bulk_storage", (0, 0)).ok().unwrap_or(0);
        assert!(w.connect_ports("alice", flt1, sto_only, PortMedium::SolidItem, PortMedium::SolidItem).is_ok());
        assert!(w.configure_filter("alice", flt1, Some("material.steel_ingot"), None).is_ok());
        assert!(w.deposit_item("alice", flt1, "material.copper_ingot").is_ok());
        assert_eq!(w.step_node(flt1).ok(), Some(false));
        assert!(w.nodes[&sto_only].buffer.is_empty());
        assert_eq!(w.nodes[&flt1].fault_state, FaultState::OutputBlocked);
        // Add secondary output -> non-matching copper routes ONLY to secondary output!
        let sto_sec = w.place_node("s2", "alice", "build.bulk_storage", (0, 0)).ok().unwrap_or(0);
        assert!(w.connect_ports("alice", flt1, sto_sec, PortMedium::SolidItem, PortMedium::SolidItem).is_ok());
        assert_eq!(w.step_node(flt1).ok(), Some(true));
        assert!(w.nodes[&sto_only].buffer.is_empty());
        assert_eq!(w.nodes[&sto_sec].buffer.len(), 1);

        // 2. Atomic deposit_item: rejected DESTINATION_FULL leaves hash & fault_state byte-identical!
        let small = w.place_node("sm", "alice", "build.belt_merger", (0, 0)).ok().unwrap_or(0);
        for _ in 0..16 {
            assert!(w.deposit_item("alice", small, "material.steel_ingot").is_ok());
        }
        assert!(w.inject_fault("alice", small, FaultState::NoPower).is_ok());
        let h_before = w.canonical_sha256();
        assert_eq!(w.deposit_item("alice", small, "material.steel_ingot").err().as_deref(), Some("DESTINATION_FULL"));
        assert_eq!(w.canonical_sha256(), h_before);
        assert_eq!(w.nodes[&small].fault_state, FaultState::NoPower);

        // 3. Bounded cross-region boundary_escrows: cannot exceed dst.capacity (16)!
        let src_r0 = w.place_node("sr0", "alice", "build.bulk_storage", (0, 0)).ok().unwrap_or(0);
        let dst_r1 = w.place_node("dr1", "alice", "build.belt_merger", (1, 0)).ok().unwrap_or(0);
        assert!(w.connect_ports("alice", src_r0, dst_r1, PortMedium::SolidItem, PortMedium::SolidItem).is_ok());
        for _ in 0..25 {
            assert!(w.deposit_item("alice", src_r0, "material.steel_ingot").is_ok());
        }
        let mut esc_pushed = 0usize;
        for _ in 0..25 {
            if w.step_node(src_r0).ok() == Some(true) {
                esc_pushed += 1;
            }
        }
        assert_eq!(esc_pushed, 16);
        assert_eq!(w.boundary_escrows.len(), 16);

        // 4. remove_node prunes unloaded_regions outputs!
        let _ = w.unload_region((1, 0));
        let src_unloaded = w.place_node("su", "alice", "build.belt_merger", (2, 0)).ok().unwrap_or(0);
        let dst_live = w.place_node("dl", "alice", "build.bulk_storage", (0, 0)).ok().unwrap_or(0);
        assert!(w.connect_ports("alice", src_unloaded, dst_live, PortMedium::SolidItem, PortMedium::SolidItem).is_ok());
        assert_eq!(w.unload_region((2, 0)), 1);
        assert!(w.remove_node("rem_dl", "alice", dst_live).is_ok());
        assert_eq!(w.restore_region((2, 0)), 1);
        assert!(w.nodes[&src_unloaded].outputs.is_empty());

        // 5. Snapshot tamper attacks: u64 wrap overflow, rr_cursor=usize::MAX, next_tx_seq collision, orphaned unloaded key, M9 rail_station
        let raw_wrap = r#"{"schema_version":1,"topology_revision":1,"next_node_id":1,"next_tx_seq":1,"nodes":{},"unloaded_regions":{},"boundary_escrows":{},"player_inventories":{"alice":{"material.iron_plate":18446744073709551615,"material.steel_ingot":2}},"applied_requests":{},"blocked_events":0,"routed_operations":0,"total_minted_items":1}"#;
        assert_eq!(AdvLogisticsWorld::load_snapshot(raw_wrap).err().as_deref(), Some("TRACKED_ITEMS_OVERFLOW"));

        let mut s_rr = w.clone();
        if let Some(n) = s_rr.nodes.get_mut(&flt1) { n.rr_cursor = usize::MAX; }
        assert!(AdvLogisticsWorld::load_snapshot(&s_rr.save_snapshot().ok().unwrap_or_default()).err().unwrap_or_default().starts_with("CORRUPT_RR_CURSOR"));

        let mut s_tx = w.clone();
        s_tx.next_tx_seq = 1;
        assert!(AdvLogisticsWorld::load_snapshot(&s_tx.save_snapshot().ok().unwrap_or_default()).err().unwrap_or_default().starts_with("CORRUPT_ESCROW_TX_SEQ"));

        let mut s_m9 = w.clone();
        if let Some(n) = s_m9.nodes.get_mut(&sto_only) { n.spec_id = "machine.rail_station".to_string(); }
        assert_eq!(AdvLogisticsWorld::load_snapshot(&s_m9.save_snapshot().ok().unwrap_or_default()).err().as_deref(), Some("M9_SCOPE_EXCLUDED"));

        let mut s_ork = w.clone();
        if let Some(b) = s_ork.unloaded_regions.remove("1,0") {
            s_ork.unloaded_regions.insert("99,99".to_string(), b);
        }
        assert!(AdvLogisticsWorld::load_snapshot(&s_ork.save_snapshot().ok().unwrap_or_default()).err().unwrap_or_default().starts_with("CORRUPT_UNLOADED_REGION_KEY"));

        let sup_test = w.place_node("sup_t", "alice", "build.belt_support", (0, 0)).ok().unwrap_or(0);
        let mut s_sup_out = w.clone();
        if let Some(n) = s_sup_out.nodes.get_mut(&sup_test) { n.outputs.push(sto_only); }
        assert!(AdvLogisticsWorld::load_snapshot(&s_sup_out.save_snapshot().ok().unwrap_or_default()).err().unwrap_or_default().starts_with("CORRUPT_SUPPORT_OUTPUTS"));

        // 6. Comprehensive exact-code tests for all remaining load_snapshot & removed-node guards!
        // Removed node cannot be mutated via configure_filter / inject_fault
        assert_eq!(w.configure_filter("alice", dst_live, None, None).err().as_deref(), Some("NODE_REMOVED"));
        assert_eq!(w.inject_fault("alice", dst_live, FaultState::Faulted).err().as_deref(), Some("NODE_REMOVED"));

        // 6a) CORRUPT_NODE_SPEC_PARITY (tampered capacity & tampered paid_cost)
        let mut s_cap = w.clone();
        if let Some(n) = s_cap.nodes.get_mut(&sto_only) { n.capacity = 999; }
        assert!(AdvLogisticsWorld::load_snapshot(&s_cap.save_snapshot().ok().unwrap_or_default()).err().unwrap_or_default().starts_with("CORRUPT_NODE_SPEC_PARITY"));
        let mut s_cost = w.clone();
        if let Some(n) = s_cost.nodes.get_mut(&sto_only) { n.paid_cost.insert("material.iron_plate".into(), 1); }
        assert!(AdvLogisticsWorld::load_snapshot(&s_cost.save_snapshot().ok().unwrap_or_default()).err().unwrap_or_default().starts_with("CORRUPT_NODE_SPEC_PARITY"));

        // 6b) CORRUPT_REMOVED_NODE (removed node with non-empty buffer or inside unloaded_regions)
        let mut s_rem_buf = w.clone();
        if let Some(n) = s_rem_buf.nodes.get_mut(&dst_live) { n.buffer.push_back("material.steel_ingot".into()); }
        s_rem_buf.total_minted_items += 1;
        assert!(AdvLogisticsWorld::load_snapshot(&s_rem_buf.save_snapshot().ok().unwrap_or_default()).err().unwrap_or_default().starts_with("CORRUPT_REMOVED_NODE"));
        let mut s_un_rem = w.clone();
        if let Some(b) = s_un_rem.unloaded_regions.get_mut("1,0") {
            if let Some(n) = b.values_mut().next() { n.removed = true; }
        }
        assert!(AdvLogisticsWorld::load_snapshot(&s_un_rem.save_snapshot().ok().unwrap_or_default()).err().unwrap_or_default().starts_with("CORRUPT_REMOVED_NODE"));

        // 6c) EMPTY_UNLOADED_REGION_BUCKET
        let mut s_empty_b = w.clone();
        s_empty_b.unloaded_regions.insert("garbage".into(), BTreeMap::new());
        assert!(AdvLogisticsWorld::load_snapshot(&s_empty_b.save_snapshot().ok().unwrap_or_default()).err().unwrap_or_default().starts_with("EMPTY_UNLOADED_REGION_BUCKET"));

        // 6d) CORRUPT_NODE_OUTPUT (self-loop output)
        let mut s_loop = w.clone();
        if let Some(n) = s_loop.nodes.get_mut(&sto_only) { n.outputs.push(sto_only); }
        assert!(AdvLogisticsWorld::load_snapshot(&s_loop.save_snapshot().ok().unwrap_or_default()).err().unwrap_or_default().starts_with("CORRUPT_NODE_OUTPUT"));

        // 6e) Non-canonical tx- key ("tx-1") rejected by CORRUPT_ESCROW_TX_SEQ
        let mut s_noncan_tx = w.clone();
        s_noncan_tx.boundary_escrows.insert(
            "tx-1".into(),
            BoundaryEscrow { tx_id: "tx-1".into(), src_node: flt1, dst_node: sto_only, item_id: "material.steel_ingot".into(), owner_id: "alice".into() },
        );
        s_noncan_tx.total_minted_items += 1;
        assert!(AdvLogisticsWorld::load_snapshot(&s_noncan_tx.save_snapshot().ok().unwrap_or_default()).err().unwrap_or_default().starts_with("CORRUPT_ESCROW_TX_SEQ"));

        // 6f) ORPHAN_ESCROW_ENDPOINT (escrow referencing removed node)
        let mut s_orphan = w.clone();
        let tx_k = format!("tx-{:020}", s_orphan.next_tx_seq);
        s_orphan.next_tx_seq += 1;
        s_orphan.boundary_escrows.insert(
            tx_k.clone(),
            BoundaryEscrow { tx_id: tx_k, src_node: dst_live, dst_node: sto_only, item_id: "material.steel_ingot".into(), owner_id: "alice".into() },
        );
        s_orphan.total_minted_items += 1;
        assert!(AdvLogisticsWorld::load_snapshot(&s_orphan.save_snapshot().ok().unwrap_or_default()).err().unwrap_or_default().starts_with("ORPHAN_ESCROW_ENDPOINT"));

        // 6g) UNBOUNDED_ESCROW_EXCEEDS_CAPACITY on load
        let mut s_unb = w.clone();
        let tx_u = format!("tx-{:020}", s_unb.next_tx_seq);
        s_unb.next_tx_seq += 1;
        s_unb.boundary_escrows.insert(
            tx_u.clone(),
            BoundaryEscrow { tx_id: tx_u, src_node: src_r0, dst_node: dst_r1, item_id: "material.steel_ingot".into(), owner_id: "alice".into() },
        );
        s_unb.total_minted_items += 1;
        assert!(AdvLogisticsWorld::load_snapshot(&s_unb.save_snapshot().ok().unwrap_or_default()).err().unwrap_or_default().starts_with("UNBOUNDED_ESCROW_EXCEEDS_CAPACITY"));

        // 6h) EMPTY_REQUEST_ID_IN_SNAPSHOT
        let mut s_ereq = w.clone();
        s_ereq.applied_requests.insert(String::new(), IdempotencyEntry { payload_fingerprint: "x".into(), result_code: "1".into() });
        assert_eq!(AdvLogisticsWorld::load_snapshot(&s_ereq.save_snapshot().ok().unwrap_or_default()).err().as_deref(), Some("EMPTY_REQUEST_ID_IN_SNAPSHOT"));
    }
}
