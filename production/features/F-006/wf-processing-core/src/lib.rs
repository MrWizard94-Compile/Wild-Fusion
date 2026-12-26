use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use wf_architecture_contracts::CanonicalHasher;
use wf_industry_core::{EventKind, EventScheduler, MachineInstance, MachineKind, MachineState, ScheduledEvent};
use wf_persistence_core::{sha256_hex, GENESIS_PREV_HASH};

/// Exact M6 balance fixture constants (planning/first-playable-balance.v0.1.json).
pub const EXTRACTOR_KW: u64 = 2;
pub const EXTRACTOR_CYCLE_MS: u64 = 3_000;
pub const SMELTER_KW: u64 = 0;
pub const SMELTER_CYCLE_MS: u64 = 20_000;
pub const SMELTER_ORE_COST: u64 = 4;
pub const SMELTER_COAL_COST: u64 = 1;
pub const SMELTER_INGOT_OUTPUT: u64 = 4;

pub const ELIGIBLE_EXTRACTOR_ORES: &[&str] = &[
    "resource.iron_ore",
    "resource.copper_ore",
    "resource.coal",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SmelterRecipeSpec {
    pub id: &'static str,
    pub ore_item: &'static str,
    pub ore_qty: u64,
    pub coal_qty: u64,
    pub output_item: &'static str,
    pub output_qty: u64,
    pub duration_ms: u64,
    pub power_kw: u64,
}

pub const M6_SMELTER_RECIPES: &[SmelterRecipeSpec] = &[
    SmelterRecipeSpec {
        id: "recipe.iron_ingot",
        ore_item: "resource.iron_ore",
        ore_qty: SMELTER_ORE_COST,
        coal_qty: SMELTER_COAL_COST,
        output_item: "material.iron_ingot",
        output_qty: SMELTER_INGOT_OUTPUT,
        duration_ms: SMELTER_CYCLE_MS,
        power_kw: SMELTER_KW,
    },
    SmelterRecipeSpec {
        id: "recipe.copper_ingot",
        ore_item: "resource.copper_ore",
        ore_qty: SMELTER_ORE_COST,
        coal_qty: SMELTER_COAL_COST,
        output_item: "material.copper_ingot",
        output_qty: SMELTER_INGOT_OUTPUT,
        duration_ms: SMELTER_CYCLE_MS,
        power_kw: SMELTER_KW,
    },
];

pub fn lookup_smelter_recipe(recipe_id: &str) -> Option<&'static SmelterRecipeSpec> {
    M6_SMELTER_RECIPES.iter().find(|r| r.id == recipe_id)
}

/// All 7 canonical docs/02 §8.2 machine states with non-color icon & recovery hints (M6-013 hook).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MachineOperationalState {
    Idle,
    Running,
    NoInput,
    OutputBlocked,
    NoPower,
    Disabled,
    Faulted,
}

impl MachineOperationalState {
    pub fn all_seven() -> [Self; 7] {
        [
            Self::Idle,
            Self::Running,
            Self::NoInput,
            Self::OutputBlocked,
            Self::NoPower,
            Self::Disabled,
            Self::Faulted,
        ]
    }

