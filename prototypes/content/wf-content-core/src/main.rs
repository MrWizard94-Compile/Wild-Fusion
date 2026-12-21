use std::env;
use std::path::Path;
use std::process;
use wf_content_core::catalog::AliasMode;
use wf_content_core::{
    benchmark_schema_formats, compare_capacity_models, load_and_validate, load_catalog_file,
    run_inventory_matrix, run_rc_r100_provenance, scan_wood_timber_refs,
};
use wf_content_core::migration::run_migration_tests;

fn parse_flag<'a>(args: &'a [String], prefix: &str) -> Option<&'a str> {
    args.iter()
        .find_map(|a| a.strip_prefix(prefix))
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: content_cli <validate-catalog|scan-wood-timber|test-migrations|benchmark-schema-formats|run-inventory-matrix|compare-capacity|run-rc-r100-provenance> ...");
        process::exit(2);
    }

    match args[0].as_str() {
        "validate-catalog" => {
            if args.len() < 2 {
                eprintln!("missing catalog path");
                process::exit(2);
            }
            let mode = match parse_flag(&args[2..], "--alias-mode=") {
                Some("compat") => AliasMode::Compat,
                _ => AliasMode::Strict,
            };
            match load_and_validate(Path::new(&args[1]), mode) {
                Ok(rep) => {
                    println!("{}", serde_json::to_string_pretty(&rep).unwrap());
                }
                Err(rep) => {
                    println!("{}", serde_json::to_string_pretty(&rep).unwrap());
                    process::exit(1);
                }
            }
        }
        "scan-wood-timber" => {
            let root = args.get(1).map(|s| s.as_str()).unwrap_or(".");
            let rep = scan_wood_timber_refs(Path::new(root));
            println!("{}", serde_json::to_string_pretty(&rep).unwrap());
        }
        "test-migrations" => {
            if args.len() < 4 {
                eprintln!("usage: test-migrations <canonical.json> <legacy.json> <destructive.json>");
                process::exit(2);
            }
            match run_migration_tests(Path::new(&args[1]), Path::new(&args[2]), Path::new(&args[3])) {
                Ok(rep) => {
                    println!("{}", serde_json::to_string_pretty(&rep).unwrap());
                    if !rep.all_passed {
                        process::exit(1);
                    }
                }
                Err(e) => {
                    eprintln!("{}", e);
                    process::exit(1);
                }
            }
        }
        "validate-migration" => {
            if args.len() < 3 {
                eprintln!("usage: validate-migration <canonical.json> <candidate_v0_9.json>");
                process::exit(2);
            }
            let canonical = load_catalog_file(Path::new(&args[1])).unwrap_or_else(|e| {
                println!("{}", serde_json::to_string_pretty(&e).unwrap());
                process::exit(1);
            });
            let candidate = load_catalog_file(Path::new(&args[2])).unwrap_or_else(|e| {
                println!("{}", serde_json::to_string_pretty(&e).unwrap());
                process::exit(1);
            });
            match wf_content_core::migrate_v0_9_to_v1_0(&candidate, canonical.items.len(), canonical.recipes.len()) {
                Ok((_migrated, notes)) => {
                    println!("{}", serde_json::to_string_pretty(&serde_json::json!({ "accepted": true, "notes": notes })).unwrap());
                }
                Err(e) => {
                    println!("{}", serde_json::to_string_pretty(&e).unwrap());
                    process::exit(1);
                }
            }
        }
        "benchmark-schema-formats" => {
            if args.len() < 3 {
                eprintln!("usage: benchmark-schema-formats <catalog.json> <neg_dir> [--iters=N]");
                process::exit(2);
            }
            let iters: usize = parse_flag(&args[3..], "--iters=")
                .and_then(|s| s.parse().ok())
                .unwrap_or(50);
            match benchmark_schema_formats(Path::new(&args[1]), Path::new(&args[2]), iters) {
                Ok(rep) => {
                    println!("{}", serde_json::to_string_pretty(&rep).unwrap());
                    if !rep.all_canonical_digests_match
                        || rep.modes.iter().any(|m| {
                            !m.valid_catalog_accepted
                                || !m.digest_repeatable
                                || !m.roundtrip_lossless
                                || m.negative_fixtures_rejected != m.negative_fixtures_total
                        })
                    {
                        process::exit(1);
                    }
                }
                Err(e) => {
                    eprintln!("{}", e);
                    process::exit(1);
                }
            }
        }
        "run-inventory-matrix" => {
            if args.len() < 2 {
                eprintln!("missing catalog path");
                process::exit(2);
            }
            let manifest = load_catalog_file(Path::new(&args[1])).unwrap_or_else(|e| {
                eprintln!("{:?}", e);
                process::exit(1);
            });
            let rep = run_inventory_matrix(&manifest);
            println!("{}", serde_json::to_string_pretty(&rep).unwrap());
            if !rep.all_cases_passed || !rep.all_items_conserved || !rep.fuzz_10k_conserved {
                process::exit(1);
            }
        }
        "compare-capacity" => {
            if args.len() < 2 {
                eprintln!("missing catalog path");
                process::exit(2);
            }
            let manifest = load_catalog_file(Path::new(&args[1])).unwrap_or_else(|e| {
                eprintln!("{:?}", e);
                process::exit(1);
            });
            let rep = compare_capacity_models(&manifest);
            println!("{}", serde_json::to_string_pretty(&rep).unwrap());
            if rep
                .modes
                .iter()
                .any(|m| !m.conserved || !m.deterministic_sha256_match)
            {
                process::exit(1);
            }
        }
        "run-rc-r100-provenance" => {
            let neg = parse_flag(&args[1..], "--inject-negative=").unwrap_or("none");
            match run_rc_r100_provenance(neg) {
                Ok(rep) => {
                    println!("{}", serde_json::to_string_pretty(&rep).unwrap());
                    if rep.verdict != "PASS" {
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
    use std::path::PathBuf;
    use wf_content_core::migration::{decode_compiled_pack, encode_compiled_pack};

    fn catalog_path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../fp-catalog.v1.0.json")
    }

    fn legacy_path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../fp-catalog-legacy-timber.v0.9.json")
    }

    #[test]
    fn canonical_and_legacy_share_sha256() {
        let c = load_and_validate(&catalog_path(), AliasMode::Strict).expect("canonical valid");
        let l = load_and_validate(&legacy_path(), AliasMode::Compat).expect("legacy compat valid");
        assert_eq!(c.raw_item_count, 6);
        assert_eq!(c.manufactured_item_count, 6);
        assert_eq!(c.recipe_count, 7);
        assert_eq!(c.canonical_sha256, l.canonical_sha256);
    }

    #[test]
    fn compiled_pack_roundtrip_and_tamper_reject() {
        let m = load_catalog_file(&catalog_path()).unwrap();
        let mut pack = encode_compiled_pack(&m).unwrap();
        let (decoded, _sha) = decode_compiled_pack(&pack).unwrap();
        assert_eq!(decoded.items.len(), 12);
        let last = pack.len() - 1;
        pack[last] ^= 0xFF;
        assert!(decode_compiled_pack(&pack).is_err());
    }

    #[test]
    fn inventory_matrix_and_10k_fuzz_conserve() {
        let m = load_catalog_file(&catalog_path()).unwrap();
        let rep = run_inventory_matrix(&m);
        assert!(rep.all_cases_passed);
        assert!(rep.all_items_conserved);
        assert!(rep.fuzz_10k_conserved);
    }

    #[test]
    fn rc_r100_positive_and_negative_controls() {
        let pos = run_rc_r100_provenance("none").unwrap();
        assert_eq!(pos.verdict, "PASS");
        assert!(!pos.private_leakage_detected);
        assert!(run_rc_r100_provenance("duplicate").is_err());
        assert!(run_rc_r100_provenance("missing").is_err());
        assert!(run_rc_r100_provenance("unauthorized").is_err());
    }
}
