#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M3 (WP-302) Slice 1 Verifier (`AP-302-01-A` / `AP-302-01-B`)
 * Verifies ACCEPT:WP-301 (`d76574e...`), builds & tests `wf-industry-core` offline with zero render/window/network deps,
 * validates headless Extractor/Smelter/Assembler state machine (nonzero output, cancel/replace stale guard,
 * duplicate completion idempotency, blocked output stall/resume, restart snapshot equality, conservation),
 * runs 8/8 real/semantic negative controls, checks unselected D-01/D-20/D-21/D-37/D-39, and enforces strict parity.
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
const CATALOG_PATH = 'prototypes/content/fp-catalog.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';

const CARGO_TOML = 'prototypes/industry/wf-industry-core/Cargo.toml';
const CARGO_LOCK = 'prototypes/industry/wf-industry-core/Cargo.lock';
const SRC_FILES = [
  'prototypes/industry/wf-industry-core/src/lib.rs',
  'prototypes/industry/wf-industry-core/src/scheduler.rs',
  'prototypes/industry/wf-industry-core/src/machine.rs',
  'prototypes/industry/wf-industry-core/src/belt.rs',
  'prototypes/industry/wf-industry-core/src/benchmark.rs',
  'prototypes/industry/wf-industry-core/src/main.rs',
];
const REPORT_PATH = 'prototypes/industry/batch-state-machine-report.v1.0.json';
const OUT_REL = 'prototypes/industry/ap-302-01-machines-receipt.v1.0.json';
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

