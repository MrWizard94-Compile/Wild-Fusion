use std::env;
use std::path::Path;
use wf_content_core::catalog::AliasMode;
use wf_content_core::{load_catalog_file, validate_catalog};
use wf_world_core::{
    build_seed_manifest, check_placement, compare_terrain_families, run_lifecycle_and_sweep,
    run_pot04_boundary_scenario, validate_local_edit, RegionCoord, RegionLifecycleManager,
    GENERATOR_VERSION,
};

fn load_cat(path: &str) -> (wf_content_core::CatalogManifest, String) {
    let manifest = load_catalog_file(Path::new(path)).unwrap_or_else(|errs| {
        eprintln!("{{\"error\":\"{:?}\"}}", errs);
        std::process::exit(2);
    });
    let report = validate_catalog(&manifest, AliasMode::Strict);
    if !report.valid {
        eprintln!("{{\"error\":\"INVALID_CATALOG\",\"details\":{:?}}}", report.errors);
        std::process::exit(2);
    }
    (manifest, report.canonical_sha256)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: world_cli <subcommand> [catalog_path]");
        std::process::exit(2);
    }
    match args[1].as_str() {
        "seed-manifest" => {
            let path = args.get(2).map(|s| s.as_str()).unwrap_or("prototypes/content/fp-catalog.v1.0.json");
            let (cat, sha) = load_cat(path);
            let out = build_seed_manifest(&cat, &sha);
            println!("{}", serde_json::to_string_pretty(&out).unwrap());
        }
        "sweep-lifecycle" => {
            let path = args.get(2).map(|s| s.as_str()).unwrap_or("prototypes/content/fp-catalog.v1.0.json");
            let (cat, sha) = load_cat(path);
            let items: Vec<String> = cat.items.iter().map(|i| i.id.clone()).collect();
            let out = run_lifecycle_and_sweep(&items, &sha);
            println!("{}", serde_json::to_string_pretty(&out).unwrap());
        }
        "terrain-compare" => {
            let out = compare_terrain_families(1);
            println!("{}", serde_json::to_string_pretty(&out).unwrap());
        }
        "pot04-boundary" => {
            let path = args.get(2).map(|s| s.as_str()).unwrap_or("prototypes/content/fp-catalog.v1.0.json");
            let (cat, sha) = load_cat(path);
            let items: Vec<String> = cat.items.iter().map(|i| i.id.clone()).collect();
            let out = run_pot04_boundary_scenario(&items, &sha);
            println!("{}", serde_json::to_string_pretty(&out).unwrap());
        }
        "reject-version-mismatch" => {
            let mut mgr = RegionLifecycleManager::new(1, GENERATOR_VERSION, "cat", 256, vec![]);
            let c = RegionCoord { rx: 0, ry: 0 };
            let ep = mgr.load_region(c, "node-a").unwrap();
            mgr.save_and_unload(c, ep).unwrap();
            let mut mgr2 = RegionLifecycleManager::new(1, "wf-worldgen/2.0", "cat", 256, vec![]);
            mgr2.persisted_store = mgr.persisted_store;
            let err = mgr2.load_region(c, "node-a").unwrap_err();
            println!("{}", serde_json::to_string(&err).unwrap());
            std::process::exit(3);
        }
        "reject-dual-load" => {
            let mut mgr = RegionLifecycleManager::new(1, GENERATOR_VERSION, "cat", 256, vec![]);
            let c = RegionCoord { rx: 0, ry: 0 };
            let _ = mgr.load_region(c, "node-a").unwrap();
            let err = mgr.load_region(c, "node-b").unwrap_err();
            println!("{}", serde_json::to_string(&err).unwrap());
            std::process::exit(3);
        }
        "reject-invalid-slope" => {
            let res = check_placement("steep_32deg", 625, false, false, false);
            println!("{}", serde_json::to_string(&res).unwrap());
            if !res.accepted {
                std::process::exit(3);
            }
        }
        "reject-edit-cap" => {
            if let Err(code) = validate_local_edit(-5000) {
                println!("{{\"code\":\"EDIT_DEPTH_EXCEEDED\",\"detail\":\"{}\"}}", code);
                std::process::exit(3);
            }
        }
        other => {
            eprintln!("{{\"error\":\"UNKNOWN_SUBCOMMAND\",\"subcommand\":\"{}\"}}", other);
            std::process::exit(2);
        }
    }
}
