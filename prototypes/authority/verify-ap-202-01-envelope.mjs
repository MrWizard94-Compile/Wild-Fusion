#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M2 (WP-202) Slice 1 Verifier (`AP-202-01-A` / `AP-202-01-B`)
 * Verifies ACCEPT:G-M1 (`507c52b...`), builds & runs `wf-authority-core` (`cargo test --offline --locked`
 * + `authority_cli --scenario=envelope-matrix`) in ephemeral /tmp (deleted in `finally`), checks zero
 * render/window dependencies in cargo tree, checks D-01/D-02/D-20/D-21/D-37/D-39 unselected, enforces
 * strict read-only parity, and validates 8/8 negative controls (6 real non-zero subprocess probes).
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const SCHEMA_PATH = 'prototypes/authority/command-envelope-schema.v1.0.json';
const CARGO_TOML = 'prototypes/authority/wf-authority-core/Cargo.toml';
const CARGO_LOCK = 'prototypes/authority/wf-authority-core/Cargo.lock';
const IDENTITY_RS = 'prototypes/authority/wf-authority-core/src/identity.rs';
const PERMS_RS = 'prototypes/authority/wf-authority-core/src/permissions.rs';
const ENVELOPE_RS = 'prototypes/authority/wf-authority-core/src/envelope.rs';
const GM1_ACC_PATH = 'evidence/gates/M1/g-m1-completion-acceptance.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';
const GM1_SHA = '507c52b586fc4970ff10209af9235198f9ea154c';
const OUT_REL = 'prototypes/authority/ap-202-01-envelope-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const FORBIDDEN_CRATES = ['wgpu', 'winit', 'bevy_render', 'bevy_pbr'];

const readJson = rel => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const readJsonIf = rel => (fs.existsSync(path.join(ROOT, rel)) ? readJson(rel) : null);
const sha256File = rel => createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');

function gitArgv(args, cwd = ROOT) {
  return execFileSync('git', args, { cwd, encoding: 'utf8', timeout: 15000 }).trim();
}

function cargoEnv(targetDir) {
  const env = {
    PATH: '/opt/nvm/current/bin:/opt/pyenv/shims:/opt/pyenv/bin:/opt/cargo/bin:/usr/local/bin:/usr/bin:/bin',
    RUSTUP_HOME: '/opt/rustup',
    CARGO_HOME: '/opt/cargo',
    CARGO_TARGET_DIR: targetDir,
    CARGO_NET_OFFLINE: 'true',
    RUSTFLAGS: '-D warnings',
    LC_ALL: 'C',
    LANG: 'C',
  };
  delete env.DISPLAY;
  delete env.WAYLAND_DISPLAY;
  delete env.XDG_RUNTIME_DIR;
  return env;
}

function scanRepoHygiene() {
  const symlinks = [];
  const targetDirs = [];
  const walk = rel => {
    const abs = path.join(ROOT, rel);
    for (const ent of fs.readdirSync(abs, { withFileTypes: true })) {
      if (ent.name === '.git') continue;
      const childRel = rel ? path.join(rel, ent.name) : ent.name;
      if (ent.isSymbolicLink()) symlinks.push(childRel);
      else if (ent.isDirectory()) {
        if (ent.name === 'target') targetDirs.push(childRel);
        walk(childRel);
      }
    }
  };
  walk('');
  return { symlinks, targetDirs };
}

