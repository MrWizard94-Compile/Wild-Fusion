#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M4 (WP-403) Slice 5 Verifier (`AP-403-01-A` / `AP-403-01-B`)
 * Validates ACCEPT:WP-401 & ACCEPT:WP-402 + `WP402_FINAL_SHA` ancestry, builds & tests pure-Rust offline
 * `wf-handoff-core` (zero render/window/network deps), runs live hardened authority probe (dormant
 * duplicate-load reject, unauthorized wake reject, live stale epoch e1 reject, monotonic e3>e2>e1 across
 * fresh restart, catalog mismatch reject), runs 5 REAL OS SIGKILL escrow crash recovery tests (0 orphaned,
 * 0 dupes, conserved), checks D-10 & D-25 unselected in `planning/`, 8/8 negative controls, and parity.
 */
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const WP401_SHA = '111635de3c3b34ace9aa1c227faee5569f88bf3c';
const WP402_SHA = '3325b25dd765acb3c634c601726004bc06a99e5f';
const WP401_ACC = 'prototypes/world/wp-401-completion-acceptance.v1.0.json';
const WP402_ACC = 'prototypes/persistence/wp-402-completion-acceptance.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';

const IFACE_PATH = 'prototypes/handoff/region-handoff-interface.v1.0.json';
const REPORT_PATH = 'prototypes/handoff/authority-handoff-report.v1.0.json';
const CARGO_TOML = 'prototypes/handoff/wf-handoff-core/Cargo.toml';
const CARGO_LOCK = 'prototypes/handoff/wf-handoff-core/Cargo.lock';
const SRC_FILES = [
  'prototypes/handoff/wf-handoff-core/src/lib.rs',
  'prototypes/handoff/wf-handoff-core/src/main.rs',
  'prototypes/handoff/wf-handoff-core/src/authority.rs',
  'prototypes/handoff/wf-handoff-core/src/escrow.rs',
  'prototypes/handoff/wf-handoff-core/src/dormant.rs',
];
const OUT_REL = 'prototypes/handoff/ap-403-01-handoff-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const FORBIDDEN_RE = /\b(wgpu|winit|bevy_render|bevy_pbr|ash|vulkan|x11|wayland|tokio|quinn|lightyear|renet|reqwest)\b/i;
const ESCROW_POINTS = [
  'before_prepare',
  'after_prepare_before_transit',
  'mid_in_transit',
  'after_settle_before_ack',
  'after_settle_ack',
];
const UNSELECTED_DECISIONS = [
  ['D-08', 'M4'], ['D-09', 'M4'], ['D-10', 'M4'],
  ['D-01', 'M5'], ['D-17', 'M5'], ['D-25', 'M7'],
  ['D-20', 'M8'], ['D-21', 'M8'], ['D-37', 'M5'], ['D-39', 'M11'],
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

function spawnAndSigkill(bin, argv, env) {
  return new Promise((resolve, reject) => {
    const child = spawn(bin, argv, { env, stdio: ['pipe', 'pipe', 'pipe'] });
    let stdout = '';
    let stderr = '';
    let killed = false;
    const timer = setTimeout(() => {
      if (!killed) {
        killed = true;
        child.kill('SIGKILL');
        reject(new Error(`timeout_waiting_kill_now:${argv.join(' ')}`));
      }
    }, 15000);
    child.stdout.on('data', chunk => {
      stdout += chunk.toString('utf8');
      if (!killed && stdout.includes('KILL_NOW')) {
        killed = true;
        child.kill('SIGKILL');
      }
    });
    child.stderr.on('data', chunk => { stderr += chunk.toString('utf8'); });
    child.on('close', (code, signal) => {
      clearTimeout(timer);
      if (signal !== 'SIGKILL') return reject(new Error(`expected_sigkill_got:${code}:${signal}:${stderr}`));
      resolve({ signal, stdout });
    });
  });
}

async function runHandoffProbes() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap403-01-'));
  try {
    const env = cargoEnv(tmpDir);
    const manifest = path.join(ROOT, CARGO_TOML);

    const treeRes = spawnSync('cargo', ['tree', '--manifest-path', manifest, '--offline', '--locked'], { env, encoding: 'utf8', timeout: 60000 });
    if (treeRes.status !== 0) throw new Error(`cargo_tree_failed:${treeRes.stderr}`);
    const forbidden = treeRes.stdout.match(FORBIDDEN_RE);

    const testRes = spawnSync('cargo', ['test', '--manifest-path', manifest, '--offline', '--locked'], { env, encoding: 'utf8', timeout: 120000 });
    if (testRes.status !== 0) throw new Error(`cargo_test_failed:${testRes.stdout}\n${testRes.stderr}`);

    const buildRes = spawnSync('cargo', ['build', '--release', '--manifest-path', manifest, '--bin', 'handoff_cli', '--offline', '--locked'], { env, encoding: 'utf8', timeout: 180000 });
    if (buildRes.status !== 0) throw new Error(`cargo_build_failed:${buildRes.stderr}`);

    const bin = path.join(tmpDir, 'release', 'handoff_cli');

    const authRes = spawnSync(bin, ['authority-probe', path.join(tmpDir, 'auth')], { env, encoding: 'utf8', timeout: 20000 });
    if (authRes.status !== 0) throw new Error(`authority_probe_failed:${authRes.stdout}:${authRes.stderr}`);
    const authority = JSON.parse(authRes.stdout);

    const escrowResults = [];
    for (const pt of ESCROW_POINTS) {
      const workDir = path.join(tmpDir, `escrow_${pt}`);
      const kill = await spawnAndSigkill(bin, ['crash-escrow', workDir, pt, '--block'], env);
      const r1 = spawnSync(bin, ['recover-escrow', workDir], { env, encoding: 'utf8', timeout: 15000 });
      if (r1.status !== 0) throw new Error(`recover_escrow_failed:${pt}:${r1.stdout}`);
      const rec1 = JSON.parse(r1.stdout);
      // Second recovery must be idempotent with zero double settlement
      const r2 = spawnSync(bin, ['recover-escrow', workDir], { env, encoding: 'utf8', timeout: 15000 });
      const rec2 = JSON.parse(r2.stdout);

      escrowResults.push({
        crash_point: pt,
        signal: kill.signal,
        acked: kill.stdout.includes('ACKED:tx:escrow:001'),
        final_state: rec1.final_state,
        source_qty: rec1.source_qty,
        dest_qty: rec1.dest_qty,
        escrow_qty: rec1.escrow_qty,
        conserved: rec1.conserved,
        orphaned_escrow: rec1.orphaned_escrow,
        double_settlement: rec1.double_settlement,
        idempotent_second_recover: rec1.state_sha256 === rec2.state_sha256,
        state_sha256: rec1.state_sha256,
      });
    }

    const core = {
      schema_version: '1.0',
      output_id: 'WP-403/OUT-02',
      interface_version: 'handoff-interface/v1.0',
      authority_probe: authority,
      escrow_sigkill_matrix: escrowResults,
      d25_compatibility_note: {
        status: 'unselected_until_M7',
        central_single_authority: 'Supported when both endpoints reside in one node.',
        durable_two_phase_escrow: 'Verified above across 5 real OS SIGKILL crash points (0 orphaned, 0 double settlement, 100% conserved).',
      },
    };
    const digest = createHash('sha256').update(JSON.stringify(core)).digest('hex');

    return {
      forbidden_deps_present: forbidden ? [forbidden[0]] : [],
      report: { ...core, report_digest_sha256: digest },
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function assertAp40301(wp401Acc, wp402Acc, decDoc, iface, savedReport, probes, env) {
  if (wp401Acc?.status !== 'accepted' || wp401Acc?.accept_wp_401?.status !== 'accepted') throw new Error('wp_401_not_accepted');
  if (wp402Acc?.status !== 'accepted' || wp402Acc?.accept_wp_402?.status !== 'accepted') throw new Error('wp_402_not_accepted');
  if (env.branch !== 'main' || !env.ancestry_ok) throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  if (env.symlink_count > 0 || env.target_dir_count > 0) throw new Error('repo_hygiene_violation');
  if ((probes.forbidden_deps_present || []).length > 0) throw new Error(`forbidden_render_deps:${probes.forbidden_deps_present.join(',')}`);
  if (iface?.interface_version !== 'handoff-interface/v1.0') throw new Error('incompatible_handoff_interface');

  const a = probes.report.authority_probe;
  if (!a.monotonic_across_restart || a.active_owner_count_after_handoff !== 1) {
    throw new Error('authority_epoch_or_single_owner_failed');
  }
  if (a.duplicate_dormant_load_code !== 'DUPLICATE_LOAD_REJECTED') throw new Error('dormant_dup_load_not_rejected');
  if (a.stale_live_epoch_e1_code !== 'STALE_OWNER_EPOCH') throw new Error('stale_live_epoch_not_rejected');
  if (a.unauthorized_wake_code !== 'UNAUTHORIZED_TRANSITION_MUTATION') throw new Error('unauthorized_wake_not_rejected');
  if (a.catalog_mismatch_code !== 'CONTENT_CATALOG_MISMATCH') throw new Error('catalog_mismatch_not_rejected');

  const esc = probes.report.escrow_sigkill_matrix;
  if (esc.length !== 5 || esc.some(r => r.signal !== 'SIGKILL' || !r.conserved || r.orphaned_escrow || r.double_settlement || !r.idempotent_second_recover)) {
    throw new Error('escrow_recovery_invariant_failed');
  }
  if (savedReport && JSON.stringify(savedReport) !== JSON.stringify(probes.report)) {
    throw new Error('handoff_report_drift');
  }
  for (const [did, gate] of UNSELECTED_DECISIONS) {
    const dec = (decDoc.decisions || []).find(d => d.id === did);
    if (!dec || dec.value_accepted !== false || dec.selection?.value !== null || dec.source_gate !== gate) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }
}

function runNegativeControls(wp401Acc, wp402Acc, decDoc, iface, savedReport, probes, env) {
  const clone = v => JSON.parse(JSON.stringify(v));
  const cases = [
    { id: 'dual_owner_rejected', fn: () => { const p = clone(probes); p.report.authority_probe.active_owner_count_after_handoff = 2; assertAp40301(wp401Acc, wp402Acc, decDoc, iface, null, p, env); }, expect: 'authority_epoch_or_single_owner_failed' },
    { id: 'dormant_dup_load_rejected', fn: () => { const p = clone(probes); p.report.authority_probe.duplicate_dormant_load_code = 'OK'; assertAp40301(wp401Acc, wp402Acc, decDoc, iface, null, p, env); }, expect: 'dormant_dup_load_not_rejected' },
    { id: 'stale_epoch_accepted_rejected', fn: () => { const p = clone(probes); p.report.authority_probe.stale_live_epoch_e1_code = 'OK'; assertAp40301(wp401Acc, wp402Acc, decDoc, iface, null, p, env); }, expect: 'stale_live_epoch_not_rejected' },
    { id: 'unauth_wake_accepted_rejected', fn: () => { const p = clone(probes); p.report.authority_probe.unauthorized_wake_code = 'OK'; assertAp40301(wp401Acc, wp402Acc, decDoc, iface, null, p, env); }, expect: 'unauthorized_wake_not_rejected' },
    { id: 'orphaned_escrow_rejected', fn: () => { const p = clone(probes); p.report.escrow_sigkill_matrix[2].orphaned_escrow = true; assertAp40301(wp401Acc, wp402Acc, decDoc, iface, null, p, env); }, expect: 'escrow_recovery_invariant_failed' },
    { id: 'double_settlement_rejected', fn: () => { const p = clone(probes); p.report.escrow_sigkill_matrix[3].double_settlement = true; assertAp40301(wp401Acc, wp402Acc, decDoc, iface, null, p, env); }, expect: 'escrow_recovery_invariant_failed' },
    { id: 'forbidden_render_dep_rejected', fn: () => { const p = clone(probes); p.forbidden_deps_present = ['wgpu']; assertAp40301(wp401Acc, wp402Acc, decDoc, iface, savedReport, p, env); }, expect: 'forbidden_render_deps:wgpu' },
    { id: 'premature_d25_lock_rejected', fn: () => { const d = clone(decDoc); d.decisions.find(x => x.id === 'D-25').value_accepted = true; assertAp40301(wp401Acc, wp402Acc, d, iface, savedReport, probes, env); }, expect: 'premature_decision_lock:D-25' },
  ];
  const results = [];
  for (const c of cases) {
    let reason = null;
    try { c.fn(); } catch (e) { reason = String(e.message || e); }
    if (reason !== c.expect) throw new Error(`negative_control_mismatch:${c.id}:got=${reason}:want=${c.expect}`);
    results.push({ id: c.id, detected: true, reason });
  }
  return { total: cases.length, detected: results.length, cases: results };
}

async function main() {
  const args = process.argv.slice(2);
  const writeMode = args.includes('--write');
  const revIdx = args.indexOf('--reviewer');
  const reviewer = revIdx >= 0 ? args[revIdx + 1] : null;

  const wp401Acc = readJson(WP401_ACC);
  const wp402Acc = readJson(WP402_ACC);
  const decDoc = readJson(DECISIONS_PATH);
  const iface = readJson(IFACE_PATH);
  const probes = await runHandoffProbes();

  if (writeMode) {
    fs.writeFileSync(path.join(ROOT, REPORT_PATH), JSON.stringify(probes.report, null, 2) + '\n');
  }
  const savedReport = readJson(REPORT_PATH);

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
    ancestry_ok: isAncestor(WP401_SHA, headSha) && isAncestor(WP402_SHA, headSha) && isAncestor(WP402_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  assertAp40301(wp401Acc, wp402Acc, decDoc, iface, savedReport, probes, env);
  const negControls = runNegativeControls(wp401Acc, wp402Acc, decDoc, iface, savedReport, probes, env);

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (writeMode ? null : existing?.independent_review?.reviewer_conversation_id || null);

  if (writeMode) {
    const trackedInputs = [
      IFACE_PATH,
      CARGO_TOML,
      CARGO_LOCK,
      ...SRC_FILES,
      REPORT_PATH,
      'prototypes/handoff/verify-ap-403-01-handoff.mjs',
    ];
    const inputHashes = Object.fromEntries(trackedInputs.map(p => [p, sha256File(p)]));
    const receipt = {
      schema_version: '1.0',
      work_package: 'WP-403',
      slice_id: 'AP-403-01',
      work_id: 'AP-403-01-A',
      review_id: 'AP-403-01-B',
      integration_id: 'AP-403-01-C',
      status: finalReviewer ? 'independently_reviewed' : 'self_tested',
      logical_write_set: ['prototypes/handoff/'],
      review_write_set: ['evidence/architecture-planning/AP-403-01/'],
      execution_baseline: WP402_SHA,
      command_binding_protocol: {
        type: 'argv_no_shell_interpolation',
        pinned_execution_head: WP402_SHA,
        adapter_path: 'prototypes/handoff/verify-ap-403-01-handoff.mjs',
        tool_version: process.version,
        argv: ['node', 'prototypes/handoff/verify-ap-403-01-handoff.mjs'],
        cwd: 'Wild-Fusion',
        bounded_timeout_ms: 180000,
        input_hashes: inputHashes,
        expected_positive: 'Hardened single-owner authority (dormant dup-load, stale live e1, unauth wake, monotonic e3>e2>e1, catalog mismatch), 5 real OS SIGKILL escrow crash recoveries conserved, D-10/D-25 unselected, 8/8 negative controls',
        expected_negative: '8/8 injected negative controls rejected with exact semantic reason codes',
      },
      summary: {
        output_id: 'WP-403/OUT-02',
        interface_version: 'handoff-interface/v1.0',
        escrow_sigkill_count: probes.report.escrow_sigkill_matrix.length,
        report_digest_sha256: probes.report.report_digest_sha256,
        negative_controls_passed: `${negControls.detected}/${negControls.total}`,
      },
      independent_review: finalReviewer
        ? {
            reviewer_conversation_id: finalReviewer,
            review_receipt_path: 'evidence/architecture-planning/AP-403-01/review-receipt.v1.0.json',
            verdict: 'independently_reviewed',
          }
        : null,
      external_spend_usd: 0,
      public_release_authorized: false,
      cap16_status: 'blocked',
    };
    fs.writeFileSync(OUT_ABS, JSON.stringify(receipt, null, 2) + '\n');
  }

  const onDisk = readJsonIf(OUT_REL);
  if (onDisk) {
    for (const [rel, expectedSha] of Object.entries(onDisk.command_binding_protocol?.input_hashes || {})) {
      const actual = sha256File(rel);
      if (actual !== expectedSha) throw new Error(`input_hash_drift:${rel}:got=${actual}:want=${expectedSha}`);
    }
  }

  console.log(JSON.stringify({
    tool: 'verify-ap-403-01-handoff.mjs',
    wrote_files: writeMode,
    status: 'PASS',
    on_disk_status: onDisk?.status || null,
    git_check: { branch: env.branch, head_sha: env.head_sha, remote_head_sha: env.remote_head_sha, ancestry_verified: env.ancestry_ok },
    authority_probe: probes.report.authority_probe,
    escrow_sigkill_count: probes.report.escrow_sigkill_matrix.length,
    report_digest_sha256: probes.report.report_digest_sha256,
    zero_render_deps: true,
    negative_controls: negControls,
  }, null, 2));
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch(err => { console.error(err); process.exit(1); });
}
