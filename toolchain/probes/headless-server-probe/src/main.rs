use std::env;
use std::process;

#[derive(Debug, PartialEq, Eq)]
struct ProbeResult {
    seed: u64,
    ticks: u32,
    stockpile_milli: i64,
    power_budget_milli: i64,
    checksum: u64,
}

fn step_tick(state: &mut (i64, i64, u64), tick: u32, seed: u64) {
    let prng = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add((tick as u64).wrapping_mul(1442695040888963407) | 1);
    let mined_milli = 250 + ((prng >> 32) % 101) as i64;
    let upkeep_milli = 100;
    state.0 += mined_milli - upkeep_milli;
    state.1 = (state.0 / 4).clamp(100, 10_000);
    state.2 ^= prng.rotate_left((tick % 31) + 1) ^ ((state.0 as u64) << 16) ^ (state.1 as u64);
    state.2 = state.2.wrapping_mul(0x9E37_79B9_7F4A_7C15);
}

fn run_simulation(seed: u64, ticks: u32) -> ProbeResult {
    let mut state = (1000_i64, 250_i64, seed ^ 0x5746_504F_5430_3001);
    for tick in 0..ticks {
        step_tick(&mut state, tick, seed);
    }
    ProbeResult {
        seed,
        ticks,
        stockpile_milli: state.0,
        power_budget_milli: state.1,
        checksum: state.2,
    }
}

fn parse_args(args: &[String]) -> Result<(u64, u32), String> {
    let mut seed: Option<u64> = None;
    let mut ticks: Option<u32> = None;
    for arg in args {
        if let Some(v) = arg.strip_prefix("--seed=") {
            seed = Some(v.parse::<u64>().map_err(|_| format!("invalid_seed:{v}"))?);
        } else if let Some(v) = arg.strip_prefix("--ticks=") {
            ticks = Some(v.parse::<u32>().map_err(|_| format!("invalid_ticks:{v}"))?);
        } else {
            return Err(format!("unknown_arg:{arg}"));
        }
    }
    let s = seed.ok_or_else(|| "missing_seed".to_string())?;
    let t = ticks.ok_or_else(|| "missing_ticks".to_string())?;
    if t == 0 || t > 100_000 {
        return Err(format!("out_of_range_ticks:{t}"));
    }
    Ok((s, t))
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let (seed, ticks) = match parse_args(&args) {
        Ok(v) => v,
        Err(e) => {
            eprintln!(
                "{{\"probe\":\"wf-headless-server-probe\",\"error\":\"{e}\",\"status\":\"error\"}}"
            );
            process::exit(2);
        }
    };
    let r = run_simulation(seed, ticks);
    println!(
        "{{\"probe\":\"wf-headless-server-probe\",\"seed\":{},\"ticks\":{},\"stockpile_milli\":{},\"power_budget_milli\":{},\"checksum\":{},\"display_required\":false,\"gpu_required\":false,\"status\":\"ok\"}}",
        r.seed, r.ticks, r.stockpile_milli, r.power_budget_milli, r.checksum
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_repeatability() {
        let a = run_simulation(42, 60);
        let b = run_simulation(42, 60);
        assert_eq!(a, b);
    }

    #[test]
    fn fixed_point_conservation_positive() {
        let r = run_simulation(10401, 120);
        assert!(r.stockpile_milli > 1000);
        assert!(r.power_budget_milli >= 100 && r.power_budget_milli <= 10_000);
    }

    #[test]
    fn invalid_args_rejected() {
        assert!(parse_args(&[]).is_err());
        assert!(parse_args(&["--seed=abc".into(), "--ticks=10".into()]).is_err());
        assert!(parse_args(&["--seed=1".into(), "--ticks=0".into()]).is_err());
        assert!(parse_args(&["--unknown=1".into()]).is_err());
    }
}
