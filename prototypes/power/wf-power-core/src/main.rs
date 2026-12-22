use std::env;
use std::process;
use wf_power_core::{compare_shedding_policies, run_fuel_matrix, run_topology_matrix};

fn parse_flag<'a>(args: &'a [String], prefix: &str) -> Option<&'a str> {
    args.iter().find_map(|a| a.strip_prefix(prefix))
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: power_cli <run-topology-matrix|compare-shedding|run-fuel-matrix> ...");
        process::exit(2);
    }
    match args[0].as_str() {
        "run-topology-matrix" => {
            let neg = parse_flag(&args[1..], "--inject-negative=").unwrap_or("none");
            match run_topology_matrix(neg) {
                Ok(rep) => {
                    println!("{}", serde_json::to_string_pretty(&rep).unwrap());
                    if !rep.all_passed {
                        process::exit(1);
                    }
                }
                Err(e) => {
                    println!("{}", serde_json::to_string_pretty(&e).unwrap());
                    process::exit(1);
                }
            }
        }
        "compare-shedding" => match compare_shedding_policies() {
            Ok(rep) => {
                println!("{}", serde_json::to_string_pretty(&rep).unwrap());
                if !rep.equal_graph_and_demand || rep.modes.iter().any(|m| !m.never_over_allocated) {
                    process::exit(1);
                }
            }
            Err(e) => {
                println!("{}", serde_json::to_string_pretty(&e).unwrap());
                process::exit(1);
            }
        },
        "run-fuel-matrix" => {
            let neg = parse_flag(&args[1..], "--inject-negative=").unwrap_or("none");
            match run_fuel_matrix(neg) {
                Ok(rep) => {
                    println!("{}", serde_json::to_string_pretty(&rep).unwrap());
                    if !rep.all_passed {
                        process::exit(1);
                    }
                }
                Err(e) => {
                    println!("{}", serde_json::to_string_pretty(&e).unwrap());
                    process::exit(1);
                }
            }
        }
        other => {
            eprintln!("unknown subcommand '{}'", other);
            process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topology_and_shedding_invariants() {
        let rep = run_topology_matrix("none").unwrap();
        assert!(rep.all_passed);
        assert_eq!(rep.recompute_count_before_steady, 1);
        assert_eq!(rep.recompute_count_after_steady, 1);
        assert_eq!(rep.recompute_count_after_split, 2);
        assert_eq!(run_topology_matrix("over-alloc").unwrap_err().code, "OVER_ALLOCATION_PREVENTED");
        assert_eq!(run_topology_matrix("disconnected-active").unwrap_err().code, "DISCONNECTED_LOAD_ZERO_KW");
        assert_eq!(run_topology_matrix("invalid-graph").unwrap_err().code, "INVALID_GRAPH");
        assert_eq!(run_topology_matrix("tie-nondet").unwrap_err().code, "TIE_BREAK_DETERMINISTIC_VERIFIED");

        let cmp = compare_shedding_policies().unwrap();
        assert!(cmp.equal_graph_and_demand);
        assert!(cmp.modes.iter().all(|m| m.never_over_allocated));
    }

    #[test]
    fn fuel_matrix_and_negatives() {
        let rep = run_fuel_matrix("none").unwrap();
        assert!(rep.all_passed);
        assert!(rep.admitted_10kw_2_4_4_ok);
        assert!(rep.restart_exact_sha256_match);
        assert!(rep.zero_free_energy_after_depletion);
        assert_eq!(run_fuel_matrix("double-debit").unwrap_err().code, "DOUBLE_FUEL_DEBIT_PREVENTED");
        assert_eq!(run_fuel_matrix("free-restart").unwrap_err().code, "FREE_RESTART_PREVENTED");
        assert_eq!(run_fuel_matrix("energy-overflow").unwrap_err().code, "ENERGY_OVERFLOW");
    }
}
