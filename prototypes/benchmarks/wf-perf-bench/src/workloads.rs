use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use wf_domain_hardened::HardenedAuthorityStore;
use wf_industry_core::{BeltLane, BeltMode, EventScheduler, MachineInstance, MachineKind, MachineState};
use wf_persistence_core::{
    append_wal_frame, sha256_hex, write_snapshot, DurabilityClass, OpKind, PersistedWorldState,
    SnapshotEnvelope, WalFrame, WorldOp, EXPECTED_CATALOG_SHA256, GENESIS_PREV_HASH,
};
use wf_power_core::{allocate_component, PowerGraph, PowerNode, PowerNodeKind, SheddingPolicy};
use wf_world_core::GENERATOR_VERSION;

pub const TICK_HZ: u64 = 30;
pub const TICK_PERIOD_NS: u64 = 1_000_000_000 / TICK_HZ;
pub const PROVISIONAL_P95_CEILING_MS: f64 = 16.67;
pub const PROVISIONAL_P99_CEILING_MS: f64 = 33.33;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostEnvironment {
    pub os: String,
    pub arch: String,
    pub cpu_count: usize,
    pub mem_total_kib: u64,
    pub hostname: String,
    pub renderer_class: String,
    pub hardware_gpu_verified: bool,
}

pub fn collect_host_env() -> HostEnvironment {
    let cpu_count = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let mem_total_kib = fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("MemTotal:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|v| v.parse::<u64>().ok())
        })
        .unwrap_or(0);
    let hostname = fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "unknown".to_string());
    HostEnvironment {
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        cpu_count,
        mem_total_kib,
        hostname,
        renderer_class: "headless_cpu_only".to_string(),
        hardware_gpu_verified: false,
    }
}

pub fn read_rss_kib() -> u64 {
    fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmRSS:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|v| v.parse::<u64>().ok())
        })
        .unwrap_or(0)
}

pub fn read_proc_io_write_bytes() -> u64 {
    fs::read_to_string("/proc/self/io")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("write_bytes:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|v| v.parse::<u64>().ok())
        })
        .unwrap_or(0)
}

pub fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Pure-Rust UTC ISO-8601 formatter (Howard Hinnant civil-from-days algorithm).
pub fn format_utc_rfc3339(secs: u64, millis: u32) -> String {
    let days = (secs / 86_400) as i64;
    let tod = secs % 86_400;
    let hour = tod / 3600;
    let min = (tod % 3600) / 60;
    let sec = tod % 60;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        year, m, d, hour, min, sec, millis
    )
}

pub fn now_utc_iso() -> String {
    let d = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    format_utc_rfc3339(d.as_secs(), d.subsec_millis())
}

pub fn percentile_f64(samples: &mut [f64], pct: f64) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let idx = (((pct / 100.0) * samples.len() as f64).ceil() as usize)
        .saturating_sub(1)
        .min(samples.len() - 1);
    (samples[idx] * 1000.0).round() / 1000.0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkloadProfile {
    Idle,
    Active,
    Blocked,
    TopologyChange,
    SaveRegionSpike,
}

impl WorkloadProfile {
    pub fn all() -> [Self; 5] {
        [
            Self::Idle,
            Self::Active,
            Self::Blocked,
            Self::TopologyChange,
            Self::SaveRegionSpike,
        ]
    }
}

pub struct FactoryRig {
    pub machine_count: usize,
    pub authority: HardenedAuthorityStore,
    pub authority_epoch: u64,
    pub sched: EventScheduler,
    pub machines: Vec<MachineInstance>,
    pub belts: Vec<BeltLane>,
    pub grid: PowerGraph,
    pub p_state: PersistedWorldState,
    pub prev_hash: String,
    pub wal_seq: u64,
    pub op_counter: u64,
    pub critical_txs_submitted: u64,
    pub critical_txs_committed: u64,
    pub critical_txs_dropped: u64,
    pub events_processed: u64,
    pub idle_ticks_skipped: u64,
    pub wal_bytes_written: u64,
    pub active_edge_on: bool,
}

