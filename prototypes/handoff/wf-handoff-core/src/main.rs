use std::env;
use std::path::Path;
use wf_handoff_core::{
    recover_escrow, run_dormant_comparison, run_escrow_crash_step, validate_elapsed_window,
    AuthorityState, AuthorityStore,
};
use wf_persistence_core::EXPECTED_CATALOG_SHA256;
use wf_world_core::GENERATOR_VERSION;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: handoff_cli <subcommand> ...");
        std::process::exit(2);
    }
    match args[1].as_str() {
        "authority-probe" => {
            let dir = Path::new(&args[2]);
            let _ = std::fs::create_dir_all(dir);
            let fp = dir.join("auth.json");
            let mut s = AuthorityStore::new();
            let e1 = s.load_region("reg:0_0", "node-a", EXPECTED_CATALOG_SHA256, GENERATOR_VERSION).unwrap();
            s.transition_state("reg:0_0", e1, "system", AuthorityState::Dormant).unwrap();
            let dup_dormant = s.load_region("reg:0_0", "node-b", EXPECTED_CATALOG_SHA256, GENERATOR_VERSION).unwrap_err().code;
            let unauth_wake = s.transition_state("reg:0_0", e1, "mallory", AuthorityState::Active).unwrap_err().code;
            s.transition_state("reg:0_0", e1, "system", AuthorityState::Active).unwrap();
            let e2 = s.handoff_region("reg:0_0", e1, "node-b", "system").unwrap();
            let stale_e1 = s.transition_state("reg:0_0", e1, "system", AuthorityState::Dormant).unwrap_err().code;
            let owners = s.active_owner_count("reg:0_0");
            s.transition_state("reg:0_0", e2, "system", AuthorityState::Unloaded).unwrap();
            s.save_to_file(&fp).unwrap();
            let mut s2 = AuthorityStore::load_from_file(&fp).unwrap();
            let e3 = s2.load_region("reg:0_0", "node-c", EXPECTED_CATALOG_SHA256, GENERATOR_VERSION).unwrap();
            let cat_err = s2.load_region("reg:1_0", "node-c", "bad_catalog_sha", GENERATOR_VERSION).unwrap_err().code;
            println!(
                "{}",
                serde_json::to_string(&serde_json::json!({
                    "e1": e1,
                    "e2": e2,
                    "e3_after_restart": e3,
                    "monotonic_across_restart": e3 > e2 && e2 > e1,
                    "duplicate_dormant_load_code": dup_dormant,
                    "unauthorized_wake_code": unauth_wake,
                    "stale_live_epoch_e1_code": stale_e1,
                    "catalog_mismatch_code": cat_err,
                    "active_owner_count_after_handoff": owners
                }))
                .unwrap()
            );
        }
        "crash-escrow" => {
            let dir = Path::new(&args[2]);
            let point = &args[3];
            let block = args.get(4).map(|s| s == "--block").unwrap_or(false);
            if let Err(e) = run_escrow_crash_step(dir, point, block) {
                println!("{}", serde_json::to_string(&e).unwrap());
                std::process::exit(3);
            }
        }
        "recover-escrow" => match recover_escrow(Path::new(&args[2])) {
            Ok(r) => println!("{}", serde_json::to_string(&r).unwrap()),
            Err(e) => {
                println!("{}", serde_json::to_string(&e).unwrap());
                std::process::exit(3);
            }
        },
        "dormant-compare" => {
            let rep = run_dormant_comparison();
            println!("{}", serde_json::to_string_pretty(&rep).unwrap());
        }
        "reject-unknown-policy" => {
            let err = validate_elapsed_window(0, 60, "UNBOUNDED_TURBO").unwrap_err();
            println!("{}", serde_json::to_string(&err).unwrap());
            std::process::exit(3);
        }
        "reject-clock-rewind" => {
            let err = validate_elapsed_window(100, 50, "CAPPED").unwrap_err();
            println!("{}", serde_json::to_string(&err).unwrap());
            std::process::exit(3);
        }
        "reject-unauthorized-wake" => {
            let mut s = AuthorityStore::new();
            let e1 = s.load_region("reg:0_0", "node-a", EXPECTED_CATALOG_SHA256, GENERATOR_VERSION).unwrap();
            s.transition_state("reg:0_0", e1, "system", AuthorityState::Dormant).unwrap();
            let err = s.transition_state("reg:0_0", e1, "intruder", AuthorityState::Active).unwrap_err();
            println!("{}", serde_json::to_string(&err).unwrap());
            std::process::exit(3);
        }
        other => {
            eprintln!("{{\"error\":\"UNKNOWN_SUBCOMMAND\",\"subcommand\":\"{}\"}}", other);
            std::process::exit(2);
        }
    }
}
