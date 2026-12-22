#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M4 Gate (`G-M4`) Slice 1 Verifier (`AP-G-M4-01-A` / `AP-G-M4-01-B`, `G-M4/OUT-01`)
 * Validates ACCEPT:G-M3, ACCEPT:WP-401, ACCEPT:WP-402, ACCEPT:WP-403, git ancestry (`WP401_SHA`, `WP402_SHA`,
 * `WP403_SHA`), and ALL 6 M4 WP slice receipts via `validateSliceReceipt` (`POT-04: PASS`, `RC-R-163: PASS`,
 * `POT-05: PASS`, `RC-R-007: PASS`). Builds & tests pure-Rust offline `wf-m4-integration` linking all 7 crates
 * (zero render/window/network deps), runs live integrated 7-crate proof + 2 real OS `SIGKILL` crash recoveries
 * (`mid_journal_append_partial_frame` & `after_ack`), verifies unselected M4/future decisions, 8/8 negative
 * controls, and strict parity.
 */
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const WP401_SHA = '111635de3c3b34ace9aa1c227faee5569f88bf3c';
const WP402_SHA = '3325b25dd765acb3c634c601726004bc06a99e5f';
const WP403_SHA = '5ddc98693c5c4fa805c4a943eb45992248e5e1a4';

const GM3_ACC = 'evidence/gates/M3/g-m3-completion-acceptance.v1.0.json';
const WP401_ACC = 'prototypes/world/wp-401-completion-acceptance.v1.0.json';
const WP402_ACC = 'prototypes/persistence/wp-402-completion-acceptance.v1.0.json';
const WP403_ACC = 'prototypes/handoff/wp-403-completion-acceptance.v1.0.json';
const UPSTREAM_RECEIPTS = [
  'prototypes/world/ap-401-01-world-receipt.v1.0.json',
  'prototypes/world/ap-401-02-terrain-receipt.v1.0.json',
  'prototypes/persistence/ap-402-01-crash-receipt.v1.0.json',
  'prototypes/persistence/ap-402-02-migration-receipt.v1.0.json',
  'prototypes/handoff/ap-403-01-handoff-receipt.v1.0.json',
  'prototypes/handoff/ap-403-02-dormant-receipt.v1.0.json',
];

const CATALOG_PATH = 'prototypes/content/fp-catalog.v1.0.json';
const CARGO_TOML = 'evidence/gates/M4/wf-m4-integration/Cargo.toml';
const CARGO_LOCK = 'evidence/gates/M4/wf-m4-integration/Cargo.lock';
const MAIN_RS = 'evidence/gates/M4/wf-m4-integration/src/main.rs';
const BUNDLE_PATH = 'evidence/gates/M4/m4-integrated-world-bundle.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';
const OUT_REL = 'evidence/gates/M4/ap-g-m4-01-integration-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const FORBIDDEN_RE = /\b(wgpu|winit|bevy_render|bevy_pbr|ash|vulkan|x11|wayland|tokio|quinn|lightyear|renet|reqwest)\b/i;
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

