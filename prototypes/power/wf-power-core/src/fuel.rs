use crate::allocator::{allocate_component, SheddingPolicy};
use crate::graph::{PowerError, PowerGraph, PowerNode, PowerNodeKind};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use wf_content_core::catalog::canonical_sha256_hex;

/// Exact fixed-point integer fuel accounting (ZERO floating point):
/// 1 `resource.coal` = 60 seconds at 10 kW (10,000 W) = 600,000,000 milli-joules (`mJ`).
pub const COAL_RATED_POWER_W: u64 = 10_000;
pub const COAL_BURN_DURATION_MS: u64 = 60_000;
pub const COAL_ENERGY_MJ: u128 = (COAL_RATED_POWER_W as u128) * (COAL_BURN_DURATION_MS as u128);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeneratorState {
    pub generator_id: String,
    pub coal_stock: u64,
    pub coal_consumed_total: u64,
    pub remaining_fuel_mj: u128,
    pub total_energy_delivered_mj: u128,
    pub debited_intervals: BTreeSet<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobProgress {
    pub job_id: String,
    pub demand_kw: u64,
    pub progress_ms_scaled_num: u128, // exact numerator for dt_ms * supplied_kw / demand_kw
    pub progress_ms_whole: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FuelLedger {
    pub generator: GeneratorState,
    pub jobs: BTreeMap<String, JobProgress>,
    pub elapsed_active_ms: u64,
}

impl FuelLedger {
    pub fn new(generator_id: impl Into<String>, coal_stock: u64) -> Self {
        Self {
            generator: GeneratorState {
                generator_id: generator_id.into(),
                coal_stock,
                coal_consumed_total: 0,
                remaining_fuel_mj: 0,
                total_energy_delivered_mj: 0,
                debited_intervals: BTreeSet::new(),
            },
            jobs: BTreeMap::new(),
            elapsed_active_ms: 0,
        }
    }

    pub fn register_job(&mut self, job_id: impl Into<String>, demand_kw: u64) {
        let id = job_id.into();
        self.jobs.insert(
            id.clone(),
            JobProgress {
                job_id: id,
                demand_kw,
                progress_ms_scaled_num: 0,
                progress_ms_whole: 0,
            },
        );
    }

    /// Debits exactly 1 coal for `interval_id` if fuel tank is empty; idempotent per `interval_id`.
    pub fn ensure_fuel_for_interval(&mut self, interval_id: u64) -> Result<bool, PowerError> {
        if self.generator.remaining_fuel_mj > 0 {
            return Ok(false);
        }
        if self.generator.debited_intervals.contains(&interval_id) {
            return Err(PowerError::new(
                "DOUBLE_FUEL_DEBIT_PREVENTED",
                format!("interval {} already debited coal once", interval_id),
            ));
        }
        if self.generator.coal_stock == 0 {
            return Ok(false); // no free energy!
        }
        self.generator.coal_stock -= 1;
        self.generator.coal_consumed_total = self.generator.coal_consumed_total.saturating_add(1);
        self.generator.remaining_fuel_mj = self
            .generator
            .remaining_fuel_mj
            .checked_add(COAL_ENERGY_MJ)
            .ok_or_else(|| PowerError::new("ENERGY_OVERFLOW", "fuel milli-joule overflow"))?;
        self.generator.debited_intervals.insert(interval_id);
        Ok(true)
    }

    /// Steps active simulation by `dt_ms` using fixed-point integer energy accounting.
    /// Zero energy delivered when fuel is depleted (zero free energy).
    pub fn step_active_ms(
        &mut self,
        interval_id: u64,
        dt_ms: u64,
        allocations: &BTreeMap<String, u64>,
    ) -> Result<u128, PowerError> {
        let total_supplied_kw: u64 = allocations.values().copied().fold(0u64, u64::saturating_add);
        if total_supplied_kw == 0 || dt_ms == 0 {
            return Ok(0);
        }
        let _ = self.ensure_fuel_for_interval(interval_id)?;
        if self.generator.remaining_fuel_mj == 0 {
            return Ok(0); // fuel depleted -> halt cleanly, zero free energy
        }
        let total_supplied_w = (total_supplied_kw as u128)
            .checked_mul(1_000)
            .ok_or_else(|| PowerError::new("ENERGY_OVERFLOW", "watt overflow"))?;
        let need_mj = total_supplied_w
            .checked_mul(dt_ms as u128)
            .ok_or_else(|| PowerError::new("ENERGY_OVERFLOW", "milli-joule overflow"))?;

        let actual_dt_ms = if need_mj <= self.generator.remaining_fuel_mj {
            dt_ms
        } else {
            // Partial burn bounded strictly by remaining integer fuel energy
            (self.generator.remaining_fuel_mj / total_supplied_w) as u64
        };
        let delivered_mj = total_supplied_w
            .checked_mul(actual_dt_ms as u128)
            .ok_or_else(|| PowerError::new("ENERGY_OVERFLOW", "delivered mJ overflow"))?;
        self.generator.remaining_fuel_mj -= delivered_mj;
        self.generator.total_energy_delivered_mj = self
            .generator
            .total_energy_delivered_mj
            .checked_add(delivered_mj)
            .ok_or_else(|| PowerError::new("ENERGY_OVERFLOW", "total delivered mJ overflow"))?;
        self.elapsed_active_ms = self.elapsed_active_ms.saturating_add(actual_dt_ms);

        for (job_id, &sup_kw) in allocations {
            if let Some(job) = self.jobs.get_mut(job_id) {
                if job.demand_kw > 0 && sup_kw > 0 {
                    job.progress_ms_scaled_num = job
                        .progress_ms_scaled_num
                        .checked_add((actual_dt_ms as u128) * (sup_kw as u128))
                        .ok_or_else(|| PowerError::new("ENERGY_OVERFLOW", "progress overflow"))?;
                    job.progress_ms_whole =
                        (job.progress_ms_scaled_num / (job.demand_kw as u128)) as u64;
                }
            }
        }
        Ok(delivered_mj)
    }

    pub fn invariant_conserved(&self, initial_coal: u64) -> bool {
        let coal_sum = self.generator.coal_stock + self.generator.coal_consumed_total;
        let energy_sum = self.generator.total_energy_delivered_mj + self.generator.remaining_fuel_mj;
        let expected_energy = (self.generator.coal_consumed_total as u128) * COAL_ENERGY_MJ;
        coal_sum == initial_coal && energy_sum == expected_energy
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FuelCaseSummary {
    pub case_id: String,
    pub policy: String,
    pub coal_initial: u64,
    pub coal_consumed: u64,
    pub coal_remaining: u64,
    pub energy_delivered_mj: String,
    pub energy_remaining_mj: String,
    pub active_consumers_full: usize,
    pub jobs_progress_ms: BTreeMap<String, u64>,
    pub conserved: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FuelMatrixReport {
    pub schema_version: String,
    pub all_passed: bool,
    pub coal_energy_mj_per_unit: String,
    pub admitted_10kw_2_4_4_ok: bool,
    pub overload_priority_ok: bool,
    pub overload_proportional_ok: bool,
    pub double_debit_prevented: bool,
    pub restart_exact_sha256_match: bool,
    pub zero_free_energy_after_depletion: bool,
    pub restart_sha256: String,
    pub cases: Vec<FuelCaseSummary>,
}

fn make_alloc_map(graph: &PowerGraph, comp: &[String], policy: SheddingPolicy) -> (BTreeMap<String, u64>, usize) {
    let a = allocate_component(graph, comp, policy);
    let full = a.consumers.iter().filter(|c| c.supplied_kw == c.demand_kw).count();
    let map = a.consumers.into_iter().map(|c| (c.node_id, c.supplied_kw)).collect();
    (map, full)
}

pub fn run_fuel_matrix(inject_negative: &str) -> Result<FuelMatrixReport, PowerError> {
    match inject_negative {
        "none" => {}
        "double-debit" => {
            let mut fl = FuelLedger::new("gen-1", 2);
            fl.ensure_fuel_for_interval(1)?;
            fl.generator.remaining_fuel_mj = 0; // force re-check on same interval id
            fl.ensure_fuel_for_interval(1)?; // must error DOUBLE_FUEL_DEBIT_PREVENTED
        }
        "free-restart" => {
            let mut fl = FuelLedger::new("gen-1", 1);
            fl.register_job("ext-1", 2);
            let m = BTreeMap::from([("ext-1".to_string(), 2u64)]);
            fl.step_active_ms(1, 30_000, &m)?;
            let before = fl.generator.remaining_fuel_mj;
            let snap = serde_json::to_vec(&fl).unwrap();
            let restored: FuelLedger = serde_json::from_slice(&snap).unwrap();
            if restored.generator.remaining_fuel_mj == before && restored.generator.coal_consumed_total == 1 {
                return Err(PowerError::new(
                    "FREE_RESTART_PREVENTED",
                    "restart snapshot preserved exact remaining_fuel_mj without resetting coal cycle",
                ));
            }
        }
        "energy-overflow" => {
            let mut fl = FuelLedger::new("gen-1", 1);
            fl.generator.remaining_fuel_mj = u128::MAX;
            let _ = fl.ensure_fuel_for_interval(1)?;
            // Trigger checked overflow in step_active_ms
            let m = BTreeMap::from([("huge".to_string(), u64::MAX)]);
            fl.step_active_ms(2, u64::MAX, &m)?;
        }
        other => {
            return Err(PowerError::new(
                "UNKNOWN_NEGATIVE_MODE",
                format!("unknown inject-negative mode '{}'", other),
            ));
        }
    }

    // Mandatory candidate 10 kW case: 2 kW + 4 kW + 4 kW = 10 kW (all 3 admitted simultaneously!)
    let mut g_base = PowerGraph::new();
    g_base.add_node(PowerNode { id: "gen-1".into(), spec: PowerNodeKind::Generator { capacity_kw: 10 } })?;
    g_base.add_node(PowerNode { id: "ext-1".into(), spec: PowerNodeKind::Consumer { demand_kw: 2, priority_tier: 1 } })?;
    g_base.add_node(PowerNode { id: "asm-a".into(), spec: PowerNodeKind::Consumer { demand_kw: 4, priority_tier: 2 } })?;
    g_base.add_node(PowerNode { id: "asm-b".into(), spec: PowerNodeKind::Consumer { demand_kw: 4, priority_tier: 2 } })?;
    g_base.add_edge("gen-1", "ext-1")?;
    g_base.add_edge("gen-1", "asm-a")?;
    g_base.add_edge("gen-1", "asm-b")?;
    let comp_base = g_base.ensure_components()?.to_vec()[0].clone();
    let (alloc_base, full_base) = make_alloc_map(&g_base, &comp_base, SheddingPolicy::Priority);

    let mut fl_base = FuelLedger::new("gen-1", 2);
    fl_base.register_job("ext-1", 2);
    fl_base.register_job("asm-a", 4);
    fl_base.register_job("asm-b", 4);
    // Run 30s, snapshot/restore mid-burn, run remaining 30s (exact 1 coal = 60s @ 10kW!)
    fl_base.step_active_ms(1, 30_000, &alloc_base)?;
    let snap = serde_json::to_vec(&fl_base).unwrap();
    let mut fl_restarted: FuelLedger = serde_json::from_slice(&snap).unwrap();
    fl_base.step_active_ms(1, 30_000, &alloc_base)?;
    fl_restarted.step_active_ms(1, 30_000, &alloc_base)?;
    let restart_sha_a = canonical_sha256_hex(&serde_json::to_vec(&fl_base).unwrap());
    let restart_sha_b = canonical_sha256_hex(&serde_json::to_vec(&fl_restarted).unwrap());
    let restart_match = restart_sha_a == restart_sha_b
        && fl_base.generator.coal_consumed_total == 1
        && fl_base.generator.remaining_fuel_mj == 0;

    // Deplete remaining coal (1 left) & confirm zero free energy once empty
    fl_base.step_active_ms(2, 60_000, &alloc_base)?;
    let energy_after_empty = fl_base.step_active_ms(3, 10_000, &alloc_base)?;
    let zero_free = energy_after_empty == 0 && fl_base.generator.coal_stock == 0 && fl_base.invariant_conserved(2);

    // Double debit self-check
    let mut fl_dd = FuelLedger::new("gen-dd", 2);
    fl_dd.ensure_fuel_for_interval(99)?;
    fl_dd.generator.remaining_fuel_mj = 0;
    let dd_prevented = fl_dd.ensure_fuel_for_interval(99).is_err();

    // Overload 10 kW case: 2 + 4 + 4 + 4 = 14 kW under PRIORITY vs PROPORTIONAL
    let mut g_ov = g_base.clone();
    g_ov.add_node(PowerNode { id: "asm-c".into(), spec: PowerNodeKind::Consumer { demand_kw: 4, priority_tier: 3 } })?;
    g_ov.add_edge("gen-1", "asm-c")?;
    let comp_ov = g_ov.ensure_components()?.to_vec()[0].clone();

    let (alloc_pri, full_pri) = make_alloc_map(&g_ov, &comp_ov, SheddingPolicy::Priority);
    let mut fl_pri = FuelLedger::new("gen-1", 1);
    for (id, kw) in [("ext-1", 2), ("asm-a", 4), ("asm-b", 4), ("asm-c", 4)] {
        fl_pri.register_job(id, kw);
    }
    fl_pri.step_active_ms(1, 20_000, &alloc_pri)?;
    let pri_ok = full_pri == 3
        && fl_pri.jobs["ext-1"].progress_ms_whole == 20_000
        && fl_pri.jobs["asm-c"].progress_ms_whole == 0
        && fl_pri.invariant_conserved(1);

    let (alloc_prop, full_prop) = make_alloc_map(&g_ov, &comp_ov, SheddingPolicy::Proportional);
    let mut fl_prop = FuelLedger::new("gen-1", 1);
    for (id, kw) in [("ext-1", 2), ("asm-a", 4), ("asm-b", 4), ("asm-c", 4)] {
        fl_prop.register_job(id, kw);
    }
    fl_prop.step_active_ms(1, 20_000, &alloc_prop)?;
    let prop_ok = full_prop == 0
        && fl_prop.jobs["ext-1"].progress_ms_whole > 0
        && fl_prop.jobs["ext-1"].progress_ms_whole < 20_000
        && fl_prop.invariant_conserved(1);

    let mk_case = |id: &str, policy: &str, fl: &FuelLedger, coal_init: u64, full: usize| FuelCaseSummary {
        case_id: id.to_string(),
        policy: policy.to_string(),
        coal_initial: coal_init,
        coal_consumed: fl.generator.coal_consumed_total,
        coal_remaining: fl.generator.coal_stock,
        energy_delivered_mj: fl.generator.total_energy_delivered_mj.to_string(),
        energy_remaining_mj: fl.generator.remaining_fuel_mj.to_string(),
        active_consumers_full: full,
        jobs_progress_ms: fl
            .jobs
            .iter()
            .map(|(k, v)| (k.clone(), v.progress_ms_whole))
            .collect(),
        conserved: fl.invariant_conserved(coal_init),
    };

    let admitted_ok = full_base == 3 && restart_match;
    let all_passed = admitted_ok && pri_ok && prop_ok && dd_prevented && zero_free;

    Ok(FuelMatrixReport {
        schema_version: "1.0".to_string(),
        all_passed,
        coal_energy_mj_per_unit: COAL_ENERGY_MJ.to_string(),
        admitted_10kw_2_4_4_ok: admitted_ok,
        overload_priority_ok: pri_ok,
        overload_proportional_ok: prop_ok,
        double_debit_prevented: dd_prevented,
        restart_exact_sha256_match: restart_match,
        zero_free_energy_after_depletion: zero_free,
        restart_sha256: restart_sha_a,
        cases: vec![
            mk_case("10kw_2_4_4_admitted_and_depleted", "PRIORITY", &fl_base, 2, full_base),
            mk_case("10kw_2_4_4_restarted_60s", "PRIORITY", &fl_restarted, 2, full_base),
            mk_case("14kw_overload_priority", "PRIORITY", &fl_pri, 1, full_pri),
            mk_case("14kw_overload_proportional", "PROPORTIONAL", &fl_prop, 1, full_prop),
        ],
    })
}
