//! Wild Fusion — Milestone M6 WP-F-007 Pure Deterministic Automation Core
//! Covers:
//!   - M6-010: Directed 0 kW conveyor belts (strictly paced 2 items/s = 500 ms/cell & 500 ms/item via
//!             `BELT_STEP_MS` and `next_depart_tick_ms`, backpressure release clamping, same-tick escrow
//!             staging pacing, 20-digit FIFO tx IDs, per-belt head-of-line blocking across
//!             `boundary_escrows`), cross-region boundary escrow handoff (`wf-handoff-core` / IF-07),
//!             full destination backpressure (`STOP_UPSTREAM_PRESERVE_BUFFER`), deterministic belt removal
//!             returning all in-transit & boundary-escrow items to owner inventory, and read-only visual
//!             projection isolation.
//!   - M6-011: Electric assembler (4 kW on real `wf-power-core` 10 kW generator grid) executing
//!             `recipe.mechanical_parts` (2 iron_ingot -> 1 mechanical_parts, 6_000 ms, 4 kW) and
//!             `recipe.basic_circuit` (1 iron_ingot + 2 wire -> 1 basic_circuit, 8_000 ms, 4 kW) via
//!             `wf-industry-core` (`MachineInstance` + `EventScheduler`), with strictly zero progress
//!             while `NoPower` or `OutputBlocked`, plus paid expansion consuming manufactured output
//!             (`recipe.conveyor_segment` -> `build.conveyor` + `component.basic_circuit` unlock).

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use wf_architecture_contracts::CanonicalHasher;
use wf_handoff_core::{CargoManifest, EscrowState};
pub use wf_industry_core::MachineState;
use wf_industry_core::{
    BeltLane, BeltMode, BeltSlot, EventKind, EventScheduler, MachineInstance, MachineKind,
    NonColorStatus,
};
use wf_power_core::{allocate_component, PowerGraph, PowerNode, PowerNodeKind, SheddingPolicy};

pub const M6_AUTOMATION_SCHEMA_VERSION: &str = "1.0";
pub const BELT_ITEMS_PER_SEC: u64 = 2;
pub const BELT_STEP_MS: u64 = 500;
pub const GENERATOR_CAPACITY_KW: u64 = 10;
pub const ASSEMBLER_DEMAND_KW: u64 = 4;
pub const RECIPE_MECH_PARTS_MS: u64 = 6_000;
pub const RECIPE_BASIC_CIRCUIT_MS: u64 = 8_000;
pub const BACKPRESSURE_RULE: &str = "STOP_UPSTREAM_PRESERVE_BUFFER";
pub const BELT_REMOVAL_RULE: &str = "RETURN_IN_TRANSIT_AND_ESCROW_TO_OWNER_INVENTORY";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutomationError {
    pub code: String,
    pub message: String,
}

impl AutomationError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeSpec {
    pub recipe_id: String,
    pub station: String,
    pub inputs: BTreeMap<String, u64>,
    pub outputs: BTreeMap<String, u64>,
    pub duration_ms: u64,
    pub demand_kw: u64,
}

