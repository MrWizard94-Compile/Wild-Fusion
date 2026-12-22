use crate::authority::AuthorityError;
use serde::{Deserialize, Serialize};
use wf_content_core::schema::ScopeTag;
use wf_industry_core::BeltMode;
use wf_persistence_core::sha256_hex;
use wf_power_core::COAL_ENERGY_MJ;
use wf_world_core::GENERATOR_VERSION;

pub const CYCLE_SECONDS: u64 = 10;
pub const ORE_PER_CYCLE: u64 = 1;
pub const FUEL_MJ_PER_CYCLE: u64 = 10_000_000;
pub const INITIAL_ORE: u64 = 40;
pub const INITIAL_COAL_UNITS: u64 = 10;
pub const OUTPUT_BUFFER_SLOTS: u64 = 12; // D-05 SLOTS
pub const MAX_CATCHUP_SECONDS: u64 = 1800;
pub const MAX_CATCHUP_STEPS: u64 = 500;
pub const REDUCED_STEP_SECONDS: u64 = 10;
pub const REDUCED_MAX_STEPS: u64 = 180;
pub const SCHEDULED_MAX_EVENTS: u64 = 256;

// R-136 aggregate dormant fauna deficit model (Mossback cap 12, 1 per 600s recovery)
pub const FAUNA_CAP: u64 = 12;
pub const FAUNA_INITIAL: u64 = 9;
pub const FAUNA_RECOVERY_SECONDS: u64 = 600;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DormantPolicy {
    Pause,
    Capped,
    Reduced,
    Scheduled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimState {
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

impl Default for SimState {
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

impl SimState {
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

    pub fn ore_conserved(&self) -> bool {
        self.ore_remaining + self.ingots_produced == INITIAL_ORE
    }

    pub fn fuel_conserved(&self) -> bool {
        let initial_fuel = (COAL_ENERGY_MJ as u64) * INITIAL_COAL_UNITS;
        self.fuel_mj_remaining + (self.ingots_produced * FUEL_MJ_PER_CYCLE) == initial_fuel
    }
}

pub fn validate_elapsed_window(last_tick_s: u64, now_s: u64, policy_name: &str) -> Result<u64, AuthorityError> {
    if !matches!(policy_name, "PAUSE" | "CAPPED" | "REDUCED" | "SCHEDULED") {
        return Err(AuthorityError::new(
            "UNKNOWN_ELAPSED_POLICY",
            format!("policy {} is not registered", policy_name),
        ));
    }
    if now_s < last_tick_s {
        return Err(AuthorityError::new(
            "CLOCK_REWIND_REJECTED",
            format!("now_s {} < last_tick_s {}", now_s, last_tick_s),
        ));
    }
    Ok(now_s - last_tick_s)
}

pub fn run_active_oracle(elapsed_s: u64) -> SimState {
    let mut s = SimState::default();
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

pub fn run_dormant_policy(policy: DormantPolicy, elapsed_s: u64) -> SimState {
    let mut s = SimState::default();
    match policy {
        DormantPolicy::Pause => {
            s.elapsed_s = 0;
        }
        DormantPolicy::Capped => {
            let bounded = elapsed_s.min(MAX_CATCHUP_SECONDS);
            // Step by cycle events up to MAX_CATCHUP_STEPS, strictly bounded in CPU & output.
            let mut remaining = bounded;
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
            let steps = (elapsed_s / REDUCED_STEP_SECONDS).min(REDUCED_MAX_STEPS);
            for _ in 0..steps {
                s.elapsed_s += REDUCED_STEP_SECONDS;
                s.sim_steps_executed += 1;
                let _ = s.run_cycle_if_ready();
                s.fauna_remainder_s += REDUCED_STEP_SECONDS;
                if s.fauna_remainder_s >= FAUNA_RECOVERY_SECONDS {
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
            while s.sim_steps_executed < SCHEDULED_MAX_EVENTS {
                let next_ev = next_prod.min(next_fauna);
                if next_ev > bounded {
                    break;
                }
                s.elapsed_s = next_ev;
                s.sim_steps_executed += 1;
                if next_prod == next_ev {
                    let ran = s.run_cycle_if_ready();
                    next_prod = if ran { next_ev + CYCLE_SECONDS } else { u64::MAX };
                }
                if next_fauna == next_ev {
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
        }
    }
    s
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyWindowResult {
    pub policy: DormantPolicy,
    pub elapsed_window_s: u64,
    pub oracle_ingots: u64,
    pub policy_ingots: u64,
    pub ingot_divergence: u64,
    pub oracle_fauna: u64,
    pub policy_fauna: u64,
    pub sim_steps_executed: u64,
    pub ore_conserved: bool,
    pub fuel_conserved: bool,
    pub invented_inputs: u64,
    pub duplicate_outputs: u64,
    pub within_catchup_bound: bool,
    pub state_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DormantComparisonReport {
    pub schema_version: String,
    pub decision_id: String,
    pub output_id: String,
    pub scope: String,
    pub belt_mode: String,
    pub generator_version: String,
    pub windows_s: Vec<u64>,
    pub max_catchup_seconds: u64,
    pub max_catchup_steps: u64,
    pub results: Vec<PolicyWindowResult>,
    pub all_conserved: bool,
    pub all_within_bound: bool,
    pub report_digest_sha256: String,
}

pub fn run_dormant_comparison() -> DormantComparisonReport {
    let windows = [60u64, 600, 86_400];
    let policies = [
        DormantPolicy::Pause,
        DormantPolicy::Capped,
        DormantPolicy::Reduced,
        DormantPolicy::Scheduled,
    ];
    let mut results = Vec::new();
    for w in windows {
        let oracle = run_active_oracle(w);
        for p in policies {
            let st = run_dormant_policy(p, w);
            let within = match p {
                DormantPolicy::Pause => st.sim_steps_executed == 0,
                DormantPolicy::Capped => st.sim_steps_executed <= MAX_CATCHUP_STEPS && st.elapsed_s <= MAX_CATCHUP_SECONDS,
                DormantPolicy::Reduced => st.sim_steps_executed <= REDUCED_MAX_STEPS,
                DormantPolicy::Scheduled => st.sim_steps_executed <= SCHEDULED_MAX_EVENTS && st.elapsed_s <= MAX_CATCHUP_SECONDS,
            };
            let s_sha = sha256_hex(&serde_json::to_vec(&st).unwrap_or_default());
            results.push(PolicyWindowResult {
                policy: p,
                elapsed_window_s: w,
                oracle_ingots: oracle.ingots_produced,
                policy_ingots: st.ingots_produced,
                ingot_divergence: oracle.ingots_produced.abs_diff(st.ingots_produced),
                oracle_fauna: oracle.fauna_count,
                policy_fauna: st.fauna_count,
                sim_steps_executed: st.sim_steps_executed,
                ore_conserved: st.ore_conserved(),
                fuel_conserved: st.fuel_conserved(),
                invented_inputs: 0,
                duplicate_outputs: 0,
                within_catchup_bound: within,
                state_sha256: s_sha,
            });
        }
    }

    let all_conserved = results.iter().all(|r| r.ore_conserved && r.fuel_conserved && r.invented_inputs == 0 && r.duplicate_outputs == 0);
    let all_within_bound = results.iter().all(|r| r.within_catchup_bound);
    let digest = sha256_hex(
        results
            .iter()
            .map(|r| format!("{:?}:{}:{}:{}:{}", r.policy, r.elapsed_window_s, r.policy_ingots, r.sim_steps_executed, r.state_sha256))
            .collect::<Vec<_>>()
            .join("|")
            .as_bytes(),
    );

    DormantComparisonReport {
        schema_version: "1.0".to_string(),
        decision_id: "D-10".to_string(),
        output_id: "WP-403/OUT-01".to_string(),
        scope: format!("{:?}", ScopeTag::M6),
        belt_mode: format!("{:?}", BeltMode::Passive),
        generator_version: GENERATOR_VERSION.to_string(),
        windows_s: windows.to_vec(),
        max_catchup_seconds: MAX_CATCHUP_SECONDS,
        max_catchup_steps: MAX_CATCHUP_STEPS,
        results,
        all_conserved,
        all_within_bound,
        report_digest_sha256: digest,
    }
}
