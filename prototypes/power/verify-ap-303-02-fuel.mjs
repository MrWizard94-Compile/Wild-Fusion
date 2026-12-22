#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M3 (WP-303) Slice 2 Verifier (`AP-303-02-A` / `AP-303-02-B`)
 * Validates AP-303-01 receipt + WP303_S1_SHA ancestry, builds `wf-power-core` offline in ephemeral /tmp,
 * verifies fixed-point integer fuel accounting (600,000,000 mJ/coal debited once), 10 kW 2+4+4 admission,
 * 14 kW overload handling under PRIORITY & PROPORTIONAL, mid-burn restart SHA-256 exact match,
 * zero free energy after depletion, 8/8 exact semantic/CLI negative controls, and strict parity.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const WP303_S1_SHA = 'e2ba3224158667c962aca572642d33452948ac83';
const S1_RECEIPT_REL = 'prototypes/power/ap-303-01-topology-receipt.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';

const CARGO_TOML = 'prototypes/power/wf-power-core/Cargo.toml';
const CARGO_LOCK = 'prototypes/power/wf-power-core/Cargo.lock';
const FUEL_REPORT_PATH = 'prototypes/power/power-fuel-and-interruption-report.v1.0.json';
const OUT_REL = 'prototypes/power/ap-303-02-fuel-receipt.v1.0.json';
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

