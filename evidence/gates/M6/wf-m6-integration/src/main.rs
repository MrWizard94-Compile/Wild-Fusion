use serde::Serialize;
use std::env;
use std::fs;
use wf_architecture_contracts::CanonicalHasher;
use wf_m6_integration::{
    run_m6_001_and_028, run_m6_022_server_benchmark, run_m6_024_end_to_end, run_m6_030_journeys,
    M6001And028Report, M6022Report, M6024Report, M6030Report,
};

#[derive(Serialize)]
struct GM6IntegrationOutput {
    schema_version: &'static str,
    milestone: &'static str,
    work_package: &'static str,
    m6_001_and_028: M6001And028Report,
    m6_024: M6024Report,
    m6_030: M6030Report,
    m6_022: M6022Report,
    deterministic_gameplay_digest_sha256: String,
}

fn main() {
    let dir = env::temp_dir().join(format!("wf-gm6-cli-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");

    let m6_001_and_028 = run_m6_001_and_028();
    let m6_024 = run_m6_024_end_to_end(&dir);
    let m6_030 = run_m6_030_journeys(&dir);
    let m6_022 = run_m6_022_server_benchmark(&dir);

    let mut h = CanonicalHasher::new("wf-g-m6-deterministic/1.1");
    h.write_str(&m6_001_and_028.catalog_canonical_sha256);
    h.write_str(&m6_001_and_028.before_sha256);
    h.write_str(&m6_001_and_028.after_excluded_sha256);
    h.write_str(&m6_001_and_028.post_conflict_sha256);
    h.write_str(&m6_024.integrated_sha256);
    h.write_str(&m6_030.world_baseline_sha256);
    h.write_str(&m6_030.j_m6_01_saved_sha256);
    h.write_str(&m6_030.j_m6_02_final_sha256);
    h.write_str(&m6_030.j_m6_03_sha256);
    let deterministic_gameplay_digest_sha256 = h.finalize_hex();

    let _ = fs::remove_dir_all(&dir);

    let out = GM6IntegrationOutput {
        schema_version: "1.0",
        milestone: "M6",
        work_package: "G-M6",
        m6_001_and_028,
        m6_024,
        m6_030,
        m6_022,
        deterministic_gameplay_digest_sha256,
    };
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
}
