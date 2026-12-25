use std::env;
use std::path::PathBuf;
use std::process;
use wf_vertical_slice::{
    execute_pre_crash_vertical_slice, recover_and_project_vertical_slice,
};

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("crash-mid-loop") => {
            let cat = PathBuf::from(args.get(2).expect("catalog path required"));
            let dir = PathBuf::from(args.get(3).expect("state dir required"));
            let block = args.iter().any(|a| a == "--block");
            match execute_pre_crash_vertical_slice(&cat, &dir, block) {
                Ok(pre) => {
                    println!("{}", serde_json::to_string_pretty(&pre).unwrap());
                }
                Err(e) => {
                    eprintln!("ERROR: {}", e);
                    process::exit(1);
                }
            }
        }
        Some("recover-and-project") => {
            let dir = PathBuf::from(args.get(2).expect("state dir required"));
            let expect_settled = args.iter().any(|a| a == "--expect-already-settled");
            match recover_and_project_vertical_slice(&dir, expect_settled) {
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
            eprintln!("Usage:\n  vslice_cli crash-mid-loop <catalog_json> <state_dir> [--block]\n  vslice_cli recover-and-project <state_dir>");
            process::exit(2);
        }
    }
}
