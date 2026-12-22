use std::env;
use std::path::Path;
use std::process;
use wf_content_core::load_catalog_file;
use wf_industry_core::{compare_belts, run_machine_matrix, run_pot03_benchmark};

fn parse_flag<'a>(args: &'a [String], prefix: &str) -> Option<&'a str> {
    args.iter().find_map(|a| a.strip_prefix(prefix))
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: industry_cli <run-machine-matrix|compare-belts|run-pot03-benchmark> ...");
        process::exit(2);
    }
    match args[0].as_str() {
        "run-machine-matrix" => {
            if args.len() < 2 {
                eprintln!("missing catalog path");
                process::exit(2);
            }
            let catalog = load_catalog_file(Path::new(&args[1])).unwrap_or_else(|e| {
                eprintln!("{:?}", e);
                process::exit(1);
            });
            let neg = parse_flag(&args[2..], "--inject-negative=").unwrap_or("none");
            match run_machine_matrix(&catalog, neg) {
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
        "compare-belts" => {
            let neg = parse_flag(&args[1..], "--inject-negative=").unwrap_or("none");
            match compare_belts(neg) {
                Ok(rep) => {
                    println!("{}", serde_json::to_string_pretty(&rep).unwrap());
                    if !rep.geometry_equal || !rep.all_conserved {
                        process::exit(1);
                    }
                }
                Err(e) => {
                    println!("{}", serde_json::to_string_pretty(&e).unwrap());
                    process::exit(1);
                }
            }
        }
        "run-pot03-benchmark" => {
            let rep = run_pot03_benchmark();
            println!("{}", serde_json::to_string_pretty(&rep).unwrap());
            if rep.verdict != "PASS" {
                process::exit(1);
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
    use std::path::PathBuf;

    fn catalog_path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../content/fp-catalog.v1.0.json")
    }

    #[test]
    fn machine_matrix_and_negatives() {
        let cat = load_catalog_file(&catalog_path()).unwrap();
        let rep = run_machine_matrix(&cat, "none").unwrap();
        assert!(rep.all_passed);
        assert_eq!(rep.chain_mechanical_parts_produced, 2);
        assert_eq!(run_machine_matrix(&cat, "dup-complete").unwrap_err().code, "DUPLICATE_COMPLETION_BLOCKED");
        assert_eq!(run_machine_matrix(&cat, "stale-cancel").unwrap_err().code, "STALE_CANCELLED_EVENT_DISCARDED");
        assert_eq!(run_machine_matrix(&cat, "negative-stock").unwrap_err().code, "NEGATIVE_STOCK_PREVENTED");
        assert_eq!(run_machine_matrix(&cat, "unbounded-buf").unwrap_err().code, "BUFFER_OVERFLOW");
    }

    #[test]
    fn belts_and_pot03() {
        let b = compare_belts("none").unwrap();
        assert!(b.geometry_equal && b.all_conserved);
        assert_eq!(compare_belts("overflow-queue").unwrap_err().code, "BELT_BUFFER_FULL");
        assert_eq!(compare_belts("lost-on-remove").unwrap_err().code, "REMOVAL_RECONCILIATION_VERIFIED");
        let p = run_pot03_benchmark();
        assert_eq!(p.verdict, "PASS");
        assert!(p.correctness_and_benchmark_strictly_separated);
    }
}