impl FactoryRig {
    pub fn new(machine_count: usize, work_dir: &Path) -> Result<Self, String> {
        fs::create_dir_all(work_dir).map_err(|e| e.to_string())?;
        let mut authority = HardenedAuthorityStore::new();
        let authority_epoch = authority
            .load_region("reg:0_0", "bench-node-0", EXPECTED_CATALOG_SHA256, GENERATOR_VERSION)
            .map_err(|e| e.message)?;
        let sched = EventScheduler::new();
        let mut machines = Vec::with_capacity(machine_count);
        let mut belts = Vec::with_capacity((machine_count / 4).max(1));
        let mut grid = PowerGraph::new();
        // Partition power graph into <=100-consumer islands to respect wf-power-core's 256-node component bound
        let island_size = 100usize;
        let islands = (machine_count + island_size - 1) / island_size;
        for isl in 0..islands {
            grid.add_node(PowerNode {
                id: format!("gen-{:02}", isl),
                spec: PowerNodeKind::Generator {
                    capacity_kw: (island_size as u64) * 10,
                },
            })
            .map_err(|e| e.message)?;
        }

        for i in 0..machine_count {
            let mut m = MachineInstance::new(format!("m-{:04}", i), MachineKind::Assembler, 16, 16);
            m.deposit_input("material.iron_ingot", 16)
                .map_err(|e| e.message)?;
            machines.push(m);
            let nid = format!("c-{:04}", i);
            let gen_id = format!("gen-{:02}", i / island_size);
            grid.add_node(PowerNode {
                id: nid.clone(),
                spec: PowerNodeKind::Consumer {
                    demand_kw: 4,
                    priority_tier: (i % 3 + 1) as u32,
                },
            })
            .map_err(|e| e.message)?;
            grid.add_edge(&gen_id, &nid).map_err(|e| e.message)?;
        }
        // Optional cross-branch tie inside island 0 for topology_change
        if machine_count >= 2 {
            let _ = grid.add_edge("c-0000", "c-0001");
        }
        grid.ensure_components().map_err(|e| e.message)?;

        for b in 0..(machine_count / 4).max(1) {
            belts.push(BeltLane::new(
                format!("belt-{:03}", b),
                BeltMode::Passive,
                4,
                8,
            ));
        }

        let p_state = PersistedWorldState::initial(EXPECTED_CATALOG_SHA256);
        let snap_path = work_dir.join("snapshot.json");
        write_snapshot(
            &snap_path,
            &SnapshotEnvelope::seal(p_state.clone(), 0, GENESIS_PREV_HASH),
        )
        .map_err(|e| e.message)?;
        let wal_bytes_written = fs::metadata(&snap_path).map(|m| m.len()).unwrap_or(0);

        Ok(Self {
            machine_count,
            authority,
            authority_epoch,
            sched,
            machines,
            belts,
            grid,
            p_state,
            prev_hash: GENESIS_PREV_HASH.to_string(),
            wal_seq: 0,
            op_counter: 0,
            critical_txs_submitted: 0,
            critical_txs_committed: 0,
            critical_txs_dropped: 0,
            events_processed: 0,
            idle_ticks_skipped: 0,
            wal_bytes_written,
            active_edge_on: true,
        })
    }

