//! Wild Fusion — Milestone M6 WP-F-007 Pure Deterministic Automation Core
//! Covers:
//!   - M6-010: Directed 0 kW conveyor belts (2 items/s = 500 ms/cell), cross-region boundary escrow
//!             handoff (`wf-handoff-core`), full destination backpressure, deterministic belt removal
//!             returning all in-transit & boundary-escrow items to owner inventory, and read-only
//!             visual projection isolation (visuals are never authority).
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
    BeltLane, BeltMode, EventKind, EventScheduler, MachineInstance, MachineKind, NonColorStatus,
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
    pub fn total_items(&self) -> u64 {
        self.items.values().copied().fold(0u64, u64::saturating_add)
    }

    pub fn can_accept(&self, qty: u64) -> bool {
        self.total_items().checked_add(qty).map(|n| n <= self.max_items).unwrap_or(false)
    }

    pub fn deposit(&mut self, item_id: &str, qty: u64) -> Result<(), AutomationError> {
        if qty == 0 {
            return Err(AutomationError::new("INVALID_QTY", "qty must be > 0"));
        }
        if !self.can_accept(qty) {
            return Err(AutomationError::new(
                "DESTINATION_FULL",
                format!("storage '{}' full ({} + {} > {})", self.storage_id, self.total_items(), qty, self.max_items),
            ));
        }
        *self.items.entry(item_id.to_string()).or_insert(0) += qty;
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
    pub backpressure_events: u64,
    pub delivered_count: u64,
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

fn add_item(map: &mut BTreeMap<String, u64>, item_id: &str, qty: u64) {
    if qty > 0 {
        *map.entry(item_id.to_string()).or_insert(0) += qty;
    }
}

fn sub_item(map: &mut BTreeMap<String, u64>, item_id: &str, qty: u64) -> Result<(), AutomationError> {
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
        world.recompute_power();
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

    fn log_event(&mut self, kind: &str, entity_id: &str, detail: impl Into<String>) {
        self.event_log.push(AutomationEventLogEntry {
            tick_ms: self.now_ms,
            kind: kind.to_string(),
            entity_id: entity_id.to_string(),
            detail: detail.into(),
        });
    }

    fn check_or_record_idempotency(&mut self, request_id: &str, fingerprint: &str) -> Result<bool, AutomationError> {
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
        self.processed_requests
            .insert(request_id.to_string(), fingerprint.to_string());
        Ok(false)
    }

    /// Solves the real IF-04 `wf-power-core::PowerGraph` (`gen.01` 10 kW -> `power.pole.01` -> assemblers 4 kW).
    pub fn recompute_power(&mut self) {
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
            .expect("add gen");
        graph
            .add_node(PowerNode {
                id: "power.pole.01".to_string(),
                spec: PowerNodeKind::Relay,
            })
            .expect("add pole");
        if self.breaker_closed {
            graph
                .add_edge(&self.generator_id, "power.pole.01")
                .expect("connect gen-pole");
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
                .expect("add assembler");
            graph
                .add_edge("power.pole.01", &asm.machine_id)
                .expect("connect pole-asm");
        }
        let mut alloc_map: BTreeMap<String, u64> = BTreeMap::new();
        let comps = graph.ensure_components().expect("components").to_vec();
        for comp in &comps {
            let res = allocate_component(&graph, comp, SheddingPolicy::Priority);
            for c in res.consumers {
                alloc_map.insert(c.node_id, c.supplied_kw);
            }
        }
        for asm in self.assemblers.values_mut() {
            let alloc = *alloc_map.get(&asm.machine_id).unwrap_or(&0);
            let was_powered = asm.inner.powered;
            asm.allocated_kw = alloc;
            asm.inner.powered = alloc >= asm.demand_kw;
            if !asm.inner.powered {
                asm.inner.status = NonColorStatus::StarvedPowerOff;
                if was_powered {
                    // Bump event_rev so any pre-outage scheduled event is deterministically ignored as stale!
                    if let MachineState::Running { ref mut event_rev, .. } = asm.inner.state {
                        asm.inner.current_rev = asm.inner.current_rev.saturating_add(1);
                        *event_rev = asm.inner.current_rev;
                    }
                }
            } else if !was_powered {
                // Power restored: reschedule remaining work cleanly from `self.now_ms`!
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
    }

    pub fn set_power_state(&mut self, generator_fueled: bool, breaker_closed: bool) {
        self.generator_fueled = generator_fueled;
        self.breaker_closed = breaker_closed;
        self.recompute_power();
        self.revision = self.revision.saturating_add(1);
        self.log_event(
            "power_state_changed",
            &self.generator_id.clone(),
            format!("fueled={},breaker_closed={}", generator_fueled, breaker_closed),
        );
    }

    /// Pushes an item onto a directed belt from its exact declared `from_node_id` (storage or assembler output).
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
        let fp = format!("push|{}|{}|{}|{}", belt_id, source_node_id, item_id, qty);
        if self.check_or_record_idempotency(request_id, &fp)? {
            return Ok(true);
        }

        let belt_from = self
            .belts
            .get(belt_id)
            .ok_or_else(|| AutomationError::new("UNKNOWN_BELT", belt_id))?
            .from_node_id
            .clone();
        if belt_from != source_node_id {
            self.processed_requests.remove(request_id);
            return Err(AutomationError::new(
                "WRONG_BELT_DIRECTION",
                format!("belt '{}' input port is '{}', not '{}'", belt_id, belt_from, source_node_id),
            ));
        }

        // Verify belt capacity BEFORE debiting source (atomic!)
        let lane_cap_ok = {
            let b = self.belts.get(belt_id).unwrap();
            b.lane.in_flight_count().checked_add(qty).map(|n| n <= b.lane.capacity_items).unwrap_or(false)
        };
        if !lane_cap_ok {
            self.processed_requests.remove(request_id);
            return Err(AutomationError::new("BELT_BUFFER_FULL", format!("belt '{}' is full", belt_id)));
        }

        // Debit source storage or machine output
        if let Some(st) = self.storages.get_mut(source_node_id) {
            if let Err(e) = st.withdraw(item_id, qty) {
                self.processed_requests.remove(request_id);
                return Err(e);
            }
        } else if let Some(asm) = self.assemblers.get_mut(source_node_id) {
            if let Err(e) = asm.inner.withdraw_output(item_id, qty) {
                self.processed_requests.remove(request_id);
                return Err(AutomationError::new(&e.code, e.message));
            }
            // Unblock assembler if output space just freed up!
            let _ = asm.inner.try_unblock_output();
            if !asm.inner.powered {
                asm.inner.status = NonColorStatus::StarvedPowerOff;
            }
        } else {
            self.processed_requests.remove(request_id);
            return Err(AutomationError::new("UNKNOWN_SOURCE_NODE", source_node_id));
        }

        let belt = self.belts.get_mut(belt_id).unwrap();
        belt.lane
            .push_item(item_id, qty, self.now_ms)
            .map_err(|e| AutomationError::new(&e.code, e.message))?;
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
            asm.inner
                .input_total()
                .checked_add(qty)
                .map(|n| n <= asm.inner.max_input_items)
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

    /// Steps all directed belts and cross-region boundary escrows deterministically at `self.now_ms`.
    pub fn step_belts(&mut self) {
        // 1. Settle any pending cross-region boundary escrows whose destination now has capacity.
        let escrow_ids: Vec<String> = self.boundary_escrows.keys().cloned().collect();
        for tx_id in escrow_ids {
            let rec = self.boundary_escrows[&tx_id].clone();
            if self.destination_can_accept(&rec.to_node_id, rec.manifest.qty) {
                assert!(!self.settled_boundary_txs.contains(&tx_id), "duplicate boundary settlement");
                assert!(rec.manifest.verify(), "corrupt boundary cargo manifest");
                self.deliver_to_destination(&rec.to_node_id, &rec.manifest.item_id, rec.manifest.qty)
                    .expect("destination verified available");
                self.boundary_escrows.remove(&tx_id);
                self.settled_boundary_txs.insert(tx_id.clone());
                if let Some(b) = self.belts.get_mut(&rec.belt_id) {
                    b.delivered_count = b.delivered_count.saturating_add(rec.manifest.qty);
                }
                self.revision = self.revision.saturating_add(1);
                self.log_event(
                    "boundary_escrow_settled",
                    &rec.belt_id,
                    format!("tx={} item={} qty={} -> {}", tx_id, rec.manifest.item_id, rec.manifest.qty, rec.to_node_id),
                );
            } else if let Some(b) = self.belts.get_mut(&rec.belt_id) {
                b.backpressure_events = b.backpressure_events.saturating_add(1);
            }
        }

        // 2. Step each belt lane in deterministic key order.
        let belt_ids: Vec<String> = self.belts.keys().cloned().collect();
        for bid in belt_ids {
            loop {
                let (to_node, from_reg, to_reg, owner, front_qty, front_ready) = {
                    let b = &self.belts[&bid];
                    match b.lane.buffer.front() {
                        Some(slot) => (
                            b.to_node_id.clone(),
                            b.from_region.clone(),
                            b.to_region.clone(),
                            b.owner_player_id.clone(),
                            slot.qty,
                            slot.ready_tick_ms <= self.now_ms,
                        ),
                        None => break,
                    }
                };
                if !front_ready {
                    break;
                }
                let cross_region = from_reg != to_reg;
                let has_pending_escrow = self.boundary_escrows.values().any(|e| e.belt_id == bid);
                let dest_ok = self.destination_can_accept(&to_node, front_qty);
                if has_pending_escrow || !dest_ok {
                    // Backpressure rule: STOP_UPSTREAM_PRESERVE_BUFFER (do not pop item from belt!)
                    self.belts.get_mut(&bid).unwrap().backpressure_events += 1;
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
                    self.next_escrow_seq = self.next_escrow_seq.saturating_add(1);
                    let tx_id = format!("tx:belt:{}:{:04}", bid, self.next_escrow_seq);
                    let mut manifest = CargoManifest {
                        manifest_id: format!("manifest:{}", tx_id),
                        version: "1.0".to_string(),
                        item_id: slot.item_id.clone(),
                        qty: slot.qty,
                        owner_id: owner,
                        source_region: from_reg,
                        dest_region: to_reg,
                        owner_epoch: self.revision + 1,
                        tx_id: tx_id.clone(),
                        state: EscrowState::InTransit,
                        manifest_sha256: String::new(),
                    }
                    .seal();
                    assert!(manifest.verify());
                    // Deliver immediately across boundary (settle atomically!)
                    self.deliver_to_destination(&to_node, &slot.item_id, slot.qty)
                        .expect("destination verified available");
                    manifest.state = EscrowState::Settled;
                    let _settled = manifest.seal();
                    self.settled_boundary_txs.insert(tx_id.clone());
                    self.belts.get_mut(&bid).unwrap().delivered_count += slot.qty;
                    self.revision = self.revision.saturating_add(1);
                    self.log_event(
                        "belt_boundary_settled",
                        &bid,
                        format!("tx={} item={} qty={} -> {}", tx_id, slot.item_id, slot.qty, to_node),
                    );
                } else {
                    self.deliver_to_destination(&to_node, &slot.item_id, slot.qty)
                        .expect("destination verified available");
                    self.belts.get_mut(&bid).unwrap().delivered_count += slot.qty;
                    self.revision = self.revision.saturating_add(1);
                    self.log_event(
                        "belt_delivered",
                        &bid,
                        format!("item={} qty={} -> {}", slot.item_id, slot.qty, to_node),
                    );
                }
            }
        }
    }

    /// Stages a cross-region belt slot into an active `InTransit` boundary escrow (used to verify
    /// mid-boundary removal and backpressure reconciliation without losing or duplicating items).
    pub fn stage_boundary_escrow_from_belt(
        &mut self,
        belt_id: &str,
    ) -> Result<String, AutomationError> {
        let b = self
            .belts
            .get_mut(belt_id)
            .ok_or_else(|| AutomationError::new("UNKNOWN_BELT", belt_id))?;
        if b.from_region == b.to_region {
            return Err(AutomationError::new("NOT_CROSS_REGION_BELT", belt_id));
        }
        let slot = b
            .lane
            .buffer
            .pop_front()
            .ok_or_else(|| AutomationError::new("BELT_EMPTY", belt_id))?;
        let to_node = b.to_node_id.clone();
        let owner = b.owner_player_id.clone();
        let from_reg = b.from_region.clone();
        let to_reg = b.to_region.clone();

        self.next_escrow_seq = self.next_escrow_seq.saturating_add(1);
        let tx_id = format!("tx:escrow:{}:{:04}", belt_id, self.next_escrow_seq);
        let manifest = CargoManifest {
            manifest_id: format!("manifest:{}", tx_id),
            version: "1.0".to_string(),
            item_id: slot.item_id.clone(),
            qty: slot.qty,
            owner_id: owner,
            source_region: from_reg,
            dest_region: to_reg,
            owner_epoch: self.revision + 1,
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
        self.revision = self.revision.saturating_add(1);
        self.log_event("boundary_escrow_staged", belt_id, format!("tx={} qty={}", tx_id, slot.qty));
        Ok(tx_id)
    }

    /// Deterministically removes a belt segment under `BELT_REMOVAL_RULE`:
    /// atomically returns ALL in-transit belt items AND any unsettled boundary escrows for `belt_id`
    /// to `recovery_player_id` (must equal belt owner). Idempotent by `request_id`.
    pub fn remove_belt(
        &mut self,
        request_id: &str,
        belt_id: &str,
        recovery_player_id: &str,
    ) -> Result<BeltRemovalReceipt, AutomationError> {
        let fp = format!("remove_belt|{}|{}", belt_id, recovery_player_id);
        if self.check_or_record_idempotency(request_id, &fp)? {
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
            .ok_or_else(|| {
                self.processed_requests.remove(request_id);
                AutomationError::new("UNKNOWN_BELT", belt_id)
            })?
            .owner_player_id
            .clone();
        if owner != recovery_player_id {
            self.processed_requests.remove(request_id);
            return Err(AutomationError::new(
                "UNAUTHORIZED_RECOVERY_TARGET",
                format!("belt '{}' owner is '{}', not '{}'", belt_id, owner, recovery_player_id),
            ));
        }

        let belt = self.belts.remove(belt_id).unwrap();
        let mut recovered: BTreeMap<String, u64> = BTreeMap::new();
        let _ = belt.lane.remove_and_reconcile(&mut recovered);

        let mut recovered_escrows = Vec::new();
        let escrow_ids: Vec<String> = self
            .boundary_escrows
            .iter()
            .filter(|(_, r)| r.belt_id == belt_id)
            .map(|(k, _)| k.clone())
            .collect();
        for tx_id in escrow_ids {
            if let Some(rec) = self.boundary_escrows.remove(&tx_id) {
                add_item(&mut recovered, &rec.manifest.item_id, rec.manifest.qty);
                recovered_escrows.push(tx_id);
            }
        }

        let inv = self.player_inventories.entry(recovery_player_id.to_string()).or_default();
        for (item_id, qty) in &recovered {
            add_item(inv, item_id, *qty);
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
            let total_len_mm = (b.lane.length_cells as i64).saturating_mul(1_000);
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
    /// - Unpowered running assemblers accrue STRICTLY `0 ms` progress (tracked in `zero_progress_unpowered_ms`).
    /// - Blocked-output assemblers accrue STRICTLY `0 ms` progress (tracked in `zero_progress_blocked_ms`).
    /// - Powered running assemblers advance progress and settle atomically via `EventScheduler::pop_ready`.
    pub fn advance_time(&mut self, delta_ms: u64) {
        if delta_ms == 0 {
            return;
        }
        let target_ms = self.now_ms.saturating_add(delta_ms);
        self.now_ms = target_ms;

        // 1. Update assembler progress strictly respecting power and blocked-output invariants.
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

        // 2. Pop all ready scheduler events and commit completions atomically!
        let recipes = m6_automation_recipes();
        while let Some(ev) = self.scheduler.pop_ready(target_ms) {
            let Some(asm) = self.assemblers.get_mut(&ev.machine_id) else {
                continue;
            };
            if !asm.inner.powered || asm.allocated_kw < asm.demand_kw {
                // Outage occurred: stale event ignored because recompute_power bumped current_rev!
                continue;
            }
            let recipe_id = match &asm.inner.state {
                MachineState::Running { recipe_id, .. } => recipe_id.clone(),
                _ => continue,
            };
            let Some(spec) = recipes.get(&recipe_id) else {
                continue;
            };
            let outcome = asm
                .inner
                .handle_completion(&ev, &spec.outputs)
                .expect("valid scheduled completion");
            if outcome == "completed" || outcome == "blocked_output" {
                // Atomic input consumption recorded in sink_debits + output creation in source_credits
                for (in_item, &in_qty) in &spec.inputs {
                    add_item(&mut self.sink_debits, in_item, in_qty);
                }
                for (out_item, &out_qty) in &spec.outputs {
                    add_item(&mut self.source_credits, out_item, out_qty);
                }
                *asm.completed_recipes.entry(recipe_id.clone()).or_insert(0) += 1;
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

        // 3. Step belts & boundary escrows at the new timestamp.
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
        add_item(inv, item_id, qty);
        self.revision = self.revision.saturating_add(1);
        self.log_event(
            "assembler_output_withdrawn",
            machine_id,
            format!("player={} item={} qty={} unblocked={}", player_id, item_id, qty, unblocked),
        );
        Ok(unblocked)
    }

    /// Transfers an item from a storage node to a player inventory (for workbench crafting / expansion).
    pub fn withdraw_storage_to_player(
        &mut self,
        storage_id: &str,
        player_id: &str,
        item_id: &str,
        qty: u64,
    ) -> Result<(), AutomationError> {
        let st = self
            .storages
            .get_mut(storage_id)
            .ok_or_else(|| AutomationError::new("UNKNOWN_STORAGE", storage_id))?;
        st.withdraw(item_id, qty)?;
        let inv = self.player_inventories.entry(player_id.to_string()).or_default();
        add_item(inv, item_id, qty);
        self.revision = self.revision.saturating_add(1);
        Ok(())
    }

    /// Crafts `recipe.conveyor_segment` at the workbench: `1 iron_ingot + 1 mechanical_parts -> 2 conveyor_segment`.
    pub fn craft_conveyor_segments(
        &mut self,
        request_id: &str,
        player_id: &str,
    ) -> Result<bool, AutomationError> {
        let fp = format!("craft_conveyor_segments|{}", player_id);
        if self.check_or_record_idempotency(request_id, &fp)? {
            return Ok(true);
        }
        let recipes = m6_automation_recipes();
        let spec = &recipes["recipe.conveyor_segment"];
        let inv = self.player_inventories.entry(player_id.to_string()).or_default();
        for (item, &need) in &spec.inputs {
            if *inv.get(item).unwrap_or(&0) < need {
                self.processed_requests.remove(request_id);
                return Err(AutomationError::new("INSUFFICIENT_MATERIALS", format!("missing {} {}", need, item)));
            }
        }
        for (item, &need) in &spec.inputs {
            sub_item(inv, item, need)?;
            add_item(&mut self.sink_debits, item, need);
        }
        for (item, &qty) in &spec.outputs {
            add_item(inv, item, qty);
            add_item(&mut self.source_credits, item, qty);
        }
        self.revision = self.revision.saturating_add(1);
        self.log_event("workbench_crafted", player_id, "recipe.conveyor_segment -> +2 component.conveyor_segment");
        Ok(false)
    }

    /// Paid expansion (`build.conveyor`): consumes `1 component.conveyor_segment` to install a new directed belt!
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
        let fp = format!(
            "place_belt|{}|{}|{}|{}|{}|{}|{}|{}",
            player_id, belt_id, from_node_id, to_node_id, from_region, to_region, length_cells, capacity_items
        );
        if self.check_or_record_idempotency(request_id, &fp)? {
            return Ok(true);
        }
        if self.belts.contains_key(belt_id) {
            self.processed_requests.remove(request_id);
            return Err(AutomationError::new("DUPLICATE_BELT_ID", belt_id));
        }
        let inv = self.player_inventories.entry(player_id.to_string()).or_default();
        if let Err(e) = sub_item(inv, "component.conveyor_segment", 1) {
            self.processed_requests.remove(request_id);
            return Err(e);
        }
        add_item(&mut self.sink_debits, "component.conveyor_segment", 1);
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
                backpressure_events: 0,
                delivered_count: 0,
            },
        );
        self.revision = self.revision.saturating_add(1);
        self.log_event(
            "expansion_belt_placed",
            belt_id,
            format!("player={} paid=1x component.conveyor_segment route={}->{}", player_id, from_node_id, to_node_id),
        );
        Ok(false)
    }

    /// Paid advanced unlock consuming `1 component.basic_circuit` (`docs/02 §6.2`).
    pub fn unlock_circuit_expansion(
        &mut self,
        request_id: &str,
        player_id: &str,
        expansion_id: &str,
    ) -> Result<bool, AutomationError> {
        let fp = format!("unlock_circuit|{}|{}", player_id, expansion_id);
        if self.check_or_record_idempotency(request_id, &fp)? {
            return Ok(true);
        }
        let inv = self.player_inventories.entry(player_id.to_string()).or_default();
        if let Err(e) = sub_item(inv, "component.basic_circuit", 1) {
            self.processed_requests.remove(request_id);
            return Err(e);
        }
        add_item(&mut self.sink_debits, "component.basic_circuit", 1);
        self.unlocked_expansions.insert(expansion_id.to_string());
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

    /// Collision-free length-prefixed canonical SHA-256 covering `schema_version`, every map key AND struct
    /// identity field, every flag/enum/buffer/escrow/receipt, and ledger accounting.
    pub fn canonical_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-f007-automation/1.0");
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
            h.write_u64(b.lane.length_cells);
            h.write_u64(b.lane.capacity_items);
            h.write_u64(b.lane.throughput_items_per_sec);
            h.write_u64(b.lane.power_demand_kw);
            h.write_bool(b.lane.powered);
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
            h.write_str(&e.manifest.item_id);
            h.write_u64(e.manifest.qty);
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
            for (ik, &iv) in &a.inner.input_buf { h.write_str(ik); h.write_u64(iv); }
            h.write_u64(a.inner.reserved_inputs.len() as u64);
            for (rk, &rv) in &a.inner.reserved_inputs { h.write_str(rk); h.write_u64(rv); }
            h.write_u64(a.inner.output_buf.len() as u64);
            for (ok, &ov) in &a.inner.output_buf { h.write_str(ok); h.write_u64(ov); }
            h.write_u64(a.inner.completed_ops.len() as u64);
            for op in &a.inner.completed_ops { h.write_str(op); }
        }

        h.write_str("unlocked_expansions");
        h.write_u64(self.unlocked_expansions.len() as u64);
        for ex in &self.unlocked_expansions { h.write_str(ex); }

        h.write_str("scheduler");
        let mut sched_copy = self.scheduler.clone();
        let mut sched_events = Vec::new();
        while let Some(ev) = sched_copy.pop_ready(u64::MAX) {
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
        for (k, &v) in &self.initial_ledger { h.write_str(k); h.write_u64(v); }
        h.write_u64(self.source_credits.len() as u64);
        for (k, &v) in &self.source_credits { h.write_str(k); h.write_u64(v); }
        h.write_u64(self.sink_debits.len() as u64);
        for (k, &v) in &self.sink_debits { h.write_str(k); h.write_u64(v); }

        h.write_str("processed_requests");
        h.write_u64(self.processed_requests.len() as u64);
        for (k, v) in &self.processed_requests { h.write_str(k); h.write_str(v); }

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
            for (ik, &iv) in &r.recovered_items { h.write_str(ik); h.write_u64(iv); }
            h.write_u64(r.recovered_escrow_txs.len() as u64);
            for tx in &r.recovered_escrow_txs { h.write_str(tx); }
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
        for (k, st) in &snap.world.storages {
            if k != &st.storage_id {
                return Err(AutomationError::new("CORRUPT_KEY_IDENTITY", "storage key != storage_id"));
            }
            if st.total_items() > st.max_items {
                return Err(AutomationError::new("CORRUPT_CAPACITY_BOUND", "storage exceeds max_items"));
            }
        }
        for (k, b) in &snap.world.belts {
            if k != &b.belt_id || k != &b.lane.lane_id {
                return Err(AutomationError::new("CORRUPT_KEY_IDENTITY", "belt key != belt_id"));
            }
            if b.lane.in_flight_count() > b.lane.capacity_items {
                return Err(AutomationError::new("CORRUPT_CAPACITY_BOUND", "belt exceeds capacity_items"));
            }
        }
        for (k, e) in &snap.world.boundary_escrows {
            if k != &e.tx_id || !e.manifest.verify() {
                return Err(AutomationError::new("CORRUPT_ESCROW_IDENTITY", "escrow key/manifest invalid"));
            }
            if snap.world.settled_boundary_txs.contains(k) {
                return Err(AutomationError::new("DOUBLE_SETTLED_ESCROW", "escrow already settled"));
            }
        }
        for (k, a) in &snap.world.assemblers {
            if k != &a.machine_id || k != &a.inner.machine_id {
                return Err(AutomationError::new("CORRUPT_KEY_IDENTITY", "assembler key != machine_id"));
            }
            if a.inner.input_total() > a.inner.max_input_items || a.inner.output_total() > a.inner.max_output_items {
                return Err(AutomationError::new("CORRUPT_CAPACITY_BOUND", "assembler buffer exceeds max"));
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
    fn m6_010_belt_boundary_backpressure_removal_and_visual_non_authority() {
        let mut w = AutomationWorld::seeded_m6_factory();

        // Wrong direction push MUST fail cleanly without debiting storage!
        assert_eq!(
            w.push_onto_belt("req-wrong-dir", "belt.cross.01", "storage.dst.01", "material.iron_ingot", 1)
                .unwrap_err()
                .code,
            "WRONG_BELT_DIRECTION"
        );
        assert_eq!(w.storage_item_qty("storage.src.01", "material.iron_ingot"), 12);

        // Push 4 ingots across cross-region belt (reg:0_0 -> reg:1_0) to fill storage.dst.01 (max_items = 4)
        for i in 0..4u64 {
            assert!(!w.push_onto_belt(&format!("req-fill-{}", i), "belt.cross.01", "storage.src.01", "material.iron_ingot", 1).unwrap());
            // Idempotent replay does NOT double-push
            assert!(w.push_onto_belt(&format!("req-fill-{}", i), "belt.cross.01", "storage.src.01", "material.iron_ingot", 1).unwrap());
        }
        w.advance_time(2_000);
        assert_eq!(w.storage_item_qty("storage.dst.01", "material.iron_ingot"), 4);
        assert_eq!(w.settled_boundary_txs.len(), 4);
        assert!(w.verify_conservation());

        // Destination is now FULL (4/4)! Push 3 more ingots onto belt.cross.01 -> backpressure halts delivery!
        for i in 0..3u64 {
            assert!(!w.push_onto_belt(&format!("req-bp-{}", i), "belt.cross.01", "storage.src.01", "material.iron_ingot", 1).unwrap());
        }
        // Stage 1 of those 3 into an active cross-region InTransit boundary escrow while dst is full!
        let esc_tx = w.stage_boundary_escrow_from_belt("belt.cross.01").unwrap();
        w.advance_time(5_000);
        assert_eq!(w.storage_item_qty("storage.dst.01", "material.iron_ingot"), 4);
        assert_eq!(w.belts["belt.cross.01"].lane.in_flight_count(), 2);
        assert_eq!(w.boundary_escrows.len(), 1);
        assert!(w.belts["belt.cross.01"].backpressure_events >= 1);
        assert!(w.verify_conservation());

        // Visual projection is strictly read-only & non-authoritative: mutating it has ZERO effect!
        let before_sha = w.canonical_sha256();
        let mut vis = w.project_belt_visuals();
        assert!(vis.read_only && !vis.authoritative);
        assert_eq!(vis.visual_items.len(), 2);
        vis.visual_items.clear();
        vis.authoritative = true;
        assert_eq!(w.reject_visual_projection_as_authority(&vis).unwrap_err().code, "VISUAL_PROJECTION_NOT_AUTHORITY");
        assert_eq!(w.canonical_sha256(), before_sha);
        assert_eq!(w.belts["belt.cross.01"].lane.in_flight_count(), 2);

        // Unauthorized non-owner removal fails without deleting belt
        assert_eq!(
            w.remove_belt("req-rem-bad", "belt.cross.01", "player_intruder").unwrap_err().code,
            "UNAUTHORIZED_RECOVERY_TARGET"
        );

        // Remove belt with 2 in-transit items + 1 active boundary escrow -> ALL 3 returned to owner inventory!
        let rec = w.remove_belt("req-rem-1", "belt.cross.01", "player_alpha").unwrap();
        assert!(!rec.replayed_idempotent);
        assert_eq!(rec.recovered_items.get("material.iron_ingot").copied(), Some(3));
        assert_eq!(rec.recovered_escrow_txs, vec![esc_tx]);
        assert_eq!(w.player_item_qty("player_alpha", "material.iron_ingot"), 3);
        assert!(w.boundary_escrows.is_empty());
        assert!(w.verify_conservation());

        // Repeating remove_belt with same request_id replays idempotently without double-returning!
        let rec2 = w.remove_belt("req-rem-1", "belt.cross.01", "player_alpha").unwrap();
        assert!(rec2.replayed_idempotent);
        assert_eq!(w.player_item_qty("player_alpha", "material.iron_ingot"), 3);
        assert!(w.verify_conservation());
    }

    #[test]
    fn m6_011_assembler_recipes_nopower_blocked_output_and_paid_expansion() {
        let mut w = AutomationWorld::seeded_m6_factory();

        // Feed 5 iron_ingot + 2 wire from storage.src.01 to assembler.01 over belt.to_asm.01
        w.push_onto_belt("p-ing-1", "belt.to_asm.01", "storage.src.01", "material.iron_ingot", 5).unwrap();
        w.push_onto_belt("p-wire-1", "belt.to_asm.01", "storage.src.01", "component.wire", 1).unwrap();
        w.advance_time(2_000);
        w.push_onto_belt("p-wire-2", "belt.to_asm.01", "storage.src.01", "component.wire", 1).unwrap();
        w.advance_time(2_000);
        assert_eq!(w.assemblers["assembler.01"].inner.input_buf["material.iron_ingot"], 5);
        assert_eq!(w.assemblers["assembler.01"].inner.input_buf["component.wire"], 2);

        // 1. Cut power BEFORE start -> start fails STARVED_POWER_OFF with zero debit!
        w.set_power_state(false, true);
        assert_eq!(w.assemblers["assembler.01"].allocated_kw, 0);
        assert_eq!(
            w.start_assembler_job("assembler.01", "op-mp-1", "recipe.mechanical_parts").unwrap_err().code,
            "STARVED_POWER_OFF"
        );
        assert_eq!(w.assemblers["assembler.01"].progress_ms, 0);

        // 2. Restore power (10 kW gen -> 4 kW assembler) and start recipe.mechanical_parts (6_000 ms)
        w.set_power_state(true, true);
        assert_eq!(w.assemblers["assembler.01"].allocated_kw, 4);
        w.start_assembler_job("assembler.01", "op-mp-1", "recipe.mechanical_parts").unwrap();

        // Advance 2_000 ms -> progress == 2_000 ms, then open breaker for 10_000 ms!
        w.advance_time(2_000);
        assert_eq!(w.assemblers["assembler.01"].progress_ms, 2_000);
        w.set_power_state(true, false);
        w.advance_time(10_000);
        // STRICTLY ZERO progress while unpowered!
        assert_eq!(w.assemblers["assembler.01"].progress_ms, 2_000);
        assert_eq!(w.assemblers["assembler.01"].zero_progress_unpowered_ms, 10_000);
        assert!(w.assemblers["assembler.01"].inner.output_buf.is_empty());

        // Restore breaker -> requires remaining 4_000 ms to finish!
        w.set_power_state(true, true);
        w.advance_time(3_999);
        assert!(w.assemblers["assembler.01"].inner.output_buf.is_empty());
        w.advance_time(1);
        assert_eq!(w.assemblers["assembler.01"].inner.output_buf.get("component.mechanical_parts").copied(), Some(1));
        assert!(w.verify_conservation());

        // 3. Output buffer is now FULL (1/1)! Start 2nd recipe.mechanical_parts -> completes into BlockedOutput!
        w.start_assembler_job("assembler.01", "op-mp-2", "recipe.mechanical_parts").unwrap();
        w.advance_time(6_000);
        assert!(matches!(w.assemblers["assembler.01"].inner.state, MachineState::BlockedOutput { .. }));
        assert_eq!(w.assemblers["assembler.01"].inner.status, NonColorStatus::BlockedOutputFull);

        // Advance 15_000 ms while OutputBlocked -> STRICTLY zero progress & cannot start new job!
        w.advance_time(15_000);
        assert_eq!(w.assemblers["assembler.01"].zero_progress_blocked_ms, 15_000);
        assert_eq!(
            w.start_assembler_job("assembler.01", "op-circ-blocked", "recipe.basic_circuit").unwrap_err().code,
            "OUTPUT_BLOCKED"
        );
        assert!(w.verify_conservation());

        // Withdraw 1st mechanical_parts -> automatically unblocks 2nd mechanical_parts into output_buf!
        let unblocked = w.withdraw_assembler_output_to_player("assembler.01", "player_alpha", "component.mechanical_parts", 1).unwrap();
        assert!(unblocked);
        assert!(matches!(w.assemblers["assembler.01"].inner.state, MachineState::Idle));
        assert_eq!(w.assemblers["assembler.01"].inner.output_buf.get("component.mechanical_parts").copied(), Some(1));
        w.withdraw_assembler_output_to_player("assembler.01", "player_alpha", "component.mechanical_parts", 1).unwrap();
        assert_eq!(w.player_item_qty("player_alpha", "component.mechanical_parts"), 2);

        // 4. Run recipe.basic_circuit (1 iron_ingot + 2 wire -> 1 basic_circuit in 8_000 ms at 4 kW)!
        w.start_assembler_job("assembler.01", "op-circ-1", "recipe.basic_circuit").unwrap();
        w.advance_time(7_999);
        assert!(w.assemblers["assembler.01"].inner.output_buf.is_empty());
        w.advance_time(1);
        assert_eq!(w.assemblers["assembler.01"].inner.output_buf.get("component.basic_circuit").copied(), Some(1));
        w.withdraw_assembler_output_to_player("assembler.01", "player_alpha", "component.basic_circuit", 1).unwrap();
        assert!(w.verify_conservation());

        // 5. Real paid expansion using manufactured mechanical_parts & basic_circuit!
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
        assert!(w.unlocked_expansions.contains("expansion.automated_routing_tier1"));
        assert!(w.verify_conservation());

        // 6. Snapshot save/reload bit-exact + tamper negative controls!
        let snap = w.export_verified_snapshot();
        let reloaded = AutomationWorld::verify_and_load_snapshot(&snap).unwrap();
        assert_eq!(w.canonical_sha256(), reloaded.canonical_sha256());

        let mut bad_snap = snap.clone();
        bad_snap.world.generator_fueled = !bad_snap.world.generator_fueled;
        assert_eq!(
            AutomationWorld::verify_and_load_snapshot(&bad_snap).unwrap_err().code,
            "SNAPSHOT_DIGEST_MISMATCH"
        );
    }
}