pub fn m6_automation_recipes() -> BTreeMap<String, RecipeSpec> {
    let mut out = BTreeMap::new();
    out.insert(
        "recipe.mechanical_parts".to_string(),
        RecipeSpec {
            recipe_id: "recipe.mechanical_parts".to_string(),
            station: "assembler".to_string(),
            inputs: BTreeMap::from([("material.iron_ingot".to_string(), 2)]),
            outputs: BTreeMap::from([("component.mechanical_parts".to_string(), 1)]),
            duration_ms: RECIPE_MECH_PARTS_MS,
            demand_kw: ASSEMBLER_DEMAND_KW,
        },
    );
    out.insert(
        "recipe.basic_circuit".to_string(),
        RecipeSpec {
            recipe_id: "recipe.basic_circuit".to_string(),
            station: "assembler".to_string(),
            inputs: BTreeMap::from([
                ("material.iron_ingot".to_string(), 1),
                ("component.wire".to_string(), 2),
            ]),
            outputs: BTreeMap::from([("component.basic_circuit".to_string(), 1)]),
            duration_ms: RECIPE_BASIC_CIRCUIT_MS,
            demand_kw: ASSEMBLER_DEMAND_KW,
        },
    );
    out.insert(
        "recipe.conveyor_segment".to_string(),
        RecipeSpec {
            recipe_id: "recipe.conveyor_segment".to_string(),
            station: "workbench".to_string(),
            inputs: BTreeMap::from([
                ("material.iron_ingot".to_string(), 1),
                ("component.mechanical_parts".to_string(), 1),
            ]),
            outputs: BTreeMap::from([("component.conveyor_segment".to_string(), 2)]),
            duration_ms: 5_000,
            demand_kw: 0,
        },
    );
    out
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageNode {
    pub storage_id: String,
    pub region_id: String,
    pub owner_player_id: String,
    pub max_items: u64,
    pub items: BTreeMap<String, u64>,
}

impl StorageNode {
    pub fn total_items_u128(&self) -> Option<u128> {
        let mut sum = 0u128;
        for &v in self.items.values() {
            sum = sum.checked_add(v as u128)?;
        }
        Some(sum)
    }

    pub fn total_items(&self) -> u64 {
        self.total_items_u128()
            .and_then(|v| u64::try_from(v).ok())
            .unwrap_or(u64::MAX)
    }

    pub fn can_accept(&self, qty: u64) -> bool {
        self.total_items_u128()
            .and_then(|t| t.checked_add(qty as u128))
            .map(|n| n <= self.max_items as u128)
            .unwrap_or(false)
    }

    pub fn deposit(&mut self, item_id: &str, qty: u64) -> Result<(), AutomationError> {
        if qty == 0 {
            return Err(AutomationError::new("INVALID_QTY", "qty must be > 0"));
        }
        if !self.can_accept(qty) {
            return Err(AutomationError::new(
                "DESTINATION_FULL",
                format!(
                    "storage '{}' full ({:?} + {} > {})",
                    self.storage_id,
                    self.total_items_u128(),
                    qty,
                    self.max_items
                ),
            ));
        }
        let cur = *self.items.get(item_id).unwrap_or(&0);
        let next = cur
            .checked_add(qty)
            .ok_or_else(|| AutomationError::new("ARITHMETIC_OVERFLOW", "storage stack overflow"))?;
        self.items.insert(item_id.to_string(), next);
        Ok(())
    }

    pub fn withdraw(&mut self, item_id: &str, qty: u64) -> Result<(), AutomationError> {
        if qty == 0 {
            return Err(AutomationError::new("INVALID_QTY", "qty must be > 0"));
        }
        let cur = *self.items.get(item_id).unwrap_or(&0);
        if cur < qty {
            return Err(AutomationError::new(
                "INSUFFICIENT_STOCK",
                format!("storage '{}' has {} {}, need {}", self.storage_id, cur, item_id, qty),
            ));
        }
        if cur == qty {
            self.items.remove(item_id);
        } else {
            self.items.insert(item_id.to_string(), cur - qty);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectedBeltSegment {
    pub belt_id: String,
    pub owner_player_id: String,
    pub from_node_id: String,
    pub to_node_id: String,
    pub from_region: String,
    pub to_region: String,
    pub direction_vec_mm: [i64; 3],
    pub lane: BeltLane,
    pub next_depart_tick_ms: u64,
    pub backpressure_events: u64,
    pub delivered_count: u64,
}

impl DirectedBeltSegment {
    pub fn step_interval_ms(&self) -> u64 {
        let rate = self.lane.throughput_items_per_sec;
        if rate == 0 {
            BELT_STEP_MS
        } else {
            (1_000 / rate).max(1)
        }
    }

    pub fn in_flight_u128(&self) -> Option<u128> {
        let mut sum = 0u128;
        for s in &self.lane.buffer {
            sum = sum.checked_add(s.qty as u128)?;
        }
        Some(sum)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoundaryEscrowRecord {
    pub tx_id: String,
    pub belt_id: String,
    pub to_node_id: String,
    pub manifest: CargoManifest,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssemblerUnit {
    pub machine_id: String,
    pub region_id: String,
    pub owner_player_id: String,
    pub demand_kw: u64,
    pub allocated_kw: u64,
    pub active_recipe_id: Option<String>,
    pub progress_ms: u64,
    pub target_duration_ms: u64,
    pub last_tick_ms: u64,
    pub zero_progress_unpowered_ms: u64,
    pub zero_progress_blocked_ms: u64,
    pub completed_recipes: BTreeMap<String, u64>,
    pub inner: MachineInstance,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BeltVisualItem {
    pub belt_id: String,
    pub item_id: String,
    pub qty: u64,
    pub interp_offset_mm: i64,
}

/// Strictly read-only client presentation copy; mutating or submitting this never affects authoritative state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BeltVisualProjection {
    pub read_only: bool,
    pub authoritative: bool,
    pub snapshot_revision: u64,
    pub now_ms: u64,
    pub visual_items: Vec<BeltVisualItem>,
    pub projection_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BeltRemovalReceipt {
    pub request_id: String,
    pub belt_id: String,
    pub recovery_player_id: String,
    pub rule: String,
    pub recovered_items: BTreeMap<String, u64>,
    pub recovered_escrow_txs: Vec<String>,
    pub replayed_idempotent: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutomationEventLogEntry {
    pub tick_ms: u64,
    pub kind: String,
    pub entity_id: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerifiedAutomationSnapshot {
    pub schema_version: String,
    pub world: AutomationWorld,
    pub digest_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutomationWorld {
    pub schema_version: String,
    pub revision: u64,
    pub now_ms: u64,
    pub generator_id: String,
    pub generator_fueled: bool,
    pub breaker_closed: bool,
    pub next_escrow_seq: u64,
    pub player_inventories: BTreeMap<String, BTreeMap<String, u64>>,
    pub storages: BTreeMap<String, StorageNode>,
    pub belts: BTreeMap<String, DirectedBeltSegment>,
    pub boundary_escrows: BTreeMap<String, BoundaryEscrowRecord>,
    pub settled_boundary_txs: BTreeSet<String>,
    pub assemblers: BTreeMap<String, AssemblerUnit>,
    pub unlocked_expansions: BTreeSet<String>,
    pub scheduler: EventScheduler,
    pub initial_ledger: BTreeMap<String, u64>,
    pub source_credits: BTreeMap<String, u64>,
    pub sink_debits: BTreeMap<String, u64>,
    pub processed_requests: BTreeMap<String, String>,
    pub removal_receipts: BTreeMap<String, BeltRemovalReceipt>,
    pub event_log: Vec<AutomationEventLogEntry>,
}

fn check_add_item(map: &BTreeMap<String, u64>, item_id: &str, qty: u64) -> Result<u64, AutomationError> {
    let cur = *map.get(item_id).unwrap_or(&0);
    cur.checked_add(qty)
        .ok_or_else(|| AutomationError::new("ARITHMETIC_OVERFLOW", format!("overflow adding {} {}", qty, item_id)))
}

fn add_item(map: &mut BTreeMap<String, u64>, item_id: &str, qty: u64) -> Result<(), AutomationError> {
    if qty == 0 {
        return Ok(());
    }
    let next = check_add_item(map, item_id, qty)?;
    map.insert(item_id.to_string(), next);
    Ok(())
}

fn sub_item(map: &mut BTreeMap<String, u64>, item_id: &str, qty: u64) -> Result<(), AutomationError> {
    if qty == 0 {
        return Err(AutomationError::new("INVALID_QTY", "qty must be > 0"));
    }
    let cur = *map.get(item_id).unwrap_or(&0);
    if cur < qty {
        return Err(AutomationError::new(
            "INSUFFICIENT_STOCK",
            format!("need {} {}, have {}", qty, item_id, cur),
        ));
    }
    if cur == qty {
        map.remove(item_id);
    } else {
        map.insert(item_id.to_string(), cur - qty);
    }
    Ok(())
}

fn req_fingerprint(tag: &str, parts_str: &[&str], parts_u64: &[u64]) -> String {
    let mut h = CanonicalHasher::new("wf-f007-req-fp/1.0");
    h.write_str(tag);
    h.write_u64(parts_str.len() as u64);
    for s in parts_str {
        h.write_str(s);
    }
    h.write_u64(parts_u64.len() as u64);
    for &n in parts_u64 {
        h.write_u64(n);
    }
    h.finalize_hex()
}

fn map_sum_u128(map: &BTreeMap<String, u64>) -> Option<u128> {
    let mut sum = 0u128;
    for &v in map.values() {
        sum = sum.checked_add(v as u128)?;
    }
    Some(sum)
}

fn belt_mode_str(m: BeltMode) -> &'static str {
    match m {
        BeltMode::Passive => "passive",
        BeltMode::Powered => "powered",
    }
}

fn machine_kind_str(k: MachineKind) -> &'static str {
    match k {
        MachineKind::Extractor => "extractor",
        MachineKind::Smelter => "smelter",
        MachineKind::Assembler => "assembler",
    }
}

fn escrow_state_str(s: EscrowState) -> &'static str {
    match s {
        EscrowState::Prepared => "prepared",
        EscrowState::InTransit => "in_transit",
        EscrowState::Settled => "settled",
        EscrowState::Aborted => "aborted",
    }
}

fn exact_scheduler_next_seq(sched: &EventScheduler) -> u64 {
    serde_json::to_value(sched)
        .ok()
        .and_then(|v| v.get("next_seq").and_then(|n| n.as_u64()))
        .unwrap_or(0)
}

impl AutomationWorld {
    /// Seeds a deterministic M6 factory world with:
    /// - `storage.src.01` (`reg:0_0`, cap 32): seeded with `12 material.iron_ingot`, `4 component.wire`
    /// - `storage.dst.01` (`reg:1_0`, cap 4 — intentionally bounded for backpressure test!)
    /// - `belt.cross.01`: directed `storage.src.01` (`reg:0_0`) -> `storage.dst.01` (`reg:1_0`), 0 kW, 2 items/s, cap 6
    /// - `assembler.01` (`reg:0_0`, 4 kW, input cap 16, output cap 1 — bounded for OutputBlocked test!)
    /// - `belt.to_asm.01`: directed `storage.src.01` -> `assembler.01`, 0 kW, 2 items/s, cap 6
    /// - `gen.01` (`10 kW` coal generator wired to `assembler.01` via `power.pole.01`)
    pub fn seeded_m6_factory() -> Self {
        let mut storages = BTreeMap::new();
        let src_items = BTreeMap::from([
            ("material.iron_ingot".to_string(), 12u64),
            ("component.wire".to_string(), 4u64),
        ]);
        storages.insert(
            "storage.src.01".to_string(),
            StorageNode {
                storage_id: "storage.src.01".to_string(),
                region_id: "reg:0_0".to_string(),
                owner_player_id: "player_alpha".to_string(),
                max_items: 32,
                items: src_items.clone(),
            },
        );
        storages.insert(
            "storage.dst.01".to_string(),
            StorageNode {
                storage_id: "storage.dst.01".to_string(),
                region_id: "reg:1_0".to_string(),
                owner_player_id: "player_alpha".to_string(),
                max_items: 4,
                items: BTreeMap::new(),
            },
        );
        storages.insert(
            "storage.exp.01".to_string(),
            StorageNode {
                storage_id: "storage.exp.01".to_string(),
                region_id: "reg:0_0".to_string(),
                owner_player_id: "player_alpha".to_string(),
                max_items: 16,
                items: BTreeMap::new(),
            },
        );

        let mut belts = BTreeMap::new();
        belts.insert(
            "belt.cross.01".to_string(),
            DirectedBeltSegment {
                belt_id: "belt.cross.01".to_string(),
                owner_player_id: "player_alpha".to_string(),
                from_node_id: "storage.src.01".to_string(),
                to_node_id: "storage.dst.01".to_string(),
                from_region: "reg:0_0".to_string(),
                to_region: "reg:1_0".to_string(),
                direction_vec_mm: [1_000, 0, 0],
                lane: BeltLane::new("belt.cross.01", BeltMode::Passive, 2, 6),
                next_depart_tick_ms: 0,
                backpressure_events: 0,
                delivered_count: 0,
            },
        );
        belts.insert(
            "belt.to_asm.01".to_string(),
            DirectedBeltSegment {
                belt_id: "belt.to_asm.01".to_string(),
                owner_player_id: "player_alpha".to_string(),
                from_node_id: "storage.src.01".to_string(),
                to_node_id: "assembler.01".to_string(),
                from_region: "reg:0_0".to_string(),
                to_region: "reg:0_0".to_string(),
                direction_vec_mm: [0, 1_000, 0],
                lane: BeltLane::new("belt.to_asm.01", BeltMode::Passive, 2, 6),
                next_depart_tick_ms: 0,
                backpressure_events: 0,
                delivered_count: 0,
            },
        );

        let mut assemblers = BTreeMap::new();
        assemblers.insert(
            "assembler.01".to_string(),
            AssemblerUnit {
                machine_id: "assembler.01".to_string(),
                region_id: "reg:0_0".to_string(),
                owner_player_id: "player_alpha".to_string(),
                demand_kw: ASSEMBLER_DEMAND_KW,
                allocated_kw: 0,
                active_recipe_id: None,
                progress_ms: 0,
                target_duration_ms: 0,
                last_tick_ms: 0,
                zero_progress_unpowered_ms: 0,
                zero_progress_blocked_ms: 0,
                completed_recipes: BTreeMap::new(),
                inner: MachineInstance::new("assembler.01", MachineKind::Assembler, 16, 1),
            },
        );

        let mut player_inventories = BTreeMap::new();
        player_inventories.insert("player_alpha".to_string(), BTreeMap::new());

        let mut world = Self {
            schema_version: M6_AUTOMATION_SCHEMA_VERSION.to_string(),
            revision: 0,
            now_ms: 0,
            generator_id: "gen.01".to_string(),
            generator_fueled: true,
            breaker_closed: true,
            next_escrow_seq: 0,
            player_inventories,
            storages,
            belts,
            boundary_escrows: BTreeMap::new(),
            settled_boundary_txs: BTreeSet::new(),
            assemblers,
            unlocked_expansions: BTreeSet::new(),
            scheduler: EventScheduler::new(),
            initial_ledger: src_items,
            source_credits: BTreeMap::new(),
            sink_debits: BTreeMap::new(),
            processed_requests: BTreeMap::new(),
            removal_receipts: BTreeMap::new(),
            event_log: Vec::new(),
        };
        let _ = world.recompute_power();
        world
    }

    pub fn player_item_qty(&self, player_id: &str, item_id: &str) -> u64 {
        self.player_inventories
            .get(player_id)
            .and_then(|inv| inv.get(item_id))
            .copied()
            .unwrap_or(0)
    }

    pub fn storage_item_qty(&self, storage_id: &str, item_id: &str) -> u64 {
        self.storages
            .get(storage_id)
            .and_then(|s| s.items.get(item_id))
            .copied()
            .unwrap_or(0)
    }

    fn node_region(&self, node_id: &str) -> Option<&str> {
        if let Some(st) = self.storages.get(node_id) {
            Some(st.region_id.as_str())
        } else if let Some(asm) = self.assemblers.get(node_id) {
            Some(asm.region_id.as_str())
        } else {
            None
        }
    }

    fn log_event(&mut self, kind: &str, entity_id: &str, detail: impl Into<String>) {
        self.event_log.push(AutomationEventLogEntry {
            tick_ms: self.now_ms,
            kind: kind.to_string(),
            entity_id: entity_id.to_string(),
            detail: detail.into(),
        });
    }

    /// Strictly read-only idempotency pre-check: NEVER leaks/records `request_id` on downstream error.
    fn check_idempotency(&self, request_id: &str, fingerprint: &str) -> Result<bool, AutomationError> {
        if request_id.trim().is_empty() {
            return Err(AutomationError::new("INVALID_REQUEST_ID", "empty request_id"));
        }
        if let Some(prev) = self.processed_requests.get(request_id) {
            if prev == fingerprint {
                return Ok(true);
            }
            return Err(AutomationError::new(
                "IDEMPOTENCY_CONFLICT",
                format!("request_id '{}' reused with different payload", request_id),
            ));
        }
        Ok(false)
    }

    fn record_idempotency(&mut self, request_id: &str, fingerprint: String) {
        self.processed_requests.insert(request_id.to_string(), fingerprint);
    }

    /// Fallible IF-04 `wf-power-core::PowerGraph` solver (zero `.expect()` panics).
    pub fn try_solve_power_allocations(&self) -> Result<BTreeMap<String, u64>, AutomationError> {
        let mut graph = PowerGraph::new();
        let gen_kind = if self.generator_fueled && self.breaker_closed {
            PowerNodeKind::Generator {
                capacity_kw: GENERATOR_CAPACITY_KW,
            }
        } else {
            PowerNodeKind::Relay
        };
        graph
            .add_node(PowerNode {
                id: self.generator_id.clone(),
                spec: gen_kind,
            })
            .map_err(|e| AutomationError::new("CORRUPT_POWER_GRAPH", format!("{:?}", e)))?;
        graph
            .add_node(PowerNode {
                id: "power.pole.01".to_string(),
                spec: PowerNodeKind::Relay,
            })
            .map_err(|e| AutomationError::new("CORRUPT_POWER_GRAPH", format!("{:?}", e)))?;
        if self.breaker_closed {
            graph
                .add_edge(&self.generator_id, "power.pole.01")
                .map_err(|e| AutomationError::new("CORRUPT_POWER_GRAPH", format!("{:?}", e)))?;
        }
        for asm in self.assemblers.values() {
            graph
                .add_node(PowerNode {
                    id: asm.machine_id.clone(),
                    spec: PowerNodeKind::Consumer {
                        demand_kw: asm.demand_kw,
                        priority_tier: 1,
                    },
                })
                .map_err(|e| AutomationError::new("CORRUPT_POWER_GRAPH", format!("{:?}", e)))?;
            graph
                .add_edge("power.pole.01", &asm.machine_id)
                .map_err(|e| AutomationError::new("CORRUPT_POWER_GRAPH", format!("{:?}", e)))?;
        }
        let mut alloc_map: BTreeMap<String, u64> = BTreeMap::new();
        let comps = graph
            .ensure_components()
            .map_err(|e| AutomationError::new("CORRUPT_POWER_GRAPH", format!("{:?}", e)))?
            .to_vec();
        for comp in &comps {
            let res = allocate_component(&graph, comp, SheddingPolicy::Priority);
            for c in res.consumers {
                alloc_map.insert(c.node_id, c.supplied_kw);
            }
        }
        Ok(alloc_map)
    }

    /// Recomputes assembler power state cleanly using fallible `try_solve_power_allocations` (no panics).
    pub fn recompute_power(&mut self) -> Result<(), AutomationError> {
        let alloc_map = self.try_solve_power_allocations()?;
        for asm in self.assemblers.values_mut() {
            let alloc = *alloc_map.get(&asm.machine_id).unwrap_or(&0);
            let was_powered = asm.inner.powered;
            asm.allocated_kw = alloc;
            asm.inner.powered = alloc >= asm.demand_kw;
            if !asm.inner.powered {
                asm.inner.status = NonColorStatus::StarvedPowerOff;
                if was_powered {
                    if let MachineState::Running { ref mut event_rev, .. } = asm.inner.state {
                        asm.inner.current_rev = asm.inner.current_rev.saturating_add(1);
                        *event_rev = asm.inner.current_rev;
                    }
                }
            } else if !was_powered {
                if let MachineState::Running {
                    ref op_id,
                    ref mut event_rev,
                    ref mut finish_tick_ms,
                    ..
                } = asm.inner.state
                {
                    let rem = asm.target_duration_ms.saturating_sub(asm.progress_ms);
                    asm.inner.current_rev = asm.inner.current_rev.saturating_add(1);
                    *event_rev = asm.inner.current_rev;
                    *finish_tick_ms = self.now_ms.saturating_add(rem);
                    asm.inner.status = NonColorStatus::OkRunning;
                    self.scheduler.schedule(
                        *finish_tick_ms,
                        asm.machine_id.clone(),
                        op_id.clone(),
                        asm.inner.current_rev,
                        EventKind::JobComplete,
                    );
                } else if matches!(asm.inner.state, MachineState::Idle) {
                    asm.inner.status = NonColorStatus::OkIdle;
                } else if matches!(asm.inner.state, MachineState::BlockedOutput { .. }) {
                    asm.inner.status = NonColorStatus::BlockedOutputFull;
                }
            }
        }
        Ok(())
    }

    pub fn set_power_state(&mut self, generator_fueled: bool, breaker_closed: bool) {
        self.generator_fueled = generator_fueled;
        self.breaker_closed = breaker_closed;
        if self.recompute_power().is_ok() {
            self.revision = self.revision.saturating_add(1);
            self.log_event(
                "power_state_changed",
                &self.generator_id.clone(),
                format!("fueled={},breaker_closed={}", generator_fueled, breaker_closed),
            );
        }
    }

    /// Pushes `qty` items onto a directed belt from its exact declared `from_node_id`, expanding into
    /// unit-paced slots spaced by `step_interval_ms()` (`500 ms/cell` travel & `500 ms/item` = `2 items/s`).
    pub fn push_onto_belt(
        &mut self,
        request_id: &str,
        belt_id: &str,
        source_node_id: &str,
        item_id: &str,
        qty: u64,
    ) -> Result<bool, AutomationError> {
        if qty == 0 {
            return Err(AutomationError::new("INVALID_QTY", "qty must be > 0"));
        }
        let fp = req_fingerprint("push", &[belt_id, source_node_id, item_id], &[qty]);
        if self.check_idempotency(request_id, &fp)? {
            return Ok(true);
        }

        let (belt_from, lane_cap_ok) = {
            let b = self
                .belts
                .get(belt_id)
                .ok_or_else(|| AutomationError::new("UNKNOWN_BELT", belt_id))?;
            let cap_ok = b
                .in_flight_u128()
                .and_then(|c| c.checked_add(qty as u128))
                .map(|n| n <= b.lane.capacity_items as u128)
                .unwrap_or(false);
            (b.from_node_id.clone(), cap_ok)
        };
        if belt_from != source_node_id {
            return Err(AutomationError::new(
                "WRONG_BELT_DIRECTION",
                format!("belt '{}' input port is '{}', not '{}'", belt_id, belt_from, source_node_id),
            ));
        }
        if !lane_cap_ok {
            return Err(AutomationError::new(
                "BELT_BUFFER_FULL",
                format!("belt '{}' is full", belt_id),
            ));
        }

        if let Some(st) = self.storages.get_mut(source_node_id) {
            st.withdraw(item_id, qty)?;
        } else if let Some(asm) = self.assemblers.get_mut(source_node_id) {
            asm.inner
                .withdraw_output(item_id, qty)
                .map_err(|e| AutomationError::new(&e.code, e.message))?;
            let _ = asm.inner.try_unblock_output();
            if !asm.inner.powered {
                asm.inner.status = NonColorStatus::StarvedPowerOff;
            }
        } else {
            return Err(AutomationError::new("UNKNOWN_SOURCE_NODE", source_node_id));
        }

        let belt = self.belts.get_mut(belt_id).unwrap();
        let step_ms = belt.step_interval_ms();
        let travel_ms = belt.lane.length_cells.saturating_mul(step_ms);
        let mut min_ready = self.now_ms.saturating_add(travel_ms).max(belt.next_depart_tick_ms);
        if let Some(back) = belt.lane.buffer.back() {
            min_ready = min_ready.max(back.ready_tick_ms.saturating_add(step_ms));
        }
        for i in 0..qty {
            let ready = min_ready.saturating_add(i.saturating_mul(step_ms));
            belt.lane.buffer.push_back(BeltSlot {
                item_id: item_id.to_string(),
                qty: 1,
                ready_tick_ms: ready,
            });
        }

        self.record_idempotency(request_id, fp);
        self.revision = self.revision.saturating_add(1);
        self.log_event(
            "belt_push",
            belt_id,
            format!("from={} item={} qty={}", source_node_id, item_id, qty),
        );
        Ok(false)
    }

    fn destination_can_accept(&self, to_node_id: &str, qty: u64) -> bool {
        if let Some(st) = self.storages.get(to_node_id) {
            st.can_accept(qty)
        } else if let Some(asm) = self.assemblers.get(to_node_id) {
            map_sum_u128(&asm.inner.input_buf)
                .and_then(|t| t.checked_add(qty as u128))
                .map(|n| n <= asm.inner.max_input_items as u128)
                .unwrap_or(false)
        } else {
            false
        }
    }

    fn deliver_to_destination(&mut self, to_node_id: &str, item_id: &str, qty: u64) -> Result<(), AutomationError> {
        if let Some(st) = self.storages.get_mut(to_node_id) {
            st.deposit(item_id, qty)
        } else if let Some(asm) = self.assemblers.get_mut(to_node_id) {
            asm.inner
                .deposit_input(item_id, qty)
                .map_err(|e| AutomationError::new(&e.code, e.message))
        } else {
            Err(AutomationError::new("DISCONNECTED_BELT_ROUTE", to_node_id))
        }
    }

    /// Steps all directed belts and cross-region boundary escrows deterministically at `self.now_ms`:
    /// - Strict 20-digit FIFO ordering in `boundary_escrows` with per-belt head-of-line blocking
    /// - Strict `2 items/s` (`500 ms/item`) pacing via `next_depart_tick_ms`
    /// - Backpressure release clamping: while blocked at `now_ms`, `next_depart_tick_ms` clamps to `>= now_ms`,
    ///   so when destination frees up, at most 1 item exits per `500 ms` (never bursting stale buffered slots!).
    pub fn step_belts(&mut self) {
        // 1. Settle pending cross-region boundary escrows in strict 20-digit FIFO order with per-belt HOL blocking.
        let escrow_ids: Vec<String> = self.boundary_escrows.keys().cloned().collect();
        let mut hol_blocked_belts: BTreeSet<String> = BTreeSet::new();
        for tx_id in escrow_ids {
            let rec = self.boundary_escrows[&tx_id].clone();
            if hol_blocked_belts.contains(&rec.belt_id) {
                continue;
            }
            let (belt_ready, step_ms) = match self.belts.get(&rec.belt_id) {
                Some(b) => (b.next_depart_tick_ms <= self.now_ms, b.step_interval_ms()),
                None => (true, BELT_STEP_MS),
            };
            if !belt_ready {
                hol_blocked_belts.insert(rec.belt_id.clone());
                continue;
            }
            if self.destination_can_accept(&rec.to_node_id, rec.manifest.qty) {
                if self.settled_boundary_txs.contains(&tx_id) || !rec.manifest.verify() {
                    hol_blocked_belts.insert(rec.belt_id.clone());
                    continue;
                }
                if self
                    .deliver_to_destination(&rec.to_node_id, &rec.manifest.item_id, rec.manifest.qty)
                    .is_ok()
                {
                    self.boundary_escrows.remove(&tx_id);
                    self.settled_boundary_txs.insert(tx_id.clone());
                    if let Some(b) = self.belts.get_mut(&rec.belt_id) {
                        b.delivered_count = b.delivered_count.saturating_add(rec.manifest.qty);
                        b.next_depart_tick_ms = self.now_ms.saturating_add(step_ms);
                    }
                    self.revision = self.revision.saturating_add(1);
                    self.log_event(
                        "boundary_escrow_settled",
                        &rec.belt_id,
                        format!(
                            "tx={} item={} qty={} -> {}",
                            tx_id, rec.manifest.item_id, rec.manifest.qty, rec.to_node_id
                        ),
                    );
                } else {
                    hol_blocked_belts.insert(rec.belt_id.clone());
                }
            } else {
                hol_blocked_belts.insert(rec.belt_id.clone());
                if let Some(b) = self.belts.get_mut(&rec.belt_id) {
                    b.backpressure_events = b.backpressure_events.saturating_add(1);
                    b.next_depart_tick_ms = b.next_depart_tick_ms.max(self.now_ms);
                }
            }
        }

        // 2. Step each belt lane in deterministic key order with strict `next_depart_tick_ms` pacing.
        let belt_ids: Vec<String> = self.belts.keys().cloned().collect();
        for bid in belt_ids {
            loop {
                let (to_node, from_reg, to_reg, owner, front_qty, depart_ms, step_ms) = {
                    let b = &self.belts[&bid];
                    match b.lane.buffer.front() {
                        Some(slot) => {
                            let step = b.step_interval_ms();
                            let eff = slot.ready_tick_ms.max(b.next_depart_tick_ms);
                            (
                                b.to_node_id.clone(),
                                b.from_region.clone(),
                                b.to_region.clone(),
                                b.owner_player_id.clone(),
                                slot.qty,
                                eff,
                                step,
                            )
                        }
                        None => break,
                    }
                };
                if depart_ms > self.now_ms {
                    break;
                }
                let cross_region = from_reg != to_reg;
                let has_pending_escrow = self.boundary_escrows.values().any(|e| e.belt_id == bid);
                let dest_ok = self.destination_can_accept(&to_node, front_qty);
                if has_pending_escrow || !dest_ok {
                    // Backpressure rule: STOP_UPSTREAM_PRESERVE_BUFFER + release clamping!
                    let b = self.belts.get_mut(&bid).unwrap();
                    b.backpressure_events = b.backpressure_events.saturating_add(1);
                    b.next_depart_tick_ms = b.next_depart_tick_ms.max(self.now_ms);
                    self.log_event(
                        "belt_backpressure",
                        &bid,
                        format!("rule={} blocked_dest={}", BACKPRESSURE_RULE, to_node),
                    );
                    break;
                }
                let Some(slot) = self.belts.get_mut(&bid).unwrap().lane.pop_ready(self.now_ms, false) else {
                    break;
                };
                if cross_region {
                    let Some(next_seq) = self.next_escrow_seq.checked_add(1) else {
                        self.belts.get_mut(&bid).unwrap().lane.buffer.push_front(slot);
                        break;
                    };
                    let next_rev = self.revision.saturating_add(1);
                    let tx_id = format!("tx:belt:{}:{:020}", bid, next_seq);
                    let mut manifest = CargoManifest {
                        manifest_id: format!("manifest:{}", tx_id),
                        version: "1.0".to_string(),
                        item_id: slot.item_id.clone(),
                        qty: slot.qty,
                        owner_id: owner,
                        source_region: from_reg,
                        dest_region: to_reg,
                        owner_epoch: next_rev,
                        tx_id: tx_id.clone(),
                        state: EscrowState::InTransit,
                        manifest_sha256: String::new(),
                    }
                    .seal();
                    if self.deliver_to_destination(&to_node, &slot.item_id, slot.qty).is_ok() {
                        self.next_escrow_seq = next_seq;
                        manifest.state = EscrowState::Settled;
                        let _settled = manifest.seal();
                        self.settled_boundary_txs.insert(tx_id.clone());
                        let b = self.belts.get_mut(&bid).unwrap();
                        b.delivered_count = b.delivered_count.saturating_add(slot.qty);
                        b.next_depart_tick_ms = depart_ms.saturating_add(step_ms);
                        self.revision = next_rev;
                        self.log_event(
                            "belt_boundary_settled",
                            &bid,
                            format!("tx={} item={} qty={} -> {}", tx_id, slot.item_id, slot.qty, to_node),
                        );
                    } else {
                        self.belts.get_mut(&bid).unwrap().lane.buffer.push_front(slot);
                        break;
                    }
                } else if self.deliver_to_destination(&to_node, &slot.item_id, slot.qty).is_ok() {
                    let b = self.belts.get_mut(&bid).unwrap();
                    b.delivered_count = b.delivered_count.saturating_add(slot.qty);
                    b.next_depart_tick_ms = depart_ms.saturating_add(step_ms);
                    self.revision = self.revision.saturating_add(1);
                    self.log_event(
                        "belt_delivered",
                        &bid,
                        format!("item={} qty={} -> {}", slot.item_id, slot.qty, to_node),
                    );
                } else {
                    self.belts.get_mut(&bid).unwrap().lane.buffer.push_front(slot);
                    break;
                }
            }
        }
    }

    /// Stages a cross-region belt slot into an active `InTransit` boundary escrow with 20-digit FIFO tx ID,
    /// enforcing exact `2 items/s` (`500 ms/item`) same-tick pacing (`BELT_SLOT_NOT_READY` if paced).
    pub fn stage_boundary_escrow_from_belt(
        &mut self,
        belt_id: &str,
    ) -> Result<String, AutomationError> {
        // Atomic pre-check BEFORE mutating belt buffer or next_depart_tick_ms!
        let next_seq = self
            .next_escrow_seq
            .checked_add(1)
            .ok_or_else(|| AutomationError::new("ARITHMETIC_OVERFLOW", "escrow seq overflow"))?;
        let (to_node, owner, from_reg, to_reg, slot) = {
            let b = self
                .belts
                .get_mut(belt_id)
                .ok_or_else(|| AutomationError::new("UNKNOWN_BELT", belt_id))?;
            if b.from_region == b.to_region {
                return Err(AutomationError::new("NOT_CROSS_REGION_BELT", belt_id));
            }
            let front = b
                .lane
                .buffer
                .front()
                .ok_or_else(|| AutomationError::new("BELT_EMPTY", belt_id))?;
            let step_ms = b.step_interval_ms();
            let depart_ms = front.ready_tick_ms.max(b.next_depart_tick_ms);
            if depart_ms > self.now_ms {
                return Err(AutomationError::new(
                    "BELT_SLOT_NOT_READY",
                    format!("belt '{}' next paced departure is {} ms (now={} ms)", belt_id, depart_ms, self.now_ms),
                ));
            }
            let slot = b.lane.buffer.pop_front().unwrap();
            b.next_depart_tick_ms = self.now_ms.saturating_add(step_ms);
            (
                b.to_node_id.clone(),
                b.owner_player_id.clone(),
                b.from_region.clone(),
                b.to_region.clone(),
                slot,
            )
        };

        self.next_escrow_seq = next_seq;
        let next_rev = self.revision.saturating_add(1);
        let tx_id = format!("tx:escrow:{}:{:020}", belt_id, self.next_escrow_seq);
        let manifest = CargoManifest {
            manifest_id: format!("manifest:{}", tx_id),
            version: "1.0".to_string(),
            item_id: slot.item_id.clone(),
            qty: slot.qty,
            owner_id: owner,
            source_region: from_reg,
            dest_region: to_reg,
            owner_epoch: next_rev,
            tx_id: tx_id.clone(),
            state: EscrowState::InTransit,
            manifest_sha256: String::new(),
        }
        .seal();
        self.boundary_escrows.insert(
            tx_id.clone(),
            BoundaryEscrowRecord {
                tx_id: tx_id.clone(),
                belt_id: belt_id.to_string(),
                to_node_id: to_node,
                manifest,
            },
        );
        self.revision = next_rev;
        self.log_event("boundary_escrow_staged", belt_id, format!("tx={} qty={}", tx_id, slot.qty));
        Ok(tx_id)
    }

    /// Deterministically removes a belt segment under `BELT_REMOVAL_RULE`:
    /// atomically returns ALL in-transit belt items AND any unsettled boundary escrows for `belt_id`
    /// to `recovery_player_id` (must equal belt owner). Idempotent by `request_id`; zero empty map insertion on denial.
    pub fn remove_belt(
        &mut self,
        request_id: &str,
        belt_id: &str,
        recovery_player_id: &str,
    ) -> Result<BeltRemovalReceipt, AutomationError> {
        let fp = req_fingerprint("remove_belt", &[belt_id, recovery_player_id], &[]);
        if self.check_idempotency(request_id, &fp)? {
            let mut rec = self
                .removal_receipts
                .get(request_id)
                .cloned()
                .ok_or_else(|| AutomationError::new("MISSING_RECEIPT", request_id))?;
            rec.replayed_idempotent = true;
            return Ok(rec);
        }
        let owner = self
            .belts
            .get(belt_id)
            .ok_or_else(|| AutomationError::new("UNKNOWN_BELT", belt_id))?
            .owner_player_id
            .clone();
        if owner != recovery_player_id {
            return Err(AutomationError::new(
                "UNAUTHORIZED_RECOVERY_TARGET",
                format!("belt '{}' owner is '{}', not '{}'", belt_id, owner, recovery_player_id),
            ));
        }

        let mut recovered: BTreeMap<String, u64> = BTreeMap::new();
        for slot in &self.belts[belt_id].lane.buffer {
            add_item(&mut recovered, &slot.item_id, slot.qty)?;
        }
        let escrow_ids: Vec<String> = self
            .boundary_escrows
            .iter()
            .filter(|(_, r)| r.belt_id == belt_id)
            .map(|(k, _)| k.clone())
            .collect();
        for tx_id in &escrow_ids {
            let rec = &self.boundary_escrows[tx_id];
            add_item(&mut recovered, &rec.manifest.item_id, rec.manifest.qty)?;
        }
        if let Some(inv) = self.player_inventories.get(recovery_player_id) {
            for (item_id, &qty) in &recovered {
                check_add_item(inv, item_id, qty)?;
            }
        }

        let _belt = self.belts.remove(belt_id).unwrap();
        let mut recovered_escrows = Vec::new();
        for tx_id in escrow_ids {
            if self.boundary_escrows.remove(&tx_id).is_some() {
                recovered_escrows.push(tx_id);
            }
        }
        if !recovered.is_empty() {
            let inv = self.player_inventories.entry(recovery_player_id.to_string()).or_default();
            for (item_id, &qty) in &recovered {
                add_item(inv, item_id, qty)?;
            }
        }

        let receipt = BeltRemovalReceipt {
            request_id: request_id.to_string(),
            belt_id: belt_id.to_string(),
            recovery_player_id: recovery_player_id.to_string(),
            rule: BELT_REMOVAL_RULE.to_string(),
            recovered_items: recovered,
            recovered_escrow_txs: recovered_escrows,
            replayed_idempotent: false,
        };
        self.record_idempotency(request_id, fp);
        self.removal_receipts.insert(request_id.to_string(), receipt.clone());
        self.revision = self.revision.saturating_add(1);
        self.log_event(
            "belt_removed_reconciled",
            belt_id,
            format!("owner={} rule={}", recovery_player_id, BELT_REMOVAL_RULE),
        );
        Ok(receipt)
    }

    /// Produces a strictly read-only client visual projection for belts (integer mm interpolation).
    pub fn project_belt_visuals(&self) -> BeltVisualProjection {
        let mut items = Vec::new();
        for b in self.belts.values() {
            let total_travel = b.lane.travel_time_ms().max(1);
            let total_len_mm = i64::try_from(b.lane.length_cells)
                .unwrap_or(i64::MAX)
                .saturating_mul(1_000);
            for slot in &b.lane.buffer {
                let remaining = slot.ready_tick_ms.saturating_sub(self.now_ms).min(total_travel);
                let elapsed = total_travel.saturating_sub(remaining);
                let offset_mm = ((elapsed as i128 * total_len_mm as i128) / (total_travel as i128)) as i64;
                items.push(BeltVisualItem {
                    belt_id: b.belt_id.clone(),
                    item_id: slot.item_id.clone(),
                    qty: slot.qty,
                    interp_offset_mm: offset_mm,
                });
            }
        }
        let mut h = CanonicalHasher::new("wf-f007-visual-proj/1.0");
        h.write_u64(self.revision);
        h.write_u64(self.now_ms);
        h.write_u64(items.len() as u64);
        for vi in &items {
            h.write_str(&vi.belt_id);
            h.write_str(&vi.item_id);
            h.write_u64(vi.qty);
            h.write_i64(vi.interp_offset_mm);
        }
        BeltVisualProjection {
            read_only: true,
            authoritative: false,
            snapshot_revision: self.revision,
            now_ms: self.now_ms,
            visual_items: items,
            projection_sha256: h.finalize_hex(),
        }
    }

    /// Fail-closed guard proving visual projections can NEVER be promoted to authoritative belt state.
    pub fn reject_visual_projection_as_authority(
        &self,
        _proj: &BeltVisualProjection,
    ) -> Result<(), AutomationError> {
        Err(AutomationError::new(
            "VISUAL_PROJECTION_NOT_AUTHORITY",
            "belt visual projections are read-only presentation and cannot mutate authoritative ledger",
        ))
    }

    /// Starts an electric assembler recipe job via `wf-industry-core::MachineInstance::start_job`.
    pub fn start_assembler_job(
        &mut self,
        machine_id: &str,
        op_id: &str,
        recipe_id: &str,
    ) -> Result<(), AutomationError> {
        let recipes = m6_automation_recipes();
        let spec = recipes
            .get(recipe_id)
            .ok_or_else(|| AutomationError::new("UNKNOWN_RECIPE", recipe_id))?;
        if spec.station != "assembler" {
            return Err(AutomationError::new("WRONG_STATION", recipe_id));
        }
        // Pre-validate sink_debits & source_credits overflow bounds BEFORE starting job!
        for (in_item, &in_qty) in &spec.inputs {
            check_add_item(&self.sink_debits, in_item, in_qty)?;
        }
        for (out_item, &out_qty) in &spec.outputs {
            check_add_item(&self.source_credits, out_item, out_qty)?;
        }
        let asm = self
            .assemblers
            .get_mut(machine_id)
            .ok_or_else(|| AutomationError::new("UNKNOWN_MACHINE", machine_id))?;
        if matches!(asm.inner.state, MachineState::BlockedOutput { .. }) {
            asm.inner.status = NonColorStatus::BlockedOutputFull;
            return Err(AutomationError::new("OUTPUT_BLOCKED", "assembler output buffer blocked"));
        }
        if !asm.inner.powered || asm.allocated_kw < spec.demand_kw {
            asm.inner.status = NonColorStatus::StarvedPowerOff;
            return Err(AutomationError::new("STARVED_POWER_OFF", "assembler lacks 4 kW power"));
        }
        asm.inner
            .start_job(
                &mut self.scheduler,
                op_id,
                recipe_id,
                &spec.inputs,
                self.now_ms,
                spec.duration_ms,
            )
            .map_err(|e| AutomationError::new(&e.code, e.message))?;
        asm.active_recipe_id = Some(recipe_id.to_string());
        asm.progress_ms = 0;
        asm.target_duration_ms = spec.duration_ms;
        asm.last_tick_ms = self.now_ms;
        let alloc_kw = asm.allocated_kw;
        self.revision = self.revision.saturating_add(1);
        self.log_event(
            "assembler_job_started",
            machine_id,
            format!("op={} recipe={} kw={} duration_ms={}", op_id, recipe_id, alloc_kw, spec.duration_ms),
        );
        Ok(())
    }

    /// Advances simulation time deterministically in integer milliseconds.
    pub fn advance_time(&mut self, delta_ms: u64) {
        if delta_ms == 0 {
            return;
        }
        let target_ms = self.now_ms.saturating_add(delta_ms);
        self.now_ms = target_ms;

        for asm in self.assemblers.values_mut() {
            let dt = target_ms.saturating_sub(asm.last_tick_ms);
            asm.last_tick_ms = target_ms;
            match asm.inner.state {
                MachineState::Running { .. } => {
                    if asm.inner.powered && asm.allocated_kw >= asm.demand_kw {
                        asm.progress_ms = asm.progress_ms.saturating_add(dt).min(asm.target_duration_ms);
                        asm.inner.status = NonColorStatus::OkRunning;
                    } else {
                        asm.zero_progress_unpowered_ms = asm.zero_progress_unpowered_ms.saturating_add(dt);
                        asm.inner.status = NonColorStatus::StarvedPowerOff;
                    }
                }
                MachineState::BlockedOutput { .. } => {
                    asm.zero_progress_blocked_ms = asm.zero_progress_blocked_ms.saturating_add(dt);
                    asm.inner.status = NonColorStatus::BlockedOutputFull;
                }
                MachineState::Idle => {
                    if !asm.inner.powered {
                        asm.inner.status = NonColorStatus::StarvedPowerOff;
                    }
                }
            }
        }

        let recipes = m6_automation_recipes();
        while let Some(ev) = self.scheduler.pop_ready(target_ms) {
            let Some(asm) = self.assemblers.get_mut(&ev.machine_id) else {
                continue;
            };
            if !asm.inner.powered || asm.allocated_kw < asm.demand_kw {
                continue;
            }
            let recipe_id = match &asm.inner.state {
                MachineState::Running { recipe_id, .. } => recipe_id.clone(),
                _ => continue,
            };
            let Some(spec) = recipes.get(&recipe_id) else {
                continue;
            };
            // Pre-validate ledger arithmetic bounds BEFORE mutating machine state via handle_completion!
            let ledger_ok = spec
                .inputs
                .iter()
                .all(|(k, &q)| check_add_item(&self.sink_debits, k, q).is_ok())
                && spec
                    .outputs
                    .iter()
                    .all(|(k, &q)| check_add_item(&self.source_credits, k, q).is_ok());
            if !ledger_ok {
                continue;
            }
            let Ok(outcome) = asm.inner.handle_completion(&ev, &spec.outputs) else {
                continue;
            };
            if outcome == "completed" || outcome == "blocked_output" {
                for (in_item, &in_qty) in &spec.inputs {
                    add_item(&mut self.sink_debits, in_item, in_qty).expect("pre-checked sink_debits");
                }
                for (out_item, &out_qty) in &spec.outputs {
                    add_item(&mut self.source_credits, out_item, out_qty).expect("pre-checked source_credits");
                }
                let prev_cnt = *asm.completed_recipes.get(&recipe_id).unwrap_or(&0);
                asm.completed_recipes
                    .insert(recipe_id.clone(), prev_cnt.saturating_add(1));
                asm.active_recipe_id = None;
                asm.progress_ms = 0;
                asm.target_duration_ms = 0;
                self.revision = self.revision.saturating_add(1);
                let mid = ev.machine_id.clone();
                let oid = ev.op_id.clone();
                self.log_event(
                    "assembler_job_settled",
                    &mid,
                    format!("op={} recipe={} outcome={}", oid, recipe_id, outcome),
                );
            }
        }

        self.step_belts();
    }

    /// Withdraws manufactured output from an assembler to a player inventory and automatically unblocks `BlockedOutput`.
    pub fn withdraw_assembler_output_to_player(
        &mut self,
        machine_id: &str,
        player_id: &str,
        item_id: &str,
        qty: u64,
    ) -> Result<bool, AutomationError> {
        if qty == 0 {
            return Err(AutomationError::new("INVALID_QTY", "qty must be > 0"));
        }
        if let Some(inv) = self.player_inventories.get(player_id) {
            check_add_item(inv, item_id, qty)?;
        }
        let asm = self
            .assemblers
            .get_mut(machine_id)
            .ok_or_else(|| AutomationError::new("UNKNOWN_MACHINE", machine_id))?;
        asm.inner
            .withdraw_output(item_id, qty)
            .map_err(|e| AutomationError::new(&e.code, e.message))?;
        let unblocked = asm.inner.try_unblock_output();
        if !asm.inner.powered {
            asm.inner.status = NonColorStatus::StarvedPowerOff;
        }
        let inv = self.player_inventories.entry(player_id.to_string()).or_default();
        add_item(inv, item_id, qty)?;
        self.revision = self.revision.saturating_add(1);
        self.log_event(
            "assembler_output_withdrawn",
            machine_id,
            format!("player={} item={} qty={} unblocked={}", player_id, item_id, qty, unblocked),
        );
        Ok(unblocked)
    }

    /// Transfers an item from a storage node to a player inventory (atomic overflow check BEFORE debit!).
    pub fn withdraw_storage_to_player(
        &mut self,
        storage_id: &str,
        player_id: &str,
        item_id: &str,
        qty: u64,
    ) -> Result<(), AutomationError> {
        if qty == 0 {
            return Err(AutomationError::new("INVALID_QTY", "qty must be > 0"));
        }
        if let Some(inv) = self.player_inventories.get(player_id) {
            check_add_item(inv, item_id, qty)?;
        }
        let st = self
            .storages
            .get_mut(storage_id)
            .ok_or_else(|| AutomationError::new("UNKNOWN_STORAGE", storage_id))?;
        st.withdraw(item_id, qty)?;
        let inv = self.player_inventories.entry(player_id.to_string()).or_default();
        add_item(inv, item_id, qty)?;
        self.revision = self.revision.saturating_add(1);
        Ok(())
    }

    /// Crafts `recipe.conveyor_segment` at the workbench: `1 iron_ingot + 1 mechanical_parts -> 2 conveyor_segment`.
    /// Never inserts an empty `player_inventories` entry for an unseen player on denial.
    pub fn craft_conveyor_segments(
        &mut self,
        request_id: &str,
        player_id: &str,
    ) -> Result<bool, AutomationError> {
        let fp = req_fingerprint("craft_conveyor_segments", &[player_id], &[]);
        if self.check_idempotency(request_id, &fp)? {
            return Ok(true);
        }
        let recipes = m6_automation_recipes();
        let spec = &recipes["recipe.conveyor_segment"];
        let Some(existing_inv) = self.player_inventories.get(player_id) else {
            return Err(AutomationError::new("INSUFFICIENT_MATERIALS", "player has no inventory"));
        };
        for (item, &need) in &spec.inputs {
            if *existing_inv.get(item).unwrap_or(&0) < need {
                return Err(AutomationError::new("INSUFFICIENT_MATERIALS", format!("missing {} {}", need, item)));
            }
            check_add_item(&self.sink_debits, item, need)?;
        }
        for (item, &qty) in &spec.outputs {
            check_add_item(existing_inv, item, qty)?;
            check_add_item(&self.source_credits, item, qty)?;
        }

        let inv = self.player_inventories.get_mut(player_id).unwrap();
        for (item, &need) in &spec.inputs {
            sub_item(inv, item, need)?;
            add_item(&mut self.sink_debits, item, need)?;
        }
        for (item, &qty) in &spec.outputs {
            add_item(inv, item, qty)?;
            add_item(&mut self.source_credits, item, qty)?;
        }
        self.record_idempotency(request_id, fp);
        self.revision = self.revision.saturating_add(1);
        self.log_event("workbench_crafted", player_id, "recipe.conveyor_segment -> +2 component.conveyor_segment");
        Ok(false)
    }

    /// Paid expansion (`build.conveyor`): validates topology/geometry/regions & stock BEFORE debiting
    /// `1 component.conveyor_segment`. Never inserts empty `player_inventories` entry on unseen-player denial.
    pub fn place_expansion_belt(
        &mut self,
        request_id: &str,
        player_id: &str,
        belt_id: &str,
        from_node_id: &str,
        to_node_id: &str,
        from_region: &str,
        to_region: &str,
        length_cells: u64,
        capacity_items: u64,
    ) -> Result<bool, AutomationError> {
        let fp = req_fingerprint(
            "place_belt",
            &[player_id, belt_id, from_node_id, to_node_id, from_region, to_region],
            &[length_cells, capacity_items],
        );
        if self.check_idempotency(request_id, &fp)? {
            return Ok(true);
        }
        if belt_id.trim().is_empty() {
            return Err(AutomationError::new("INVALID_BELT_ID", "belt_id cannot be empty"));
        }
        if self.belts.contains_key(belt_id) {
            return Err(AutomationError::new("DUPLICATE_BELT_ID", belt_id));
        }
        if from_node_id == to_node_id {
            return Err(AutomationError::new("SELF_LOOP_BELT", "from_node_id == to_node_id"));
        }
        if length_cells == 0 || capacity_items == 0 {
            return Err(AutomationError::new("INVALID_BELT_GEOMETRY", "length_cells and capacity_items must be > 0"));
        }
        let actual_from_reg = self
            .node_region(from_node_id)
            .ok_or_else(|| AutomationError::new("UNKNOWN_SOURCE_NODE", from_node_id))?
            .to_string();
        let actual_to_reg = self
            .node_region(to_node_id)
            .ok_or_else(|| AutomationError::new("UNKNOWN_DEST_NODE", to_node_id))?
            .to_string();
        if actual_from_reg != from_region || actual_to_reg != to_region {
            return Err(AutomationError::new(
                "REGION_MISMATCH",
                format!("expected {}->{}, got {}->{}", actual_from_reg, actual_to_reg, from_region, to_region),
            ));
        }
        if self.player_item_qty(player_id, "component.conveyor_segment") < 1 {
            return Err(AutomationError::new("INSUFFICIENT_STOCK", "need 1 component.conveyor_segment"));
        }
        check_add_item(&self.sink_debits, "component.conveyor_segment", 1)?;

        let inv = self.player_inventories.get_mut(player_id).unwrap();
        sub_item(inv, "component.conveyor_segment", 1)?;
        add_item(&mut self.sink_debits, "component.conveyor_segment", 1)?;

        self.belts.insert(
            belt_id.to_string(),
            DirectedBeltSegment {
                belt_id: belt_id.to_string(),
                owner_player_id: player_id.to_string(),
                from_node_id: from_node_id.to_string(),
                to_node_id: to_node_id.to_string(),
                from_region: from_region.to_string(),
                to_region: to_region.to_string(),
                direction_vec_mm: [0, -1_000, 0],
                lane: BeltLane::new(belt_id, BeltMode::Passive, length_cells, capacity_items),
                next_depart_tick_ms: 0,
                backpressure_events: 0,
                delivered_count: 0,
            },
        );
        self.record_idempotency(request_id, fp);
        self.revision = self.revision.saturating_add(1);
        self.log_event(
            "expansion_belt_placed",
            belt_id,
            format!(
                "player={} paid=1x component.conveyor_segment route={}->{}",
                player_id, from_node_id, to_node_id
            ),
        );
        Ok(false)
    }

    /// Paid advanced unlock consuming `1 component.basic_circuit` (`docs/02 §6.2`).
    /// Rejects re-unlocking an already-unlocked `expansion_id` BEFORE debiting; never inserts empty
    /// `player_inventories` entry on unseen-player denial.
    pub fn unlock_circuit_expansion(
        &mut self,
        request_id: &str,
        player_id: &str,
        expansion_id: &str,
    ) -> Result<bool, AutomationError> {
        let fp = req_fingerprint("unlock_circuit", &[player_id, expansion_id], &[]);
        if self.check_idempotency(request_id, &fp)? {
            return Ok(true);
        }
        if expansion_id.trim().is_empty() {
            return Err(AutomationError::new("INVALID_EXPANSION_ID", "empty expansion_id"));
        }
        if self.unlocked_expansions.contains(expansion_id) {
            return Err(AutomationError::new("ALREADY_UNLOCKED", expansion_id));
        }
        if self.player_item_qty(player_id, "component.basic_circuit") < 1 {
            return Err(AutomationError::new("INSUFFICIENT_STOCK", "need 1 component.basic_circuit"));
        }
        check_add_item(&self.sink_debits, "component.basic_circuit", 1)?;

        let inv = self.player_inventories.get_mut(player_id).unwrap();
        sub_item(inv, "component.basic_circuit", 1)?;
        add_item(&mut self.sink_debits, "component.basic_circuit", 1)?;
        self.unlocked_expansions.insert(expansion_id.to_string());
        self.record_idempotency(request_id, fp);
        self.revision = self.revision.saturating_add(1);
        self.log_event(
            "circuit_expansion_unlocked",
            expansion_id,
            format!("player={} paid=1x component.basic_circuit", player_id),
        );
        Ok(false)
    }

    /// Strict checked `u128` total-item conservation invariant across every container, belt, boundary escrow,
    /// machine buffer (input + reserved + output + pending_outputs), player inventory, and sink/source ledger.
    pub fn verify_conservation(&self) -> bool {
        let mut live: BTreeMap<String, u128> = BTreeMap::new();
        let mut add_u128 = |item: &str, qty: u64| -> bool {
            if qty == 0 {
                return false;
            }
            let entry = live.entry(item.to_string()).or_insert(0);
            match entry.checked_add(qty as u128) {
                Some(v) => {
                    *entry = v;
                    true
                }
                None => false,
            }
        };

        for inv in self.player_inventories.values() {
            for (k, &v) in inv {
                if !add_u128(k, v) {
                    return false;
                }
            }
        }
        for st in self.storages.values() {
            for (k, &v) in &st.items {
                if !add_u128(k, v) {
                    return false;
                }
            }
        }
        for b in self.belts.values() {
            for slot in &b.lane.buffer {
                if !add_u128(&slot.item_id, slot.qty) {
                    return false;
                }
            }
        }
        for esc in self.boundary_escrows.values() {
            if !esc.manifest.verify() || !add_u128(&esc.manifest.item_id, esc.manifest.qty) {
                return false;
            }
        }
        for asm in self.assemblers.values() {
            for (k, &v) in &asm.inner.input_buf {
                if !add_u128(k, v) {
                    return false;
                }
            }
            for (k, &v) in &asm.inner.reserved_inputs {
                if !add_u128(k, v) {
                    return false;
                }
            }
            for (k, &v) in &asm.inner.output_buf {
                if !add_u128(k, v) {
                    return false;
                }
            }
            if let MachineState::BlockedOutput { ref pending_outputs, .. } = asm.inner.state {
                for (k, &v) in pending_outputs {
                    if !add_u128(k, v) {
                        return false;
                    }
                }
            }
        }

        let mut all_items: BTreeSet<String> = BTreeSet::new();
        all_items.extend(live.keys().cloned());
        all_items.extend(self.initial_ledger.keys().cloned());
        all_items.extend(self.source_credits.keys().cloned());
        all_items.extend(self.sink_debits.keys().cloned());

        for item in all_items {
            let lhs = match live
                .get(&item)
                .copied()
                .unwrap_or(0)
                .checked_add(*self.sink_debits.get(&item).unwrap_or(&0) as u128)
            {
                Some(v) => v,
                None => return false,
            };
            let rhs = match (*self.initial_ledger.get(&item).unwrap_or(&0) as u128)
                .checked_add(*self.source_credits.get(&item).unwrap_or(&0) as u128)
            {
                Some(v) => v,
                None => return false,
            };
            if lhs != rhs {
                return false;
            }
        }
        true
    }

    /// Collision-free length-prefixed canonical SHA-256 covering `schema_version`, EVERY map key AND struct
    /// identity field, `BeltMode`, `next_depart_tick_ms`, ALL `CargoManifest` fields individually, `MachineKind`,
    /// exact `scheduler.next_seq`, every flag/enum/buffer/escrow/receipt, and ledger accounting.
    pub fn canonical_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-f007-automation/1.2");
        h.write_str(&self.schema_version);
        h.write_u64(self.revision);
        h.write_u64(self.now_ms);
        h.write_str(&self.generator_id);
        h.write_bool(self.generator_fueled);
        h.write_bool(self.breaker_closed);
        h.write_u64(self.next_escrow_seq);

        h.write_str("players");
        h.write_u64(self.player_inventories.len() as u64);
        for (pid, inv) in &self.player_inventories {
            h.write_str(pid);
            h.write_u64(inv.len() as u64);
            for (k, &v) in inv {
                h.write_str(k);
                h.write_u64(v);
            }
        }

        h.write_str("storages");
        h.write_u64(self.storages.len() as u64);
        for (k, st) in &self.storages {
            h.write_str(k);
            h.write_str(&st.storage_id);
            h.write_str(&st.region_id);
            h.write_str(&st.owner_player_id);
            h.write_u64(st.max_items);
            h.write_u64(st.items.len() as u64);
            for (ik, &iv) in &st.items {
                h.write_str(ik);
                h.write_u64(iv);
            }
        }

        h.write_str("belts");
        h.write_u64(self.belts.len() as u64);
        for (k, b) in &self.belts {
            h.write_str(k);
            h.write_str(&b.belt_id);
            h.write_str(&b.owner_player_id);
            h.write_str(&b.from_node_id);
            h.write_str(&b.to_node_id);
            h.write_str(&b.from_region);
            h.write_str(&b.to_region);
            h.write_i64(b.direction_vec_mm[0]);
            h.write_i64(b.direction_vec_mm[1]);
            h.write_i64(b.direction_vec_mm[2]);
            h.write_str(&b.lane.lane_id);
            h.write_str(belt_mode_str(b.lane.mode));
            h.write_u64(b.lane.length_cells);
            h.write_u64(b.lane.capacity_items);
            h.write_u64(b.lane.throughput_items_per_sec);
            h.write_u64(b.lane.power_demand_kw);
            h.write_bool(b.lane.powered);
            h.write_u64(b.next_depart_tick_ms);
            h.write_u64(b.lane.buffer.len() as u64);
            for slot in &b.lane.buffer {
                h.write_str(&slot.item_id);
                h.write_u64(slot.qty);
                h.write_u64(slot.ready_tick_ms);
            }
            h.write_u64(b.backpressure_events);
            h.write_u64(b.delivered_count);
        }

        h.write_str("boundary_escrows");
        h.write_u64(self.boundary_escrows.len() as u64);
        for (k, e) in &self.boundary_escrows {
            h.write_str(k);
            h.write_str(&e.tx_id);
            h.write_str(&e.belt_id);
            h.write_str(&e.to_node_id);
            h.write_str(&e.manifest.manifest_id);
            h.write_str(&e.manifest.version);
            h.write_str(&e.manifest.item_id);
            h.write_u64(e.manifest.qty);
            h.write_str(&e.manifest.owner_id);
            h.write_str(&e.manifest.source_region);
            h.write_str(&e.manifest.dest_region);
            h.write_u64(e.manifest.owner_epoch);
            h.write_str(&e.manifest.tx_id);
            h.write_str(escrow_state_str(e.manifest.state));
            h.write_str(&e.manifest.manifest_sha256);
        }

        h.write_str("settled_boundary_txs");
        h.write_u64(self.settled_boundary_txs.len() as u64);
        for tx in &self.settled_boundary_txs {
            h.write_str(tx);
        }

        h.write_str("assemblers");
        h.write_u64(self.assemblers.len() as u64);
        for (k, a) in &self.assemblers {
            h.write_str(k);
            h.write_str(&a.machine_id);
            h.write_str(&a.region_id);
            h.write_str(&a.owner_player_id);
            h.write_u64(a.demand_kw);
            h.write_u64(a.allocated_kw);
            h.write_bool(a.active_recipe_id.is_some());
            if let Some(ref rid) = a.active_recipe_id {
                h.write_str(rid);
            }
            h.write_u64(a.progress_ms);
            h.write_u64(a.target_duration_ms);
            h.write_u64(a.last_tick_ms);
            h.write_u64(a.zero_progress_unpowered_ms);
            h.write_u64(a.zero_progress_blocked_ms);
            h.write_u64(a.completed_recipes.len() as u64);
            for (rk, &rv) in &a.completed_recipes {
                h.write_str(rk);
                h.write_u64(rv);
            }
            h.write_str(&a.inner.machine_id);
            h.write_str(machine_kind_str(a.inner.kind));
            h.write_u64(a.inner.current_rev);
            h.write_u64(a.inner.max_input_items);
            h.write_u64(a.inner.max_output_items);
            h.write_bool(a.inner.powered);
            h.write_str(a.inner.status.symbol());
            match &a.inner.state {
                MachineState::Idle => h.write_str("idle"),
                MachineState::Running { op_id, recipe_id, event_rev, finish_tick_ms } => {
                    h.write_str("running");
                    h.write_str(op_id);
                    h.write_str(recipe_id);
                    h.write_u64(*event_rev);
                    h.write_u64(*finish_tick_ms);
                }
                MachineState::BlockedOutput { op_id, recipe_id, pending_outputs } => {
                    h.write_str("blocked_output");
                    h.write_str(op_id);
                    h.write_str(recipe_id);
                    h.write_u64(pending_outputs.len() as u64);
                    for (pk, &pv) in pending_outputs {
                        h.write_str(pk);
                        h.write_u64(pv);
                    }
                }
            }
            h.write_u64(a.inner.input_buf.len() as u64);
            for (ik, &iv) in &a.inner.input_buf {
                h.write_str(ik);
                h.write_u64(iv);
            }
            h.write_u64(a.inner.reserved_inputs.len() as u64);
            for (rk, &rv) in &a.inner.reserved_inputs {
                h.write_str(rk);
                h.write_u64(rv);
            }
            h.write_u64(a.inner.output_buf.len() as u64);
            for (ok, &ov) in &a.inner.output_buf {
                h.write_str(ok);
                h.write_u64(ov);
            }
            h.write_u64(a.inner.completed_ops.len() as u64);
            for op in &a.inner.completed_ops {
                h.write_str(op);
            }
        }

        h.write_str("unlocked_expansions");
        h.write_u64(self.unlocked_expansions.len() as u64);
        for ex in &self.unlocked_expansions {
            h.write_str(ex);
        }

        h.write_str("scheduler");
        // Exact private `EventScheduler::next_seq` without saturation ambiguity!
        h.write_u64(exact_scheduler_next_seq(&self.scheduler));
        let mut sched_events = Vec::new();
        let mut orig_copy = self.scheduler.clone();
        while let Some(ev) = orig_copy.pop_ready(u64::MAX) {
            sched_events.push(ev);
        }
        h.write_u64(sched_events.len() as u64);
        for ev in &sched_events {
            h.write_u64(ev.tick_ms);
            h.write_u64(ev.seq);
            h.write_str(&ev.machine_id);
            h.write_str(&ev.op_id);
            h.write_u64(ev.event_rev);
            h.write_str(match ev.kind {
                EventKind::JobComplete => "job_complete",
                EventKind::BeltTransfer => "belt_transfer",
            });
        }

        h.write_str("ledgers");
        h.write_u64(self.initial_ledger.len() as u64);
        for (k, &v) in &self.initial_ledger {
            h.write_str(k);
            h.write_u64(v);
        }
        h.write_u64(self.source_credits.len() as u64);
        for (k, &v) in &self.source_credits {
            h.write_str(k);
            h.write_u64(v);
        }
        h.write_u64(self.sink_debits.len() as u64);
        for (k, &v) in &self.sink_debits {
            h.write_str(k);
            h.write_u64(v);
        }

        h.write_str("processed_requests");
        h.write_u64(self.processed_requests.len() as u64);
        for (k, v) in &self.processed_requests {
            h.write_str(k);
            h.write_str(v);
        }

        h.write_str("removal_receipts");
        h.write_u64(self.removal_receipts.len() as u64);
        for (k, r) in &self.removal_receipts {
            h.write_str(k);
            h.write_str(&r.request_id);
            h.write_str(&r.belt_id);
            h.write_str(&r.recovery_player_id);
            h.write_str(&r.rule);
            h.write_bool(r.replayed_idempotent);
            h.write_u64(r.recovered_items.len() as u64);
            for (ik, &iv) in &r.recovered_items {
                h.write_str(ik);
                h.write_u64(iv);
            }
            h.write_u64(r.recovered_escrow_txs.len() as u64);
            for tx in &r.recovered_escrow_txs {
                h.write_str(tx);
            }
        }

        h.write_str("event_log");
        h.write_u64(self.event_log.len() as u64);
        for ev in &self.event_log {
            h.write_u64(ev.tick_ms);
            h.write_str(&ev.kind);
            h.write_str(&ev.entity_id);
            h.write_str(&ev.detail);
        }

        h.finalize_hex()
    }

    pub fn export_verified_snapshot(&self) -> VerifiedAutomationSnapshot {
        VerifiedAutomationSnapshot {
            schema_version: self.schema_version.clone(),
            world: self.clone(),
            digest_sha256: self.canonical_sha256(),
        }
    }

    /// Strict fail-closed snapshot verification enforcing schema, digest, key/identity parity,
    /// u128 capacity bounds, M6 Passive 0 kW 2 items/s belt invariants, InTransit escrow parity,
    /// full `AssemblerUnit` state / `reserved_inputs` / `demand_kw == 4` / `MachineKind::Assembler` /
    /// `last_tick_ms == now_ms` validation, fallible `try_solve_power_allocations` consistency, and conservation.
    pub fn verify_and_load_snapshot(snap: &VerifiedAutomationSnapshot) -> Result<Self, AutomationError> {
        if snap.schema_version != M6_AUTOMATION_SCHEMA_VERSION
            || snap.world.schema_version != M6_AUTOMATION_SCHEMA_VERSION
        {
            return Err(AutomationError::new("UNSUPPORTED_SCHEMA_VERSION", &snap.schema_version));
        }
        let expected = snap.world.canonical_sha256();
        if snap.digest_sha256 != expected {
            return Err(AutomationError::new("SNAPSHOT_DIGEST_MISMATCH", "snapshot digest mismatch"));
        }
        if snap.world.generator_id.trim().is_empty() || snap.world.generator_id == "power.pole.01" {
            return Err(AutomationError::new("CORRUPT_POWER_GRAPH", "invalid generator_id"));
        }
        for (k, st) in &snap.world.storages {
            if k != &st.storage_id {
                return Err(AutomationError::new("CORRUPT_KEY_IDENTITY", "storage key != storage_id"));
            }
            let total = st
                .total_items_u128()
                .ok_or_else(|| AutomationError::new("CORRUPT_CAPACITY_BOUND", "storage total overflow"))?;
            if total > st.max_items as u128 {
                return Err(AutomationError::new("CORRUPT_CAPACITY_BOUND", "storage exceeds max_items"));
            }
        }
        for (k, b) in &snap.world.belts {
            if k != &b.belt_id || k != &b.lane.lane_id {
                return Err(AutomationError::new("CORRUPT_KEY_IDENTITY", "belt key != belt_id"));
            }
            if b.lane.mode != BeltMode::Passive
                || b.lane.power_demand_kw != 0
                || b.lane.throughput_items_per_sec != BELT_ITEMS_PER_SEC
                || b.lane.length_cells == 0
                || b.lane.capacity_items == 0
            {
                return Err(AutomationError::new(
                    "CORRUPT_BELT_CONFIG",
                    "M6 belt must be Passive, 0 kW, 2 items/s, positive len/cap",
                ));
            }
            let inflight = b
                .in_flight_u128()
                .ok_or_else(|| AutomationError::new("CORRUPT_CAPACITY_BOUND", "belt in_flight overflow"))?;
            if inflight > b.lane.capacity_items as u128 {
                return Err(AutomationError::new("CORRUPT_CAPACITY_BOUND", "belt exceeds capacity_items"));
            }
        }
        for (k, e) in &snap.world.boundary_escrows {
            if k != &e.tx_id
                || e.tx_id != e.manifest.tx_id
                || e.manifest.state != EscrowState::InTransit
                || !e.manifest.verify()
                || !snap.world.belts.contains_key(&e.belt_id)
            {
                return Err(AutomationError::new("CORRUPT_ESCROW_IDENTITY", "escrow key/belt/tx_id/state/manifest invalid"));
            }
            if snap.world.settled_boundary_txs.contains(k) {
                return Err(AutomationError::new("DOUBLE_SETTLED_ESCROW", "escrow already settled"));
            }
        }
        let recipes = m6_automation_recipes();
        for (k, a) in &snap.world.assemblers {
            if k != &a.machine_id || k != &a.inner.machine_id {
                return Err(AutomationError::new("CORRUPT_KEY_IDENTITY", "assembler key != machine_id"));
            }
            if a.machine_id == snap.world.generator_id || a.machine_id == "power.pole.01" {
                return Err(AutomationError::new("CORRUPT_POWER_GRAPH", "assembler ID collides with generator/pole"));
            }
            if a.inner.kind != MachineKind::Assembler {
                return Err(AutomationError::new("CORRUPT_MACHINE_KIND", "assembler inner.kind != Assembler"));
            }
            if a.demand_kw != ASSEMBLER_DEMAND_KW {
                return Err(AutomationError::new("CORRUPT_ASSEMBLER_DEMAND", "M6 assembler demand_kw must be 4"));
            }
            if a.last_tick_ms != snap.world.now_ms {
                return Err(AutomationError::new("CORRUPT_TICK_PARITY", "assembler last_tick_ms != world.now_ms"));
            }
            let in_tot = map_sum_u128(&a.inner.input_buf)
                .ok_or_else(|| AutomationError::new("CORRUPT_CAPACITY_BOUND", "input_buf overflow"))?;
            let out_tot = map_sum_u128(&a.inner.output_buf)
                .ok_or_else(|| AutomationError::new("CORRUPT_CAPACITY_BOUND", "output_buf overflow"))?;
            if in_tot > a.inner.max_input_items as u128 || out_tot > a.inner.max_output_items as u128 {
                return Err(AutomationError::new("CORRUPT_CAPACITY_BOUND", "assembler buffer exceeds max"));
            }
            match &a.inner.state {
                MachineState::Idle => {
                    if a.active_recipe_id.is_some()
                        || a.progress_ms != 0
                        || a.target_duration_ms != 0
                        || !a.inner.reserved_inputs.is_empty()
                    {
                        return Err(AutomationError::new("CORRUPT_MACHINE_STATE", "idle assembler has active progress or reserved_inputs"));
                    }
                }
                MachineState::Running { op_id, recipe_id, event_rev, .. } => {
                    let Some(spec) = recipes.get(recipe_id).filter(|s| s.station == "assembler") else {
                        return Err(AutomationError::new("CORRUPT_MACHINE_STATE", "running assembler unknown recipe"));
                    };
                    if a.active_recipe_id.as_deref() != Some(recipe_id.as_str())
                        || a.target_duration_ms != spec.duration_ms
                        || a.progress_ms > a.target_duration_ms
                        || a.inner.reserved_inputs != spec.inputs
                        || *event_rev > a.inner.current_rev
                        || a.inner.completed_ops.contains(op_id)
                    {
                        return Err(AutomationError::new("CORRUPT_MACHINE_STATE", "running assembler metadata/reserved_inputs mismatch"));
                    }
                }
                MachineState::BlockedOutput { op_id, recipe_id, pending_outputs } => {
                    let Some(spec) = recipes.get(recipe_id).filter(|s| s.station == "assembler") else {
                        return Err(AutomationError::new("CORRUPT_MACHINE_STATE", "blocked assembler unknown recipe"));
                    };
                    if a.active_recipe_id.is_some()
                        || a.progress_ms != 0
                        || a.target_duration_ms != 0
                        || !a.inner.reserved_inputs.is_empty()
                        || pending_outputs != &spec.outputs
                        || a.inner.completed_ops.contains(op_id)
                    {
                        return Err(AutomationError::new("CORRUPT_MACHINE_STATE", "blocked assembler metadata/outputs/reserved_inputs mismatch"));
                    }
                }
            }
        }
        let expected_allocs = snap.world.try_solve_power_allocations()?;
        for (k, a) in &snap.world.assemblers {
            let expected_kw = *expected_allocs.get(k).unwrap_or(&0);
            let expected_powered = expected_kw >= a.demand_kw;
            if a.allocated_kw != expected_kw || a.inner.powered != expected_powered {
                return Err(AutomationError::new(
                    "CORRUPT_POWER_STATE",
                    format!(
                        "assembler '{}' power state ({} kW, powered={}) disagrees with grid ({} kW, powered={})",
                        k, a.allocated_kw, a.inner.powered, expected_kw, expected_powered
                    ),
                ));
            }
        }
        for (k, r) in &snap.world.removal_receipts {
            if k != &r.request_id {
                return Err(AutomationError::new("CORRUPT_KEY_IDENTITY", "removal receipt key != request_id"));
            }
        }
        if !snap.world.verify_conservation() {
            return Err(AutomationError::new("CONSERVATION_VIOLATION", "snapshot violates item conservation"));
        }
        Ok(snap.world.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m6_010_belt_pacing_backpressure_clamp_hol_escrow_removal_and_visual_non_authority() {
        let mut w = AutomationWorld::seeded_m6_factory();

        // Wrong direction & unknown belt MUST fail cleanly without debiting storage or leaking request_id!
        assert_eq!(
            w.push_onto_belt("req-wrong-dir", "belt.cross.01", "storage.dst.01", "material.iron_ingot", 1)
                .unwrap_err()
                .code,
            "WRONG_BELT_DIRECTION"
        );
        assert_eq!(
            w.push_onto_belt("req-unknown-belt", "belt.nonexistent", "storage.src.01", "material.iron_ingot", 1)
                .unwrap_err()
                .code,
            "UNKNOWN_BELT"
        );
        assert!(!w.processed_requests.contains_key("req-unknown-belt"));
        assert_eq!(w.storage_item_qty("storage.src.01", "material.iron_ingot"), 12);

        // Push 4 ingots at t=0 -> strict 2 items/s (500 ms/cell travel + 500 ms/item spacing)
        for i in 0..4u64 {
            assert!(!w.push_onto_belt(&format!("req-fill-{}", i), "belt.cross.01", "storage.src.01", "material.iron_ingot", 1).unwrap());
            assert!(w.push_onto_belt(&format!("req-fill-{}", i), "belt.cross.01", "storage.src.01", "material.iron_ingot", 1).unwrap());
        }
        w.advance_time(999);
        assert_eq!(w.storage_item_qty("storage.dst.01", "material.iron_ingot"), 0);
        w.advance_time(1); // t = 1000 ms -> item 1 exits!
        assert_eq!(w.storage_item_qty("storage.dst.01", "material.iron_ingot"), 1);
        w.advance_time(499); // t = 1499 ms -> item 2 NOT yet ready!
        assert_eq!(w.storage_item_qty("storage.dst.01", "material.iron_ingot"), 1);
        w.advance_time(1); // t = 1500 ms -> item 2 exits (strictly 2 items/s)!
        assert_eq!(w.storage_item_qty("storage.dst.01", "material.iron_ingot"), 2);
        w.advance_time(1_000); // t = 2500 ms -> items 3 & 4 exit!
        assert_eq!(w.storage_item_qty("storage.dst.01", "material.iron_ingot"), 4);
        assert_eq!(w.settled_boundary_txs.len(), 4);
        assert!(w.settled_boundary_txs.iter().all(|tx| tx.ends_with("00000000000000000001")
            || tx.ends_with("00000000000000000002")
            || tx.ends_with("00000000000000000003")
            || tx.ends_with("00000000000000000004")));
        assert!(w.verify_conservation());

        // Destination is now FULL (4/4)! Fill belt.cross.01 to FULL capacity (6/6) -> 7th push MUST fail BELT_BUFFER_FULL!
        for i in 0..6u64 {
            assert!(!w.push_onto_belt(&format!("req-bp-{}", i), "belt.cross.01", "storage.src.01", "material.iron_ingot", 1).unwrap());
        }
        let src_before_full = w.storage_item_qty("storage.src.01", "material.iron_ingot");
        assert_eq!(
            w.push_onto_belt("req-bp-overflow", "belt.cross.01", "storage.src.01", "material.iron_ingot", 1)
                .unwrap_err()
                .code,
            "BELT_BUFFER_FULL"
        );
        assert_eq!(w.storage_item_qty("storage.src.01", "material.iron_ingot"), src_before_full);

        // Advance past travel time so slots are backpressured at head -> backpressure clamps next_depart_tick_ms!
        w.advance_time(4_000); // now = 6500 ms; next_depart_tick_ms clamped to 6500 ms!

        // Stage escrow 1 at t=6500 -> succeeds and advances next_depart_tick_ms to 7000 ms!
        let esc_1 = w.stage_boundary_escrow_from_belt("belt.cross.01").unwrap();
        assert!(esc_1.contains("00000000000000000005"));
        // Same-tick 2nd stage_boundary_escrow_from_belt MUST fail BELT_SLOT_NOT_READY (strict 500 ms pacing)!
        assert_eq!(
            w.stage_boundary_escrow_from_belt("belt.cross.01").unwrap_err().code,
            "BELT_SLOT_NOT_READY"
        );
        w.advance_time(500); // now = 7000 ms -> stage escrow 2 cleanly!
        let esc_2 = w.stage_boundary_escrow_from_belt("belt.cross.01").unwrap();
        assert!(esc_2.contains("00000000000000000006"));
        assert!(esc_1 < esc_2); // strict 20-digit FIFO order!

        // Drain 2 slots from dst at t=7500 -> ONLY esc_1 settles at t=7500 (backpressure release clamping!),
        // esc_2 MUST wait 500 ms until t=8000 (no same-tick burst)!
        w.advance_time(500); // now = 7500 ms (still full, both escrows held)
        assert!(w.boundary_escrows.contains_key(&esc_1) && w.boundary_escrows.contains_key(&esc_2));
        w.withdraw_storage_to_player("storage.dst.01", "player_alpha", "material.iron_ingot", 2).unwrap();
        w.step_belts(); // t = 7500 ms: esc_1 settles (dst 2->3), esc_2 held by 500 ms pacing!
        assert!(!w.boundary_escrows.contains_key(&esc_1));
        assert!(w.settled_boundary_txs.contains(&esc_1));
        assert!(w.boundary_escrows.contains_key(&esc_2));
        assert_eq!(w.storage_item_qty("storage.dst.01", "material.iron_ingot"), 3);

        w.advance_time(499); // t = 7999 ms -> esc_2 still paced!
        assert!(w.boundary_escrows.contains_key(&esc_2));
        w.advance_time(1); // t = 8000 ms -> esc_2 settles (dst 3->4, full again)!
        assert!(!w.boundary_escrows.contains_key(&esc_2));
        assert!(w.settled_boundary_txs.contains(&esc_2));
        assert_eq!(w.storage_item_qty("storage.dst.01", "material.iron_ingot"), 4);

        // Stage 1 remaining escrow at t=8500 (3 in-transit + 1 escrow = 4 on belt.cross.01)
        w.advance_time(500); // t = 8500 ms
        let esc_rem_tx = w.stage_boundary_escrow_from_belt("belt.cross.01").unwrap();
        w.advance_time(2_000);
        assert_eq!(w.belts["belt.cross.01"].lane.in_flight_count(), 3);
        assert_eq!(w.boundary_escrows.len(), 1);
        assert!(w.belts["belt.cross.01"].backpressure_events >= 1);

        // Visual projection is strictly read-only & non-authoritative: mutating it has ZERO effect!
        let before_sha = w.canonical_sha256();
        let mut vis = w.project_belt_visuals();
        assert!(vis.read_only && !vis.authoritative);
        assert_eq!(vis.visual_items.len(), 3);
        vis.visual_items.clear();
        vis.authoritative = true;
        assert_eq!(w.reject_visual_projection_as_authority(&vis).unwrap_err().code, "VISUAL_PROJECTION_NOT_AUTHORITY");
        assert_eq!(w.canonical_sha256(), before_sha);

        // Unauthorized non-owner removal fails without deleting belt or inserting empty unseen inventory!
        assert_eq!(
            w.remove_belt("req-rem-bad", "belt.cross.01", "player_intruder").unwrap_err().code,
            "UNAUTHORIZED_RECOVERY_TARGET"
        );
        assert!(!w.player_inventories.contains_key("player_intruder"));

        // Remove belt with 3 in-transit + 1 escrow -> ALL 4 returned (+2 withdrawn earlier = 6)!
        let rec = w.remove_belt("req-rem-1", "belt.cross.01", "player_alpha").unwrap();
        assert!(!rec.replayed_idempotent);
        assert_eq!(rec.recovered_items.get("material.iron_ingot").copied(), Some(4));
        assert_eq!(rec.recovered_escrow_txs, vec![esc_rem_tx]);
        assert_eq!(w.player_item_qty("player_alpha", "material.iron_ingot"), 6);
        assert!(w.boundary_escrows.is_empty());
        assert!(w.verify_conservation());

        let rec2 = w.remove_belt("req-rem-1", "belt.cross.01", "player_alpha").unwrap();
        assert!(rec2.replayed_idempotent);
        assert_eq!(w.player_item_qty("player_alpha", "material.iron_ingot"), 6);
        assert!(w.verify_conservation());
    }

    #[test]
    fn m6_011_assembler_recipes_nopower_blocked_output_and_paid_expansion() {
        let mut w = AutomationWorld::seeded_m6_factory();

        // Feed 5 iron_ingot + 2 wire over belt.to_asm.01 at strict 2 items/s (6 items -> 3500 ms, +1 -> 1500 ms)
        w.push_onto_belt("p-ing-1", "belt.to_asm.01", "storage.src.01", "material.iron_ingot", 5).unwrap();
        w.push_onto_belt("p-wire-1", "belt.to_asm.01", "storage.src.01", "component.wire", 1).unwrap();
        w.advance_time(3_500);
        w.push_onto_belt("p-wire-2", "belt.to_asm.01", "storage.src.01", "component.wire", 1).unwrap();
        w.advance_time(1_500);
        assert_eq!(w.assemblers["assembler.01"].inner.input_buf["material.iron_ingot"], 5);
        assert_eq!(w.assemblers["assembler.01"].inner.input_buf["component.wire"], 2);

        w.set_power_state(false, true);
        assert_eq!(w.assemblers["assembler.01"].allocated_kw, 0);
        assert_eq!(
            w.start_assembler_job("assembler.01", "op-mp-1", "recipe.mechanical_parts").unwrap_err().code,
            "STARVED_POWER_OFF"
        );

        w.set_power_state(true, true);
        assert_eq!(w.assemblers["assembler.01"].allocated_kw, 4);
        w.start_assembler_job("assembler.01", "op-mp-1", "recipe.mechanical_parts").unwrap();

        w.advance_time(2_000);
        assert_eq!(w.assemblers["assembler.01"].progress_ms, 2_000);
        w.set_power_state(true, false);
        w.advance_time(10_000);
        assert_eq!(w.assemblers["assembler.01"].progress_ms, 2_000);
        assert_eq!(w.assemblers["assembler.01"].zero_progress_unpowered_ms, 10_000);
        assert!(w.assemblers["assembler.01"].inner.output_buf.is_empty());

        w.set_power_state(true, true);
        w.advance_time(3_999);
        assert!(w.assemblers["assembler.01"].inner.output_buf.is_empty());
        w.advance_time(1);
        assert_eq!(w.assemblers["assembler.01"].inner.output_buf.get("component.mechanical_parts").copied(), Some(1));
        assert!(w.verify_conservation());

        // Block output with 2nd mechanical_parts batch
        w.start_assembler_job("assembler.01", "op-mp-2", "recipe.mechanical_parts").unwrap();
        w.advance_time(6_000);
        assert!(matches!(w.assemblers["assembler.01"].inner.state, MachineState::BlockedOutput { .. }));
        w.advance_time(15_000);
        assert_eq!(w.assemblers["assembler.01"].zero_progress_blocked_ms, 15_000);
        assert_eq!(
            w.start_assembler_job("assembler.01", "op-circ-blocked", "recipe.basic_circuit").unwrap_err().code,
            "OUTPUT_BLOCKED"
        );

        // Zero-qty withdrawal rejected without revision bump
        let rev_before_zero = w.revision;
        assert_eq!(
            w.withdraw_assembler_output_to_player("assembler.01", "player_alpha", "nonexistent.item", 0).unwrap_err().code,
            "INVALID_QTY"
        );
        assert_eq!(w.revision, rev_before_zero);

        let unblocked = w.withdraw_assembler_output_to_player("assembler.01", "player_alpha", "component.mechanical_parts", 1).unwrap();
        assert!(unblocked);
        assert!(matches!(w.assemblers["assembler.01"].inner.state, MachineState::Idle));
        w.withdraw_assembler_output_to_player("assembler.01", "player_alpha", "component.mechanical_parts", 1).unwrap();
        assert_eq!(w.player_item_qty("player_alpha", "component.mechanical_parts"), 2);

        // Basic circuit: 1 iron_ingot + 2 wire -> 1 basic_circuit in 8_000 ms at 4 kW
        w.start_assembler_job("assembler.01", "op-circ-1", "recipe.basic_circuit").unwrap();
        w.advance_time(7_999);
        assert!(w.assemblers["assembler.01"].inner.output_buf.is_empty());
        w.advance_time(1);
        assert_eq!(w.assemblers["assembler.01"].inner.output_buf.get("component.basic_circuit").copied(), Some(1));
        w.withdraw_assembler_output_to_player("assembler.01", "player_alpha", "component.basic_circuit", 1).unwrap();
        assert!(w.verify_conservation());

        // Paid expansion + unseen-player denial zero-insertion invariant!
        let sha_before_unseen = w.canonical_sha256();
        assert_eq!(
            w.craft_conveyor_segments("unseen-craft", "player_ghost").unwrap_err().code,
            "INSUFFICIENT_MATERIALS"
        );
        assert_eq!(
            w.place_expansion_belt("unseen-belt", "player_ghost", "belt.g", "storage.src.01", "storage.exp.01", "reg:0_0", "reg:0_0", 2, 4).unwrap_err().code,
            "INSUFFICIENT_STOCK"
        );
        assert_eq!(
            w.unlock_circuit_expansion("unseen-unlock", "player_ghost", "exp.ghost").unwrap_err().code,
            "INSUFFICIENT_STOCK"
        );
        assert!(!w.player_inventories.contains_key("player_ghost"));
        assert_eq!(w.canonical_sha256(), sha_before_unseen);

        w.withdraw_storage_to_player("storage.src.01", "player_alpha", "material.iron_ingot", 1).unwrap();
        assert!(!w.craft_conveyor_segments("req-craft-belt", "player_alpha").unwrap());
        assert_eq!(w.player_item_qty("player_alpha", "component.conveyor_segment"), 2);

        assert!(!w.place_expansion_belt(
            "req-exp-belt",
            "player_alpha",
            "belt.expansion.02",
            "storage.src.01",
            "storage.exp.01",
            "reg:0_0",
            "reg:0_0",
            2,
            4
        ).unwrap());
        assert_eq!(w.player_item_qty("player_alpha", "component.conveyor_segment"), 1);
        w.push_onto_belt("req-exp-flow", "belt.expansion.02", "storage.src.01", "material.iron_ingot", 2).unwrap();
        w.advance_time(2_000);
        assert_eq!(w.storage_item_qty("storage.exp.01", "material.iron_ingot"), 2);
        assert!(!w.unlock_circuit_expansion("req-unlock-1", "player_alpha", "expansion.automated_routing_tier1").unwrap());
        assert_eq!(
            w.unlock_circuit_expansion("req-unlock-dup", "player_alpha", "expansion.automated_routing_tier1").unwrap_err().code,
            "ALREADY_UNLOCKED"
        );
        assert!(w.verify_conservation());
    }

    #[test]
    fn hardening_hol_escrow_blocking_snapshot_validation_delimiter_and_overflow_guards() {
        let w = AutomationWorld::seeded_m6_factory();

        // 1. Per-belt head-of-line blocking across boundary_escrows:
        //    Escrow 1 (qty=2, blocked when dst has 1 free slot) MUST block Escrow 2 (qty=1) behind it on the SAME belt!
        let mut w_hol = AutomationWorld::seeded_m6_factory();
        w_hol.storages.get_mut("storage.dst.01").unwrap().items.insert("material.iron_ingot".into(), 3); // 1 free slot (3/4)
        w_hol.initial_ledger.insert("material.iron_ingot".into(), 18); // 12 src + 3 dst + 3 escrows
        let tx1 = "tx:escrow:belt.cross.01:00000000000000000001".to_string();
        let tx2 = "tx:escrow:belt.cross.01:00000000000000000002".to_string();
        let mk = |tx: &str, qty: u64| CargoManifest {
            manifest_id: format!("manifest:{}", tx),
            version: "1.0".into(),
            item_id: "material.iron_ingot".into(),
            qty,
            owner_id: "player_alpha".into(),
            source_region: "reg:0_0".into(),
            dest_region: "reg:1_0".into(),
            owner_epoch: 1,
            tx_id: tx.into(),
            state: EscrowState::InTransit,
            manifest_sha256: String::new(),
        }.seal();
        w_hol.boundary_escrows.insert(tx1.clone(), BoundaryEscrowRecord { tx_id: tx1.clone(), belt_id: "belt.cross.01".into(), to_node_id: "storage.dst.01".into(), manifest: mk(&tx1, 2) });
        w_hol.boundary_escrows.insert(tx2.clone(), BoundaryEscrowRecord { tx_id: tx2.clone(), belt_id: "belt.cross.01".into(), to_node_id: "storage.dst.01".into(), manifest: mk(&tx2, 1) });
        w_hol.step_belts();
        // Neither settles: tx1 needs 2 (only 1 free) and tx2 (needing 1) is strictly HOL-blocked behind tx1!
        assert!(w_hol.boundary_escrows.contains_key(&tx1) && w_hol.boundary_escrows.contains_key(&tx2));
        assert_eq!(w_hol.storage_item_qty("storage.dst.01", "material.iron_ingot"), 3);

        // 2. Snapshot digest + structural validation (BeltMode, next_depart_tick_ms, MachineKind, scheduler.next_seq,
        //    CargoManifest delimiter shift, demand_kw != 4, reserved_inputs, power state, tick parity)
        let snap = w.export_verified_snapshot();
        let mut b_mode = snap.clone();
        b_mode.world.belts.get_mut("belt.to_asm.01").unwrap().lane.mode = BeltMode::Powered;
        assert_eq!(AutomationWorld::verify_and_load_snapshot(&b_mode).unwrap_err().code, "SNAPSHOT_DIGEST_MISMATCH");
        assert_eq!(AutomationWorld::verify_and_load_snapshot(&b_mode.world.export_verified_snapshot()).unwrap_err().code, "CORRUPT_BELT_CONFIG");

        let mut b_dep = snap.clone();
        b_dep.world.belts.get_mut("belt.to_asm.01").unwrap().next_depart_tick_ms = 9_999;
        assert_eq!(AutomationWorld::verify_and_load_snapshot(&b_dep).unwrap_err().code, "SNAPSHOT_DIGEST_MISMATCH");

        let mut m_kind = snap.clone();
        m_kind.world.assemblers.get_mut("assembler.01").unwrap().inner.kind = MachineKind::Extractor;
        assert_eq!(AutomationWorld::verify_and_load_snapshot(&m_kind).unwrap_err().code, "SNAPSHOT_DIGEST_MISMATCH");
        assert_eq!(AutomationWorld::verify_and_load_snapshot(&m_kind.world.export_verified_snapshot()).unwrap_err().code, "CORRUPT_MACHINE_KIND");

        let mut bad_demand = w.clone();
        bad_demand.assemblers.get_mut("assembler.01").unwrap().demand_kw = 2;
        assert_eq!(AutomationWorld::verify_and_load_snapshot(&bad_demand.export_verified_snapshot()).unwrap_err().code, "CORRUPT_ASSEMBLER_DEMAND");

        let mut bad_resv = w.clone();
        bad_resv.assemblers.get_mut("assembler.01").unwrap().inner.reserved_inputs.insert("material.iron_ingot".into(), 1);
        assert_eq!(AutomationWorld::verify_and_load_snapshot(&bad_resv.export_verified_snapshot()).unwrap_err().code, "CORRUPT_MACHINE_STATE");

        // Exact scheduler.next_seq tamper including u64::MAX boundary!
        let mut json_val: serde_json::Value = serde_json::to_value(&snap).unwrap();
        json_val["world"]["scheduler"]["next_seq"] = serde_json::json!(u64::MAX);
        let tampered_seq: VerifiedAutomationSnapshot = serde_json::from_value(json_val).unwrap();
        assert_eq!(AutomationWorld::verify_and_load_snapshot(&tampered_seq).unwrap_err().code, "SNAPSHOT_DIGEST_MISMATCH");

        // CargoManifest delimiter-shifted tamper
        let mut w_esc = AutomationWorld::seeded_m6_factory();
        w_esc.belts.get_mut("belt.cross.01").unwrap().owner_player_id = "alpha|reg:0_0".to_string();
        w_esc.belts.get_mut("belt.cross.01").unwrap().from_region = "reg:1_0".to_string();
        w_esc.belts.get_mut("belt.cross.01").unwrap().to_region = "reg:2_0".to_string();
        w_esc.push_onto_belt("esc-push", "belt.cross.01", "storage.src.01", "material.iron_ingot", 1).unwrap();
        w_esc.now_ms = 1_000;
        let tx = w_esc.stage_boundary_escrow_from_belt("belt.cross.01").unwrap();
        let mut esc_shifted = w_esc.export_verified_snapshot();
        let mf = &mut esc_shifted.world.boundary_escrows.get_mut(&tx).unwrap().manifest;
        mf.owner_id = "alpha".to_string();
        mf.source_region = "reg:0_0|reg:1_0".to_string();
        assert_eq!(AutomationWorld::verify_and_load_snapshot(&esc_shifted).unwrap_err().code, "SNAPSHOT_DIGEST_MISMATCH");

        // Unpowered generator + powered assembler & colliding power graph IDs fail cleanly without panic!
        let mut bad_pwr = w.clone();
        bad_pwr.generator_fueled = false;
        bad_pwr.breaker_closed = false;
        assert_eq!(AutomationWorld::verify_and_load_snapshot(&bad_pwr.export_verified_snapshot()).unwrap_err().code, "CORRUPT_POWER_STATE");

        let mut bad_id = w.clone();
        bad_id.generator_id = "power.pole.01".to_string();
        assert!(bad_id.try_solve_power_allocations().is_err());
        assert_eq!(AutomationWorld::verify_and_load_snapshot(&bad_id.export_verified_snapshot()).unwrap_err().code, "CORRUPT_POWER_GRAPH");

        // Delimiter-shifted request fingerprints trigger IDEMPOTENCY_CONFLICT!
        let mut w_del = AutomationWorld::seeded_m6_factory();
        w_del.player_inventories.insert("player_alpha".into(), BTreeMap::from([("component.basic_circuit".into(), 2u64)]));
        w_del.player_inventories.insert("player_alpha|exp".into(), BTreeMap::from([("component.basic_circuit".into(), 2u64)]));
        w_del.initial_ledger.insert("component.basic_circuit".into(), 4);
        assert!(!w_del.unlock_circuit_expansion("req-delim", "player_alpha", "exp|tier1").unwrap());
        assert_eq!(w_del.unlock_circuit_expansion("req-delim", "player_alpha|exp", "tier1").unwrap_err().code, "IDEMPOTENCY_CONFLICT");

        // Overflow guard rejects u64::MAX inventory cleanly without debit!
        let mut w_ov = AutomationWorld::seeded_m6_factory();
        w_ov.player_inventories.get_mut("player_alpha").unwrap().insert("material.iron_ingot".into(), u64::MAX);
        assert_eq!(
            w_ov.withdraw_storage_to_player("storage.src.01", "player_alpha", "material.iron_ingot", 1).unwrap_err().code,
            "ARITHMETIC_OVERFLOW"
        );
        assert_eq!(w_ov.storage_item_qty("storage.src.01", "material.iron_ingot"), 12);

        // B-1 (re-audit): Snapshot roundtrip while actively Running AND while BlockedOutput + forged completed_ops rejection!
        let mut w_rt = AutomationWorld::seeded_m6_factory();
        w_rt.push_onto_belt("rt-in", "belt.to_asm.01", "storage.src.01", "material.iron_ingot", 4).unwrap();
        w_rt.advance_time(3_000);
        w_rt.start_assembler_job("assembler.01", "op-rt-1", "recipe.mechanical_parts").unwrap();
        w_rt.advance_time(2_000);
        // Roundtrip while Running
        let snap_run = w_rt.export_verified_snapshot();
        let loaded_run = AutomationWorld::verify_and_load_snapshot(&snap_run).unwrap();
        assert_eq!(loaded_run.canonical_sha256(), w_rt.canonical_sha256());
        let mut bad_run = w_rt.clone();
        bad_run.assemblers.get_mut("assembler.01").unwrap().inner.completed_ops.insert("op-rt-1".into());
        assert_eq!(AutomationWorld::verify_and_load_snapshot(&bad_run.export_verified_snapshot()).unwrap_err().code, "CORRUPT_MACHINE_STATE");
        // Complete op-rt-1, then run op-rt-2 into BlockedOutput and roundtrip!
        w_rt.advance_time(4_000);
        w_rt.start_assembler_job("assembler.01", "op-rt-2", "recipe.mechanical_parts").unwrap();
        w_rt.advance_time(6_000);
        assert!(matches!(w_rt.assemblers["assembler.01"].inner.state, MachineState::BlockedOutput { .. }));
        let snap_blk = w_rt.export_verified_snapshot();
        let mut loaded_blk = AutomationWorld::verify_and_load_snapshot(&snap_blk).unwrap();
        assert_eq!(loaded_blk.canonical_sha256(), w_rt.canonical_sha256());
        assert!(loaded_blk.withdraw_assembler_output_to_player("assembler.01", "player_alpha", "component.mechanical_parts", 1).unwrap());
        assert!(loaded_blk.verify_conservation());
        // Forged completed_ops on BlockedOutput rejected!
        let mut bad_blk = w_rt.clone();
        bad_blk.assemblers.get_mut("assembler.01").unwrap().inner.completed_ops.insert("op-rt-2".into());
        assert_eq!(AutomationWorld::verify_and_load_snapshot(&bad_blk.export_verified_snapshot()).unwrap_err().code, "CORRUPT_MACHINE_STATE");

        // B-2 (re-audit): next_escrow_seq == u64::MAX preserves conservation in stage_boundary_escrow_from_belt AND step_belts!
        let mut w_seq = AutomationWorld::seeded_m6_factory();
        w_seq.next_escrow_seq = u64::MAX;
        w_seq.push_onto_belt("seq-p", "belt.cross.01", "storage.src.01", "material.iron_ingot", 1).unwrap();
        w_seq.now_ms = 1_000;
        assert_eq!(w_seq.stage_boundary_escrow_from_belt("belt.cross.01").unwrap_err().code, "ARITHMETIC_OVERFLOW");
        assert_eq!(w_seq.belts["belt.cross.01"].lane.in_flight_count(), 1);
        assert!(w_seq.verify_conservation());
        w_seq.step_belts();
        assert_eq!(w_seq.belts["belt.cross.01"].lane.in_flight_count(), 1);
        assert!(w_seq.verify_conservation());

        // B-3 (re-audit): u64::MAX ledger boundary rejected cleanly in start_assembler_job AND preserved in advance_time!
        let mut w_led = AutomationWorld::seeded_m6_factory();
        w_led.push_onto_belt("led-p", "belt.to_asm.01", "storage.src.01", "material.iron_ingot", 2).unwrap();
        w_led.advance_time(2_000);
        w_led.source_credits.insert("component.mechanical_parts".into(), u64::MAX);
        w_led.sink_debits.insert("component.mechanical_parts".into(), u64::MAX);
        assert!(w_led.verify_conservation());
        assert_eq!(
            w_led.start_assembler_job("assembler.01", "op-ov", "recipe.mechanical_parts").unwrap_err().code,
            "ARITHMETIC_OVERFLOW"
        );
        assert!(w_led.verify_conservation());
        // Simulate mid-job ledger reaching u64::MAX before completion -> advance_time refuses corrupt completion!
        w_led.source_credits.remove("component.mechanical_parts");
        w_led.sink_debits.remove("component.mechanical_parts");
        w_led.start_assembler_job("assembler.01", "op-ov2", "recipe.mechanical_parts").unwrap();
        w_led.source_credits.insert("component.mechanical_parts".into(), u64::MAX);
        w_led.sink_debits.insert("component.mechanical_parts".into(), u64::MAX);
        w_led.advance_time(6_000);
        assert!(w_led.verify_conservation());

        // Non-blocking note 1: orphaned escrow whose belt_id does not exist is rejected on snapshot load!
        let mut w_orph = w_esc.clone();
        w_orph.belts.remove("belt.cross.01");
        assert_eq!(
            AutomationWorld::verify_and_load_snapshot(&w_orph.export_verified_snapshot()).unwrap_err().code,
            "CORRUPT_ESCROW_IDENTITY"
        );
    }
}
