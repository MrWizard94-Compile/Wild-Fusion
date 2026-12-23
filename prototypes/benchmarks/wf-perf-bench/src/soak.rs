use crate::workloads::{
    collect_host_env, now_utc_iso, percentile_f64, read_proc_io_write_bytes, read_rss_kib,
    FactoryRig, HostEnvironment, WorkloadProfile, PROVISIONAL_P95_CEILING_MS,
    PROVISIONAL_P99_CEILING_MS, TICK_HZ, TICK_PERIOD_NS,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};
use wf_persistence_core::{recover_layout, sha256_hex, StorageLayout};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinuteBucket {
    pub minute_index: u64,
    pub ticks: u64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub max_ms: f64,
    pub rss_kib: u64,
    pub wal_bytes_written_total: u64,
    pub critical_txs_committed_total: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoakRunResult {
    pub run_index: u64,
    pub start_utc: String,
    pub end_utc: String,
    pub elapsed_s: f64,
    pub ticks_executed: u64,
    pub overrun_ticks: u64,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub max_ms: f64,
    pub rss_start_kib: u64,
    pub rss_end_kib: u64,
    pub rss_growth_pct: f64,
    pub wal_bytes_written: u64,
    pub proc_write_bytes_delta: u64,
    pub critical_txs_submitted: u64,
    pub critical_txs_committed: u64,
    pub critical_txs_dropped: u64,
    pub wal_recovery_verified: bool,
    pub wal_frames_verified: usize,
    pub per_minute: Vec<MinuteBucket>,
    pub within_provisional_budget: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pot06SoakReport {
    pub schema_version: String,
    pub case_id: String,
    pub work_package: String,
    pub slice_id: String,
    pub workload_profile: String,
    pub machine_count: usize,
    pub tick_hz: u64,
    pub warmup_s: u64,
    pub warmup_ticks: u64,
    pub warmup_start_utc: String,
    pub warmup_end_utc: String,
    pub warmup_elapsed_s: f64,
    pub measured_run_target_s: u64,
    pub measured_run_count: usize,
    pub provisional_p95_ceiling_ms: f64,
    pub provisional_p99_ceiling_ms: f64,
    pub host_env: HostEnvironment,
    pub runs: Vec<SoakRunResult>,
    pub worst_p95_ms: f64,
    pub worst_p99_ms: f64,
    pub total_critical_txs_dropped: u64,
    pub all_runs_passed: bool,
    pub report_digest_sha256: String,
}

/// Real wall-clock paced 30 Hz soak: `warmup_s` warmup followed by `run_count` x `run_s` measured runs.
/// Production POT-06 uses warmup_s=60, run_s=600, run_count=3 (1800 + 3*18000 = 55800 ticks total).
pub fn run_paced_soak(
    work_dir: &Path,
    machine_count: usize,
    warmup_s: u64,
    run_s: u64,
    run_count: usize,
) -> Result<Pot06SoakReport, String> {
    let _ = fs::remove_dir_all(work_dir);
    let warmup_dir = work_dir.join("warmup");
    let mut warmup_rig = FactoryRig::new(machine_count, &warmup_dir)?;
    let warmup_ticks = warmup_s * TICK_HZ;
    let period = Duration::from_nanos(TICK_PERIOD_NS);

    let warmup_start_utc = now_utc_iso();
    let warmup_start = Instant::now();
    for t in 1..=warmup_ticks {
        let save_spike = t % TICK_HZ == 0;
        let topo = t % (TICK_HZ * 5) == 0;
        warmup_rig.step_tick(t, WorkloadProfile::Active, &warmup_dir, save_spike, topo)?;
        let deadline = warmup_start + period.mul_f64(t as f64);
        let now = Instant::now();
        if deadline > now {
            std::thread::sleep(deadline - now);
        }
    }
    let warmup_elapsed_s = ((warmup_start.elapsed().as_secs_f64() * 1000.0).round()) / 1000.0;
    let warmup_end_utc = now_utc_iso();
    let _ = fs::remove_dir_all(&warmup_dir);

    let ticks_per_run = run_s * TICK_HZ;
    let ticks_per_min = (60 * TICK_HZ).max(1);
    let mut runs = Vec::with_capacity(run_count);

    for run_idx in 1..=run_count {
        let run_dir = work_dir.join(format!("run_{}", run_idx));
        let mut rig = FactoryRig::new(machine_count, &run_dir)?;
        let rss_start = read_rss_kib();
        let io_start = read_proc_io_write_bytes();
        let mut all_samples = Vec::with_capacity(ticks_per_run as usize);
        let mut min_samples = Vec::with_capacity(ticks_per_min as usize);
        let mut per_minute = Vec::new();
        let mut overruns = 0u64;

        let start_utc = now_utc_iso();
        let run_start = Instant::now();
        for t in 1..=ticks_per_run {
            let save_spike = t % TICK_HZ == 0;
            let topo = t % (TICK_HZ * 5) == 0;
            let ts = Instant::now();
            rig.step_tick(t, WorkloadProfile::Active, &run_dir, save_spike, topo)?;
            let work_ms = ts.elapsed().as_secs_f64() * 1000.0;
            if work_ms > PROVISIONAL_P99_CEILING_MS {
                overruns += 1;
            }
            all_samples.push(work_ms);
            min_samples.push(work_ms);

            if t % ticks_per_min == 0 || t == ticks_per_run {
                let mut b = min_samples.clone();
                let bp95 = percentile_f64(&mut b, 95.0);
                let bp99 = percentile_f64(&mut b, 99.0);
                let bmax = (b.last().copied().unwrap_or(0.0) * 1000.0).round() / 1000.0;
                per_minute.push(MinuteBucket {
                    minute_index: (t + ticks_per_min - 1) / ticks_per_min,
                    ticks: min_samples.len() as u64,
                    p95_ms: bp95,
                    p99_ms: bp99,
                    max_ms: bmax,
                    rss_kib: read_rss_kib(),
                    wal_bytes_written_total: rig.wal_bytes_written,
                    critical_txs_committed_total: rig.critical_txs_committed,
                });
                min_samples.clear();
            }

            let deadline = run_start + period.mul_f64(t as f64);
            let now = Instant::now();
            if deadline > now {
                std::thread::sleep(deadline - now);
            }
        }
        let elapsed_s = ((run_start.elapsed().as_secs_f64() * 1000.0).round()) / 1000.0;
        let end_utc = now_utc_iso();
        let rss_end = read_rss_kib();
        let io_end = read_proc_io_write_bytes();
        let growth_pct = if rss_start > 0 {
            (((rss_end as f64 - rss_start as f64) / rss_start as f64) * 10000.0).round() / 100.0
        } else {
            0.0
        };
        let (rec_state, rec_rep) = recover_layout(StorageLayout::RegionShardedWal, &run_dir)
            .map_err(|e| format!("soak_wal_recovery_failed:run={}:{}", run_idx, e.message))?;
        let wal_recovery_verified = rec_state.revision == rig.p_state.revision
            && rec_rep.replayed_frames == rig.critical_txs_committed as usize
            && rec_rep.torn_tail_bytes_discarded == 0;
        let wal_frames_verified = rec_rep.replayed_frames;

        let mut s_sorted = all_samples;
        let p50 = percentile_f64(&mut s_sorted, 50.0);
        let p95 = percentile_f64(&mut s_sorted, 95.0);
        let p99 = percentile_f64(&mut s_sorted, 99.0);
        let max_ms = (s_sorted.last().copied().unwrap_or(0.0) * 1000.0).round() / 1000.0;
        let passed = p95 <= PROVISIONAL_P95_CEILING_MS
            && p99 <= PROVISIONAL_P99_CEILING_MS
            && rig.critical_txs_dropped == 0
            && wal_recovery_verified
            && elapsed_s >= run_s as f64 * 0.999;

        runs.push(SoakRunResult {
            run_index: run_idx as u64,
            start_utc,
            end_utc,
            elapsed_s,
            ticks_executed: ticks_per_run,
            overrun_ticks: overruns,
            p50_ms: p50,
            p95_ms: p95,
            p99_ms: p99,
            max_ms,
            rss_start_kib: rss_start,
            rss_end_kib: rss_end,
            rss_growth_pct: growth_pct,
            wal_bytes_written: rig.wal_bytes_written,
            proc_write_bytes_delta: io_end.saturating_sub(io_start),
            critical_txs_submitted: rig.critical_txs_submitted,
            critical_txs_committed: rig.critical_txs_committed,
            critical_txs_dropped: rig.critical_txs_dropped,
            wal_recovery_verified,
            wal_frames_verified,
            per_minute,
            within_provisional_budget: passed,
        });
        let _ = fs::remove_dir_all(&run_dir);
    }

    let worst_p95 = runs.iter().map(|r| r.p95_ms).fold(0.0_f64, f64::max);
    let worst_p99 = runs.iter().map(|r| r.p99_ms).fold(0.0_f64, f64::max);
    let total_dropped = runs.iter().map(|r| r.critical_txs_dropped).sum();
    let all_ok = runs.iter().all(|r| r.within_provisional_budget) && total_dropped == 0;
    let digest = sha256_hex(&serde_json::to_vec(&runs).unwrap_or_default());

    Ok(Pot06SoakReport {
        schema_version: "1.0".into(),
        case_id: "POT-06".into(),
        work_package: "WP-501".into(),
        slice_id: "AP-501-01".into(),
        workload_profile: "active_1000_plus_1hz_save_region_spike_plus_5s_topology".into(),
        machine_count,
        tick_hz: TICK_HZ,
        warmup_s,
        warmup_ticks,
        warmup_start_utc,
        warmup_end_utc,
        warmup_elapsed_s,
        measured_run_target_s: run_s,
        measured_run_count: run_count,
        provisional_p95_ceiling_ms: PROVISIONAL_P95_CEILING_MS,
        provisional_p99_ceiling_ms: PROVISIONAL_P99_CEILING_MS,
        host_env: collect_host_env(),
        runs,
        worst_p95_ms: worst_p95,
        worst_p99_ms: worst_p99,
        total_critical_txs_dropped: total_dropped,
        all_runs_passed: all_ok,
        report_digest_sha256: digest,
    })
}