function runMachineProbes() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap-302-01-'));
  const t0 = Date.now();
  try {
    const env = cargoEnv(tmpDir);
    const manifest = path.join(ROOT, CARGO_TOML);

    const treeRes = spawnSync('cargo', ['tree', '--manifest-path', manifest, '--offline', '--locked'], { env, encoding: 'utf8', timeout: 60000 });
    if (treeRes.status !== 0) throw new Error(`cargo_tree_failed:${treeRes.stderr}`);
    const forbidden = treeRes.stdout.match(FORBIDDEN_RE);

    const testRes = spawnSync('cargo', ['test', '--manifest-path', manifest, '--offline', '--locked'], { env, encoding: 'utf8', timeout: 120000 });
    if (testRes.status !== 0) throw new Error(`cargo_test_failed:${testRes.stdout}\n${testRes.stderr}`);

    const buildRes = spawnSync('cargo', ['build', '--manifest-path', manifest, '--bin', 'industry_cli', '--offline', '--locked'], { env, encoding: 'utf8', timeout: 120000 });
    if (buildRes.status !== 0) throw new Error(`cargo_build_failed:${buildRes.stderr}`);

    const bin = path.join(tmpDir, 'debug', 'industry_cli');
    const run = args => spawnSync(bin, args, { env, encoding: 'utf8', timeout: 60000 });

    const posRes = run(['run-machine-matrix', path.join(ROOT, CATALOG_PATH), '--inject-negative=none']);
    if (posRes.status !== 0) throw new Error(`machine_matrix_failed:${posRes.stdout}`);
    const liveReport = JSON.parse(posRes.stdout);

    const runNeg = mode => {
      const r = run(['run-machine-matrix', path.join(ROOT, CATALOG_PATH), `--inject-negative=${mode}`]);
      let code = null;
      try { code = JSON.parse(r.stdout).code || null; } catch {}
      return { status: r.status, code };
    };

    return {
      elapsed_ms: Date.now() - t0,
      forbidden_deps_present: forbidden ? [forbidden[0]] : [],
      live_report: liveReport,
      real_negatives: {
        'dup-complete': runNeg('dup-complete'),
        'stale-cancel': runNeg('stale-cancel'),
        'negative-stock': runNeg('negative-stock'),
        'unbounded-buf': runNeg('unbounded-buf'),
      },
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

const EXPECTED_NEG_CODES = {
  'dup-complete': 'DUPLICATE_COMPLETION_BLOCKED',
  'stale-cancel': 'STALE_CANCELLED_EVENT_DISCARDED',
  'negative-stock': 'NEGATIVE_STOCK_PREVENTED',
  'unbounded-buf': 'BUFFER_OVERFLOW',
};

function assertAp30201(wp301Acc, decDoc, savedReport, probes, env) {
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
  const r = probes.live_report;
  if (!r || !r.all_passed) throw new Error('machine_matrix_not_passed');
  if (!(r.chain_mechanical_parts_produced > 0)) throw new Error('zero_chain_output');
  if (r.duplicate_completions_blocked < 2) throw new Error('duplicate_completions_not_blocked');
  if (r.stale_events_discarded < 1) throw new Error('stale_events_not_discarded');
  if (!r.blocked_output_stalled || !r.blocked_output_resumed) throw new Error('blocked_output_check_failed');
  if (!r.restart_snapshot_sha256_match) throw new Error('restart_snapshot_mismatch');
  if (!r.items_conserved || r.negative_stock_errors !== 0 || !r.buffer_overflow_rejected) {
    throw new Error('machine_conservation_violation');
  }
  if (JSON.stringify(r) !== JSON.stringify(savedReport)) {
    throw new Error('batch_machine_report_drift');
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
  const savedReport = readJson(REPORT_PATH);
  const probes = runMachineProbes();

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

  assertAp30201(wp301Acc, decDoc, savedReport, probes, env);

  const trackedInputs = [WP301_ACC_PATH, CATALOG_PATH, CARGO_TOML, CARGO_LOCK, ...SRC_FILES, REPORT_PATH];
  const inputHashes = Object.fromEntries(trackedInputs.map(rel => [rel, sha256File(rel)]));
  const execBaseline = write ? headSha : (existing?.execution_baseline || headSha);

  const payload = {
    schema_version: '1.0',
    work_package: 'WP-302',
    slice_id: 'AP-302-01',
    work_id: 'AP-302-01-A',
    review_id: 'AP-302-01-B',
    integration_id: 'AP-302-01-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['prototypes/industry/'],
    review_write_set: ['evidence/architecture-planning/AP-302-01/'],
    execution_baseline: execBaseline,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: execBaseline,
      adapter_path: 'prototypes/industry/verify-ap-302-01-machines.mjs',
      tool_version: process.version,
      argv: ['node', 'prototypes/industry/verify-ap-302-01-machines.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 180000,
      input_hashes: inputHashes,
      expected_positive: 'Headless Extractor->Smelter->Assembler chain yields nonzero component.mechanical_parts, blocks duplicate completions, discards stale cancelled event revisions, stalls/resumes blocked output, matches restart snapshot bit-for-bit, and conserves all items',
      expected_negative: 'Duplicate completion, stale cancelled event, negative stock withdrawal, buffer overflow, zero output, broken restart snapshot, or conservation mismatch fails',
    },
    machine_matrix_summary: probes.live_report,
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
      review_id: 'AP-302-01-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, probes, ctx: { wp301Acc, decDoc, savedReport, probes, env } };
}

function runNegativeControls(ctx) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const both = (c, fn) => { fn(c.probes.live_report); fn(c.savedReport); };
  const controls = [
    ['real_cli_dup_complete_blocked', c => { c.probes.real_negatives['dup-complete'].status = 0; }],
    ['real_cli_stale_cancel_discarded', c => { c.probes.real_negatives['stale-cancel'].status = 0; }],
    ['real_cli_negative_stock_prevented', c => { c.probes.real_negatives['negative-stock'].status = 0; }],
    ['real_cli_buffer_overflow_rejected', c => { c.probes.real_negatives['unbounded-buf'].status = 0; }],
    ['zero_chain_output_rejected', c => both(c, r => { r.chain_mechanical_parts_produced = 0; })],
    ['blocked_output_failure_rejected', c => both(c, r => { r.blocked_output_stalled = false; })],
    ['restart_snapshot_mismatch_rejected', c => both(c, r => { r.restart_snapshot_sha256_match = false; })],
    ['conservation_violation_rejected', c => both(c, r => { r.items_conserved = false; })],
  ];
  return controls.map(([id, mut]) => {
    const copy = clone(ctx);
    mut(copy);
    let detected = false;
    let reason = null;
    try {
      assertAp30201(copy.wp301Acc, copy.decDoc, copy.savedReport, copy.probes, copy.env);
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
    throw new Error('stale_on_disk_ap_302_01_machines_receipt_rerun_with_write');
  }
  const negatives = runNegativeControls(ctx);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-302-01-machines.mjs',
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
    final_ledger_sha256: payload.machine_matrix_summary.final_ledger_sha256,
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
