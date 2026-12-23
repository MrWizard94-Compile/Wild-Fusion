#!/usr/bin/env node
/**
 * Wild Fusion — Milestone `M5` / `WP-501` Slice 1 Verifier (`AP-501-01-A` / `AP-501-01-B`)
 *
 * Validates:
 *  - `ACCEPT:G-M4` (`09c73e0722e50351b397860bb3b5bb2258e48861`) and `GAP-CLOSURE-M4`
 *    (`072003f8b47884664747b148bd3fed95ce830cfa`) ancestry on `main` & `origin/main` + receipts
 *  - Zero symlinks, zero committed `target/` dirs, zero `FORBIDDEN_RE` deps in `wf-perf-bench`
 *  - Offline `cargo test --locked` on `wf-perf-bench` + live `matrix` & `placement-compare` spot-checks
 *  - All 6 Wave 1 benchmark reports + non-blank PNG screenshot:
 *      1. `pot06-workload-matrix.v1.0.json` (15 cells: 100/500/1000 x 5 profiles)
 *      2. `pot06-server-soak-3x600s.v1.0.json` (60s warmup + 3x >=600s measured runs, WAL recovery verified)
 *      3. `d17-placement-comparison.v1.0.json` (`GRID`, `HYBRID`, `FREE`, undo exact)
 *      4. `gpu-bench-vm-smoke.v1.0.json` + `gpu-bench-vm-smoke.png` (MUST enforce `vm_software_rasterizer` & `hardware_gpu_verified === false`)
 *      5. `d37-cmsp-comparison.v1.0.json` (pinned CMSP commit + 3 real unit tests PASS)
 *      6. `pot06-network-comparator.v1.0.json` (strictly separates real 2/4 OS-client runs from synthetic 16/32 sweeps)
 *  - All 11 M5+ decisions remain unselected inside untouched `planning/adopted-decision-contracts.v1.0.json`
 *  - 8/8 assertion-throwing negative controls (incl. llvmpipe-as-GPU, <600s soak, synthetic-as-real, dropped critical tx, premature D-01 lock)
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const GM4_SHA = '09c73e0722e50351b397860bb3b5bb2258e48861';
const GAP_CLOSURE_SHA = '072003f8b47884664747b148bd3fed95ce830cfa';
const GM4_ACC = 'evidence/gates/M4/g-m4-completion-acceptance.v1.0.json';
const GAP_RECEIPT = 'production/hardening/gap-closure-receipt.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';

const BENCH_DIR = 'prototypes/benchmarks';
const PERF_TOML = `${BENCH_DIR}/wf-perf-bench/Cargo.toml`;
const PERF_LOCK = `${BENCH_DIR}/wf-perf-bench/Cargo.lock`;
const GPU_TOML = `${BENCH_DIR}/wf-gpu-bench/Cargo.toml`;
const GPU_LOCK = `${BENCH_DIR}/wf-gpu-bench/Cargo.lock`;

const REPORT_MATRIX = `${BENCH_DIR}/pot06-workload-matrix.v1.0.json`;
const REPORT_SOAK = `${BENCH_DIR}/pot06-server-soak-3x600s.v1.0.json`;
const REPORT_D17 = `${BENCH_DIR}/d17-placement-comparison.v1.0.json`;
const REPORT_GPU_SMOKE = `${BENCH_DIR}/gpu-bench-vm-smoke.v1.0.json`;
const PNG_GPU_SMOKE = `${BENCH_DIR}/gpu-bench-vm-smoke.png`;
const REPORT_D37 = `${BENCH_DIR}/d37-cmsp-comparison.v1.0.json`;
const REPORT_NET = `${BENCH_DIR}/pot06-network-comparator.v1.0.json`;

const VERIFIER_REL = `${BENCH_DIR}/verify-ap-501-01-workloads.mjs`;
const OUT_REL = `${BENCH_DIR}/ap-501-01-workloads-receipt.v1.0.json`;

const TRACKED_INPUTS = [
  PERF_TOML,
  PERF_LOCK,
  `${BENCH_DIR}/wf-perf-bench/src/lib.rs`,
  `${BENCH_DIR}/wf-perf-bench/src/main.rs`,
  `${BENCH_DIR}/wf-perf-bench/src/workloads.rs`,
  `${BENCH_DIR}/wf-perf-bench/src/soak.rs`,
  `${BENCH_DIR}/wf-perf-bench/src/placement.rs`,
  GPU_TOML,
  GPU_LOCK,
  `${BENCH_DIR}/wf-gpu-bench/src/main.rs`,
  `${BENCH_DIR}/run-workstation-gpu-bench.mjs`,
  `${BENCH_DIR}/run-d37-cmsp-probe.mjs`,
  `${BENCH_DIR}/run-pot06-network-comparator.mjs`,
  REPORT_MATRIX,
  REPORT_SOAK,
  REPORT_D17,
  REPORT_GPU_SMOKE,
  PNG_GPU_SMOKE,
  REPORT_D37,
  REPORT_NET,
  VERIFIER_REL,
];

const FORBIDDEN_RE = /\b(wgpu|winit|bevy_render|bevy_pbr|ash|vulkan|x11|wayland|tokio|quinn|lightyear|renet|reqwest)\b/i;

const UNSELECTED_DECISIONS = [
  ['D-01', 'M5'],
  ['D-17', 'M5'],
  ['D-33', 'M5/M9'],
  ['D-37', 'M5'],
  ['D-41', 'M5/M10'],
  ['D-15', 'M10'],
  ['D-25', 'M7'],
  ['D-20', 'M8'],
  ['D-21', 'M8'],
  ['D-32', 'M6+'],
  ['D-39', 'M11'],
];

const readJson = rel => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const readJsonIf = rel => (fs.existsSync(path.join(ROOT, rel)) ? readJson(rel) : null);
const sha256File = rel => createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');

function gitArgv(args, cwd = ROOT) {
  return execFileSync('git', args, { cwd, encoding: 'utf8', timeout: 15000 }).trim();
}

function cargoEnv(targetDir) {
  return {
    PATH: '/opt/nvm/current/bin:/opt/pyenv/shims:/opt/pyenv/bin:/opt/cargo/bin:/usr/local/bin:/usr/bin:/bin',
    RUSTUP_HOME: '/opt/rustup',
    CARGO_HOME: '/opt/cargo',
    CARGO_TARGET_DIR: targetDir,
    CARGO_NET_OFFLINE: 'true',
    RUSTFLAGS: '-D warnings',
    HOME: os.homedir(),
  };
}

function scanRepoHygiene() {
  const symlinks = [];
  const targetDirs = [];
  function walk(dir) {
    for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
      if (ent.name === '.git') continue;
      const full = path.join(dir, ent.name);
      if (ent.isSymbolicLink()) symlinks.push(path.relative(ROOT, full));
      else if (ent.isDirectory()) {
        if (ent.name === 'target') targetDirs.push(path.relative(ROOT, full));
        else walk(full);
      }
    }
  }
  walk(ROOT);
  return { symlinks, targetDirs };
}

function runPerfSpotChecks() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap-501-01-'));
  try {
    const env = cargoEnv(tmpDir);
    const manifest = path.join(ROOT, PERF_TOML);

    const treeRes = spawnSync('cargo', ['tree', '--manifest-path', manifest, '--offline', '--locked'], {
      env,
      encoding: 'utf8',
      timeout: 60000,
    });
    if (treeRes.status !== 0) throw new Error(`cargo_tree_failed:${treeRes.stderr}`);
    const forbidden = treeRes.stdout.match(FORBIDDEN_RE);

    const testRes = spawnSync('cargo', ['test', '--manifest-path', manifest, '--offline', '--locked'], {
      env,
      encoding: 'utf8',
      timeout: 180000,
    });
    if (testRes.status !== 0) throw new Error(`cargo_test_failed:${testRes.stdout}\n${testRes.stderr}`);

    const buildRes = spawnSync(
      'cargo',
      ['build', '--release', '--manifest-path', manifest, '--offline', '--locked'],
      { env, encoding: 'utf8', timeout: 180000 },
    );
    if (buildRes.status !== 0) throw new Error(`cargo_build_failed:${buildRes.stderr}`);

    const bin = path.join(tmpDir, 'release', 'wf-perf-bench');
    const spotMatPath = path.join(tmpDir, 'spot_matrix.json');
    const spotPlcPath = path.join(tmpDir, 'spot_plc.json');
    const mRes = spawnSync(bin, ['matrix', spotMatPath, path.join(tmpDir, 'mat_work'), '10'], {
      env,
      encoding: 'utf8',
      timeout: 60000,
    });
    if (mRes.status !== 0) throw new Error(`spot_matrix_failed:${mRes.stderr}`);
    const pRes = spawnSync(bin, ['placement-compare', spotPlcPath, '200'], {
      env,
      encoding: 'utf8',
      timeout: 60000,
    });
    if (pRes.status !== 0) throw new Error(`spot_placement_failed:${pRes.stderr}`);

    return {
      forbidden_deps_present: forbidden ? [forbidden[0]] : [],
      spot_matrix: JSON.parse(fs.readFileSync(spotMatPath, 'utf8')),
      spot_placement: JSON.parse(fs.readFileSync(spotPlcPath, 'utf8')),
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function assertAp50101(ctx) {
  const { gm4Acc, gapSummary, decDoc, spot, reports, env } = ctx;
  if (gm4Acc?.status !== 'accepted' || gm4Acc?.accept_g_m4?.status !== 'accepted') {
    throw new Error('gm4_not_accepted');
  }
  if (gapSummary?.status !== 'independently_reviewed') {
    throw new Error('gap_closure_not_reviewed');
  }
  if (env.branch !== 'main' || !env.ancestry_ok) {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  }
  if (env.symlink_count > 0 || env.target_dir_count > 0) {
    throw new Error('repo_hygiene_violation');
  }
  if ((spot.forbidden_deps_present || []).length > 0) {
    throw new Error(`forbidden_deps:${spot.forbidden_deps_present.join(',')}`);
  }
  if (spot.spot_matrix?.cells?.length !== 15 || spot.spot_matrix?.total_critical_txs_dropped !== 0) {
    throw new Error('spot_matrix_failed');
  }

  // 1. Workload matrix
  const mat = reports.matrix;
  if (mat.tick_hz !== 30 || (mat.cells || []).length !== 15 || mat.total_critical_txs_dropped !== 0 || !mat.all_cells_within_budget) {
    throw new Error('workload_matrix_invalid');
  }

  // 2. Real paced 60s warmup + 3x600s server soak
  const soak = reports.soak;
  if (soak.warmup_s < 60 || soak.warmup_elapsed_s < 59.5 || soak.measured_run_count !== 3 || (soak.runs || []).length !== 3) {
    throw new Error('soak_schedule_insufficient');
  }
  for (const r of soak.runs) {
    if (r.elapsed_s < 599.5 || r.ticks_executed !== 18000) {
      throw new Error(`soak_run_too_short:run=${r.run_index}`);
    }
    if (r.critical_txs_dropped !== 0 || !r.wal_recovery_verified) {
      throw new Error(`soak_critical_tx_or_wal_failed:run=${r.run_index}`);
    }
    if (!Array.isArray(r.per_minute) || r.per_minute.length !== 10 || !(r.per_minute[0].rss_kib > 0)) {
      throw new Error(`soak_per_minute_missing:run=${r.run_index}`);
    }
    const steadyPct = ((r.per_minute[9].rss_kib - r.per_minute[0].rss_kib) / r.per_minute[0].rss_kib) * 100;
    if (steadyPct > 10.0) {
      throw new Error(`soak_steady_rss_growth_exceeded:run=${r.run_index}:pct=${steadyPct.toFixed(2)}`);
    }
    if (r.run_index >= 2 && (typeof r.rss_growth_pct !== 'number' || r.rss_growth_pct > 10.0)) {
      throw new Error(`soak_post_warmup_rss_exceeded:run=${r.run_index}:pct=${r.rss_growth_pct}`);
    }
    if (typeof r.rss_end_kib !== 'number' || r.rss_end_kib > 65536) {
      throw new Error(`soak_rss_ceiling_exceeded:run=${r.run_index}:kib=${r.rss_end_kib}`);
    }
  }
  if (soak.worst_p95_ms > 16.67 || soak.worst_p99_ms > 33.33 || soak.total_critical_txs_dropped !== 0 || !soak.all_runs_passed) {
    throw new Error('soak_budget_or_drop_violation');
  }

  // 3. D-17 placement comparator (matches live spot check digest)
  const d17 = reports.d17;
  if (d17.decision_id !== 'D-17' || !d17.all_undo_exact || (d17.results || []).length !== 3) {
    throw new Error('d17_placement_invalid');
  }
  const spotRes = spot.spot_placement?.results || [];
  if (spotRes.length !== 3) throw new Error('d17_determinism_drift');
  for (let i = 0; i < 3; i++) {
    const a = d17.results[i];
    const b = spotRes[i];
    if (
      a.mode !== b.mode ||
      a.placed_count !== b.placed_count ||
      a.snap_hits !== b.snap_hits ||
      a.collision_rejections !== b.collision_rejections ||
      a.undo_restore_exact !== b.undo_restore_exact ||
      a.max_socket_error_mm !== b.max_socket_error_mm ||
      a.determinism_digest_sha256 !== b.determinism_digest_sha256
    ) {
      throw new Error('d17_determinism_drift');
    }
  }

  // 4. PA-03 GPU VM smoke quarantine check (MUST NOT claim hardware GPU verified!)
  const gpu = reports.gpuSmoke;
  const isCpuOrSw = /cpu/i.test(gpu.adapter?.device_type || '') || /llvmpipe|lavapipe|swiftshader|software/i.test(gpu.adapter?.name || '');
  if (isCpuOrSw && (gpu.hardware_gpu_verified !== false || gpu.renderer_class !== 'vm_software_rasterizer')) {
    throw new Error('pa03_software_rasterizer_mislabeled_as_gpu');
  }
  if (gpu.hardware_gpu_verified === true || gpu.renderer_class !== 'vm_software_rasterizer' || gpu.smoke_software_mode !== true) {
    throw new Error('gpu_smoke_quarantine_flag_invalid');
  }
  if (gpu.resolution !== '1920x1080' || (gpu.scenes || []).length !== 4 || !(reports.gpuPngBytes > 1000)) {
    throw new Error('gpu_smoke_scene_or_png_invalid');
  }

  // 5. D-37 CMSP probe
  const d37 = reports.d37;
  if (d37.decision_id !== 'D-37' || d37.cmsp_observed_head !== 'c60bb2d483738840587ca0fba80877f580516742' || d37.cmsp_facts?.provides_3d_engine_or_udp_runtime !== false) {
    throw new Error('d37_cmsp_pin_mismatch');
  }
  if ((d37.unit_test_results || []).length !== 3 || d37.unit_test_results.some(t => !t.passed)) {
    throw new Error('d37_cmsp_tests_failed');
  }

  // 6. POT-06 network comparator (strict separation of real OS clients vs synthetic sweeps)
  const net = reports.net;
  if (!net.real_and_synthetic_strictly_separated || (net.stacks || []).length !== 2) {
    throw new Error('net_comparator_separation_invalid');
  }
  for (const s of net.stacks) {
    if ((s.real_os_client_runs || []).length !== 2) throw new Error(`net_missing_real_runs:${s.stack}`);
    for (const run of s.real_os_client_runs) {
      if (run.evidence_class !== 'real_os_client_processes' || run.distinct_os_pids !== run.client_count) {
        throw new Error(`net_fake_or_collided_real_clients:${s.stack}`);
      }
    }
    if (s.synthetic_client_sweep?.evidence_class !== 'synthetic_sweep_not_real_os_clients') {
      throw new Error(`net_synthetic_mislabeled:${s.stack}`);
    }
  }

  // 7. Unselected M5+ decisions remain untouched inside planning/
  for (const [did, gate] of UNSELECTED_DECISIONS) {
    const dec = (decDoc.decisions || []).find(x => x.id === did);
    if (!dec || dec.value_accepted !== false || dec.selection?.value !== null || dec.source_gate !== gate) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }
}

function runNegativeControls(ctx) {
  const clone = v => JSON.parse(JSON.stringify(v));
  const cases = [
    {
      id: 'gap_closure_unreviewed_rejected',
      fn: () => { const c = clone(ctx); c.gapSummary.status = 'self_tested_candidate'; assertAp50101(c); },
      expect: 'gap_closure_not_reviewed',
    },
    {
      id: 'forbidden_dep_rejected',
      fn: () => { const c = clone(ctx); c.spot.forbidden_deps_present = ['tokio']; assertAp50101(c); },
      expect: 'forbidden_deps:tokio',
    },
    {
      id: 'llvmpipe_as_gpu_rejected',
      fn: () => {
        const c = clone(ctx);
        c.reports.gpuSmoke.adapter.name = 'llvmpipe';
        c.reports.gpuSmoke.hardware_gpu_verified = true;
        c.reports.gpuSmoke.renderer_class = 'hardware_discrete_or_integrated_gpu';
        assertAp50101(c);
      },
      expect: 'pa03_software_rasterizer_mislabeled_as_gpu',
    },
    {
      id: 'soak_under_600s_rejected',
      fn: () => { const c = clone(ctx); c.reports.soak.runs[1].elapsed_s = 120; assertAp50101(c); },
      expect: 'soak_run_too_short:run=2',
    },
    {
      id: 'soak_dropped_critical_tx_rejected',
      fn: () => { const c = clone(ctx); c.reports.soak.runs[0].critical_txs_dropped = 1; assertAp50101(c); },
      expect: 'soak_critical_tx_or_wal_failed:run=1',
    },
    {
      id: 'synthetic_as_real_os_client_rejected',
      fn: () => {
        const c = clone(ctx);
        c.reports.net.stacks[0].real_os_client_runs[0].distinct_os_pids = 1;
        assertAp50101(c);
      },
      expect: 'net_fake_or_collided_real_clients:LIGHTYEAR',
    },
    {
      id: 'd37_cmsp_pin_mismatch_rejected',
      fn: () => { const c = clone(ctx); c.reports.d37.cmsp_observed_head = '0000'; assertAp50101(c); },
      expect: 'd37_cmsp_pin_mismatch',
    },
    {
      id: 'premature_d01_lock_rejected',
      fn: () => {
        const c = clone(ctx);
        c.decDoc.decisions.find(x => x.id === 'D-01').value_accepted = true;
        assertAp50101(c);
      },
      expect: 'premature_decision_lock:D-01',
    },
  ];
  const results = [];
  for (const tc of cases) {
    let reason = null;
    try { tc.fn(); } catch (e) { reason = String(e.message || e); }
    if (reason !== tc.expect) {
      throw new Error(`negative_control_mismatch:${tc.id}:got=${reason}:want=${tc.expect}`);
    }
    results.push({ id: tc.id, detected: true, reason });
  }
  return { total: cases.length, detected: results.length, cases: results };
}

async function main() {
  const args = process.argv.slice(2);
  const writeMode = args.includes('--write');
  const revIdx = args.indexOf('--reviewer');
  const reviewer = revIdx >= 0 ? args[revIdx + 1] : null;

  const gm4Acc = readJson(GM4_ACC);
  const gapSummary = validateSliceReceipt(readJson(GAP_RECEIPT), { root: ROOT });
  const decDoc = readJson(DECISIONS_PATH);
  const spot = runPerfSpotChecks();
  const reports = {
    matrix: readJson(REPORT_MATRIX),
    soak: readJson(REPORT_SOAK),
    d17: readJson(REPORT_D17),
    gpuSmoke: readJson(REPORT_GPU_SMOKE),
    gpuPngBytes: fs.statSync(path.join(ROOT, PNG_GPU_SMOKE)).size,
    d37: readJson(REPORT_D37),
    net: readJson(REPORT_NET),
  };

  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const rawBranch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const branch = rawBranch === 'HEAD' && headSha === remoteSha ? 'main' : rawBranch;
  const isAncestor = (anc, desc) => spawnSync('git', ['merge-base', '--is-ancestor', anc, desc], { cwd: ROOT }).status === 0;
  const hygiene = scanRepoHygiene();

  const env = {
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    ancestry_ok:
      isAncestor(GM4_SHA, headSha) &&
      isAncestor(GAP_CLOSURE_SHA, headSha) &&
      isAncestor(GAP_CLOSURE_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  const ctx = { gm4Acc, gapSummary, decDoc, spot, reports, env };
  assertAp50101(ctx);
  const negControls = runNegativeControls(ctx);

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (writeMode ? null : existing?.independent_review?.reviewer_conversation_id || null);

  if (writeMode) {
    const inputHashes = Object.fromEntries(TRACKED_INPUTS.map(p => [p, sha256File(p)]));
    const receipt = {
      schema_version: '1.0',
      work_package: 'WP-501',
      slice_id: 'AP-501-01',
      work_id: 'AP-501-01-A',
      review_id: 'AP-501-01-B',
      integration_id: 'AP-501-01-C',
      status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      pa03_gpu_status: 'blocked_pa03_workstation_gpu',
      logical_write_set: [`${BENCH_DIR}/`],
      review_write_set: ['evidence/architecture-planning/AP-501-01/'],
      execution_baseline: GAP_CLOSURE_SHA,
      command_binding_protocol: {
        type: 'argv_no_shell_interpolation',
        pinned_execution_head: GAP_CLOSURE_SHA,
        adapter_path: VERIFIER_REL,
        tool_version: process.version,
        argv: ['node', VERIFIER_REL],
        cwd: 'Wild-Fusion',
        bounded_timeout_ms: 240000,
        input_hashes: inputHashes,
        expected_positive: 'GAP-CLOSURE-M4 valid, zero FORBIDDEN_RE in wf-perf-bench, 15-cell workload matrix + genuine 60s warmup & 3x600s soak (WAL recovery verified, 0 dropped critical txs), D-17 determinism match, PA-03 GPU VM smoke quarantined (hardware_gpu_verified=false), D-37 CMSP pinned tests 3/3 PASS, POT-06 real/synthetic network strictly separated, 11 M5+ decisions unselected, 8/8 negative controls',
        expected_negative: '8/8 injected negative controls rejected with exact semantic reason codes',
      },
      summary: {
        workload_cells: reports.matrix.cells.length,
        matrix_worst_p95_ms: reports.matrix.worst_p95_ms,
        matrix_worst_p99_ms: reports.matrix.worst_p99_ms,
        soak_runs: reports.soak.runs.length,
        soak_worst_p95_ms: reports.soak.worst_p95_ms,
        soak_worst_p99_ms: reports.soak.worst_p99_ms,
        soak_total_critical_txs_dropped: reports.soak.total_critical_txs_dropped,
        gpu_vm_smoke_renderer_class: reports.gpuSmoke.renderer_class,
        gpu_vm_smoke_hardware_verified: reports.gpuSmoke.hardware_gpu_verified,
        d37_cmsp_pin: reports.d37.cmsp_observed_head,
        negative_controls_passed: `${negControls.detected}/${negControls.total}`,
      },
      independent_review: finalReviewer
        ? {
            reviewer_conversation_id: finalReviewer,
            review_receipt_path: 'evidence/architecture-planning/AP-501-01/review-receipt.v1.0.json',
            verdict: 'independently_reviewed',
          }
        : null,
      external_spend_usd: 0,
      public_release_authorized: false,
      cap16_status: 'blocked',
    };
    fs.writeFileSync(path.join(ROOT, OUT_REL), JSON.stringify(receipt, null, 2) + '\n');
  }

  const onDisk = readJsonIf(OUT_REL);
  if (onDisk) {
    for (const [rel, expectedSha] of Object.entries(onDisk.command_binding_protocol?.input_hashes || {})) {
      const actual = sha256File(rel);
      if (actual !== expectedSha) throw new Error(`input_hash_drift:${rel}:got=${actual}:want=${expectedSha}`);
    }
  }

  console.log(JSON.stringify({
    tool: 'verify-ap-501-01-workloads.mjs',
    wrote_files: writeMode,
    status: 'PASS',
    on_disk_status: onDisk?.status || null,
    git_check: { branch: env.branch, head_sha: env.head_sha, remote_head_sha: env.remote_head_sha, ancestry_verified: env.ancestry_ok },
    soak_worst_p95_ms: reports.soak.worst_p95_ms,
    soak_worst_p99_ms: reports.soak.worst_p99_ms,
    soak_dropped: reports.soak.total_critical_txs_dropped,
    gpu_vm_smoke_verified: reports.gpuSmoke.hardware_gpu_verified,
    negative_controls: negControls,
  }, null, 2));
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch(err => { console.error(err); process.exit(1); });
}