function runSigkillProbe(bin, env, dir, point) {
  return new Promise((resolve, reject) => {
    fs.mkdirSync(dir, { recursive: true });
    const child = spawn(bin, ['crash-step', dir, point, '--block'], { env, stdio: ['pipe', 'pipe', 'pipe'] });
    let stdout = '';
    let stderr = '';
    let killed = false;
    const timer = setTimeout(() => {
      if (!killed) {
        child.kill('SIGKILL');
        reject(new Error(`sigkill_timeout:${point}:${stderr}`));
      }
    }, 20000);

    child.stdout.on('data', chunk => {
      stdout += chunk.toString('utf8');
      if (!killed && stdout.includes('KILL_NOW')) {
        killed = true;
        child.kill('SIGKILL');
      }
    });
    child.stderr.on('data', chunk => { stderr += chunk.toString('utf8'); });
    child.on('error', err => { clearTimeout(timer); reject(err); });
    child.on('close', (code, signal) => {
      clearTimeout(timer);
      if (signal !== 'SIGKILL') {
        reject(new Error(`expected_SIGKILL:point=${point}:code=${code}:sig=${signal}:err=${stderr}`));
        return;
      }
      const r1 = spawnSync(bin, ['recover', dir], { env, encoding: 'utf8', timeout: 20000 });
      const r2 = spawnSync(bin, ['recover', dir], { env, encoding: 'utf8', timeout: 20000 });
      if (r1.status !== 0 || r2.status !== 0) {
        reject(new Error(`recover_failed:${point}:${r1.stderr}:${r2.stderr}`));
        return;
      }
      const rec1 = JSON.parse(r1.stdout);
      const rec2 = JSON.parse(r2.stdout);
      const txSet = new Set(rec1.committed_tx_ids || []);
      const acked = stdout.includes('ACKED:tx:op1');
      const dupes = (rec1.committed_tx_ids || []).length !== txSet.size;
      resolve({
        crash_point: point,
        kill_signal: signal,
        acked_op1: acked,
        committed_tx_ids: rec1.committed_tx_ids,
        torn_tail_bytes_discarded: rec1.torn_tail_bytes_discarded,
        state_sha256: rec1.state_sha256,
        idempotent_second_recover: rec1.state_sha256 === rec2.state_sha256,
        duplicate_txs: dupes,
        acked_critical_lost: acked && !txSet.has('tx:op1'),
      });
    });
  });
}