    pub fn step_tick(
        &mut self,
        tick: u64,
        profile: WorkloadProfile,
        work_dir: &Path,
        force_save_spike: bool,
        force_topology: bool,
    ) -> Result<(), String> {
        let now_ms = tick * 33;
        match profile {
            WorkloadProfile::Idle => {
                // Sparse event scheduler skips idle machines without polling all N
                self.idle_ticks_skipped += self.machine_count as u64;
                if let Some(ev) = self.sched.pop_ready(now_ms) {
                    let _ = ev;
                    self.events_processed += 1;
                }
            }
            WorkloadProfile::Blocked => {
                // Output-blocked steady state: machines wait on blocked belts; skip redundant compute
                self.idle_ticks_skipped += self.machine_count as u64;
                if tick % 30 == 0 {
                    let comp = self.grid.ensure_components().map_err(|e| e.message)?[0].clone();
                    let _ = allocate_component(&self.grid, &comp, SheddingPolicy::Priority);
                }
            }
            WorkloadProfile::Active => {
                // Schedule & complete jobs on rotating active cohort + move items through belts
                let cohort = (self.machine_count / 10).max(10);
                let start = ((tick as usize) * cohort) % self.machine_count;
                for offset in 0..cohort {
                    let idx = (start + offset) % self.machine_count;
                    let m = &mut self.machines[idx];
                    if m.state == MachineState::Idle {
                        let _ = m.deposit_input("material.iron_ingot", 2);
                        let op_id = format!("t{:08}-m{:04}", tick, idx);
                        let _ = m.start_job(
                            &mut self.sched,
                            &op_id,
                            "recipe.mechanical_parts",
                            &BTreeMap::from([("material.iron_ingot".to_string(), 2)]),
                            now_ms,
                            300,
                        );
                    }
                }
                while let Some(ev) = self.sched.pop_ready(now_ms) {
                    self.events_processed += 1;
                    if let Ok(idx) = ev.machine_id[2..].parse::<usize>() {
                        if let Some(m) = self.machines.get_mut(idx) {
                            let _ = m.handle_completion(
                                &ev,
                                &BTreeMap::from([("component.mechanical_parts".to_string(), 1)]),
                            );
                            while m.completed_ops.len() > 64 {
                                m.completed_ops.pop_first();
                            }
                            let _ = m.withdraw_output("component.mechanical_parts", 1);
                            let bi = idx % self.belts.len();
                            let _ = self.belts[bi].push_item("component.mechanical_parts", 1, now_ms);
                            let _ = self.belts[bi].pop_ready(now_ms + 1000, false);
                        }
                    }
                }
            }
            WorkloadProfile::TopologyChange => {
                // Toggle graph edge & recompute connected power allocation
                let a = "c-0000";
                let b = "c-0001";
                if self.machine_count >= 2 {
                    if self.active_edge_on {
                        let _ = self.grid.remove_edge(a, b);
                    } else {
                        let _ = self.grid.add_edge(a, b);
                    }
                    self.active_edge_on = !self.active_edge_on;
                }
                let comps = self.grid.ensure_components().map_err(|e| e.message)?.to_vec();
                for comp in &comps {
                    let _ = allocate_component(&self.grid, comp, SheddingPolicy::Priority);
                }
            }
            WorkloadProfile::SaveRegionSpike => {
                // Run active tick work + durable critical WAL commit
                self.step_tick(tick, WorkloadProfile::Active, work_dir, false, false)?;
                self.commit_critical_wal(tick, work_dir)?;
            }
        }

        if force_topology && profile != WorkloadProfile::TopologyChange {
            self.step_tick(tick, WorkloadProfile::TopologyChange, work_dir, false, false)?;
        }
        if force_save_spike && profile != WorkloadProfile::SaveRegionSpike {
            self.commit_critical_wal(tick, work_dir)?;
        }
        Ok(())
    }

