#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M3 (WP-302) Slice 2 Verifier (`AP-302-02-A` / `AP-302-02-B`)
 * Validates AP-302-01 receipt + WP302_S1_SHA ancestry, builds `wf-industry-core` offline in ephemeral /tmp,
 * verifies D-04 PASSIVE vs POWERED compact belt comparison (equal geometry, non-color blockage vs shortage codes,
 * power cut, topology split & removal reconciliation, bounded queue), verifies POT-03 PASS (correctness strictly
 * separated from 100/500/1000 scaling curve; wall-clock timing kept out of strict-parity receipt fields),
 * runs 8/8 exact semantic/CLI negative controls, and enforces strict read-only receipt parity.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const WP302_S1_SHA = '046e3de4bda30ed3743bd99df5a68ba1c521000d';
const S1_RECEIPT_REL = 'prototypes/industry/ap-302-01-machines-receipt.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';

const CARGO_TOML = 'prototypes/industry/wf-industry-core/Cargo.toml';
const CARGO_LOCK = 'prototypes/industry/wf-industry-core/Cargo.lock';
const BELT_REPORT_PATH = 'prototypes/industry/belt-comparison-report.v1.0.json';
const POT03_REPORT_PATH = 'prototypes/industry/pot03-industry-benchmark.v1.0.json';
const OUT_REL = 'prototypes/industry/ap-302-02-belts-receipt.v1.0.json';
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

function stripWallClock(pot03) {
  return {
    ...pot03,
    scaling_curve: (pot03.scaling_curve || []).map(({ wall_clock_us, ...rest }) => rest),
  };
}

