use std::env;
use std::path::Path;
use std::process;
use wf_domain_hardened::{
    acquire_region_lock, recover_escrow_hardened, run_coupled_seven_crate_chain,
    run_hardened_dormant_comparison, run_hardened_escrow_crash_step, HardenedAuthorityStore,
    HardenedLocalEditMap,
};
use wf_handoff_core::{AuthorityState, INITIAL_SOURCE_QTY, TRANSFER_QTY};
use wf_persistence_core::EXPECTED_CATALOG_SHA256;
use wf_world_core::GENERATOR_VERSION;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: hardened_cli <crash-escrow|recover-escrow|coupled|authority-probe|dormant-compare|terrain-cap-probe> ...");
        process::exit(2);
    }
    match args[1].as_str() {
        "crash-escrow" => {
            let dir = Path::new(&args[2]);
            let point = &args[3];
            let block = args.get(4).map(|s| s == "--block").unwrap_or(false);
            if let Err(e) = run_hardened_escrow_crash_step(
                dir,
                point,
                block,
                "tx:hardened:001",
                "resource.iron_ore",
                INITIAL_SOURCE_QTY,
                TRANSFER_QTY,
            ) {
                eprintln!("{}", serde_json::to_string(&e).unwrap());
                process::exit(3);
            }
        }
        "recover-escrow" => {
            let dir = Path::new(&args[2]);
            let init_qty = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(INITIAL_SOURCE_QTY);
            match recover_escrow_hardened(dir, init_qty) {
                Ok(r) => println!("{}", serde_json::to_string(&r).unwrap()),
                Err(e) => {
                    eprintln!("{}", serde_json::to_string(&e).unwrap());
                    process::exit(3);
                }
            }
        }
        "coupled" => {
            let cat = Path::new(&args[2]);
            let dir = Path::new(&args[3]);
            match run_coupled_seven_crate_chain(cat, dir) {
                Ok(r) => println!("{}", serde_json::to_string_pretty(&r).unwrap()),
                Err(e) => {
                    eprintln!("{{\"error\":\"{}\"}}", e);
                    process::exit(1);
                }
            }
        }
        "authority-probe" => {
            let dir = Path::new(&args[2]);
            let _lock = acquire_region_lock(dir, "reg:0_0").unwrap();
            let lock_err = acquire_region_lock(dir, "reg:0_0").unwrap_err().code;
            let mut s = HardenedAuthorityStore::new();
            let e1 = s.load_region("reg:0_0", "node-a", EXPECTED_CATALOG_SHA256, GENERATOR_VERSION).unwrap();
            let p1_err = s.transition_state("reg:0_0", e1, "p1", AuthorityState::Dormant).unwrap_err().code;
            let illegal_err = s.transition_state("reg:0_0", e1, "system", AuthorityState::Loading).unwrap_err().code;
            s.begin_handoff("reg:0_0", e1, "system").unwrap();
            let dup_handoff_err = s.load_region("reg:0_0", "node-b", EXPECTED_CATALOG_SHA256, GENERATOR_VERSION).unwrap_err().code;
            let e2 = s.complete_handoff("reg:0_0", e1, "node-b", "system").unwrap();
            println!(
                "{}",
                serde_json::to_string(&serde_json::json!({
                    "cross_process_lock_code": lock_err,
                    "p1_actor_denied_code": p1_err,
                    "illegal_transition_code": illegal_err,
                    "handoff_in_progress_dupload_code": dup_handoff_err,
                    "e1": e1,
                    "e2": e2
                }))
                .unwrap()
            );
        }
        "dormant-compare" => {
            println!("{}", serde_json::to_string_pretty(&run_hardened_dormant_comparison()).unwrap());
        }
        "terrain-cap-probe" => {
            let mut m = HardenedLocalEditMap::new(1);
            let first = m.apply_edit(256, 128, -1200).unwrap();
            let err = m.apply_edit(256, 128, -1000).unwrap_err();
            println!(
                "{}",
                serde_json::to_string(&serde_json::json!({
                    "first_applied_mm": first,
                    "second_rejected_error": err,
                    "post_reject_delta_mm": m.delta_at(256, 128),
                    "seam_mismatch_count": m.seam_mismatch_count()
                }))
                .unwrap()
            );
        }
        other => {
            eprintln!("{{\"error\":\"UNKNOWN_SUBCOMMAND\",\"subcommand\":\"{}\"}}", other);
            process::exit(2);
        }
    }
}
