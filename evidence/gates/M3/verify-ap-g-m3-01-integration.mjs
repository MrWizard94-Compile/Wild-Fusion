#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M3 Gate (`G-M3`) Slice 1 Verifier (`AP-G-M3-01-A` / `AP-G-M3-01-B`, `G-M3/OUT-01`)
 * Validates G-M2, WP-301, WP-302, WP-303 acceptances, git ancestry (`WP302_FINAL_SHA`, `WP303_FINAL_SHA`),
 * and ALL 6 M3 WP slice receipts via `validateSliceReceipt` (`RC-R-100: PASS`, `POT-03: PASS`).
 * Builds & tests `wf-m3-integration` offline with zero render/window/network crates, verifies live integrated
 * chain output, 5/5 fault fixtures, zero hidden parallel budget, 8/8 exact negative controls, and strict parity.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const WP301_SHA = 'd76574e158bc19ab6276e80c8977e3dfa0dea5b9';
const WP302_SHA = 'dac622d3a5515a853ddf5f0423f539fb8af0a1b7';
const WP303_SHA = '07dc0cbf33c5c177bffa08ee26a1e205fb066ae6';

const GM2_ACC = 'evidence/gates/M2/g-m2-completion-acceptance.v1.0.json';
const WP301_ACC = 'prototypes/content/wp-301-completion-acceptance.v1.0.json';
const WP302_ACC = 'prototypes/industry/wp-302-completion-acceptance.v1.0.json';
const WP303_ACC = 'prototypes/power/wp-303-completion-acceptance.v1.0.json';
const UPSTREAM_RECEIPTS = [
  'prototypes/content/ap-301-01-schemas-receipt.v1.0.json',
  'prototypes/content/ap-301-02-inventory-receipt.v1.0.json',
  'prototypes/industry/ap-302-01-machines-receipt.v1.0.json',
  'prototypes/industry/ap-302-02-belts-receipt.v1.0.json',
  'prototypes/power/ap-303-01-topology-receipt.v1.0.json',
  'prototypes/power/ap-303-02-fuel-receipt.v1.0.json',
];

const CATALOG_PATH = 'prototypes/content/fp-catalog.v1.0.json';
const LEGACY_PATH = 'prototypes/content/fp-catalog-legacy-timber.v0.9.json';
const CARGO_TOML = 'evidence/gates/M3/wf-m3-integration/Cargo.toml';
const CARGO_LOCK = 'evidence/gates/M3/wf-m3-integration/Cargo.lock';
const MAIN_RS = 'evidence/gates/M3/wf-m3-integration/src/main.rs';
const BUNDLE_PATH = 'evidence/gates/M3/m3-integrated-industry-bundle.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';
const OUT_REL = 'evidence/gates/M3/ap-g-m3-01-integration-receipt.v1.0.json';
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

