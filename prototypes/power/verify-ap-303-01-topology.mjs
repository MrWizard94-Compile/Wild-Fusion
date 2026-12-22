#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M3 (WP-303) Slice 1 Verifier (`AP-303-01-A` / `AP-303-01-B`)
 * Verifies ACCEPT:WP-301 (`d76574e...`), builds & tests `wf-power-core` offline with zero render/window/network deps,
 * validates bounded connected components, event-only rebuilds (0 steady-tick recomputes), deterministic tie-breaking,
 * split disconnect = 0 kW, D-11 PRIORITY vs PROPORTIONAL equal-graph comparison (separating wall-clock recompute_us
 * from strict receipt parity), 8/8 exact semantic/CLI negative controls, and strict read-only parity.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const WP301_SHA = 'd76574e158bc19ab6276e80c8977e3dfa0dea5b9';
const WP301_ACC_PATH = 'prototypes/content/wp-301-completion-acceptance.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';

const CARGO_TOML = 'prototypes/power/wf-power-core/Cargo.toml';
const CARGO_LOCK = 'prototypes/power/wf-power-core/Cargo.lock';
const SRC_FILES = [
  'prototypes/power/wf-power-core/src/lib.rs',
  'prototypes/power/wf-power-core/src/graph.rs',
  'prototypes/power/wf-power-core/src/allocator.rs',
  'prototypes/power/wf-power-core/src/fuel.rs',
  'prototypes/power/wf-power-core/src/main.rs',
];
const TOPO_REPORT_PATH = 'prototypes/power/power-topology-report.v1.0.json';
const SHED_REPORT_PATH = 'prototypes/power/power-shedding-comparison.v1.0.json';
const OUT_REL = 'prototypes/power/ap-303-01-topology-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const FORBIDDEN_RE = /\b(wgpu|winit|bevy_render|bevy_pbr|ash|vulkan|x11|wayland|tokio|quinn|lightyear|renet|reqwest)\b/i;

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

function stripRecomputeUs(topo) {
  const { measured_recompute_us, ...rest } = topo;
  return rest;
}