function runFuelProbes() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap-303-02-'));
  const t0 = Date.now();
  try {
    const env = cargoEnv(tmpDir);
    const manifest = path.join(ROOT, CARGO_TOML);

    const treeRes = spawnSync('cargo', ['tree', '--manifest-path', manifest, '--offline', '--locked'], { env, encoding: 'utf8', timeout: 60000 });
    if (treeRes.status !== 0) throw new Error(`cargo_tree_failed:${treeRes.stderr}`);
    const forbidden = treeRes.stdout.match(FORBIDDEN_RE);

    const buildRes = spawnSync('cargo', ['build', '--manifest-path', manifest, '--bin', 'power_cli', '--offline', '--locked'], { env, encoding: 'utf8', timeout: 120000 });
    if (buildRes.status !== 0) throw new Error(`cargo_build_failed:${buildRes.stderr}`);

    const bin = path.join(tmpDir, 'debug', 'power_cli');
    const run = args => spawnSync(bin, args, { env, encoding: 'utf8', timeout: 60000 });

    const posRes = run(['run-fuel-matrix', '--inject-negative=none']);
    if (posRes.status !== 0) throw new Error(`fuel_matrix_failed:${posRes.stdout}`);
    const liveFuel = JSON.parse(posRes.stdout);

    const runNeg = mode => {
      const r = run(['run-fuel-matrix', `--inject-negative=${mode}`]);
      let code = null;
      try { code = JSON.parse(r.stdout).code || null; } catch {}
      return { status: r.status, code };
    };

    return {
      elapsed_ms: Date.now() - t0,
      forbidden_deps_present: forbidden ? [forbidden[0]] : [],
      live_fuel: liveFuel,
      real_negatives: {
        'double-debit': runNeg('double-debit'),
        'free-restart': runNeg('free-restart'),
        'energy-overflow': runNeg('energy-overflow'),
      },
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

const EXPECTED_NEG_CODES = {
  'double-debit': 'DOUBLE_FUEL_DEBIT_PREVENTED',
  'free-restart': 'FREE_RESTART_PREVENTED',
  'energy-overflow': 'ENERGY_OVERFLOW',
};

function assertAp30302(s1Summary, decDoc, savedFuel, probes, env) {
  if (!s1Summary || s1Summary.status !== 'independently_reviewed') {
    throw new Error('ap_303_01_not_independently_reviewed');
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
  const f = probes.live_fuel;
  if (!f || !f.all_passed) throw new Error('fuel_matrix_not_passed');
  if (f.coal_energy_mj_per_unit !== '600000000') throw new Error('coal_energy_constant_mismatch');
  if (!f.admitted_10kw_2_4_4_ok) throw new Error('ten_kw_2_4_4_admission_failed');
  if (!f.overload_priority_ok) throw new Error('overload_priority_failed');
  if (!f.overload_proportional_ok) throw new Error('overload_proportional_failed');
  if (!f.double_debit_prevented) throw new Error('double_debit_guard_failed');
  if (!f.restart_exact_sha256_match) throw new Error('restart_sha256_mismatch');
  if (!f.zero_free_energy_after_depletion) throw new Error('free_energy_detected');
  if ((f.cases || []).length !== 4 || f.cases.some(c => !c.conserved)) {
    throw new Error('fuel_case_conservation_failed');
  }
  if (JSON.stringify(f) !== JSON.stringify(savedFuel)) {
    throw new Error('fuel_report_drift');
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
  const s1Receipt = readJson(S1_RECEIPT_REL);
  const s1Summary = validateSliceReceipt(s1Receipt, { root: ROOT });
  const decDoc = readJson(DECISIONS_PATH);
  const savedFuel = readJson(FUEL_REPORT_PATH);
  const probes = runFuelProbes();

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
    is_s1_ancestor_head: isAncestor(WP303_S1_SHA, headSha),
    is_s1_ancestor_remote: isAncestor(WP303_S1_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  assertAp30302(s1Summary, decDoc, savedFuel, probes, env);

  const trackedInputs = [S1_RECEIPT_REL, CARGO_TOML, CARGO_LOCK, FUEL_REPORT_PATH];
  const inputHashes = Object.fromEntries(trackedInputs.map(rel => [rel, sha256File(rel)]));
  const execBaseline = write ? headSha : (existing?.execution_baseline || headSha);

  const payload = {
    schema_version: '1.0',
    work_package: 'WP-303',
    slice_id: 'AP-303-02',
    work_id: 'AP-303-02-A',
    review_id: 'AP-303-02-B',
    integration_id: 'AP-303-02-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['prototypes/power/'],
    review_write_set: ['evidence/architecture-planning/AP-303-02/'],
    execution_baseline: execBaseline,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: execBaseline,
      adapter_path: 'prototypes/power/verify-ap-303-02-fuel.mjs',
      tool_version: process.version,
      argv: ['node', 'prototypes/power/verify-ap-303-02-fuel.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 180000,
      input_hashes: inputHashes,
      expected_positive: 'Fixed-point u64/u128 fuel ledger (600,000,000 mJ/coal) admits 10 kW 2+4+4 loads simultaneously, handles 14 kW overload under PRIORITY & PROPORTIONAL, debits interval coal once, conserves fuel remainder & job progress bit-for-bit across restart, and delivers zero free energy when depleted',
      expected_negative: 'Double fuel debit, free restart cycle, energy overflow, failed 2+4+4 admission, broken overload handling, or free energy after depletion fails',
    },
    fuel_matrix_summary: probes.live_fuel,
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
      review_id: 'AP-303-02-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, probes, ctx: { s1Summary, decDoc, savedFuel, probes, env } };
}

function runNegativeControls(ctx) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const both = (c, fn) => { fn(c.probes.live_fuel); fn(c.savedFuel); };
  const controls = [
    ['real_cli_double_debit_prevented', c => { c.probes.real_negatives['double-debit'].status = 0; }],
    ['real_cli_free_restart_prevented', c => { c.probes.real_negatives['free-restart'].status = 0; }],
    ['real_cli_energy_overflow_rejected', c => { c.probes.real_negatives['energy-overflow'].status = 0; }],
    ['ten_kw_2_4_4_admission_check', c => both(c, f => { f.admitted_10kw_2_4_4_ok = false; })],
    ['overload_priority_check', c => both(c, f => { f.overload_priority_ok = false; })],
    ['overload_proportional_check', c => both(c, f => { f.overload_proportional_ok = false; })],
    ['restart_sha256_match_check', c => both(c, f => { f.restart_exact_sha256_match = false; })],
    ['zero_free_energy_check', c => both(c, f => { f.zero_free_energy_after_depletion = false; })],
  ];
  return controls.map(([id, mut]) => {
    const copy = clone(ctx);
    mut(copy);
    let detected = false;
    let reason = null;
    try {
      assertAp30302(copy.s1Summary, copy.decDoc, copy.savedFuel, copy.probes, copy.env);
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
    throw new Error('stale_on_disk_ap_303_02_fuel_receipt_rerun_with_write');
  }
  const negatives = runNegativeControls(ctx);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-303-02-fuel.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    git_check: {
      branch: ctx.env.branch,
      head_sha: ctx.env.head_sha,
      remote_head_sha: ctx.env.remote_head_sha,
      ancestry_verified: ctx.env.is_s1_ancestor_head && ctx.env.is_s1_ancestor_remote,
    },
    probe_elapsed_ms: probes.elapsed_ms,
    restart_sha256: payload.fuel_matrix_summary.restart_sha256,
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