async function runIntegrationProbes() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap-g-m4-01-'));
  try {
    const env = cargoEnv(tmpDir);
    const manifest = path.join(ROOT, CARGO_TOML);

    const treeRes = spawnSync('cargo', ['tree', '--manifest-path', manifest, '--offline', '--locked'], { env, encoding: 'utf8', timeout: 60000 });
    if (treeRes.status !== 0) throw new Error(`cargo_tree_failed:${treeRes.stderr}`);
    const forbidden = treeRes.stdout.match(FORBIDDEN_RE);

    const testRes = spawnSync('cargo', ['test', '--manifest-path', manifest, '--offline', '--locked'], { env, encoding: 'utf8', timeout: 180000 });
    if (testRes.status !== 0) throw new Error(`cargo_test_failed:${testRes.stdout}\n${testRes.stderr}`);

    const buildRes = spawnSync('cargo', ['build', '--release', '--manifest-path', manifest, '--bin', 'm4_integration_cli', '--offline', '--locked'], { env, encoding: 'utf8', timeout: 180000 });
    if (buildRes.status !== 0) throw new Error(`cargo_build_failed:${buildRes.stderr}`);

    const bin = path.join(tmpDir, 'release', 'm4_integration_cli');
    const workDir = path.join(tmpDir, 'int_run');
    const runRes = spawnSync(bin, ['run', path.join(ROOT, CATALOG_PATH), workDir], { env, encoding: 'utf8', timeout: 60000 });
    if (runRes.status !== 0) throw new Error(`integration_cli_failed:${runRes.stderr}`);
    const jsonStart = runRes.stdout.indexOf('{');
    if (jsonStart < 0) throw new Error(`integration_cli_no_json:${runRes.stdout}`);
    const rustReport = JSON.parse(runRes.stdout.slice(jsonStart));

    const sigkillMatrix = [];
    for (const pt of ['mid_journal_append_partial_frame', 'after_ack']) {
      sigkillMatrix.push(await runSigkillProbe(bin, env, path.join(tmpDir, `kill_${pt}`), pt));
    }

    const core = {
      schema_version: '1.0',
      output_id: 'G-M4/OUT-01',
      gate: 'G-M4',
      rendering_free: rustReport.rendering_free,
      rust_integration_report: rustReport,
      sigkill_recovery_probes: sigkillMatrix,
      zero_render_net_deps: !forbidden,
    };
    const digest = createHash('sha256').update(JSON.stringify(core)).digest('hex');

    return {
      forbidden_deps_present: forbidden ? [forbidden[0]] : [],
      bundle: { ...core, bundle_digest_sha256: digest },
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function assertApGM401(accs, upstreamSummaries, decDoc, savedBundle, probes, env) {
  if (accs.gm3?.status !== 'accepted' || accs.gm3?.accept_g_m3?.status !== 'accepted') throw new Error('g_m3_not_accepted');
  if (accs.wp401?.status !== 'accepted' || accs.wp401?.accept_wp_401?.status !== 'accepted') throw new Error('wp_401_not_accepted');
  if (accs.wp402?.status !== 'accepted' || accs.wp402?.accept_wp_402?.status !== 'accepted') throw new Error('wp_402_not_accepted');
  if (accs.wp403?.status !== 'accepted' || accs.wp403?.accept_wp_403?.status !== 'accepted') throw new Error('wp_403_not_accepted');
  if (upstreamSummaries.some(s => s.status !== 'independently_reviewed')) throw new Error('upstream_slice_not_reviewed');

  const wp401Cases = accs.wp401?.close_wp_401?.mandatory_cases || [];
  if (wp401Cases.find(c => c.case_id === 'POT-04')?.verdict !== 'PASS' || wp401Cases.find(c => c.case_id === 'RC-R-163')?.verdict !== 'PASS') {
    throw new Error('wp401_cases_not_pass');
  }
  const wp402Cases = accs.wp402?.close_wp_402?.mandatory_cases || [];
  if (wp402Cases.find(c => c.case_id === 'POT-05')?.verdict !== 'PASS' || wp402Cases.find(c => c.case_id === 'RC-R-007')?.verdict !== 'PASS') {
    throw new Error('wp402_cases_not_pass');
  }

  if (env.branch !== 'main' || !env.ancestry_ok) throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  if (env.symlink_count > 0 || env.target_dir_count > 0) throw new Error('repo_hygiene_violation');
  if ((probes.forbidden_deps_present || []).length > 0) throw new Error(`forbidden_deps:${probes.forbidden_deps_present.join(',')}`);

  const r = probes.bundle.rust_integration_report;
  if (!r.rendering_free || !r.all_invariants_passed) throw new Error('integration_invariants_failed');
  if (!r.authority_owner_allowed || !r.authority_unauthorized_denied || !r.fuel_conserved || !r.inventory_conserved || r.chain_mechanical_parts_output !== 2) {
    throw new Error('authority_fuel_or_inventory_invariant_failed');
  }
  if (r.adjacent_regions_seam_holes !== 0 || !r.load_order_digest_match || !r.cross_region_items_conserved) {
    throw new Error('world_boundary_invariant_failed');
  }
  if (r.corrupt_copy_mutated || r.failed_migration_mutated || r.corrupt_copy_rejected_code !== 'CORRUPT_SNAPSHOT' || r.failed_migration_rejected_code !== 'MIGRATION_INJECTED_FAILURE') {
    throw new Error('corrupt_or_migration_guard_failed');
  }
  if (!(r.authority_e3_after_restart > r.authority_e2 && r.authority_e2 > r.authority_e1)) {
    throw new Error('authority_epoch_not_monotonic');
  }
  if (!r.escrow_conserved || r.escrow_orphaned || r.escrow_double_settlement || !r.dormant_capped_conserved) {
    throw new Error('escrow_or_dormant_invariant_failed');
  }
  if (r.hidden_parallel_budget_usd !== 0 || r.unvalidated_launch_player_claim !== false) {
    throw new Error('budget_or_player_claim_violation');
  }

  const kills = probes.bundle.sigkill_recovery_probes || [];
  if (kills.length !== 2 || kills.some(k => k.kill_signal !== 'SIGKILL' || !k.idempotent_second_recover || k.duplicate_txs || k.acked_critical_lost || !(k.committed_tx_ids || []).includes('tx:op0'))) {
    throw new Error('sigkill_recovery_invariant_failed');
  }
  const midKill = kills.find(k => k.crash_point === 'mid_journal_append_partial_frame');
  if (!midKill || !(midKill.torn_tail_bytes_discarded > 0)) {
    throw new Error('mid_journal_torn_tail_not_discarded');
  }
  if (!kills.find(k => k.crash_point === 'after_ack')?.acked_op1) {
    throw new Error('after_ack_marker_missing');
  }
  if (savedBundle && JSON.stringify(savedBundle) !== JSON.stringify(probes.bundle)) {
    throw new Error('integration_bundle_drift');
  }

  for (const [did, gate] of UNSELECTED_DECISIONS) {
    const dec = (decDoc.decisions || []).find(d => d.id === did);
    if (!dec || dec.value_accepted !== false || dec.selection?.value !== null || dec.source_gate !== gate) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }
}

function runNegativeControls(accs, upstreamSummaries, decDoc, savedBundle, probes, env) {
  const clone = v => JSON.parse(JSON.stringify(v));
  const cases = [
    { id: 'upstream_unreviewed_rejected', fn: () => { const u = clone(upstreamSummaries); u[4].status = 'self_tested'; assertApGM401(accs, u, decDoc, savedBundle, probes, env); }, expect: 'upstream_slice_not_reviewed' },
    { id: 'wp402_case_not_pass_rejected', fn: () => { const a = clone(accs); a.wp402.close_wp_402.mandatory_cases[0].verdict = 'FAIL'; assertApGM401(a, upstreamSummaries, decDoc, savedBundle, probes, env); }, expect: 'wp402_cases_not_pass' },
    { id: 'forbidden_dep_rejected', fn: () => { const p = clone(probes); p.forbidden_deps_present = ['tokio']; assertApGM401(accs, upstreamSummaries, decDoc, null, p, env); }, expect: 'forbidden_deps:tokio' },
    { id: 'seam_hole_rejected', fn: () => { const p = clone(probes); p.bundle.rust_integration_report.adjacent_regions_seam_holes = 1; assertApGM401(accs, upstreamSummaries, decDoc, null, p, env); }, expect: 'world_boundary_invariant_failed' },
    { id: 'corrupt_copy_mutation_rejected', fn: () => { const p = clone(probes); p.bundle.rust_integration_report.corrupt_copy_mutated = true; assertApGM401(accs, upstreamSummaries, decDoc, null, p, env); }, expect: 'corrupt_or_migration_guard_failed' },
    { id: 'sigkill_acked_loss_rejected', fn: () => { const p = clone(probes); p.bundle.sigkill_recovery_probes[1].acked_critical_lost = true; assertApGM401(accs, upstreamSummaries, decDoc, null, p, env); }, expect: 'sigkill_recovery_invariant_failed' },
    { id: 'unvalidated_player_claim_rejected', fn: () => { const p = clone(probes); p.bundle.rust_integration_report.unvalidated_launch_player_claim = true; assertApGM401(accs, upstreamSummaries, decDoc, null, p, env); }, expect: 'budget_or_player_claim_violation' },
    { id: 'premature_d25_lock_rejected', fn: () => { const d = clone(decDoc); d.decisions.find(x => x.id === 'D-25').value_accepted = true; assertApGM401(accs, upstreamSummaries, d, savedBundle, probes, env); }, expect: 'premature_decision_lock:D-25' },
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

  const accs = {
    gm3: readJson(GM3_ACC),
    wp401: readJson(WP401_ACC),
    wp402: readJson(WP402_ACC),
    wp403: readJson(WP403_ACC),
  };
  const upstreamSummaries = UPSTREAM_RECEIPTS.map(rel => validateSliceReceipt(readJson(rel), { root: ROOT }));
  const decDoc = readJson(DECISIONS_PATH);
  const probes = await runIntegrationProbes();

  if (writeMode) {
    fs.writeFileSync(path.join(ROOT, BUNDLE_PATH), JSON.stringify(probes.bundle, null, 2) + '\n');
  }
  const savedBundle = readJson(BUNDLE_PATH);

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
    ancestry_ok: isAncestor(WP401_SHA, headSha) && isAncestor(WP402_SHA, headSha) && isAncestor(WP403_SHA, headSha) && isAncestor(WP403_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  assertApGM401(accs, upstreamSummaries, decDoc, savedBundle, probes, env);
  const negControls = runNegativeControls(accs, upstreamSummaries, decDoc, savedBundle, probes, env);

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (writeMode ? null : existing?.independent_review?.reviewer_conversation_id || null);

  if (writeMode) {
    const trackedInputs = [
      ...UPSTREAM_RECEIPTS,
      CARGO_TOML,
      CARGO_LOCK,
      MAIN_RS,
      BUNDLE_PATH,
      'evidence/gates/M4/verify-ap-g-m4-01-integration.mjs',
    ];
    const inputHashes = Object.fromEntries(trackedInputs.map(p => [p, sha256File(p)]));
    const receipt = {
      schema_version: '1.0',
      work_package: 'G-M4',
      slice_id: 'AP-G-M4-01',
      work_id: 'AP-G-M4-01-A',
      review_id: 'AP-G-M4-01-B',
      integration_id: 'AP-G-M4-01-C',
      status: finalReviewer ? 'independently_reviewed' : 'self_tested',
      logical_write_set: ['evidence/gates/M4/'],
      review_write_set: ['evidence/architecture-planning/AP-G-M4-01/'],
      execution_baseline: WP403_SHA,
      command_binding_protocol: {
        type: 'argv_no_shell_interpolation',
        pinned_execution_head: WP403_SHA,
        adapter_path: 'evidence/gates/M4/verify-ap-g-m4-01-integration.mjs',
        tool_version: process.version,
        argv: ['node', 'evidence/gates/M4/verify-ap-g-m4-01-integration.mjs'],
        cwd: 'Wild-Fusion',
        bounded_timeout_ms: 240000,
        input_hashes: inputHashes,
        expected_positive: '7-crate offline rendering-free M4 integration PASS, 2 real OS SIGKILL crash recoveries idempotent with 0 ACKed loss & 0 dupes, corrupt-copy/failed-migration non-mutating, monotonic authority epochs, escrow & dormant conserved, 6/6 upstream M4 receipts valid, 8/8 negative controls',
        expected_negative: '8/8 injected negative controls rejected with exact semantic reason codes',
      },
      summary: {
        output_id: 'G-M4/OUT-01',
        upstream_receipts_validated: upstreamSummaries.length,
        sigkill_probes_passed: probes.bundle.sigkill_recovery_probes.length,
        bundle_digest_sha256: probes.bundle.bundle_digest_sha256,
        zero_render_net_deps: true,
        negative_controls_passed: `${negControls.detected}/${negControls.total}`,
      },
      independent_review: finalReviewer
        ? {
            reviewer_conversation_id: finalReviewer,
            review_receipt_path: 'evidence/architecture-planning/AP-G-M4-01/review-receipt.v1.0.json',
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
    tool: 'verify-ap-g-m4-01-integration.mjs',
    wrote_files: writeMode,
    status: 'PASS',
    on_disk_status: onDisk?.status || null,
    git_check: { branch: env.branch, head_sha: env.head_sha, remote_head_sha: env.remote_head_sha, ancestry_verified: env.ancestry_ok },
    upstream_receipts_validated: upstreamSummaries.length,
    sigkill_probes: probes.bundle.sigkill_recovery_probes.length,
    bundle_digest_sha256: probes.bundle.bundle_digest_sha256,
    zero_render_net_deps: true,
    negative_controls: negControls,
  }, null, 2));
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch(err => { console.error(err); process.exit(1); });
}