function runSlice2Probes() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap-302-02-'));
  const t0 = Date.now();
  try {
    const env = cargoEnv(tmpDir);
    const manifest = path.join(ROOT, CARGO_TOML);

    const treeRes = spawnSync('cargo', ['tree', '--manifest-path', manifest, '--offline', '--locked'], { env, encoding: 'utf8', timeout: 60000 });
    if (treeRes.status !== 0) throw new Error(`cargo_tree_failed:${treeRes.stderr}`);
    const forbidden = treeRes.stdout.match(FORBIDDEN_RE);

    const buildRes = spawnSync('cargo', ['build', '--manifest-path', manifest, '--bin', 'industry_cli', '--offline', '--locked'], { env, encoding: 'utf8', timeout: 120000 });
    if (buildRes.status !== 0) throw new Error(`cargo_build_failed:${buildRes.stderr}`);

    const bin = path.join(tmpDir, 'debug', 'industry_cli');
    const run = args => spawnSync(bin, args, { env, encoding: 'utf8', timeout: 60000 });

    const beltRes = run(['compare-belts', '--inject-negative=none']);
    if (beltRes.status !== 0) throw new Error(`compare_belts_failed:${beltRes.stdout}`);
    const liveBelts = JSON.parse(beltRes.stdout);

    const potRes = run(['run-pot03-benchmark']);
    if (potRes.status !== 0) throw new Error(`pot03_failed:${potRes.stdout}`);
    const livePot03 = JSON.parse(potRes.stdout);

    const runBeltNeg = mode => {
      const r = run(['compare-belts', `--inject-negative=${mode}`]);
      let code = null;
      try { code = JSON.parse(r.stdout).code || null; } catch {}
      return { status: r.status, code };
    };

    return {
      elapsed_ms: Date.now() - t0,
      forbidden_deps_present: forbidden ? [forbidden[0]] : [],
      live_belts: liveBelts,
      live_pot03: livePot03,
      neg_overflow_queue: runBeltNeg('overflow-queue'),
      neg_lost_on_remove: runBeltNeg('lost-on-remove'),
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function assertAp30202(s1Summary, decDoc, savedBelts, savedPot03, probes, env) {
  if (!s1Summary || s1Summary.status !== 'independently_reviewed') {
    throw new Error('ap_302_01_not_independently_reviewed');
  }
  if (env.branch !== 'main' || !env.is_s1_ancestor_head || !env.is_s1_ancestor_remote) {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  }
  if (env.symlink_count > 0 || env.target_dir_count > 0) {
    throw new Error('repo_hygiene_violation');
  }
  if ((probes.forbidden_deps_present || []).length > 0) {
    throw new Error(`forbidden_deps:${probes.forbidden_deps_present.join(',')}`);
  }
  const b = probes.live_belts;
  if (!b.geometry_equal) throw new Error('belt_geometry_not_equal');
  if (!b.all_conserved) throw new Error('belt_conservation_failed');
  if ((b.modes || []).length !== 2) throw new Error('belt_modes_count_mismatch');
  for (const m of b.modes) {
    if (!m.non_color_distinct) throw new Error(`belt_non_color_status_not_distinct:${m.family_id}`);
    if (!m.bounded_overflow_rejected) throw new Error(`belt_overflow_not_rejected:${m.family_id}`);
    if (!m.split_preserved_all_items || !m.conserved) throw new Error(`belt_split_or_conservation_failed:${m.family_id}`);
  }
  if (JSON.stringify(b) !== JSON.stringify(savedBelts)) {
    throw new Error('belt_report_drift');
  }
  const p = probes.live_pot03;
  if (p.verdict !== 'PASS' || p.correctness_and_benchmark_strictly_separated !== true) {
    throw new Error('pot03_verdict_or_separation_failed');
  }
  if (!p.correctness?.items_conserved || p.correctness?.negative_stock_count !== 0 || p.correctness?.duplicate_completions_blocked !== 20 || p.correctness?.stale_events_discarded !== 20) {
    throw new Error('pot03_correctness_invariant_failed');
  }
  const curve = p.scaling_curve || [];
  if (curve.length !== 6) throw new Error('pot03_scaling_curve_incomplete');
  for (const n of [100, 500, 1000]) {
    const active = curve.find(x => x.logical_machines === n && x.profile === 'all_active');
    const idle = curve.find(x => x.logical_machines === n && x.profile === '90pct_idle_10pct_active');
    if (!active || !idle || idle.idle_machine_ticks_skipped !== idle.idle_machines * idle.ticks_simulated) {
      throw new Error(`pot03_idle_skip_failed:${n}`);
    }
    if (!(idle.events_processed < active.events_processed)) {
      throw new Error(`pot03_idle_not_sparser_than_active:${n}`);
    }
    if (!(active.wall_clock_us > 0) || !(idle.wall_clock_us > 0)) {
      throw new Error(`pot03_wall_clock_missing:${n}`);
    }
  }
  if (JSON.stringify(stripWallClock(p)) !== JSON.stringify(stripWallClock(savedPot03))) {
    throw new Error('pot03_deterministic_fields_drift');
  }
  if (probes.neg_overflow_queue.status === 0 || probes.neg_overflow_queue.code !== 'BELT_BUFFER_FULL') {
    throw new Error('real_cli_overflow_queue_not_rejected');
  }
  if (probes.neg_lost_on_remove.status === 0 || probes.neg_lost_on_remove.code !== 'REMOVAL_RECONCILIATION_VERIFIED') {
    throw new Error('real_cli_removal_reconciliation_failed');
  }
  for (const [did, gate] of [['D-01', 'M5'], ['D-20', 'M8'], ['D-21', 'M8'], ['D-37', 'M5'], ['D-39', 'M11']]) {
    const dec = (decDoc.decisions || []).find(d => d.id === did);
    if (!dec || dec.value_accepted !== false || dec.selection?.value !== null || dec.source_gate !== gate) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }
}

function buildPayload({ write = false, reviewer = null } = {}) {
  const s1Receipt = readJson(S1_RECEIPT_REL);
  const s1Summary = validateSliceReceipt(s1Receipt, { root: ROOT });
  const decDoc = readJson(DECISIONS_PATH);
  const savedBelts = readJson(BELT_REPORT_PATH);
  const savedPot03 = readJson(POT03_REPORT_PATH);
  const probes = runSlice2Probes();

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
    is_s1_ancestor_head: isAncestor(WP302_S1_SHA, headSha),
    is_s1_ancestor_remote: isAncestor(WP302_S1_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  assertAp30202(s1Summary, decDoc, savedBelts, savedPot03, probes, env);

  const trackedInputs = [S1_RECEIPT_REL, CARGO_TOML, CARGO_LOCK, BELT_REPORT_PATH, POT03_REPORT_PATH];
  const inputHashes = Object.fromEntries(trackedInputs.map(rel => [rel, sha256File(rel)]));
  const execBaseline = write ? headSha : (existing?.execution_baseline || headSha);

  const payload = {
    schema_version: '1.0',
    work_package: 'WP-302',
    slice_id: 'AP-302-02',
    work_id: 'AP-302-02-A',
    review_id: 'AP-302-02-B',
    integration_id: 'AP-302-02-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['prototypes/industry/'],
    review_write_set: ['evidence/architecture-planning/AP-302-02/'],
    execution_baseline: execBaseline,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: execBaseline,
      adapter_path: 'prototypes/industry/verify-ap-302-02-belts.mjs',
      tool_version: process.version,
      argv: ['node', 'prototypes/industry/verify-ap-302-02-belts.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 180000,
      input_hashes: inputHashes,
      expected_positive: 'Equal-geometry PASSIVE vs POWERED compact belts conserve items across blockage, power cut, split, and removal with distinct non-color status codes; POT-03 PASS separates deterministic correctness from 100/500/1000 scaling curve with idle machines skipping per-tick work',
      expected_negative: 'Belt queue overflow, lost items on removal, unequal geometry, missing non-color status distinction, broken conservation, idle machines doing full work, or merged correctness/benchmark fails',
    },
    mandatory_cases: {
      'POT-03': {
        verdict: probes.live_pot03.verdict,
        owner_wp: 'WP-302',
        gate: 'M3',
        correctness_and_benchmark_strictly_separated: true,
        deterministic_ledger_sha256: probes.live_pot03.correctness.deterministic_ledger_sha256,
      },
    },
    d04_belt_comparison_summary: probes.live_belts,
    pot03_deterministic_summary: stripWallClock(probes.live_pot03),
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
      review_id: 'AP-302-02-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, probes, ctx: { s1Summary, decDoc, savedBelts, savedPot03, probes, env } };
}

function runNegativeControls(ctx) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const bothBelts = (c, fn) => { fn(c.probes.live_belts); fn(c.savedBelts); };
  const bothPot = (c, fn) => { fn(c.probes.live_pot03); fn(c.savedPot03); };
  const controls = [
    ['real_cli_overflow_queue_rejected', c => { c.probes.neg_overflow_queue.status = 0; }],
    ['real_cli_lost_on_remove_rejected', c => { c.probes.neg_lost_on_remove.status = 0; }],
    ['unequal_belt_geometry_rejected', c => bothBelts(c, b => { b.geometry_equal = false; })],
    ['belt_conservation_failure_rejected', c => bothBelts(c, b => { b.all_conserved = false; })],
    ['belt_non_color_indistinct_rejected', c => bothBelts(c, b => { b.modes[0].non_color_distinct = false; })],
    ['pot03_merged_bench_correctness_rejected', c => bothPot(c, p => { p.correctness_and_benchmark_strictly_separated = false; })],
    ['pot03_idle_not_skipped_rejected', c => bothPot(c, p => { p.scaling_curve.find(x => x.logical_machines === 1000 && x.profile === '90pct_idle_10pct_active').idle_machine_ticks_skipped = 0; })],
    ['pot03_correctness_conservation_rejected', c => bothPot(c, p => { p.correctness.items_conserved = false; })],
  ];
  return controls.map(([id, mut]) => {
    const copy = clone(ctx);
    mut(copy);
    let detected = false;
    let reason = null;
    try {
      assertAp30202(copy.s1Summary, copy.decDoc, copy.savedBelts, copy.savedPot03, copy.probes, copy.env);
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
    throw new Error('stale_on_disk_ap_302_02_belts_receipt_rerun_with_write');
  }
  const negatives = runNegativeControls(ctx);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-302-02-belts.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    pot03_verdict: payload.mandatory_cases['POT-03'].verdict,
    git_check: {
      branch: ctx.env.branch,
      head_sha: ctx.env.head_sha,
      remote_head_sha: ctx.env.remote_head_sha,
      ancestry_verified: ctx.env.is_s1_ancestor_head && ctx.env.is_s1_ancestor_remote,
    },
    probe_elapsed_ms: probes.elapsed_ms,
    live_wall_clock_us_1000_active_vs_idle: [
      probes.live_pot03.scaling_curve.find(x => x.logical_machines === 1000 && x.profile === 'all_active').wall_clock_us,
      probes.live_pot03.scaling_curve.find(x => x.logical_machines === 1000 && x.profile === '90pct_idle_10pct_active').wall_clock_us,
    ],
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