    pub fn non_color_icon(&self) -> &'static str {
        match self {
            Self::Idle => "[IDLE]",
            Self::Running => "[RUN]",
            Self::NoInput => "[NO_IN]",
            Self::OutputBlocked => "[OUT_BLK]",
            Self::NoPower => "[NO_PWR]",
            Self::Disabled => "[DIS]",
            Self::Faulted => "[FAULT]",
        }
    }

    pub fn recovery_hint(&self) -> &'static str {
        match self {
            Self::Idle => "Ready for job or input feed.",
            Self::Running => "Operating normally.",
            Self::NoInput => "Supply required ore/fuel or relocate extractor to a non-empty deposit.",
            Self::OutputBlocked => "Clear output buffer or connect conveyor to available storage.",
            Self::NoPower => "Connect powered generator network supplying rated kW.",
            Self::Disabled => "Re-enable machine via authorized machine control.",
            Self::Faulted => "Inspect fault detail and remediate invalid configuration or placement.",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessingError {
    pub code: String,
    pub message: String,
}

impl ProcessingError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OreDepositSource {
    pub deposit_id: String,
    pub resource_id: String,
    pub initial_units: u64,
    pub remaining_units: u64,
}

impl OreDepositSource {
    pub fn new(deposit_id: impl Into<String>, resource_id: impl Into<String>, units: u64) -> Self {
        Self {
            deposit_id: deposit_id.into(),
            resource_id: resource_id.into(),
            initial_units: units,
            remaining_units: units,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractorUnit {
    pub machine_id: String,
    pub deposit_id: String,
    pub resource_id: String,
    pub demand_kw: u64,
    pub cycle_ms: u64,
    pub max_output_items: u64,
    pub progress_ms: u64,
    pub output_buf: BTreeMap<String, u64>,
    pub extracted_total: u64,
    pub withdrawn_total: u64,
    pub disabled: bool,
    pub fault_reason: Option<String>,
    pub state: MachineOperationalState,
}

impl ExtractorUnit {
    pub fn attach(
        machine_id: impl Into<String>,
        deposit: &OreDepositSource,
        max_output_items: u64,
    ) -> Result<Self, ProcessingError> {
        if !ELIGIBLE_EXTRACTOR_ORES.contains(&deposit.resource_id.as_str()) {
            return Err(ProcessingError::new(
                "INELIGIBLE_ORE_SOURCE",
                format!(
                    "deposit '{}' resource '{}' is not an eligible M6 extractor ore",
                    deposit.deposit_id, deposit.resource_id
                ),
            ));
        }
        Ok(Self {
            machine_id: machine_id.into(),
            deposit_id: deposit.deposit_id.clone(),
            resource_id: deposit.resource_id.clone(),
            demand_kw: EXTRACTOR_KW,
            cycle_ms: EXTRACTOR_CYCLE_MS,
            max_output_items,
            progress_ms: 0,
            output_buf: BTreeMap::new(),
            extracted_total: 0,
            withdrawn_total: 0,
            disabled: false,
            fault_reason: None,
            state: MachineOperationalState::Idle,
        })
    }

    pub fn output_total(&self) -> u64 {
        self.output_buf.values().copied().fold(0u64, u64::saturating_add)
    }

    /// Precedence matches step_ms and SmelterUnit: Faulted > Disabled > Idle.
    pub fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
        if self.fault_reason.is_some() {
            self.state = MachineOperationalState::Faulted;
        } else if self.disabled {
            self.state = MachineOperationalState::Disabled;
        } else {
            self.state = MachineOperationalState::Idle;
        }
    }

    pub fn inject_fault(&mut self, reason: Option<String>) {
        self.fault_reason = reason;
        if self.fault_reason.is_some() {
            self.state = MachineOperationalState::Faulted;
        } else if self.disabled {
            self.state = MachineOperationalState::Disabled;
        } else {
            self.state = MachineOperationalState::Idle;
        }
    }

    pub fn withdraw_output(&mut self, qty: u64) -> Result<u64, ProcessingError> {
        let cur = *self.output_buf.get(&self.resource_id).unwrap_or(&0);
        if qty == 0 || qty > cur {
            return Err(ProcessingError::new(
                "INVALID_WITHDRAW",
                format!("cannot withdraw {} {} (have {})", qty, self.resource_id, cur),
            ));
        }
        let rem = cur - qty;
        if rem == 0 {
            self.output_buf.remove(&self.resource_id);
        } else {
            self.output_buf.insert(self.resource_id.clone(), rem);
        }
        self.withdrawn_total = self.withdrawn_total.saturating_add(qty);
        Ok(qty)
    }

    /// Advances extractor by `dt_ms` using exact integer milliseconds.
    /// Zero extraction when faulted, disabled, unpowered (`supplied_kw < 2 kW`), output full, or deposit depleted.
    pub fn step_ms(
        &mut self,
        deposit: &mut OreDepositSource,
        supplied_kw: u64,
        dt_ms: u64,
    ) -> Result<u64, ProcessingError> {
        if deposit.deposit_id != self.deposit_id || deposit.resource_id != self.resource_id {
            self.fault_reason = Some("DEPOSIT_BINDING_MISMATCH".to_string());
            self.state = MachineOperationalState::Faulted;
            return Err(ProcessingError::new(
                "DEPOSIT_BINDING_MISMATCH",
                "extractor bound to different deposit",
            ));
        }
        if self.fault_reason.is_some() {
            self.state = MachineOperationalState::Faulted;
            return Ok(0);
        }
        if self.disabled {
            self.state = MachineOperationalState::Disabled;
            return Ok(0);
        }
        if supplied_kw < self.demand_kw {
            self.state = MachineOperationalState::NoPower;
            return Ok(0);
        }
        if self.output_total() >= self.max_output_items {
            self.state = MachineOperationalState::OutputBlocked;
            return Ok(0);
        }
        if deposit.remaining_units == 0 {
            self.state = MachineOperationalState::NoInput;
            self.progress_ms = 0;
            return Ok(0);
        }

        self.state = MachineOperationalState::Running;
        let mut remaining_dt = dt_ms;
        let mut produced = 0u64;

        while remaining_dt > 0 {
            if self.output_total() >= self.max_output_items {
                self.state = MachineOperationalState::OutputBlocked;
                break;
            }
            if deposit.remaining_units == 0 {
                self.state = MachineOperationalState::NoInput;
                self.progress_ms = 0;
                break;
            }
            let need = self.cycle_ms - self.progress_ms;
            if remaining_dt >= need {
                remaining_dt -= need;
                self.progress_ms = 0;
                deposit.remaining_units -= 1;
                *self.output_buf.entry(self.resource_id.clone()).or_insert(0) += 1;
                self.extracted_total = self.extracted_total.saturating_add(1);
                produced = produced.saturating_add(1);
            } else {
                self.progress_ms += remaining_dt;
                remaining_dt = 0;
            }
        }

        if self.output_total() >= self.max_output_items {
            self.state = MachineOperationalState::OutputBlocked;
        } else if deposit.remaining_units == 0 {
            self.state = MachineOperationalState::NoInput;
            self.progress_ms = 0;
        }
        Ok(produced)
    }

    pub fn conserved_against(&self, deposit: &OreDepositSource) -> bool {
        deposit.remaining_units + self.extracted_total == deposit.initial_units
            && self.output_total() + self.withdrawn_total == self.extracted_total
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BatchPhase {
    Reserved,
    OutputBlocked,
    Completed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchRecord {
    pub op_id: String,
    pub recipe_id: String,
    pub event_rev: u64,
    pub phase: BatchPhase,
    pub finish_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompletionOutcome {
    Committed,
    OutputBlocked,
    DuplicateBlocked,
    StaleDiscarded,
}

/// Fuel-fired M6 Smelter (`0 kW`, `4 ore + 1 coal -> 4 ingots` in `20 s`), backed by IF-03 `MachineInstance`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmelterUnit {
    pub inner: MachineInstance,
    pub active_recipe_id: String,
    pub disabled: bool,
    pub fault_reason: Option<String>,
    pub op_journal: BTreeMap<String, BatchRecord>,
    pub completed_batches: u64,
    pub ore_consumed_total: u64,
    pub coal_consumed_total: u64,
    pub ingots_produced_total: u64,
    pub withdrawn_ingots_total: u64,
}

impl SmelterUnit {
    pub fn new(
        machine_id: impl Into<String>,
        recipe_id: &str,
        max_input_items: u64,
        max_output_items: u64,
    ) -> Result<Self, ProcessingError> {
        let Some(spec) = lookup_smelter_recipe(recipe_id) else {
            return Err(ProcessingError::new(
                "UNKNOWN_SMELTER_RECIPE",
                format!("recipe '{}' is not an M6 smelter recipe", recipe_id),
            ));
        };
        let mut inner = MachineInstance::new(machine_id, MachineKind::Smelter, max_input_items, max_output_items);
        inner.powered = true; // M6 smelter is fuel-fired (0 kW electrical requirement)
        Ok(Self {
            inner,
            active_recipe_id: spec.id.to_string(),
            disabled: false,
            fault_reason: None,
            op_journal: BTreeMap::new(),
            completed_batches: 0,
            ore_consumed_total: 0,
            coal_consumed_total: 0,
            ingots_produced_total: 0,
            withdrawn_ingots_total: 0,
        })
    }

    pub fn load_input(&mut self, item_id: &str, qty: u64) -> Result<(), ProcessingError> {
        self.inner
            .deposit_input(item_id, qty)
            .map_err(|e| ProcessingError::new(&e.code, e.message))
    }

    pub fn withdraw_output(&mut self, item_id: &str, qty: u64) -> Result<(), ProcessingError> {
        self.inner
            .withdraw_output(item_id, qty)
            .map_err(|e| ProcessingError::new(&e.code, e.message))?;
        self.withdrawn_ingots_total = self.withdrawn_ingots_total.saturating_add(qty);
        Ok(())
    }

    pub fn operational_state(&self) -> MachineOperationalState {
        if self.fault_reason.is_some() {
            return MachineOperationalState::Faulted;
        }
        if self.disabled {
            return MachineOperationalState::Disabled;
        }
        match self.inner.state {
            MachineState::Running { .. } => MachineOperationalState::Running,
            MachineState::BlockedOutput { .. } => MachineOperationalState::OutputBlocked,
            MachineState::Idle => {
                if let Some(spec) = lookup_smelter_recipe(&self.active_recipe_id) {
                    let has_ore = *self.inner.input_buf.get(spec.ore_item).unwrap_or(&0) >= spec.ore_qty;
                    let has_coal = *self.inner.input_buf.get("resource.coal").unwrap_or(&0) >= spec.coal_qty;
                    if !has_ore || !has_coal {
                        return MachineOperationalState::NoInput;
                    }
                }
                MachineOperationalState::Idle
            }
        }
    }

    /// Commit Boundary 1 (`post_debit_pre_output`): atomically reserves `4 ore + 1 coal` once per `op_id`.
    pub fn reserve_batch(
        &mut self,
        scheduler: &mut EventScheduler,
        op_id: &str,
        now_ms: u64,
    ) -> Result<Option<ScheduledEvent>, ProcessingError> {
        if let Some(existing) = self.op_journal.get(op_id) {
            if existing.recipe_id != self.active_recipe_id {
                return Err(ProcessingError::new(
                    "IDEMPOTENCY_CONFLICT",
                    format!("op_id '{}' reused with different recipe", op_id),
                ));
            }
            return Ok(None); // Idempotent replay: zero duplicate debit!
        }
        if self.fault_reason.is_some() {
            return Err(ProcessingError::new("MACHINE_FAULTED", "smelter is faulted"));
        }
        if self.disabled {
            return Err(ProcessingError::new("MACHINE_DISABLED", "smelter is disabled"));
        }
        let spec = lookup_smelter_recipe(&self.active_recipe_id)
            .ok_or_else(|| ProcessingError::new("UNKNOWN_SMELTER_RECIPE", "invalid active recipe"))?;
        let inputs = BTreeMap::from([
            (spec.ore_item.to_string(), spec.ore_qty),
            ("resource.coal".to_string(), spec.coal_qty),
        ]);
        let ev = self
            .inner
            .start_job(scheduler, op_id, spec.id, &inputs, now_ms, spec.duration_ms)
            .map_err(|e| ProcessingError::new(&e.code, e.message))?;
        self.op_journal.insert(
            op_id.to_string(),
            BatchRecord {
                op_id: op_id.to_string(),
                recipe_id: spec.id.to_string(),
                event_rev: ev.event_rev,
                phase: BatchPhase::Reserved,
                finish_ms: ev.tick_ms,
            },
        );
        Ok(Some(ev))
    }

    /// Commit Boundary 2 (`post_output_pre_ack`): idempotently commits exact `4 ingots` or blocks on full output.
    pub fn complete_batch(
        &mut self,
        ev: &ScheduledEvent,
    ) -> Result<CompletionOutcome, ProcessingError> {
        if let Some(rec) = self.op_journal.get(&ev.op_id) {
            if rec.phase == BatchPhase::Completed {
                return Ok(CompletionOutcome::DuplicateBlocked);
            }
            if rec.phase == BatchPhase::Cancelled {
                return Ok(CompletionOutcome::StaleDiscarded);
            }
        }
        let spec = lookup_smelter_recipe(&self.active_recipe_id)
            .ok_or_else(|| ProcessingError::new("UNKNOWN_SMELTER_RECIPE", "invalid active recipe"))?;
        let outputs = BTreeMap::from([(spec.output_item.to_string(), spec.output_qty)]);
        let res = self
            .inner
            .handle_completion(ev, &outputs)
            .map_err(|e| ProcessingError::new(&e.code, e.message))?;
        match res {
            "completed" => {
                self.completed_batches = self.completed_batches.saturating_add(1);
                self.ore_consumed_total = self.ore_consumed_total.saturating_add(spec.ore_qty);
                self.coal_consumed_total = self.coal_consumed_total.saturating_add(spec.coal_qty);
                self.ingots_produced_total = self.ingots_produced_total.saturating_add(spec.output_qty);
                if let Some(rec) = self.op_journal.get_mut(&ev.op_id) {
                    rec.phase = BatchPhase::Completed;
                }
                Ok(CompletionOutcome::Committed)
            }
            "blocked_output" => {
                if let Some(rec) = self.op_journal.get_mut(&ev.op_id) {
                    rec.phase = BatchPhase::OutputBlocked;
                }
                Ok(CompletionOutcome::OutputBlocked)
            }
            "duplicate_blocked" => Ok(CompletionOutcome::DuplicateBlocked),
            "stale_discarded" => Ok(CompletionOutcome::StaleDiscarded),
            other => Err(ProcessingError::new("UNEXPECTED_OUTCOME", other)),
        }
    }

    pub fn flush_blocked_output(&mut self) -> Result<bool, ProcessingError> {
        let blocked_op = match &self.inner.state {
            MachineState::BlockedOutput { op_id, .. } => op_id.clone(),
            _ => return Ok(false),
        };
        let spec = lookup_smelter_recipe(&self.active_recipe_id)
            .ok_or_else(|| ProcessingError::new("UNKNOWN_SMELTER_RECIPE", "invalid active recipe"))?;
        let flushed = self.inner.try_unblock_output();
        if flushed {
            self.completed_batches = self.completed_batches.saturating_add(1);
            self.ore_consumed_total = self.ore_consumed_total.saturating_add(spec.ore_qty);
            self.coal_consumed_total = self.coal_consumed_total.saturating_add(spec.coal_qty);
            self.ingots_produced_total = self.ingots_produced_total.saturating_add(spec.output_qty);
            if let Some(rec) = self.op_journal.get_mut(&blocked_op) {
                rec.phase = BatchPhase::Completed;
            }
        }
        Ok(flushed)
    }

    /// Explicitly forbids refund-plus-output! Can only cancel an uncommitted Reserved batch.
    pub fn cancel_and_refund(&mut self, op_id: &str) -> Result<bool, ProcessingError> {
        let Some(rec) = self.op_journal.get(op_id) else {
            return Err(ProcessingError::new("UNKNOWN_OP_ID", format!("unknown op '{}'", op_id)));
        };
        if rec.phase == BatchPhase::Completed || rec.phase == BatchPhase::OutputBlocked {
            return Err(ProcessingError::new(
                "REFUND_AFTER_OUTPUT_FORBIDDEN",
                format!("cannot refund op '{}' after output commitment/pending output", op_id),
            ));
        }
        if rec.phase == BatchPhase::Cancelled {
            return Ok(false);
        }
        let cancelled = self
            .inner
            .cancel_active_job()
            .map_err(|e| ProcessingError::new(&e.code, e.message))?;
        if cancelled {
            if let Some(rec_mut) = self.op_journal.get_mut(op_id) {
                rec_mut.phase = BatchPhase::Cancelled;
            }
        }
        Ok(cancelled)
    }

    /// Verifies strict atomic conservation across input_buf, reserved_inputs, consumed totals, and outputs.
    pub fn invariant_conserved(&self, initial_ore: u64, initial_coal: u64) -> bool {
        let Some(spec) = lookup_smelter_recipe(&self.active_recipe_id) else {
            return false;
        };
        let ore_in = *self.inner.input_buf.get(spec.ore_item).unwrap_or(&0);
        let ore_res = *self.inner.reserved_inputs.get(spec.ore_item).unwrap_or(&0);
        let coal_in = *self.inner.input_buf.get("resource.coal").unwrap_or(&0);
        let coal_res = *self.inner.reserved_inputs.get("resource.coal").unwrap_or(&0);
        let out_buf = *self.inner.output_buf.get(spec.output_item).unwrap_or(&0);
        let pending_out = match &self.inner.state {
            MachineState::BlockedOutput { pending_outputs, .. } => {
                *pending_outputs.get(spec.output_item).unwrap_or(&0)
            }
            _ => 0,
        };
        if pending_out % spec.output_qty != 0 {
            return false;
        }
        let pending_batches = pending_out / spec.output_qty;
        let ore_total = ore_in + ore_res + self.ore_consumed_total + pending_batches * spec.ore_qty;
        let coal_total = coal_in + coal_res + self.coal_consumed_total + pending_batches * spec.coal_qty;
        let ingots_accounted = out_buf + self.withdrawn_ingots_total == self.ingots_produced_total;
        let batches_exact = self.ore_consumed_total == self.completed_batches * spec.ore_qty
            && self.coal_consumed_total == self.completed_batches * spec.coal_qty
            && self.ingots_produced_total == self.completed_batches * spec.output_qty;
        ore_total == initial_ore && coal_total == initial_coal && ingots_accounted && batches_exact
    }

    /// Collision-free length-prefixed canonical SHA-256 over full smelter state, buffers, flags, and journal.
    pub fn canonical_sha256(&self) -> String {
        let mut h = CanonicalHasher::new("wf-f006-smelter/1.1");
        h.write_str(&self.inner.machine_id);
        h.write_str(&self.active_recipe_id);
        h.write_u64(self.inner.current_rev);
        h.write_bool(self.disabled);
        h.write_bool(self.fault_reason.is_some());
        if let Some(ref f) = self.fault_reason {
            h.write_str(f);
        }
        match &self.inner.state {
            MachineState::Idle => {
                h.write_u32(0);
            }
            MachineState::Running {
                op_id,
                recipe_id,
                event_rev,
                finish_tick_ms,
            } => {
                h.write_u32(1);
                h.write_str(op_id);
                h.write_str(recipe_id);
                h.write_u64(*event_rev);
                h.write_u64(*finish_tick_ms);
            }
            MachineState::BlockedOutput {
                op_id,
                recipe_id,
                pending_outputs,
            } => {
                h.write_u32(2);
                h.write_str(op_id);
                h.write_str(recipe_id);
                h.write_u64(pending_outputs.len() as u64);
                for (k, v) in pending_outputs {
                    h.write_str(k);
                    h.write_u64(*v);
                }
            }
        }
        h.write_u64(self.completed_batches);
        h.write_u64(self.ore_consumed_total);
        h.write_u64(self.coal_consumed_total);
        h.write_u64(self.ingots_produced_total);
        h.write_u64(self.withdrawn_ingots_total);

        h.write_str("input_buf");
        h.write_u64(self.inner.input_buf.len() as u64);
        for (k, v) in &self.inner.input_buf {
            h.write_str(k);
            h.write_u64(*v);
        }

        h.write_str("reserved_inputs");
        h.write_u64(self.inner.reserved_inputs.len() as u64);
        for (k, v) in &self.inner.reserved_inputs {
            h.write_str(k);
            h.write_u64(*v);
        }

        h.write_str("output_buf");
        h.write_u64(self.inner.output_buf.len() as u64);
        for (k, v) in &self.inner.output_buf {
            h.write_str(k);
            h.write_u64(*v);
        }

        h.write_str("op_journal");
        h.write_u64(self.op_journal.len() as u64);
        for (k, rec) in &self.op_journal {
            h.write_str(k);
            h.write_str(&rec.recipe_id);
            h.write_u64(rec.event_rev);
            h.write_u64(rec.finish_ms);
            h.write_u32(match rec.phase {
                BatchPhase::Reserved => 1,
                BatchPhase::OutputBlocked => 2,
                BatchPhase::Completed => 3,
                BatchPhase::Cancelled => 4,
            });
        }
        h.finalize_hex()
    }
}

/// Durable SHA-256 chained WAL record for M6-009 real OS SIGKILL crash/recovery verification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum SmelterWalOp {
    ReserveBatch {
        op_id: String,
        recipe_id: String,
        now_ms: u64,
    },
    CompleteBatch {
        op_id: String,
        event_rev: u64,
        finish_ms: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmelterWalFrame {
    pub seq: u64,
    pub prev_hash: String,
    pub op: SmelterWalOp,
    pub frame_hash: String,
}

impl SmelterWalFrame {
    pub fn build(seq: u64, prev_hash: &str, op: SmelterWalOp) -> Self {
        let payload = serde_json::to_vec(&(&seq, prev_hash, &op)).expect("wal serialize");
        let frame_hash = sha256_hex(&payload);
        Self {
            seq,
            prev_hash: prev_hash.to_string(),
            op,
            frame_hash,
        }
    }

    pub fn verify(&self, expected_prev: &str) -> Result<(), ProcessingError> {
        if self.prev_hash != expected_prev {
            return Err(ProcessingError::new("CORRUPT_WAL_CHAIN", "prev_hash mismatch"));
        }
        let payload = serde_json::to_vec(&(&self.seq, &self.prev_hash, &self.op)).expect("wal serialize");
        let computed = sha256_hex(&payload);
        if computed != self.frame_hash {
            return Err(ProcessingError::new("CORRUPT_WAL_HASH", "frame_hash mismatch"));
        }
        Ok(())
    }
}

pub fn append_smelter_wal_frame(path: &Path, frame: &SmelterWalFrame) -> Result<(), ProcessingError> {
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| ProcessingError::new("IO_ERROR", e.to_string()))?;
    let line = serde_json::to_string(frame).map_err(|e| ProcessingError::new("SER_ERROR", e.to_string()))?;
    writeln!(f, "{}", line).map_err(|e| ProcessingError::new("IO_ERROR", e.to_string()))?;
    f.sync_all().map_err(|e| ProcessingError::new("IO_ERROR", e.to_string()))?;
    Ok(())
}

/// Byte-accurate WAL replay matching canonical IF-06 (`wf-persistence-core`):
/// - ONLY trailing bytes WITHOUT a terminating `\n` may be discarded as a torn tail.
/// - ANY `\n`-terminated line (including the final line!) that fails JSON parse, seq monotonicity,
///   `prev_hash` chaining, `frame_hash` check, or `recipe_id` binding fails closed immediately.
pub fn replay_smelter_wal(
    snap_path: &Path,
    wal_path: &Path,
) -> Result<(SmelterUnit, EventScheduler, usize, usize), ProcessingError> {
    let raw_snap = fs::read_to_string(snap_path)
        .map_err(|e| ProcessingError::new("IO_ERROR", e.to_string()))?;
    let mut smelter: SmelterUnit = serde_json::from_str(&raw_snap)
        .map_err(|e| ProcessingError::new("CORRUPT_SNAPSHOT", e.to_string()))?;
    let mut scheduler = EventScheduler::new();
    let mut frames_replayed = 0usize;
    let mut torn_tail_discarded = 0usize;

    if wal_path.exists() {
        let bytes = fs::read(wal_path)
            .map_err(|e| ProcessingError::new("IO_ERROR", e.to_string()))?;
        let mut prev_hash = GENESIS_PREV_HASH.to_string();
        let mut expected_seq = 1u64;
        let mut cursor = 0usize;

        while cursor < bytes.len() {
            let nl_pos = bytes[cursor..].iter().position(|&b| b == b'\n');
            let Some(rel_nl) = nl_pos else {
                // Unterminated trailing bytes at EOF -> genuine torn tail from crash mid-write
                torn_tail_discarded += bytes.len() - cursor;
                break;
            };
            let line_bytes = &bytes[cursor..cursor + rel_nl];
            cursor += rel_nl + 1;
            if line_bytes.iter().all(|b| b.is_ascii_whitespace()) {
                continue;
            }
            let frame: SmelterWalFrame = serde_json::from_slice(line_bytes)
                .map_err(|_| ProcessingError::new("CORRUPT_WAL_FRAME", "terminated WAL frame failed JSON parse"))?;
            if frame.seq != expected_seq {
                return Err(ProcessingError::new(
                    "CORRUPT_WAL_SEQ",
                    format!("expected WAL seq {}, found {}", expected_seq, frame.seq),
                ));
            }
            frame.verify(&prev_hash)?;
            prev_hash = frame.frame_hash.clone();
            expected_seq += 1;

            match &frame.op {
                SmelterWalOp::ReserveBatch { op_id, recipe_id, now_ms } => {
                    if recipe_id != &smelter.active_recipe_id {
                        return Err(ProcessingError::new(
                            "RECIPE_MISMATCH_IN_WAL",
                            format!(
                                "WAL recipe '{}' does not match smelter active recipe '{}'",
                                recipe_id, smelter.active_recipe_id
                            ),
                        ));
                    }
                    let _ = smelter.reserve_batch(&mut scheduler, op_id, *now_ms)?;
                }
                SmelterWalOp::CompleteBatch { op_id, event_rev, finish_ms } => {
                    let ev = ScheduledEvent {
                        tick_ms: *finish_ms,
                        seq: frame.seq,
                        machine_id: smelter.inner.machine_id.clone(),
                        op_id: op_id.clone(),
                        event_rev: *event_rev,
                        kind: EventKind::JobComplete,
                    };
                    let _ = smelter.complete_batch(&ev)?;
                }
            }
            frames_replayed += 1;
        }
    }
    Ok((smelter, scheduler, frames_replayed, torn_tail_discarded))
}

pub fn observed_seven_states_complete(seen: &BTreeSet<MachineOperationalState>) -> bool {
    MachineOperationalState::all_seven().iter().all(|s| seen.contains(s))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn tmp_dir(tag: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("wf-f006-ut-{}-{}", tag, std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn extractor_exact_threshold_rate_disabled_faulted_block_and_depletion() {
        let wood = OreDepositSource::new("dep.wood", "resource.wood", 10);
        assert_eq!(
            ExtractorUnit::attach("ext.bad", &wood, 4).unwrap_err().code,
            "INELIGIBLE_ORE_SOURCE"
        );

        let mut dep = OreDepositSource::new("dep.iron.01", "resource.iron_ore", 5);
        let mut wrong_dep = OreDepositSource::new("dep.iron.99", "resource.iron_ore", 5);
        let mut ext = ExtractorUnit::attach("ext.01", &dep, 3).unwrap();

        // Underpowered 1 kW (< 2 kW required) -> NoPower, 0 output, 0 debit
        assert_eq!(ext.step_ms(&mut dep, 1, 9_000).unwrap(), 0);
        assert_eq!(ext.state, MachineOperationalState::NoPower);
        assert_eq!(dep.remaining_units, 5);

        // Disabled on active powered non-empty deposit -> 0 output, 0 debit
        ext.set_disabled(true);
        assert_eq!(ext.step_ms(&mut dep, 2, 9_000).unwrap(), 0);
        assert_eq!(ext.state, MachineOperationalState::Disabled);
        assert_eq!(dep.remaining_units, 5);

        // Real DEPOSIT_BINDING_MISMATCH fault -> Faulted, and Faulted takes precedence over Disabled!
        assert_eq!(ext.step_ms(&mut wrong_dep, 2, 3_000).unwrap_err().code, "DEPOSIT_BINDING_MISMATCH");
        assert_eq!(ext.state, MachineOperationalState::Faulted);
        ext.set_disabled(true);
        assert_eq!(ext.state, MachineOperationalState::Faulted);
        assert_eq!(ext.step_ms(&mut dep, 2, 9_000).unwrap(), 0);
        assert_eq!(dep.remaining_units, 5);

        // Clear fault & re-enable -> test exact 2_999 ms (0 output) + 1 ms (1 output) boundary!
        ext.inject_fault(None);
        ext.set_disabled(false);
        assert_eq!(ext.step_ms(&mut dep, 2, 2_999).unwrap(), 0);
        assert_eq!(ext.state, MachineOperationalState::Running);
        assert_eq!(dep.remaining_units, 5);
        assert_eq!(ext.step_ms(&mut dep, 2, 1).unwrap(), 1);
        assert_eq!(dep.remaining_units, 4);

        // Run 6_000 ms -> 2 more ore -> reaches buffer cap 3 -> OutputBlocked
        assert_eq!(ext.step_ms(&mut dep, 2, 6_000).unwrap(), 2);
        assert_eq!(ext.state, MachineOperationalState::OutputBlocked);
        assert_eq!(dep.remaining_units, 2);
        assert_eq!(ext.step_ms(&mut dep, 2, 6_000).unwrap(), 0);
        assert_eq!(dep.remaining_units, 2);

        // Withdraw 3, run 9_000 ms -> drains final 2 units and halts with NoInput
        ext.withdraw_output(3).unwrap();
        assert_eq!(ext.step_ms(&mut dep, 2, 9_000).unwrap(), 2);
        assert_eq!(ext.state, MachineOperationalState::NoInput);
        assert_eq!(dep.remaining_units, 0);
        assert!(ext.conserved_against(&dep));
    }

    #[test]
    fn smelter_scheduler_20s_cancel_blocked_refund_and_hash_collision_free() {
        let mut sm = SmelterUnit::new("sm.01", "recipe.iron_ingot", 32, 4).unwrap();
        assert_eq!(sm.operational_state(), MachineOperationalState::NoInput);
        sm.load_input("resource.iron_ore", 8).unwrap();
        sm.load_input("resource.coal", 2).unwrap();
        assert_eq!(sm.operational_state(), MachineOperationalState::Idle);
        let h_input = sm.canonical_sha256();

        // Disabled / Faulted smelter refuses reserve_batch cleanly
        let mut sched = EventScheduler::new();
        sm.disabled = true;
        assert_eq!(sm.reserve_batch(&mut sched, "op-dis", 0).unwrap_err().code, "MACHINE_DISABLED");
        sm.disabled = false;
        sm.fault_reason = Some("OVERHEAT".to_string());
        assert_eq!(sm.reserve_batch(&mut sched, "op-flt", 0).unwrap_err().code, "MACHINE_FAULTED");
        sm.fault_reason = None;

        // Legitimate pre-output cancel_and_refund restores inputs and discards stale event
        let ev_c = sm.reserve_batch(&mut sched, "op-cancel", 0).unwrap().unwrap();
        let h_reserved = sm.canonical_sha256();
        assert_ne!(h_input, h_reserved);
        assert!(sm.cancel_and_refund("op-cancel").unwrap());
        assert_eq!(*sm.inner.input_buf.get("resource.iron_ore").unwrap(), 8);
        assert_eq!(*sm.inner.input_buf.get("resource.coal").unwrap(), 2);
        assert_eq!(sm.complete_batch(&ev_c).unwrap(), CompletionOutcome::StaleDiscarded);
        // Drain stale event from scheduler before real run
        let _ = sched.pop_ready(SMELTER_CYCLE_MS);

        // Exact 20_000 ms EventScheduler timing
        let ev1 = sm.reserve_batch(&mut sched, "op-batch-1", 1_000).unwrap().unwrap();
        assert_eq!(ev1.tick_ms, 21_000);
        assert!(sched.pop_ready(20_999).is_none());
        let popped = sched.pop_ready(21_000).expect("must fire at exact 21_000 ms");
        assert_eq!(popped, ev1);

        assert_eq!(sm.complete_batch(&popped).unwrap(), CompletionOutcome::Committed);
        let h_output = sm.canonical_sha256();
        assert_ne!(h_reserved, h_output);
        assert_ne!(h_input, h_output);
        assert_eq!(sm.complete_batch(&popped).unwrap(), CompletionOutcome::DuplicateBlocked);
        assert_eq!(sm.cancel_and_refund("op-batch-1").unwrap_err().code, "REFUND_AFTER_OUTPUT_FORBIDDEN");

        // Second batch hits OutputBlocked -> refund also forbidden while OutputBlocked!
        let ev2 = sm.reserve_batch(&mut sched, "op-batch-2", 21_000).unwrap().unwrap();
        assert_eq!(sm.complete_batch(&ev2).unwrap(), CompletionOutcome::OutputBlocked);
        assert_eq!(sm.cancel_and_refund("op-batch-2").unwrap_err().code, "REFUND_AFTER_OUTPUT_FORBIDDEN");
        assert!(sm.invariant_conserved(8, 2));

        // Explicit structural collision test: same entry in input_buf vs reserved_inputs vs output_buf -> 3 distinct hashes
        let mut s1 = SmelterUnit::new("sm.col", "recipe.iron_ingot", 16, 16).unwrap();
        let mut s2 = s1.clone();
        let mut s3 = s1.clone();
        s1.inner.input_buf.insert("resource.iron_ore".into(), 4);
        s2.inner.reserved_inputs.insert("resource.iron_ore".into(), 4);
        s3.inner.output_buf.insert("resource.iron_ore".into(), 4);
        assert_ne!(s1.canonical_sha256(), s2.canonical_sha256());
        assert_ne!(s2.canonical_sha256(), s3.canonical_sha256());
        assert_ne!(s1.canonical_sha256(), s3.canonical_sha256());
    }

    #[test]
    fn wal_integrity_rejects_terminated_corrupt_last_frame_hash_chain_seq_and_recipe() {
        let dir = tmp_dir("wal_neg");
        let snap = dir.join("sm.snap.json");
        let wal = dir.join("sm.wal");

        let mut sm = SmelterUnit::new("sm.wal", "recipe.iron_ingot", 16, 16).unwrap();
        sm.load_input("resource.iron_ore", 4).unwrap();
        sm.load_input("resource.coal", 1).unwrap();
        fs::write(&snap, serde_json::to_vec(&sm).unwrap()).unwrap();

        let f1 = SmelterWalFrame::build(
            1,
            GENESIS_PREV_HASH,
            SmelterWalOp::ReserveBatch {
                op_id: "op-1".into(),
                recipe_id: "recipe.iron_ingot".into(),
                now_ms: 0,
            },
        );

        // 1. Corrupt newline-terminated FINAL line MUST fail CORRUPT_WAL_FRAME (never silently discarded!)
        fs::write(&wal, format!("{}\n{{\"corrupt_final\":true}}\n", serde_json::to_string(&f1).unwrap())).unwrap();
        assert_eq!(replay_smelter_wal(&snap, &wal).unwrap_err().code, "CORRUPT_WAL_FRAME");

        // 2. Tampered frame payload (hash mismatch) -> CORRUPT_WAL_HASH
        let mut bad_hash = f1.clone();
        bad_hash.op = SmelterWalOp::ReserveBatch { op_id: "op-tampered".into(), recipe_id: "recipe.iron_ingot".into(), now_ms: 0 };
        fs::write(&wal, format!("{}\n", serde_json::to_string(&bad_hash).unwrap())).unwrap();
        assert_eq!(replay_smelter_wal(&snap, &wal).unwrap_err().code, "CORRUPT_WAL_HASH");

        // 3. Broken prev_hash chain -> CORRUPT_WAL_CHAIN
        let bad_chain = SmelterWalFrame::build(
            1,
            "ffffffffffffffff",
            SmelterWalOp::ReserveBatch { op_id: "op-1".into(), recipe_id: "recipe.iron_ingot".into(), now_ms: 0 },
        );
        fs::write(&wal, format!("{}\n", serde_json::to_string(&bad_chain).unwrap())).unwrap();
        assert_eq!(replay_smelter_wal(&snap, &wal).unwrap_err().code, "CORRUPT_WAL_CHAIN");

        // 4. Non-monotonic seq -> CORRUPT_WAL_SEQ
        let bad_seq = SmelterWalFrame::build(
            2,
            GENESIS_PREV_HASH,
            SmelterWalOp::ReserveBatch { op_id: "op-1".into(), recipe_id: "recipe.iron_ingot".into(), now_ms: 0 },
        );
        fs::write(&wal, format!("{}\n", serde_json::to_string(&bad_seq).unwrap())).unwrap();
        assert_eq!(replay_smelter_wal(&snap, &wal).unwrap_err().code, "CORRUPT_WAL_SEQ");

        // 5. Wrong recipe_id in WAL -> RECIPE_MISMATCH_IN_WAL
        let bad_rec = SmelterWalFrame::build(
            1,
            GENESIS_PREV_HASH,
            SmelterWalOp::ReserveBatch { op_id: "op-1".into(), recipe_id: "recipe.copper_ingot".into(), now_ms: 0 },
        );
        fs::write(&wal, format!("{}\n", serde_json::to_string(&bad_rec).unwrap())).unwrap();
        assert_eq!(replay_smelter_wal(&snap, &wal).unwrap_err().code, "RECIPE_MISMATCH_IN_WAL");

        // 6. Unterminated torn tail AFTER valid frame is safely discarded while valid frame replays!
        fs::write(&wal, format!("{}\n{{\"seq\":2,\"partial_no_nl", serde_json::to_string(&f1).unwrap())).unwrap();
        let (_rec_sm, _sc, replayed, torn) = replay_smelter_wal(&snap, &wal).unwrap();
        assert_eq!(replayed, 1);
        assert!(torn > 0);

        let _ = fs::remove_dir_all(&dir);
    }
}
