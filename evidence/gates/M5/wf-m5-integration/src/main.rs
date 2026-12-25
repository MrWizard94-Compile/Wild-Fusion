use std::env;
use std::path::PathBuf;
use std::process;
use wf_m5_integration::{prepare_m5_gate_crash, run_m5_gate_post_crash_verification};

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("crash-mid-loop") => {
            let cat = PathBuf::from(args.get(2).expect("catalog path required"));
            let dir = PathBuf::from(args.get(3).expect("state dir required"));
            let block = args.iter().any(|a| a == "--block");
            if let Err(e) = prepare_m5_gate_crash(&cat, &dir, block) {
                eprintln!("ERROR: {}", e);
                process::exit(1);
            }
        }
        Some("verify-integrated") => {
            let cat = PathBuf::from(args.get(2).expect("catalog path required"));
            let dir = PathBuf::from(args.get(3).expect("state dir required"));
            match run_m5_gate_post_crash_verification(&cat, &dir) {
                Ok(rep) => {
                    println!("{}", serde_json::to_string_pretty(&rep).unwrap());
                    if !rep.all_invariants_passed {
                        process::exit(1);
                    }
                }
                Err(e) => {
                    eprintln!("ERROR: {}", e);
                    process::exit(1);
                }
            }
        }
        _ => {
            eprintln!("Usage:\n  m5_gate_cli crash-mid-loop <catalog_json> <state_dir> [--block]\n  m5_gate_cli verify-integrated <catalog_json> <state_dir>");
            process::exit(2);
        }
    }
}