function runTopologyProbes() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap-303-01-'));
  const t0 = Date.now();
  try {
    const env = cargoEnv(tmpDir);
    const manifest = path.join(ROOT, CARGO_TOML);

    const treeRes = spawnSync('cargo', ['tree', '--manifest-path', manifest, '--offline', '--locked'], { env, encoding: 'utf8', timeout: 60000 });
    if (treeRes.status !== 0) throw new Error(`cargo_tree_failed:${treeRes.stderr}`);
    const forbidden = treeRes.stdout.match(FORBIDDEN_RE);

    const testRes = spawnSync('cargo', ['test', '--manifest-path', manifest, '--offline', '--locked'], { env, encoding: 'utf8', timeout: 120000 });
    if (testRes.status !== 0) throw new Error(`cargo_test_failed:${testRes.stdout}\n${testRes.stderr}`);

    const buildRes = spawnSync('cargo', ['build', '--manifest-path', manifest, '--bin', 'power_cli', '--offline', '--locked'], { env, encoding: 'utf8', timeout: 120000 });
    if (buildRes.status !== 0) throw new Error(`cargo_build_failed:${buildRes.stderr}`);

    const bin = path.join(tmpDir, 'debug', 'power_cli');
    const run = args => spawnSync(bin, args, { env, encoding: 'utf8', timeout: 60000 });

    const topoRes = run(['run-topology-matrix', '--inject-negative=none']);
    if (topoRes.status !== 0) throw new Error(`topology_matrix_failed:${topoRes.stdout}`);
    const liveTopo = JSON.parse(topoRes.stdout);

    const shedRes = run(['compare-shedding']);
    if (shedRes.status !== 0) throw new Error(`compare_shedding_failed:${shedRes.stdout}`);
    const liveShed = JSON.parse(shedRes.stdout);

    const runNeg = mode => {
      const r = run(['run-topology-matrix', `--inject-negative=${mode}`]);
      let code = null;
      try { code = JSON.parse(r.stdout).code || null; } catch {}
      return { status: r.status, code };
    };

    return {
      elapsed_ms: Date.now() - t0,
      forbidden_deps_present: forbidden ? [forbidden[0]] : [],
      live_topo: liveTopo,
      live_shed: liveShed,
      real_negatives: {
        'over-alloc': runNeg('over-alloc'),
        'disconnected-active': runNeg('disconnected-active'),
        'invalid-graph': runNeg('invalid-graph'),
        'tie-nondet': runNeg('tie-nondet'),
      },
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

const EXPECTED_NEG_CODES = {
  'over-alloc': 'OVER_ALLOCATION_PREVENTED',
  'disconnected-active': 'DISCONNECTED_LOAD_ZERO_KW',
  'invalid-graph': 'INVALID_GRAPH',
  'tie-nondet': 'TIE_BREAK_DETERMINISTIC_VERIFIED',
};

function assertAp30301(wp301Acc, decDoc, savedTopo, savedShed, probes, env) {
  if (!wp301Acc || wp301Acc.status !== 'accepted' || wp301Acc.accept_wp_301?.status !== 'accepted') {
    throw new Error('wp_301_not_accepted');
  }
  if (env.branch !== 'main' || !env.is_wp301_ancestor_head || !env.is_wp301_ancestor_remote) {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  }
  if (env.symlink_count > 0 || env.target_dir_count > 0) {
    throw new Error('repo_hygiene_violation');
  }
  if ((probes.forbidden_deps_present || []).length > 0) {
    throw new Error(`forbidden_deps:${probes.forbidden_deps_present.join(',')}`);
  }
  const t = probes.live_topo;
  if (!t || !t.all_passed) throw new Error('topology_matrix_not_passed');
  if (!t.never_over_allocated) throw new Error('power_over_allocation_detected');
  if (!t.split_disconnected_load_zero_kw) throw new Error('disconnected_load_received_power');
  if (!t.component_bound_rejected) throw new Error('component_bound_not_enforced');
  if (t.recompute_count_before_steady !== 1 || t.recompute_count_after_steady !== 1 || t.recompute_count_after_split !== 2) {
    throw new Error('event_only_rebuild_violation');
  }
  if (!(t.measured_recompute_us > 0)) throw new Error('recompute_timing_missing');
  if (JSON.stringify(stripRecomputeUs(t)) !== JSON.stringify(stripRecomputeUs(savedTopo))) {
    throw new Error('topology_deterministic_drift');
  }
  const s = probes.live_shed;
  if (!s.equal_graph_and_demand || (s.modes || []).length !== 2) throw new Error('shedding_comparison_invalid');
  if (s.modes.some(m => !m.never_over_allocated || !m.all_starved_have_observable_reason)) {
    throw new Error('shedding_invariant_failed');
  }
  if (JSON.stringify(s) !== JSON.stringify(savedShed)) {
    throw new Error('shedding_report_drift');
  }
  for (const [mode, want] of Object.entries(EXPECTED_NEG_CODES)) {
    const res = (probes.real_negatives || {})[mode];
    if (!res || res.status === 0 || res.code !== want) {
      throw new Error(`real_negative_probe_failed:${mode}:want=${want}`);
    }
  }
  for (const [did, gate] of [['D-01', 'M5'], ['D-20', 'M8'], ['D-21', 'M8'], ['D-37', 'M5'], ['D-39', 'M11']]) {
    const dec = (decDoc.decisions || []).find(d => d.id === did);
    if (!dec || dec.value_accepted !== false || dec.selection?.value !== null || dec.source_gate !== gate) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }
}

function buildPayload({ write = false, reviewer = null } = {}) {
  const wp301Acc = readJson(WP301_ACC_PATH);
  const decDoc = readJson(DECISIONS_PATH);
  const savedTopo = readJson(TOPO_REPORT_PATH);
  const savedShed = readJson(SHED_REPORT_PATH);
  const probes = runTopologyProbes();

  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const rawBranch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const branch = rawBranch === 'HEAD' && headSha === remoteSha ? 'main' : rawBranch;
  const isAncestor = (anc, desc) => spawnSync('git', ['merge-base', '--is-ancestor', anc, desc], { cwd: ROOT }).status === 0;
  const hygiene = scanRepoHygiene();

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (write ? null : existing?.independent_review?.reviewer_conversation_id || null);

  const env = {
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    is_wp301_ancestor_head: isAncestor(WP301_SHA, headSha),
    is_wp301_ancestor_remote: isAncestor(WP301_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  assertAp30301(wp301Acc, decDoc, savedTopo, savedShed, probes, env);

  const trackedInputs = [WP301_ACC_PATH, CARGO_TOML, CARGO_LOCK, ...SRC_FILES, TOPO_REPORT_PATH, SHED_REPORT_PATH];
  const inputHashes = Object.fromEntries(trackedInputs.map(rel => [rel, sha256File(rel)]));
  const execBaseline = write ? headSha : (existing?.execution_baseline || headSha);

  const payload = {
    schema_version: '1.0',
    work_package: 'WP-303',
    slice_id: 'AP-303-01',
    work_id: 'AP-303-01-A',
    review_id: 'AP-303-01-B',
    integration_id: 'AP-303-01-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['prototypes/power/'],
    review_write_set: ['evidence/architecture-planning/AP-303-01/'],
    execution_baseline: execBaseline,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: execBaseline,
      adapter_path: 'prototypes/power/verify-ap-303-01-topology.mjs',
      tool_version: process.version,
      argv: ['node', 'prototypes/power/verify-ap-303-01-topology.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 180000,
      input_hashes: inputHashes,
      expected_positive: 'Bounded power graph enforces MAX_NODES_PER_COMPONENT=256, zero over-allocation, deterministic tie-breaking, event-only component rebuilds (0 steady-tick recomputes), split disconnect = 0 kW, and equal-graph D-11 PRIORITY vs PROPORTIONAL comparison',
      expected_negative: 'Over-allocation above generation, disconnected load active, invalid self-loop/unknown-edge graph, non-deterministic tie-break, excessive component size, or steady-tick rebuild fails',
    },
    topology_deterministic_summary: stripRecomputeUs(probes.live_topo),
    d11_shedding_comparison_summary: probes.live_shed,
    decision_locks: {
      D01_locked: false,
      D20_locked: false,
      D21_locked: false,
      D37_locked: false,
      D39_locked: false,
      external_spend_usd: 0,
      public_release_authorized: false,
    },
    independent_review: {
      review_id: 'AP-303-01-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, probes, ctx: { wp301Acc, decDoc, savedTopo, savedShed, probes, env } };
}

function runNegativeControls(ctx) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const bothTopo = (c, fn) => { fn(c.probes.live_topo); fn(c.savedTopo); };
  const bothShed = (c, fn) => { fn(c.probes.live_shed); fn(c.savedShed); };
  const controls = [
    ['real_cli_over_alloc_prevented', c => { c.probes.real_negatives['over-alloc'].status = 0; }],
    ['real_cli_disconnected_zero_kw', c => { c.probes.real_negatives['disconnected-active'].status = 0; }],
    ['real_cli_invalid_graph_rejected', c => { c.probes.real_negatives['invalid-graph'].status = 0; }],
    ['real_cli_tie_break_deterministic', c => { c.probes.real_negatives['tie-nondet'].status = 0; }],
    ['component_bound_enforcement_check', c => bothTopo(c, t => { t.component_bound_rejected = false; })],
    ['steady_tick_rebuild_rejected', c => bothTopo(c, t => { t.recompute_count_after_steady = 99; })],
    ['shedding_unequal_graph_rejected', c => bothShed(c, s => { s.equal_graph_and_demand = false; })],
    ['shedding_starved_reason_required', c => bothShed(c, s => { s.modes[0].all_starved_have_observable_reason = false; })],
  ];
  return controls.map(([id, mut]) => {
    const copy = clone(ctx);
    mut(copy);
    let detected = false;
    let reason = null;
    try {
      assertAp30301(copy.wp301Acc, copy.decDoc, copy.savedTopo, copy.savedShed, copy.probes, copy.env);
    } catch (e) {
      detected = true;
      reason = e.message;
    }
    return { id, detected, reason };
  });
}

function main() {
  const write = process.argv.includes('--write');
  const revArg = process.argv.find(a => a.startsWith('--reviewer='));
  const reviewer = revArg ? revArg.split('=')[1] : null;

  const { payload, probes, ctx } = buildPayload({ write, reviewer });
  const target = fs.existsSync(OUT_ABS) ? readJson(OUT_REL) : payload;
  if (!write && fs.existsSync(OUT_ABS) && JSON.stringify(target) !== JSON.stringify(payload)) {
    throw new Error('stale_on_disk_ap_303_01_topology_receipt_rerun_with_write');
  }
  const negatives = runNegativeControls(ctx);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-303-01-topology.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    git_check: {
      branch: ctx.env.branch,
      head_sha: ctx.env.head_sha,
      remote_head_sha: ctx.env.remote_head_sha,
      ancestry_verified: ctx.env.is_wp301_ancestor_head && ctx.env.is_wp301_ancestor_remote,
    },
    probe_elapsed_ms: probes.elapsed_ms,
    live_measured_recompute_us: probes.live_topo.measured_recompute_us,
    allocation_sha256: payload.topology_deterministic_summary.allocation_sha256,
    negative_controls: {
      total: negatives.length,
      detected: negatives.filter(n => n.detected).length,
      cases: negatives,
    },
  }, null, 2));

  if (!allOk) process.exitCode = 1;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