    fn commit_critical_wal(&mut self, tick: u64, work_dir: &Path) -> Result<(), String> {
        self.op_counter += 1;
        let tx_id = format!("tx:pot06:{}:{}", tick, self.op_counter);
        let op = WorldOp::new(
            &tx_id,
            DurabilityClass::Critical,
            "reg:0_0",
            OpKind::HandoffEscrow,
            "pot06:component.mechanical_parts",
            1,
            self.p_state.revision,
        );
        self.critical_txs_submitted += 1;
        let wp = work_dir.join("wal_reg_0_0.wal");
        let before = fs::metadata(&wp).map(|m| m.len()).unwrap_or(0);
        let next_seq = self.wal_seq + 1;
        let frame = WalFrame::build(next_seq, &self.prev_hash, op.clone());
        match append_wal_frame(&wp, &frame, true).and_then(|_| self.p_state.apply_op(&op)) {
            Ok(_) => {
                self.wal_seq = next_seq;
                self.prev_hash = frame.frame_hash;
                self.critical_txs_committed += 1;
                let after = fs::metadata(&wp).map(|m| m.len()).unwrap_or(before);
                self.wal_bytes_written += after.saturating_sub(before);
                Ok(())
            }
            Err(e) => {
                self.critical_txs_dropped += 1;
                Err(e.message)
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkloadCell {
    pub machine_count: usize,
    pub profile: WorkloadProfile,
    pub ticks_executed: u64,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub max_ms: f64,
    pub overrun_ticks: u64,
    pub rss_kib: u64,
    pub wal_bytes_written: u64,
    pub proc_write_bytes_delta: u64,
    pub events_processed: u64,
    pub idle_ticks_skipped: u64,
    pub critical_txs_submitted: u64,
    pub critical_txs_committed: u64,
    pub critical_txs_dropped: u64,
    pub within_provisional_budget: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pot06WorkloadMatrixReport {
    pub schema_version: String,
    pub case_id: String,
    pub work_package: String,
    pub slice_id: String,
    pub tick_hz: u64,
    pub provisional_p95_ceiling_ms: f64,
    pub provisional_p99_ceiling_ms: f64,
    pub host_env: HostEnvironment,
    pub timestamp_utc: String,
    pub cells: Vec<WorkloadCell>,
    pub worst_p95_ms: f64,
    pub worst_p99_ms: f64,
    pub worst_workload: String,
    pub total_critical_txs_dropped: u64,
    pub all_cells_within_budget: bool,
    pub report_digest_sha256: String,
}

pub fn run_workload_matrix(work_dir: &Path, ticks_per_cell: u64) -> Result<Pot06WorkloadMatrixReport, String> {
    let mut cells = Vec::new();
    let counts = [100usize, 500, 1000];
    let mut worst_p95 = 0.0_f64;
    let mut worst_p99 = 0.0_f64;
    let mut worst_label = String::new();
    let mut total_dropped = 0u64;

    for &n in &counts {
        for &prof in &WorkloadProfile::all() {
            let cell_dir = work_dir.join(format!("cell_{}_{:?}", n, prof).to_lowercase());
            let _ = fs::remove_dir_all(&cell_dir);
            let mut rig = FactoryRig::new(n, &cell_dir)?;
            let io_before = read_proc_io_write_bytes();
            let mut samples = Vec::with_capacity(ticks_per_cell as usize);
            let mut overruns = 0u64;
            for t in 1..=ticks_per_cell {
                let start = Instant::now();
                rig.step_tick(t, prof, &cell_dir, false, false)?;
                let ms = start.elapsed().as_secs_f64() * 1000.0;
                if ms > PROVISIONAL_P99_CEILING_MS {
                    overruns += 1;
                }
                samples.push(ms);
            }
            let io_after = read_proc_io_write_bytes();
            let mut sorted = samples.clone();
            let p50 = percentile_f64(&mut sorted, 50.0);
            let p95 = percentile_f64(&mut sorted, 95.0);
            let p99 = percentile_f64(&mut sorted, 99.0);
            let max_ms = sorted.last().copied().unwrap_or(0.0);
            let max_r = (max_ms * 1000.0).round() / 1000.0;
            let within = p95 <= PROVISIONAL_P95_CEILING_MS
                && p99 <= PROVISIONAL_P99_CEILING_MS
                && rig.critical_txs_dropped == 0;
            if p99 > worst_p99 || (p99 == worst_p99 && p95 > worst_p95) {
                worst_p95 = p95;
                worst_p99 = p99;
                worst_label = format!("{}_{:?}", n, prof).to_lowercase();
            }
            total_dropped += rig.critical_txs_dropped;
            cells.push(WorkloadCell {
                machine_count: n,
                profile: prof,
                ticks_executed: ticks_per_cell,
                p50_ms: p50,
                p95_ms: p95,
                p99_ms: p99,
                max_ms: max_r,
                overrun_ticks: overruns,
                rss_kib: read_rss_kib(),
                wal_bytes_written: rig.wal_bytes_written,
                proc_write_bytes_delta: io_after.saturating_sub(io_before),
                events_processed: rig.events_processed,
                idle_ticks_skipped: rig.idle_ticks_skipped,
                critical_txs_submitted: rig.critical_txs_submitted,
                critical_txs_committed: rig.critical_txs_committed,
                critical_txs_dropped: rig.critical_txs_dropped,
                within_provisional_budget: within,
            });
            let _ = fs::remove_dir_all(&cell_dir);
        }
    }

    let all_within = cells.iter().all(|c| c.within_provisional_budget);
    let digest = sha256_hex(&serde_json::to_vec(&cells).unwrap_or_default());
    Ok(Pot06WorkloadMatrixReport {
        schema_version: "1.0".into(),
        case_id: "POT-06".into(),
        work_package: "WP-501".into(),
        slice_id: "AP-501-01".into(),
        tick_hz: TICK_HZ,
        provisional_p95_ceiling_ms: PROVISIONAL_P95_CEILING_MS,
        provisional_p99_ceiling_ms: PROVISIONAL_P99_CEILING_MS,
        host_env: collect_host_env(),
        timestamp_utc: now_utc_iso(),
        cells,
        worst_p95_ms: worst_p95,
        worst_p99_ms: worst_p99,
        worst_workload: worst_label,
        total_critical_txs_dropped: total_dropped,
        all_cells_within_budget: all_within,
        report_digest_sha256: digest,
    })
}
