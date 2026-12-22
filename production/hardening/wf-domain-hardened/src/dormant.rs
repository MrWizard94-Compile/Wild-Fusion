use serde::{Deserialize, Serialize};
use wf_handoff_core::DormantPolicy;
use wf_persistence_core::sha256_hex;
use wf_power_core::COAL_ENERGY_MJ;

pub const CYCLE_SECONDS: u64 = 10;
pub const ORE_PER_CYCLE: u64 = 1;
pub const FUEL_MJ_PER_CYCLE: u64 = 10_000_000;
pub const INITIAL_ORE: u64 = 40;
pub const INITIAL_COAL_UNITS: u64 = 10;
pub const OUTPUT_BUFFER_SLOTS: u64 = 12;
pub const MAX_CATCHUP_SECONDS: u64 = 1800;
pub const MAX_CATCHUP_STEPS: u64 = 500;
// Distinct REDUCED cadence (30s step, max 60 steps = 1800s -> 2/20/60 steps vs CAPPED 6/60/180 vs SCHEDULED 6/14/16)
pub const REDUCED_STEP_SECONDS: u64 = 30;
pub const REDUCED_MAX_STEPS: u64 = 60;
pub const SCHEDULED_MAX_EVENTS: u64 = 256;
pub const FAUNA_CAP: u64 = 12;
pub const FAUNA_INITIAL: u64 = 9;
pub const FAUNA_RECOVERY_SECONDS: u64 = 600;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardenedSimState {
    pub elapsed_s: u64,
    pub ore_remaining: u64,
    pub fuel_mj_remaining: u64,
    pub ingots_produced: u64,
    pub output_buffer_used: u64,
    pub fauna_count: u64,
    pub sim_steps_executed: u64,
    pub cycle_remainder_s: u64,
    pub fauna_remainder_s: u64,
}

impl Default for HardenedSimState {
    fn default() -> Self {
        Self {
            elapsed_s: 0,
            ore_remaining: INITIAL_ORE,
            fuel_mj_remaining: (COAL_ENERGY_MJ as u64) * INITIAL_COAL_UNITS,
            ingots_produced: 0,
            output_buffer_used: 0,
            fauna_count: FAUNA_INITIAL,
            sim_steps_executed: 0,
            cycle_remainder_s: 0,
            fauna_remainder_s: 0,
        }
    }
}

impl HardenedSimState {
    fn run_cycle_if_ready(&mut self) -> bool {
        if self.ore_remaining >= ORE_PER_CYCLE
            && self.fuel_mj_remaining >= FUEL_MJ_PER_CYCLE
            && self.output_buffer_used < OUTPUT_BUFFER_SLOTS
        {
            self.ore_remaining -= ORE_PER_CYCLE;
            self.fuel_mj_remaining -= FUEL_MJ_PER_CYCLE;
            self.ingots_produced += 1;
            self.output_buffer_used += 1;
            true
        } else {
            false
        }
    }
}

/// Computes `(invented_inputs, duplicate_outputs)` directly from ore & fuel conservation equations
/// instead of returning hardcoded literal zeros.
pub fn compute_conservation_deficits(s: &HardenedSimState) -> (u64, u64) {
    let initial_fuel = (COAL_ENERGY_MJ as u64) * INITIAL_COAL_UNITS;
    let expected_ore = INITIAL_ORE.saturating_sub(s.ingots_produced);
    let invented_inputs = s.ore_remaining.abs_diff(expected_ore);
    let fuel_used = initial_fuel.saturating_sub(s.fuel_mj_remaining);
    let fuel_expected_ingots = fuel_used / FUEL_MJ_PER_CYCLE;
    let duplicate_outputs = s.ingots_produced.abs_diff(fuel_expected_ingots);
    (invented_inputs, duplicate_outputs)
}