function runAuthorityProbes() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap202-01-'));
  const t0 = Date.now();
  try {
    const treeRes = spawnSync(
      '/opt/cargo/bin/cargo',
      ['tree', '--offline', '--locked', '--manifest-path', CARGO_TOML, '-p', 'wf-authority-core'],
      { cwd: ROOT, env: cargoEnv(tmpDir), encoding: 'utf8', timeout: 30000 },
    );
    if (treeRes.status !== 0) {
      throw new Error(`cargo_tree_failed:${treeRes.stderr || treeRes.stdout}`);
    }
    const foundForbiddenDeps = FORBIDDEN_CRATES.filter(c => new RegExp(`\\b${c}\\b`).test(treeRes.stdout));

    const testRes = spawnSync(
      '/opt/cargo/bin/cargo',
      ['test', '--offline', '--locked', '--manifest-path', CARGO_TOML],
      { cwd: ROOT, env: cargoEnv(tmpDir), encoding: 'utf8', timeout: 120000 },
    );
    if (testRes.status !== 0) {
      throw new Error(`cargo_test_failed:${testRes.stderr || testRes.stdout}`);
    }

    const buildRes = spawnSync(
      '/opt/cargo/bin/cargo',
      ['build', '--offline', '--locked', '--manifest-path', CARGO_TOML, '--bin', 'authority_cli'],
      { cwd: ROOT, env: cargoEnv(tmpDir), encoding: 'utf8', timeout: 120000 },
    );
    if (buildRes.status !== 0) {
      throw new Error(`cargo_build_failed:${buildRes.stderr || buildRes.stdout}`);
    }
    const cliBin = path.join(tmpDir, 'debug', 'authority_cli');

    const runRes = spawnSync(cliBin, ['--scenario=envelope-matrix'], {
      cwd: ROOT,
      env: { PATH: '/usr/bin:/bin', HOME: tmpDir, LC_ALL: 'C', LANG: 'C' },
      encoding: 'utf8',
      timeout: 30000,
    });
    if (runRes.status !== 0) {
      throw new Error(`authority_cli_failed:${runRes.stderr || runRes.stdout}`);
    }
    const matrixOut = JSON.parse(runRes.stdout);

    // 6 real live negative CLI subprocess probes
    const realNegs = {};
    for (const negKind of ['conflict', 'visitor', 'range', 'stale_rev', 'forged', 'revoked']) {
      const nr = spawnSync(cliBin, ['--scenario=envelope-matrix', `--fail-on-deny=${negKind}`], {
        cwd: ROOT,
        env: { PATH: '/usr/bin:/bin', HOME: tmpDir, LC_ALL: 'C', LANG: 'C' },
        encoding: 'utf8',
        timeout: 15000,
      });
      realNegs[negKind] = nr.status;
    }

    return {
      elapsed_ms: Date.now() - t0,
      forbidden_deps_present: foundForbiddenDeps,
      matrix: matrixOut,
      real_negatives: realNegs,
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function assertAp20201(schema, gm1Acc, decDoc, probes, env) {
  if (!gm1Acc || gm1Acc.status !== 'accepted' || gm1Acc.accept_g_m1?.status !== 'accepted') {
    throw new Error('g_m1_not_accepted');
  }
  if (env.branch !== 'main' || !env.is_gm1_ancestor_head || !env.is_gm1_ancestor_remote) {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  }
  if (env.symlink_count > 0 || env.target_dir_count > 0) {
    throw new Error('repo_hygiene_violation');
  }
  if ((probes.forbidden_deps_present || []).length > 0) {
    throw new Error(`forbidden_render_deps:${probes.forbidden_deps_present.join(',')}`);
  }
  if (
    schema.authority_model?.authoritative_side !== 'server_only' ||
    schema.authority_model?.client_completion_authority !== false ||
    schema.authority_model?.external_spend_usd !== 0 ||
    schema.authority_model?.public_release_authorized !== false
  ) {
    throw new Error('authority_or_spend_boundary_violation');
  }
  const m = probes.matrix;
  if (!m || m.all_passed !== true || m.final_revision !== 2 || m.structures_count !== 1) {
    throw new Error('envelope_matrix_failed');
  }
  const reqIds = [
    'valid_owner_place',
    'duplicate_same_payload_idempotent',
    'reused_id_changed_payload_denied',
    'unauthorized_visitor_denied',
    'out_of_range_denied',
    'stale_revision_denied',
    'forged_token_denied',
    'revoked_session_denied',
  ];
  for (const rid of reqIds) {
    const row = (m.cases || []).find(c => c.id === rid);
    if (!row || !row.passed) throw new Error(`missing_or_failed_case:${rid}`);
  }
  for (const [k, code] of Object.entries(probes.real_negatives || {})) {
    if (code === 0) throw new Error(`real_negative_probe_did_not_fail:${k}`);
  }
  for (const [did, gate] of [['D-01', 'M5'], ['D-02', 'M2'], ['D-20', 'M8'], ['D-21', 'M8'], ['D-37', 'M5'], ['D-39', 'M11']]) {
    const dec = (decDoc.decisions || []).find(d => d.id === did);
    if (!dec || dec.value_accepted !== false || dec.selection?.value !== null || dec.source_gate !== gate) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }
}

function buildPayload({ write = false, reviewer = null } = {}) {
  const schema = readJson(SCHEMA_PATH);
  const gm1Acc = readJson(GM1_ACC_PATH);
  const decDoc = readJson(DECISIONS_PATH);
  const probes = runAuthorityProbes();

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
    is_gm1_ancestor_head: isAncestor(GM1_SHA, headSha),
    is_gm1_ancestor_remote: isAncestor(GM1_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  assertAp20201(schema, gm1Acc, decDoc, probes, env);

  const trackedInputs = [SCHEMA_PATH, CARGO_TOML, CARGO_LOCK, IDENTITY_RS, PERMS_RS, ENVELOPE_RS, GM1_ACC_PATH];
  const inputHashes = Object.fromEntries(trackedInputs.map(rel => [rel, sha256File(rel)]));
  const execBaseline = write ? headSha : (existing?.execution_baseline || headSha);

  const payload = {
    schema_version: '1.0',
    work_package: 'WP-202',
    slice_id: 'AP-202-01',
    work_id: 'AP-202-01-A',
    review_id: 'AP-202-01-B',
    integration_id: 'AP-202-01-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['prototypes/authority/'],
    review_write_set: ['evidence/architecture-planning/AP-202-01/'],
    execution_baseline: execBaseline,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: execBaseline,
      adapter_path: 'prototypes/authority/verify-ap-202-01-envelope.mjs',
      tool_version: process.version,
      argv: ['node', 'prototypes/authority/verify-ap-202-01-envelope.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 120000,
      input_hashes: inputHashes,
      expected_positive: 'wf-authority-core compiles & tests offline cleanly with zero render deps; duplicate same-payload replays exact receipt; reused ID with changed payload, revoked session, forged token, out-of-range, unauthorized visitor, and stale revision deny with zero mutation',
      expected_negative: 'Idempotency conflict, unauthorized mutation, range bypass, stale revision, forged token, revoked session, client completion authority, repo target dir, or premature decision lock fails',
    },
    envelope_matrix_summary: probes.matrix,
    decision_locks: {
      D01_locked: false,
      D02_locked: false,
      D20_locked: false,
      external_spend_usd: 0,
      public_release_authorized: false,
    },
    independent_review: {
      review_id: 'AP-202-01-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, probes, ctx: { schema, gm1Acc, decDoc, probes, env } };
}

function runNegativeControls(ctx) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const controls = [
    ['real_cli_conflict_idempotency_denied', c => { c.probes.real_negatives.conflict = 0; }],
    ['real_cli_unauthorized_visitor_denied', c => { c.probes.real_negatives.visitor = 0; }],
    ['real_cli_out_of_range_denied', c => { c.probes.real_negatives.range = 0; }],
    ['real_cli_stale_revision_denied', c => { c.probes.real_negatives.stale_rev = 0; }],
    ['real_cli_forged_token_denied', c => { c.probes.real_negatives.forged = 0; }],
    ['real_cli_revoked_session_denied', c => { c.probes.real_negatives.revoked = 0; }],
    ['client_completion_authority_rejected', c => { c.schema.authority_model.client_completion_authority = true; }],
    ['premature_d02_or_d20_lock_rejected', c => { c.decDoc.decisions.find(d => d.id === 'D-20').value_accepted = true; }],
  ];
  return controls.map(([id, mut]) => {
    const copy = clone(ctx);
    mut(copy);
    let detected = false;
    let reason = null;
    try {
      assertAp20201(copy.schema, copy.gm1Acc, copy.decDoc, copy.probes, copy.env);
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
    throw new Error('stale_on_disk_ap_202_01_envelope_receipt_rerun_with_write');
  }
  const negatives = runNegativeControls(ctx);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-202-01-envelope.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    git_check: {
      branch: ctx.env.branch,
      head_sha: ctx.env.head_sha,
      remote_head_sha: ctx.env.remote_head_sha,
      ancestry_verified: ctx.env.is_gm1_ancestor_head && ctx.env.is_gm1_ancestor_remote,
    },
    probe_elapsed_ms: probes.elapsed_ms,
    envelope_matrix_cases: payload.envelope_matrix_summary.cases.length,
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
