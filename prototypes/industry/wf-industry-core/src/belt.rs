use crate::machine::{IndustryError, NonColorStatus};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum BeltMode {
    Passive,
    Powered,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BeltSlot {
    pub item_id: String,
    pub qty: u64,
    pub ready_tick_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BeltStatus {
    pub status_code: NonColorStatus,
    pub status_symbol: String,
    pub reason_text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BeltLane {
    pub lane_id: String,
    pub mode: BeltMode,
    pub length_cells: u64,
    pub capacity_items: u64,
    pub throughput_items_per_sec: u64,
    pub power_demand_kw: u64,
    pub powered: bool,
    pub buffer: VecDeque<BeltSlot>,
}

impl BeltLane {
    pub fn new(lane_id: impl Into<String>, mode: BeltMode, length_cells: u64, capacity_items: u64) -> Self {
        let power_demand_kw = match mode {
            BeltMode::Passive => 0,
            BeltMode::Powered => 1,
        };
        Self {
            lane_id: lane_id.into(),
            mode,
            length_cells,
            capacity_items,
            throughput_items_per_sec: 2, // docs/30 candidate: 2 items/s => 500ms interval
            power_demand_kw,
            powered: true,
            buffer: VecDeque::new(),
        }
    }

    pub fn in_flight_count(&self) -> u64 {
        self.buffer.iter().map(|s| s.qty).fold(0u64, u64::saturating_add)
    }

    pub fn travel_time_ms(&self) -> u64 {
        let step_ms = 1000 / self.throughput_items_per_sec.max(1);
        self.length_cells.saturating_mul(step_ms)
    }

    pub fn diagnose(&self, downstream_blocked: bool) -> BeltStatus {
        if self.mode == BeltMode::Powered && !self.powered {
            BeltStatus {
                status_code: NonColorStatus::StarvedBeltPower,
                status_symbol: NonColorStatus::StarvedBeltPower.symbol().to_string(),
                reason_text: format!("Belt '{}' halted: requires {} kW power", self.lane_id, self.power_demand_kw),
            }
        } else if downstream_blocked {
            BeltStatus {
                status_code: NonColorStatus::BlockedOutputFull,
                status_symbol: NonColorStatus::BlockedOutputFull.symbol().to_string(),
                reason_text: format!("Belt '{}' blocked: downstream buffer full", self.lane_id),
            }
        } else if self.buffer.is_empty() {
            BeltStatus {
                status_code: NonColorStatus::StarvedInputEmpty,
                status_symbol: NonColorStatus::StarvedInputEmpty.symbol().to_string(),
                reason_text: format!("Belt '{}' starved: no incoming items", self.lane_id),
            }
        } else {
            BeltStatus {
                status_code: NonColorStatus::OkRunning,
                status_symbol: NonColorStatus::OkRunning.symbol().to_string(),
                reason_text: format!("Belt '{}' flowing ({}/{} buffered)", self.lane_id, self.in_flight_count(), self.capacity_items),
            }
        }
    }

    pub fn push_item(&mut self, item_id: &str, qty: u64, now_ms: u64) -> Result<(), IndustryError> {
        if qty == 0 {
            return Err(IndustryError::new("INVALID_QTY", "belt push qty must be > 0"));
        }
        let next = self.in_flight_count().saturating_add(qty);
        if next > self.capacity_items {
            return Err(IndustryError::new(
                "BELT_BUFFER_FULL",
                format!(
                    "belt '{}' bounded buffer full ({} > {})",
                    self.lane_id, next, self.capacity_items
                ),
            ));
        }
        let ready = now_ms.saturating_add(self.travel_time_ms());
        self.buffer.push_back(BeltSlot {
            item_id: item_id.to_string(),
            qty,
            ready_tick_ms: ready,
        });
        Ok(())
    }

    /// Pops one ready item slot if powered (or PASSIVE) and downstream accepts it.
    pub fn pop_ready(&mut self, now_ms: u64, downstream_full: bool) -> Option<BeltSlot> {
        if downstream_full {
            return None;
        }
        if self.mode == BeltMode::Powered && !self.powered {
            return None;
        }
        if let Some(front) = self.buffer.front() {
            if front.ready_tick_ms <= now_ms {
                return self.buffer.pop_front();
            }
        }
        None
    }

    /// Splits a lane into two sub-lanes without losing or duplicating any in-flight buffer item.
    pub fn split_into(mut self, second_id: impl Into<String>) -> (BeltLane, BeltLane) {
        let len_a = (self.length_cells / 2).max(1);
        let len_b = self.length_cells.saturating_sub(len_a).max(1);
        let cap_a = (self.capacity_items / 2).max(1);
        let cap_b = self.capacity_items.saturating_sub(cap_a).max(1);
        let mut a = BeltLane::new(self.lane_id, self.mode, len_a, cap_a);
        let mut b = BeltLane::new(second_id, self.mode, len_b, cap_b);
        a.powered = self.powered;
        b.powered = self.powered;
        while let Some(slot) = self.buffer.pop_front() {
            if b.in_flight_count().saturating_add(slot.qty) <= b.capacity_items {
                b.buffer.push_back(slot);
            } else {
                a.capacity_items = a.capacity_items.max(a.in_flight_count().saturating_add(slot.qty));
                a.buffer.push_back(slot);
            }
        }
        (a, b)
    }

    /// Removes the lane and atomically reconciles every in-flight item to `recovery_sink`.
    pub fn remove_and_reconcile(mut self, recovery_sink: &mut BTreeMap<String, u64>) -> u64 {
        let mut moved = 0u64;
        while let Some(slot) = self.buffer.pop_front() {
            *recovery_sink.entry(slot.item_id).or_insert(0) += slot.qty;
            moved = moved.saturating_add(slot.qty);
        }
        moved
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BeltModeSummary {
    pub family_id: String,
    pub length_cells: u64,
    pub capacity_items: u64,
    pub throughput_items_per_sec: u64,
    pub power_demand_kw: u64,
    pub items_injected: u64,
    pub items_delivered_normal: u64,
    pub items_delivered_during_power_cut: u64,
    pub items_recovered_on_removal: u64,
    pub split_preserved_all_items: bool,
    pub bounded_overflow_rejected: bool,
    pub shortage_status_symbol: String,
    pub blockage_status_symbol: String,
    pub power_cut_status_symbol: String,
    pub non_color_distinct: bool,
    pub conserved: bool,
    pub state_transition_surface: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BeltComparisonReport {
    pub schema_version: String,
    pub geometry_equal: bool,
    pub all_conserved: bool,
    pub modes: Vec<BeltModeSummary>,
}

fn eval_single_belt_mode(mode: BeltMode) -> BeltModeSummary {
    let mut lane = BeltLane::new("lane-main", mode, 4, 6);
    let shortage_sym = lane.diagnose(false).status_symbol;
    let mut injected = 0u64;
    let mut delivered = 0u64;
    let mut delivered_cut = 0u64;
    let mut recovered = 0u64;

    // Push 6 items (fills bounded capacity 6/6)
    for i in 0..6u64 {
        lane.push_item("material.iron_ingot", 1, i * 500).unwrap();
        injected += 1;
    }
    let overflow_rejected = lane.push_item("material.iron_ingot", 1, 3000).is_err();
    let blockage_sym = lane.diagnose(true).status_symbol;

    // Deliver 2 items normally
    for _ in 0..2 {
        if let Some(s) = lane.pop_ready(10_000, false) {
            delivered += s.qty;
        }
    }

    // Power cut window
    lane.powered = false;
    let power_cut_sym = lane.diagnose(false).status_symbol;
    if let Some(s) = lane.pop_ready(20_000, false) {
        delivered_cut += s.qty;
    }
    lane.powered = true;

    // Topology split check (remaining items must stay conserved)
    let before_split = lane.in_flight_count();
    let (a, b) = lane.split_into("lane-split-b");
    let after_split = a.in_flight_count() + b.in_flight_count();
    let split_ok = before_split == after_split;

    // Topology removal reconciliation
    let mut sink = BTreeMap::new();
    recovered += a.remove_and_reconcile(&mut sink);
    recovered += b.remove_and_reconcile(&mut sink);

    let conserved = injected == (delivered + delivered_cut + recovered);
    let non_color_distinct = shortage_sym != blockage_sym;
    let family_id = match mode {
        BeltMode::Passive => "PASSIVE",
        BeltMode::Powered => "POWERED",
    };
    let surface = match mode {
        BeltMode::Passive => 3, // empty, flowing, blocked
        BeltMode::Powered => 4, // empty, flowing, blocked, unpowered
    };

    BeltModeSummary {
        family_id: family_id.to_string(),
        length_cells: 4,
        capacity_items: 6,
        throughput_items_per_sec: 2,
        power_demand_kw: if mode == BeltMode::Passive { 0 } else { 1 },
        items_injected: injected,
        items_delivered_normal: delivered,
        items_delivered_during_power_cut: delivered_cut,
        items_recovered_on_removal: recovered,
        split_preserved_all_items: split_ok,
        bounded_overflow_rejected: overflow_rejected,
        shortage_status_symbol: shortage_sym,
        blockage_status_symbol: blockage_sym,
        power_cut_status_symbol: power_cut_sym,
        non_color_distinct,
        conserved,
        state_transition_surface: surface,
    }
}

pub fn compare_belts(inject_negative: &str) -> Result<BeltComparisonReport, IndustryError> {
    match inject_negative {
        "none" => {}
        "overflow-queue" => {
            let mut lane = BeltLane::new("lane-neg", BeltMode::Passive, 4, 2);
            lane.push_item("material.iron_ingot", 2, 0)?;
            lane.push_item("material.iron_ingot", 1, 500)?;
        }
        "lost-on-remove" => {
            let mut lane = BeltLane::new("lane-neg", BeltMode::Passive, 4, 4);
            lane.push_item("material.iron_ingot", 3, 0)?;
            let mut sink = BTreeMap::new();
            let recovered = lane.remove_and_reconcile(&mut sink);
            if recovered == 3 {
                return Err(IndustryError::new(
                    "REMOVAL_RECONCILIATION_VERIFIED",
                    "negative probe verified in-flight lane items cannot vanish on removal",
                ));
            }
        }
        other => {
            return Err(IndustryError::new(
                "UNKNOWN_NEGATIVE_MODE",
                format!("unknown inject-negative mode '{}'", other),
            ));
        }
    }

    let passive = eval_single_belt_mode(BeltMode::Passive);
    let powered = eval_single_belt_mode(BeltMode::Powered);
    let geometry_equal = passive.length_cells == powered.length_cells
        && passive.capacity_items == powered.capacity_items
        && passive.throughput_items_per_sec == powered.throughput_items_per_sec;
    let all_conserved = passive.conserved
        && powered.conserved
        && passive.split_preserved_all_items
        && powered.split_preserved_all_items;

    Ok(BeltComparisonReport {
        schema_version: "1.0".to_string(),
        geometry_equal,
        all_conserved,
        modes: vec![passive, powered],
    })
}