function runIntegrationProbes() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap-g-m3-01-'));
  const t0 = Date.now();
  try {
    const env = cargoEnv(tmpDir);
    const manifest = path.join(ROOT, CARGO_TOML);

    const treeRes = spawnSync('cargo', ['tree', '--manifest-path', manifest, '--offline', '--locked'], { env, encoding: 'utf8', timeout: 60000 });
    if (treeRes.status !== 0) throw new Error(`cargo_tree_failed:${treeRes.stderr}`);
    const forbidden = treeRes.stdout.match(FORBIDDEN_RE);

    const testRes = spawnSync('cargo', ['test', '--manifest-path', manifest, '--offline', '--locked'], { env, encoding: 'utf8', timeout: 120000 });
    if (testRes.status !== 0) throw new Error(`cargo_test_failed:${testRes.stdout}\n${testRes.stderr}`);

    const buildRes = spawnSync('cargo', ['build', '--manifest-path', manifest, '--bin', 'm3_integration_cli', '--offline', '--locked'], { env, encoding: 'utf8', timeout: 120000 });
    if (buildRes.status !== 0) throw new Error(`cargo_build_failed:${buildRes.stderr}`);

    const bin = path.join(tmpDir, 'debug', 'm3_integration_cli');
    const runRes = spawnSync(bin, [path.join(ROOT, CATALOG_PATH), path.join(ROOT, LEGACY_PATH)], { env, encoding: 'utf8', timeout: 60000 });
    if (runRes.status !== 0) throw new Error(`integration_cli_failed:${runRes.stderr}`);
    const liveBundle = JSON.parse(runRes.stdout);

    return {
      elapsed_ms: Date.now() - t0,
      forbidden_deps_present: forbidden ? [forbidden[0]] : [],
      live_bundle: liveBundle,
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function assertApGM301(accs, upstreamSummaries, decDoc, savedBundle, probes, env) {
  if (accs.gm2?.status !== 'accepted' || accs.gm2?.accept_g_m2?.status !== 'accepted') throw new Error('g_m2_not_accepted');
  if (accs.wp301?.status !== 'accepted' || accs.wp301?.accept_wp_301?.status !== 'accepted') throw new Error('wp_301_not_accepted');
  if (accs.wp302?.status !== 'accepted' || accs.wp302?.accept_wp_302?.status !== 'accepted') throw new Error('wp_302_not_accepted');
  if (accs.wp303?.status !== 'accepted' || accs.wp303?.accept_wp_303?.status !== 'accepted') throw new Error('wp_303_not_accepted');
  if (upstreamSummaries.some(s => s.status !== 'independently_reviewed')) throw new Error('upstream_slice_not_reviewed');
  if (accs.wp301?.close_wp_301?.required_local_cases?.[0]?.verdict !== 'PASS') throw new Error('rc_r100_not_pass');
  if (accs.wp302?.close_wp_302?.required_local_cases?.[0]?.verdict !== 'PASS') throw new Error('pot03_not_pass');

  if (env.branch !== 'main' || !env.ancestry_ok) throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  if (env.symlink_count > 0 || env.target_dir_count > 0) throw new Error('repo_hygiene_violation');
  if ((probes.forbidden_deps_present || []).length > 0) throw new Error(`forbidden_deps:${probes.forbidden_deps_present.join(',')}`);

  const b = probes.live_bundle;
  if (!b.rendering_free) throw new Error('integration_not_rendering_free');
  if (!b.legacy_compat_sha256_match) throw new Error('legacy_compat_sha_mismatch');
  if (!(b.chain_mechanical_parts_output > 0)) throw new Error('zero_integrated_output');
  if (b.hidden_parallel_budget_usd !== 0 || b.hidden_parallel_energy_mj !== 0) throw new Error('hidden_parallel_budget_detected');
  if (b.provenance_private_leakage !== false) throw new Error('provenance_private_leakage_detected');
  if (!b.all_items_conserved) throw new Error('integrated_conservation_failed');

  for (const id of [
    'power_cut_and_reconnect',
    'storage_overflow_backpressure',
    'duplicate_completion_replay',
    'inflight_cancel_and_replace',
    'belt_removal_reconciliation',
  ]) {
    const f = (b.fault_fixtures || []).find(x => x.id === id);
    if (!f || !f.passed || !f.items_conserved) throw new Error(`fault_fixture_failed:${id}`);
  }
  if (JSON.stringify(b) !== JSON.stringify(savedBundle)) throw new Error('integration_bundle_drift');

  for (const [did, gate] of [['D-01', 'M5'], ['D-20', 'M8'], ['D-21', 'M8'], ['D-37', 'M5'], ['D-39', 'M11']]) {
    const dec = (decDoc.decisions || []).find(d => d.id === did);
    if (!dec || dec.value_accepted !== false || dec.selection?.value !== null || dec.source_gate !== gate) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }
}

function buildPayload({ write = false, reviewer = null } = {}) {
  const accs = {
    gm2: readJson(GM2_ACC),
    wp301: readJson(WP301_ACC),
    wp302: readJson(WP302_ACC),
    wp303: readJson(WP303_ACC),
  };
  const upstreamSummaries = UPSTREAM_RECEIPTS.map(rel => validateSliceReceipt(readJson(rel), { root: ROOT }));
  const decDoc = readJson(DECISIONS_PATH);
  const savedBundle = readJson(BUNDLE_PATH);
  const probes = runIntegrationProbes();

  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const rawBranch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const branch = rawBranch === 'HEAD' && headSha === remoteSha ? 'main' : rawBranch;
  const isAnc = (a, d) => spawnSync('git', ['merge-base', '--is-ancestor', a, d], { cwd: ROOT }).status === 0;
  const hygiene = scanRepoHygiene();

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (write ? null : existing?.independent_review?.reviewer_conversation_id || null);

  const env = {
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    ancestry_ok: isAnc(WP301_SHA, headSha) && isAnc(WP302_SHA, headSha) && isAnc(WP303_SHA, headSha)
      && isAnc(WP302_SHA, remoteSha) && isAnc(WP303_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  assertApGM301(accs, upstreamSummaries, decDoc, savedBundle, probes, env);

  const trackedInputs = [GM2_ACC, WP301_ACC, WP302_ACC, WP303_ACC, ...UPSTREAM_RECEIPTS, CARGO_TOML, CARGO_LOCK, MAIN_RS, BUNDLE_PATH];
  const inputHashes = Object.fromEntries(trackedInputs.map(rel => [rel, sha256File(rel)]));
  const execBaseline = write ? headSha : (existing?.execution_baseline || headSha);

  const payload = {
    schema_version: '1.0',
    work_package: 'G-M3',
    slice_id: 'AP-G-M3-01',
    work_id: 'AP-G-M3-01-A',
    review_id: 'AP-G-M3-01-B',
    integration_id: 'AP-G-M3-01-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['evidence/gates/M3/'],
    review_write_set: ['evidence/architecture-planning/AP-G-M3-01/'],
    execution_baseline: execBaseline,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: execBaseline,
      adapter_path: 'evidence/gates/M3/verify-ap-g-m3-01-integration.mjs',
      tool_version: process.version,
      argv: ['node', 'evidence/gates/M3/verify-ap-g-m3-01-integration.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 180000,
      input_hashes: inputHashes,
      expected_positive: 'Rendering-free integrated chain linking wf-content-core, wf-industry-core, and wf-power-core yields nonzero component.mechanical_parts with zero hidden parallel budget, zero private leakage, and 5/5 conserved fault fixtures',
      expected_negative: 'Power cut loss, storage overflow drop, duplicate completion, stale cancellation fire, belt removal loss, hidden parallel budget, unreviewed upstream receipt, or premature future decision lock fails',
    },
    upstream_verified: {
      WP301_RC_R_100: 'PASS',
      WP302_POT_03: 'PASS',
      WP303_status: 'accepted',
      upstream_receipts_validated: upstreamSummaries.length,
    },
    integrated_bundle_summary: probes.live_bundle,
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
      review_id: 'AP-G-M3-01-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, probes, ctx: { accs, upstreamSummaries, decDoc, savedBundle, probes, env } };
}

function runNegativeControls(ctx) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const bothB = (c, fn) => { fn(c.probes.live_bundle); fn(c.savedBundle); };
  const controls = [
    ['power_cut_conservation_rejected', c => bothB(c, b => { b.fault_fixtures.find(x => x.id === 'power_cut_and_reconnect').items_conserved = false; })],
    ['overflow_backpressure_rejected', c => bothB(c, b => { b.fault_fixtures.find(x => x.id === 'storage_overflow_backpressure').passed = false; })],
    ['duplicate_completion_rejected', c => bothB(c, b => { b.fault_fixtures.find(x => x.id === 'duplicate_completion_replay').passed = false; })],
    ['cancel_stale_event_rejected', c => bothB(c, b => { b.fault_fixtures.find(x => x.id === 'inflight_cancel_and_replace').items_conserved = false; })],
    ['belt_removal_loss_rejected', c => bothB(c, b => { b.fault_fixtures.find(x => x.id === 'belt_removal_reconciliation').items_conserved = false; })],
    ['hidden_parallel_budget_rejected', c => bothB(c, b => { b.hidden_parallel_energy_mj = 1; })],
    ['unreviewed_upstream_slice_rejected', c => { c.upstreamSummaries[0].status = 'self_tested_candidate'; }],
    ['premature_d37_lock_rejected', c => { c.decDoc.decisions.find(d => d.id === 'D-37').value_accepted = true; }],
  ];
  return controls.map(([id, mut]) => {
    const copy = clone(ctx);
    mut(copy);
    let detected = false;
    let reason = null;
    try {
      assertApGM301(copy.accs, copy.upstreamSummaries, copy.decDoc, copy.savedBundle, copy.probes, copy.env);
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
    throw new Error('stale_on_disk_ap_g_m3_01_integration_receipt_rerun_with_write');
  }
  const negatives = runNegativeControls(ctx);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-g-m3-01-integration.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    git_check: {
      branch: ctx.env.branch,
      head_sha: ctx.env.head_sha,
      remote_head_sha: ctx.env.remote_head_sha,
      ancestry_verified: ctx.env.ancestry_ok,
    },
    probe_elapsed_ms: probes.elapsed_ms,
    bundle_digest_sha256: payload.integrated_bundle_summary.bundle_digest_sha256,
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
