use crate::scheduler::{EventKind, EventScheduler, ScheduledEvent};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use wf_content_core::catalog::canonical_sha256_hex;
use wf_content_core::schema::CatalogManifest;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MachineKind {
    Extractor,
    Smelter,
    Assembler,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NonColorStatus {
    OkIdle,
    OkRunning,
    StarvedInputEmpty,
    BlockedOutputFull,
    StarvedPowerOff,
    StarvedBeltPower,
}

impl NonColorStatus {
    pub fn symbol(&self) -> &'static str {
        match self {
            NonColorStatus::OkIdle => "[IDLE]",
            NonColorStatus::OkRunning => "[RUN]",
            NonColorStatus::StarvedInputEmpty => "[EMPTY]",
            NonColorStatus::BlockedOutputFull => "[FULL]",
            NonColorStatus::StarvedPowerOff => "[NOPWR]",
            NonColorStatus::StarvedBeltPower => "[BLT_PWR]",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndustryError {
    pub code: String,
    pub message: String,
}

impl IndustryError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum MachineState {
    Idle,
    Running {
        op_id: String,
        recipe_id: String,
        event_rev: u64,
        finish_tick_ms: u64,
    },
    BlockedOutput {
        op_id: String,
        recipe_id: String,
        pending_outputs: BTreeMap<String, u64>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MachineInstance {
    pub machine_id: String,
    pub kind: MachineKind,
    pub state: MachineState,
    pub current_rev: u64,
    pub max_input_items: u64,
    pub max_output_items: u64,
    pub input_buf: BTreeMap<String, u64>,
    pub reserved_inputs: BTreeMap<String, u64>,
    pub output_buf: BTreeMap<String, u64>,
    pub powered: bool,
    pub status: NonColorStatus,
    pub completed_ops: BTreeSet<String>,
}

impl MachineInstance {
    pub fn new(
        machine_id: impl Into<String>,
        kind: MachineKind,
        max_input_items: u64,
        max_output_items: u64,
    ) -> Self {
        Self {
            machine_id: machine_id.into(),
            kind,
            state: MachineState::Idle,
            current_rev: 0,
            max_input_items,
            max_output_items,
            input_buf: BTreeMap::new(),
            reserved_inputs: BTreeMap::new(),
            output_buf: BTreeMap::new(),
            powered: true,
            status: NonColorStatus::OkIdle,
            completed_ops: BTreeSet::new(),
        }
    }

    pub fn input_total(&self) -> u64 {
        self.input_buf.values().copied().fold(0u64, u64::saturating_add)
    }

    pub fn output_total(&self) -> u64 {
        self.output_buf.values().copied().fold(0u64, u64::saturating_add)
    }

    pub fn deposit_input(&mut self, item_id: &str, qty: u64) -> Result<(), IndustryError> {
        let next = self
            .input_total()
            .checked_add(qty)
            .ok_or_else(|| IndustryError::new("BUFFER_OVERFLOW", "input buffer arithmetic overflow"))?;
        if next > self.max_input_items {
            return Err(IndustryError::new(
                "BUFFER_OVERFLOW",
                format!(
                    "machine '{}' input buffer full ({} > {})",
                    self.machine_id, next, self.max_input_items
                ),
            ));
        }
        *self.input_buf.entry(item_id.to_string()).or_insert(0) += qty;
        Ok(())
    }

    pub fn withdraw_output(&mut self, item_id: &str, qty: u64) -> Result<(), IndustryError> {
        let cur = *self.output_buf.get(item_id).unwrap_or(&0);
        if cur < qty {
            return Err(IndustryError::new(
                "NEGATIVE_STOCK_PREVENTED",
                format!(
                    "cannot withdraw {} {} from '{}' (have {})",
                    qty, item_id, self.machine_id, cur
                ),
            ));
        }
        let rem = cur - qty;
        if rem == 0 {
            self.output_buf.remove(item_id);
        } else {
            self.output_buf.insert(item_id.to_string(), rem);
        }
        Ok(())
    }

    pub fn start_job(
        &mut self,
        scheduler: &mut EventScheduler,
        op_id: &str,
        recipe_id: &str,
        inputs: &BTreeMap<String, u64>,
        now_ms: u64,
        duration_ms: u64,
    ) -> Result<ScheduledEvent, IndustryError> {
        if !self.powered {
            self.status = NonColorStatus::StarvedPowerOff;
            return Err(IndustryError::new(
                "STARVED_POWER_OFF",
                format!("machine '{}' has no power", self.machine_id),
            ));
        }
        if !matches!(self.state, MachineState::Idle) {
            return Err(IndustryError::new(
                "MACHINE_BUSY",
                format!("machine '{}' is not idle", self.machine_id),
            ));
        }
        if self.completed_ops.contains(op_id) {
            return Err(IndustryError::new(
                "DUPLICATE_OP_ID",
                format!("operation '{}' already completed", op_id),
            ));
        }
        for (item_id, &need) in inputs {
            let have = *self.input_buf.get(item_id).unwrap_or(&0);
            if have < need {
                self.status = NonColorStatus::StarvedInputEmpty;
                return Err(IndustryError::new(
                    "STARVED_INPUT_EMPTY",
                    format!("missing {} {}: have {}, need {}", need, item_id, have, need),
                ));
            }
        }
        for (item_id, &need) in inputs {
            let have = *self.input_buf.get(item_id).unwrap();
            if have == need {
                self.input_buf.remove(item_id);
            } else {
                self.input_buf.insert(item_id.to_string(), have - need);
            }
            *self.reserved_inputs.entry(item_id.to_string()).or_insert(0) += need;
        }
        self.current_rev = self.current_rev.saturating_add(1);
        let finish_tick_ms = now_ms.saturating_add(duration_ms);
        self.state = MachineState::Running {
            op_id: op_id.to_string(),
            recipe_id: recipe_id.to_string(),
            event_rev: self.current_rev,
            finish_tick_ms,
        };
        self.status = NonColorStatus::OkRunning;
        Ok(scheduler.schedule(
            finish_tick_ms,
            self.machine_id.clone(),
            op_id.to_string(),
            self.current_rev,
            EventKind::JobComplete,
        ))
    }

    /// Cancels any active running job, advancing `event_rev` so stale events cannot fire,
    /// and returns all reserved inputs back into `input_buf` (zero loss).
    pub fn cancel_active_job(&mut self) -> Result<bool, IndustryError> {
        match self.state {
            MachineState::Running { .. } => {
                self.current_rev = self.current_rev.saturating_add(1);
                let res = std::mem::take(&mut self.reserved_inputs);
                for (item_id, qty) in res {
                    *self.input_buf.entry(item_id).or_insert(0) += qty;
                }
                self.state = MachineState::Idle;
                self.status = NonColorStatus::OkIdle;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    /// Handles a scheduled completion event idempotently, guarding against stale revisions,
    /// duplicate completions, and blocked output buffers.
    pub fn handle_completion(
        &mut self,
        ev: &ScheduledEvent,
        outputs: &BTreeMap<String, u64>,
    ) -> Result<&'static str, IndustryError> {
        if self.completed_ops.contains(&ev.op_id) {
            return Ok("duplicate_blocked");
        }
        if ev.event_rev != self.current_rev {
            return Ok("stale_discarded");
        }
        let (active_op, active_recipe) = match &self.state {
            MachineState::Running {
                op_id, recipe_id, ..
            } if op_id == &ev.op_id => (op_id.clone(), recipe_id.clone()),
            _ => return Ok("stale_discarded"),
        };

        // Check output buffer space before committing output; stall cleanly if full!
        let out_add: u64 = outputs.values().copied().fold(0u64, u64::saturating_add);
        if self.output_total().saturating_add(out_add) > self.max_output_items {
            self.reserved_inputs.clear(); // inputs consumed into pending output product (conserved in pending_outputs)
            self.state = MachineState::BlockedOutput {
                op_id: active_op,
                recipe_id: active_recipe,
                pending_outputs: outputs.clone(),
            };
            self.status = NonColorStatus::BlockedOutputFull;
            return Ok("blocked_output");
        }

        self.reserved_inputs.clear();
        for (item_id, &qty) in outputs {
            *self.output_buf.entry(item_id.clone()).or_insert(0) += qty;
        }
        self.completed_ops.insert(active_op);
        self.state = MachineState::Idle;
        self.status = NonColorStatus::OkIdle;
        Ok("completed")
    }

    /// Attempts to flush pending outputs once downstream clears space.
    pub fn try_unblock_output(&mut self) -> bool {
        let (op_id, pending) = match &self.state {
            MachineState::BlockedOutput {
                op_id,
                pending_outputs,
                ..
            } => (op_id.clone(), pending_outputs.clone()),
            _ => return false,
        };
        let add: u64 = pending.values().copied().fold(0u64, u64::saturating_add);
        if self.output_total().saturating_add(add) > self.max_output_items {
            return false;
        }
        for (item_id, qty) in pending {
            *self.output_buf.entry(item_id).or_insert(0) += qty;
        }
        self.completed_ops.insert(op_id);
        self.state = MachineState::Idle;
        self.status = NonColorStatus::OkIdle;
        true
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineSnapshot {
    pub machines: BTreeMap<String, MachineInstance>,
    pub scheduler: EventScheduler,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MachineMatrixReport {
    pub schema_version: String,
    pub all_passed: bool,
    pub chain_mechanical_parts_produced: u64,
    pub duplicate_completions_blocked: u64,
    pub stale_events_discarded: u64,
    pub blocked_output_stalled: bool,
    pub blocked_output_resumed: bool,
    pub restart_snapshot_sha256_match: bool,
    pub final_ledger_sha256: String,
    pub items_conserved: bool,
    pub negative_stock_errors: u64,
    pub buffer_overflow_rejected: bool,
    pub trace_events: Vec<String>,
}

fn ledger_sha(machines: &[&MachineInstance], storage: &BTreeMap<String, u64>) -> String {
    let mut map = BTreeMap::new();
    for m in machines {
        map.insert(
            m.machine_id.clone(),
            (&m.input_buf, &m.reserved_inputs, &m.output_buf, &m.completed_ops),
        );
    }
    let bytes = serde_json::to_vec(&(map, storage)).unwrap_or_default();
    canonical_sha256_hex(&bytes)
}

pub fn run_machine_matrix(
    catalog: &CatalogManifest,
    inject_negative: &str,
) -> Result<MachineMatrixReport, IndustryError> {
    match inject_negative {
        "none" => {}
        "dup-complete" => {
            let mut sched = EventScheduler::new();
            let mut m = MachineInstance::new("asm-neg", MachineKind::Assembler, 8, 8);
            m.deposit_input("material.iron_ingot", 2)?;
            let ev = m.start_job(
                &mut sched,
                "op-dup-1",
                "recipe.mechanical_parts",
                &BTreeMap::from([("material.iron_ingot".to_string(), 2)]),
                0,
                6000,
            )?;
            let outs = BTreeMap::from([("component.mechanical_parts".to_string(), 1)]);
            let _ = m.handle_completion(&ev, &outs)?;
            let second = m.handle_completion(&ev, &outs)?;
            if second == "duplicate_blocked" {
                return Err(IndustryError::new(
                    "DUPLICATE_COMPLETION_BLOCKED",
                    "duplicate completion event rejected idempotently",
                ));
            }
        }
        "stale-cancel" => {
            let mut sched = EventScheduler::new();
            let mut m = MachineInstance::new("asm-neg", MachineKind::Assembler, 8, 8);
            m.deposit_input("material.iron_ingot", 2)?;
            let stale_ev = m.start_job(
                &mut sched,
                "op-cancel-1",
                "recipe.mechanical_parts",
                &BTreeMap::from([("material.iron_ingot".to_string(), 2)]),
                0,
                6000,
            )?;
            m.cancel_active_job()?;
            let outs = BTreeMap::from([("component.mechanical_parts".to_string(), 1)]);
            let res = m.handle_completion(&stale_ev, &outs)?;
            if res == "stale_discarded" {
                return Err(IndustryError::new(
                    "STALE_CANCELLED_EVENT_DISCARDED",
                    "cancelled job event revision rejected without mutating output",
                ));
            }
        }
        "negative-stock" => {
            let mut m = MachineInstance::new("asm-neg", MachineKind::Assembler, 8, 8);
            m.withdraw_output("component.mechanical_parts", 1)?;
        }
        "unbounded-buf" => {
            let mut m = MachineInstance::new("asm-neg", MachineKind::Assembler, 4, 4);
            m.deposit_input("material.iron_ingot", 5)?;
        }
        other => {
            return Err(IndustryError::new(
                "UNKNOWN_NEGATIVE_MODE",
                format!("unknown inject-negative mode '{}'", other),
            ));
        }
    }

    // Look up canonical recipe timings from catalog
    let rec_iron = catalog
        .recipes
        .iter()
        .find(|r| r.id == "recipe.iron_ingot")
        .ok_or_else(|| IndustryError::new("MISSING_RECIPE", "recipe.iron_ingot"))?;
    let rec_parts = catalog
        .recipes
        .iter()
        .find(|r| r.id == "recipe.mechanical_parts")
        .ok_or_else(|| IndustryError::new("MISSING_RECIPE", "recipe.mechanical_parts"))?;

    let mut sched = EventScheduler::new();
    let mut ext = MachineInstance::new("extractor-1", MachineKind::Extractor, 8, 8);
    let mut sml = MachineInstance::new("smelter-1", MachineKind::Smelter, 16, 8);
    let mut asm = MachineInstance::new("assembler-1", MachineKind::Assembler, 8, 1); // max_output=1 triggers blocked output cleanly!
    let mut trace = Vec::new();
    let mut dup_blocked = 0u64;
    let mut stale_discarded = 0u64;

    // Seed coal for smelter & run 4 extractor cycles -> 4 iron_ore
    sml.deposit_input("resource.coal", 1)?;
    let mut extracted_ore = 0u64;
    for i in 1..=4u64 {
        let op = format!("op-ext-{}", i);
        let ev = ext.start_job(&mut sched, &op, "extract.iron_ore", &BTreeMap::new(), (i - 1) * 3000, 3000)?;
        let out = BTreeMap::from([("resource.iron_ore".to_string(), 1)]);
        let r = ext.handle_completion(&ev, &out)?;
        trace.push(format!("{}:{}", op, r));
        ext.withdraw_output("resource.iron_ore", 1)?;
        sml.deposit_input("resource.iron_ore", 1)?;
        extracted_ore += 1;
    }

    // Smelter job 1: cancel & replace test (stale event MUST be discarded)
    let stale_sml_ev = sml.start_job(
        &mut sched,
        "op-sml-cancelled",
        &rec_iron.id,
        &BTreeMap::from([
            ("resource.iron_ore".to_string(), 4),
            ("resource.coal".to_string(), 1),
        ]),
        12000,
        (rec_iron.duration_sec as u64) * 1000,
    )?;
    sml.cancel_active_job()?;
    let sml_outs = BTreeMap::from([("material.iron_ingot".to_string(), 4)]);
    if sml.handle_completion(&stale_sml_ev, &sml_outs)? == "stale_discarded" {
        stale_discarded += 1;
        trace.push("op-sml-cancelled:stale_discarded".to_string());
    }

    // Start valid replacement smelter job, snapshot/restore mid-cycle (restart boundary check)
    let live_sml_ev = sml.start_job(
        &mut sched,
        "op-sml-1",
        &rec_iron.id,
        &BTreeMap::from([
            ("resource.iron_ore".to_string(), 4),
            ("resource.coal".to_string(), 1),
        ]),
        12000,
        (rec_iron.duration_sec as u64) * 1000,
    )?;
    let snap_bytes = serde_json::to_vec(&sml).unwrap();
    let mut sml_restarted: MachineInstance = serde_json::from_slice(&snap_bytes).unwrap();
    assert_eq!(sml, sml_restarted);
    let r_sml_a = sml.handle_completion(&live_sml_ev, &sml_outs)?;
    let r_sml_b = sml_restarted.handle_completion(&live_sml_ev, &sml_outs)?;
    let restart_match = r_sml_a == r_sml_b && sml == sml_restarted;
    trace.push(format!("op-sml-1:{}", r_sml_a));

    // Duplicate completion replay on smelter
    if sml.handle_completion(&live_sml_ev, &sml_outs)? == "duplicate_blocked" {
        dup_blocked += 1;
        trace.push("op-sml-1:duplicate_blocked".to_string());
    }

    // Transfer 4 iron_ingot -> assembler, run 2 jobs (2nd hits BlockedOutputFull because max_output_items=1)
    sml.withdraw_output("material.iron_ingot", 4)?;
    asm.deposit_input("material.iron_ingot", 4)?;
    let part_in = BTreeMap::from([("material.iron_ingot".to_string(), 2)]);
    let part_out = BTreeMap::from([("component.mechanical_parts".to_string(), 1)]);
    let ev_a1 = asm.start_job(
        &mut sched,
        "op-asm-1",
        &rec_parts.id,
        &part_in,
        32000,
        (rec_parts.duration_sec as u64) * 1000,
    )?;
    trace.push(format!("op-asm-1:{}", asm.handle_completion(&ev_a1, &part_out)?));
    if asm.handle_completion(&ev_a1, &part_out)? == "duplicate_blocked" {
        dup_blocked += 1;
        trace.push("op-asm-1:duplicate_blocked".to_string());
    }

    // Output buf is now 1/1 -> 2nd job completes into BlockedOutputFull
    let ev_a2 = asm.start_job(
        &mut sched,
        "op-asm-2",
        &rec_parts.id,
        &part_in,
        38000,
        (rec_parts.duration_sec as u64) * 1000,
    )?;
    let blocked_stalled = asm.handle_completion(&ev_a2, &part_out)? == "blocked_output"
        && asm.status == NonColorStatus::BlockedOutputFull;
    trace.push("op-asm-2:blocked_output".to_string());

    // Drain first product to storage -> unblock second product!
    let mut storage = BTreeMap::new();
    asm.withdraw_output("component.mechanical_parts", 1)?;
    *storage.entry("component.mechanical_parts".to_string()).or_insert(0u64) += 1;
    let blocked_resumed = asm.try_unblock_output();
    asm.withdraw_output("component.mechanical_parts", 1)?;
    *storage.entry("component.mechanical_parts".to_string()).or_insert(0u64) += 1;
    trace.push(format!("op-asm-2:resumed={}", blocked_resumed));

    // Negative stock check & buffer overflow check (self-tests)
    let neg_stock_ok = asm.withdraw_output("component.mechanical_parts", 1).is_err();
    let overflow_ok = asm.deposit_input("material.iron_ingot", 99).is_err();

    let produced_parts = *storage.get("component.mechanical_parts").unwrap_or(&0);
    // Conservation: 4 extracted ore + 1 coal -> 4 ingots -> 2 mechanical_parts, zero leftovers in buffers
    let leftover_sum: u64 = [&ext, &sml, &asm]
        .iter()
        .map(|m| m.input_total() + m.output_total() + m.reserved_inputs.values().copied().fold(0u64, u64::saturating_add))
        .sum();
    let items_conserved = extracted_ore == 4 && produced_parts == 2 && leftover_sum == 0;
    let sha = ledger_sha(&[&ext, &sml, &asm], &storage);
    let all_passed = produced_parts == 2
        && dup_blocked == 2
        && stale_discarded == 1
        && blocked_stalled
        && blocked_resumed
        && restart_match
        && items_conserved
        && neg_stock_ok
        && overflow_ok;

    Ok(MachineMatrixReport {
        schema_version: "1.0".to_string(),
        all_passed,
        chain_mechanical_parts_produced: produced_parts,
        duplicate_completions_blocked: dup_blocked,
        stale_events_discarded: stale_discarded,
        blocked_output_stalled: blocked_stalled,
        blocked_output_resumed: blocked_resumed,
        restart_snapshot_sha256_match: restart_match,
        final_ledger_sha256: sha,
        items_conserved,
        negative_stock_errors: if neg_stock_ok { 0 } else { 1 },
        buffer_overflow_rejected: overflow_ok,
        trace_events: trace,
    })
}
