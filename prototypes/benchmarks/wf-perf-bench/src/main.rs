use std::env;
use std::fs;
use std::path::Path;
use std::process;
use wf_perf_bench::{run_paced_soak, run_placement_comparison, run_workload_matrix};

fn write_atomic_json<T: serde::Serialize>(out_path: &Path, val: &T) -> Result<(), String> {
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = out_path.with_extension("json.tmp");
    let bytes = serde_json::to_vec_pretty(val).map_err(|e| e.to_string())?;
    fs::write(&tmp, [bytes.as_slice(), b"\n"].concat()).map_err(|e| e.to_string())?;
    fs::rename(&tmp, out_path).map_err(|e| e.to_string())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: wf-perf-bench <matrix|soak-3x600s|placement-compare> ...");
        process::exit(2);
    }
    match args[1].as_str() {
        "matrix" => {
            if args.len() < 4 {
                eprintln!("usage: wf-perf-bench matrix <out_json> <work_dir> [ticks_per_cell]");
                process::exit(2);
            }
            let out = Path::new(&args[2]);
            let work = Path::new(&args[3]);
            let ticks: u64 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(300);
            match run_workload_matrix(work, ticks) {
                Ok(rep) => {
                    write_atomic_json(out, &rep).unwrap();
                    println!("{}", serde_json::to_string(&serde_json::json!({
                        "status": "ok",
                        "out": out.display().to_string(),
                        "cells": rep.cells.len(),
                        "worst_p95_ms": rep.worst_p95_ms,
                        "worst_p99_ms": rep.worst_p99_ms,
                        "worst_workload": rep.worst_workload,
                        "total_critical_txs_dropped": rep.total_critical_txs_dropped,
                        "all_cells_within_budget": rep.all_cells_within_budget,
                        "report_digest_sha256": rep.report_digest_sha256
                    })).unwrap());
                }
                Err(e) => {
                    eprintln!("{{\"error\":\"{}\"}}", e);
                    process::exit(1);
                }
            }
        }
        "soak-3x600s" => {
            if args.len() < 5 {
                eprintln!("usage: wf-perf-bench soak-3x600s <out_json> <done_sentinel> <work_dir>");
                process::exit(2);
            }
            let out = Path::new(&args[2]);
            let done = Path::new(&args[3]);
            let work = Path::new(&args[4]);
            // Production POT-06 contract: 60s warmup + three 600s measured runs at 30 Hz on 1000 machines
            match run_paced_soak(work, 1000, 60, 600, 3) {
                Ok(rep) => {
                    write_atomic_json(out, &rep).unwrap();
                    if let Some(parent) = done.parent() {
                        let _ = fs::create_dir_all(parent);
                    }
                    fs::write(done, format!("DONE:{}\n", rep.report_digest_sha256)).unwrap();
                    println!("{}", serde_json::to_string(&serde_json::json!({
                        "status": "ok",
                        "out": out.display().to_string(),
                        "runs": rep.runs.len(),
                        "worst_p95_ms": rep.worst_p95_ms,
                        "worst_p99_ms": rep.worst_p99_ms,
                        "total_critical_txs_dropped": rep.total_critical_txs_dropped,
                        "all_runs_passed": rep.all_runs_passed,
                        "report_digest_sha256": rep.report_digest_sha256
                    })).unwrap());
                }
                Err(e) => {
                    if let Some(parent) = done.parent() {
                        let _ = fs::create_dir_all(parent);
                    }
                    let _ = fs::write(done, format!("ERROR:{}\n", e));
                    eprintln!("{{\"error\":\"{}\"}}", e);
                    process::exit(1);
                }
            }
        }
        "placement-compare" => {
            if args.len() < 3 {
                eprintln!("usage: wf-perf-bench placement-compare <out_json> [ops]");
                process::exit(2);
            }
            let out = Path::new(&args[2]);
            let ops: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(200);
            let rep = run_placement_comparison(ops);
            write_atomic_json(out, &rep).unwrap();
            println!("{}", serde_json::to_string(&serde_json::json!({
                "status": "ok",
                "out": out.display().to_string(),
                "modes": rep.results.len(),
                "all_undo_exact": rep.all_undo_exact,
                "report_digest_sha256": rep.report_digest_sha256
            })).unwrap());
        }
        other => {
            eprintln!("{{\"error\":\"UNKNOWN_SUBCOMMAND\",\"subcommand\":\"{}\"}}", other);
            process::exit(2);
        }
    }
}