pub fn run_hardened_oracle(elapsed_s: u64) -> HardenedSimState {
    let mut s = HardenedSimState::default();
    for _ in 0..elapsed_s {
        s.elapsed_s += 1;
        s.cycle_remainder_s += 1;
        s.fauna_remainder_s += 1;
        s.sim_steps_executed += 1;
        if s.cycle_remainder_s >= CYCLE_SECONDS {
            s.cycle_remainder_s -= CYCLE_SECONDS;
            let _ = s.run_cycle_if_ready();
        }
        if s.fauna_remainder_s >= FAUNA_RECOVERY_SECONDS {
            s.fauna_remainder_s -= FAUNA_RECOVERY_SECONDS;
            if s.fauna_count < FAUNA_CAP {
                s.fauna_count += 1;
            }
        }
    }
    s
}

pub fn run_hardened_dormant_policy(policy: DormantPolicy, elapsed_s: u64) -> HardenedSimState {
    let mut s = HardenedSimState::default();
    match policy {
        DormantPolicy::Pause => {
            s.elapsed_s = 0;
        }
        DormantPolicy::Capped => {
            let mut remaining = elapsed_s.min(MAX_CATCHUP_SECONDS);
            while remaining > 0 && s.sim_steps_executed < MAX_CATCHUP_STEPS {
                let dt = remaining.min(CYCLE_SECONDS);
                remaining -= dt;
                s.elapsed_s += dt;
                s.cycle_remainder_s += dt;
                s.fauna_remainder_s += dt;
                s.sim_steps_executed += 1;
                if s.cycle_remainder_s >= CYCLE_SECONDS {
                    s.cycle_remainder_s -= CYCLE_SECONDS;
                    let _ = s.run_cycle_if_ready();
                }
                if s.fauna_remainder_s >= FAUNA_RECOVERY_SECONDS {
                    s.fauna_remainder_s -= FAUNA_RECOVERY_SECONDS;
                    if s.fauna_count < FAUNA_CAP {
                        s.fauna_count += 1;
                    }
                }
            }
        }
        DormantPolicy::Reduced => {
            // Distinct 30s coarse step, max 60 steps (1800s); runs pending cycles per coarse step
            let bounded = elapsed_s.min(REDUCED_STEP_SECONDS * REDUCED_MAX_STEPS);
            let mut remaining = bounded;
            while remaining > 0 && s.sim_steps_executed < REDUCED_MAX_STEPS {
                let dt = remaining.min(REDUCED_STEP_SECONDS);
                remaining -= dt;
                s.elapsed_s += dt;
                s.cycle_remainder_s += dt;
                s.fauna_remainder_s += dt;
                s.sim_steps_executed += 1;
                while s.cycle_remainder_s >= CYCLE_SECONDS {
                    s.cycle_remainder_s -= CYCLE_SECONDS;
                    let _ = s.run_cycle_if_ready();
                }
                while s.fauna_remainder_s >= FAUNA_RECOVERY_SECONDS {
                    s.fauna_remainder_s -= FAUNA_RECOVERY_SECONDS;
                    if s.fauna_count < FAUNA_CAP {
                        s.fauna_count += 1;
                    }
                }
            }
        }
        DormantPolicy::Scheduled => {
            let bounded = elapsed_s.min(MAX_CATCHUP_SECONDS);
            let mut next_prod = CYCLE_SECONDS;
            let mut next_fauna = FAUNA_RECOVERY_SECONDS;
            let mut last_prod_ev = 0u64;
            let mut last_fauna_ev = 0u64;
            while s.sim_steps_executed < SCHEDULED_MAX_EVENTS {
                let next_ev = next_prod.min(next_fauna);
                if next_ev > bounded {
                    break;
                }
                s.elapsed_s = next_ev;
                s.sim_steps_executed += 1;
                if next_prod == next_ev {
                    last_prod_ev = next_ev;
                    let ran = s.run_cycle_if_ready();
                    next_prod = if ran { next_ev + CYCLE_SECONDS } else { u64::MAX };
                }
                if next_fauna == next_ev {
                    last_fauna_ev = next_ev;
                    if s.fauna_count < FAUNA_CAP {
                        s.fauna_count += 1;
                    }
                    next_fauna = if s.fauna_count < FAUNA_CAP {
                        next_ev + FAUNA_RECOVERY_SECONDS
                    } else {
                        u64::MAX
                    };
                }
            }
            // Advance elapsed time and remainder counters accurately up to bounded horizon
            s.elapsed_s = bounded;
            s.cycle_remainder_s = if s.output_buffer_used < OUTPUT_BUFFER_SLOTS {
                bounded.saturating_sub(last_prod_ev) % CYCLE_SECONDS
            } else {
                0
            };
            s.fauna_remainder_s = if s.fauna_count < FAUNA_CAP {
                bounded.saturating_sub(last_fauna_ev) % FAUNA_RECOVERY_SECONDS
            } else {
                0
            };
        }
    }
    s
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardenedPolicyRow {
    pub policy: DormantPolicy,
    pub elapsed_window_s: u64,
    pub oracle_ingots: u64,
    pub policy_ingots: u64,
    pub sim_steps_executed: u64,
    pub cycle_remainder_s: u64,
    pub fauna_remainder_s: u64,
    pub invented_inputs: u64,
    pub duplicate_outputs: u64,
    pub ore_conserved: bool,
    pub fuel_conserved: bool,
    pub within_catchup_bound: bool,
    pub state_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardenedDormantReport {
    pub schema_version: String,
    pub reduced_step_seconds: u64,
    pub reduced_max_steps: u64,
    pub results: Vec<HardenedPolicyRow>,
    pub all_conserved: bool,
    pub all_within_bound: bool,
    pub distinct_step_counts_at_86400: bool,
    pub report_digest_sha256: String,
}

pub fn run_hardened_dormant_comparison() -> HardenedDormantReport {
    let windows = [60u64, 600, 86_400];
    let policies = [
        DormantPolicy::Pause,
        DormantPolicy::Capped,
        DormantPolicy::Reduced,
        DormantPolicy::Scheduled,
    ];
    let mut results = Vec::new();
    for w in windows {
        let oracle = run_hardened_oracle(w);
        for p in policies {
            let st = run_hardened_dormant_policy(p, w);
            let (inv, dup) = compute_conservation_deficits(&st);
            let within = match p {
                DormantPolicy::Pause => st.sim_steps_executed == 0,
                DormantPolicy::Capped => st.sim_steps_executed <= MAX_CATCHUP_STEPS && st.elapsed_s <= MAX_CATCHUP_SECONDS,
                DormantPolicy::Reduced => st.sim_steps_executed <= REDUCED_MAX_STEPS,
                DormantPolicy::Scheduled => st.sim_steps_executed <= SCHEDULED_MAX_EVENTS && st.elapsed_s <= MAX_CATCHUP_SECONDS,
            };
            results.push(HardenedPolicyRow {
                policy: p,
                elapsed_window_s: w,
                oracle_ingots: oracle.ingots_produced,
                policy_ingots: st.ingots_produced,
                sim_steps_executed: st.sim_steps_executed,
                cycle_remainder_s: st.cycle_remainder_s,
                fauna_remainder_s: st.fauna_remainder_s,
                invented_inputs: inv,
                duplicate_outputs: dup,
                ore_conserved: inv == 0,
                fuel_conserved: dup == 0,
                within_catchup_bound: within,
                state_sha256: sha256_hex(&serde_json::to_vec(&st).unwrap_or_default()),
            });
        }
    }
    let steps_86: Vec<u64> = results.iter().filter(|r| r.elapsed_window_s == 86_400).map(|r| r.sim_steps_executed).collect();
    let mut uniq = steps_86.clone();
    uniq.sort();
    uniq.dedup();
    let all_conserved = results.iter().all(|r| r.ore_conserved && r.fuel_conserved && r.invented_inputs == 0 && r.duplicate_outputs == 0);
    let all_within_bound = results.iter().all(|r| r.within_catchup_bound);
    let digest = sha256_hex(&serde_json::to_vec(&results).unwrap_or_default());
    HardenedDormantReport {
        schema_version: "1.0".into(),
        reduced_step_seconds: REDUCED_STEP_SECONDS,
        reduced_max_steps: REDUCED_MAX_STEPS,
        results,
        all_conserved,
        all_within_bound,
        distinct_step_counts_at_86400: uniq.len() == 4,
        report_digest_sha256: digest,
    }
}
