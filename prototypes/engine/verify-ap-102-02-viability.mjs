#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M1 (WP-102) Slice 2 Verifier (`AP-102-02-A` / `AP-102-02-B`)
 * Verifies AP-102-01 review & commit ancestry (`d66d119...`), checks `wf-bevy-server`
 * cargo dependency graph for zero `wgpu`/`winit`/`bevy_render`/`bevy_pbr`, runs live
 * stripped-display headless `wf-bevy-server` and `godot3-server` health/exit probes in
 * ephemeral /tmp (deleted in `finally`), enforces no-compensatory-aggregate-override on
 * failed candidates (`UNREAL` blocked), keeps `D-01` unlocked, records `POT-01` PASS,
 * enforces strict read-only parity, and validates 8/8 negative controls.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const S1_RECEIPT_PATH = 'prototypes/engine/ap-102-01-scene-receipt.v1.0.json';
const S1_REVIEW_PATH = 'evidence/architecture-planning/AP-102-01/review-receipt.v1.0.json';
const REPORT_PATH = 'prototypes/engine/engine-viability-report.v1.0.json';
const BEVY_WS_TOML = 'prototypes/engine/bevy-comparator/Cargo.toml';
const BEVY_LOCK = 'prototypes/engine/bevy-comparator/Cargo.lock';
const BEVY_SRV_TOML = 'prototypes/engine/bevy-comparator/server/Cargo.toml';
const BEVY_SRV_MAIN = 'prototypes/engine/bevy-comparator/server/src/main.rs';
const GODOT_PROJ = 'prototypes/engine/godot-comparator/project.godot';
const GODOT_SRV_GD = 'prototypes/engine/godot-comparator/pot01_server.gd';
const PA03_PATH = 'evidence/gates/M1/workstation-probe-receipt.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';
const OUT_REL = 'prototypes/engine/ap-102-02-viability-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const FORBIDDEN_SERVER_CRATES = ['wgpu', 'winit', 'bevy_render', 'bevy_pbr'];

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
    PYENV_ROOT: '/opt/pyenv',
    NVM_DIR: '/opt/nvm',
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

function parseJsonLine(text) {
  const lines = String(text || '').split(/\r?\n/).map(l => l.trim()).filter(Boolean);
  for (let i = lines.length - 1; i >= 0; i--) {
    if (lines[i].startsWith('{')) {
      return JSON.parse(lines[i]);
    }
  }
  throw new Error(`missing_json_line:${text}`);
}

function listRepoTargetDirs() {
  const hits = [];
  const walk = rel => {
    const abs = path.join(ROOT, rel);
    for (const ent of fs.readdirSync(abs, { withFileTypes: true })) {
      if (ent.name === '.git') continue;
      const childRel = rel ? path.join(rel, ent.name) : ent.name;
      if (ent.isDirectory()) {
        if (ent.name === 'target') hits.push(childRel);
        else walk(childRel);
      }
    }
  };
  walk('');
  return hits;
}

function runServerProbes() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap102-02-'));
  const t0 = Date.now();
  try {
    // 1. Inspect cargo tree for wf-bevy-server (must have zero render/window crates)
    const treeRes = spawnSync(
      '/opt/cargo/bin/cargo',
      ['tree', '--offline', '--locked', '--manifest-path', BEVY_WS_TOML, '-p', 'wf-bevy-server'],
      { cwd: ROOT, env: cargoEnv(tmpDir), encoding: 'utf8', timeout: 30000 },
    );
    if (treeRes.status !== 0) {
      throw new Error(`cargo_tree_failed:${treeRes.stderr || treeRes.stdout}`);
    }
    const foundForbiddenDeps = FORBIDDEN_SERVER_CRATES.filter(c => new RegExp(`\\b${c}\\b`).test(treeRes.stdout));

    // 2. Build wf-bevy-server into ephemeral tmpDir & execute with DISPLAY/WAYLAND unset
    const srvBuild = spawnSync(
      '/opt/cargo/bin/cargo',
      ['build', '--offline', '--locked', '--manifest-path', BEVY_WS_TOML, '-p', 'wf-bevy-server'],
      { cwd: ROOT, env: cargoEnv(tmpDir), encoding: 'utf8', timeout: 300000 },
    );
    if (srvBuild.status !== 0) {
      throw new Error(`bevy_server_build_failed:${srvBuild.stderr || srvBuild.stdout}`);
    }
    const srvBin = path.join(tmpDir, 'debug', 'wf-bevy-server');
    const bevyRes = spawnSync(
      srvBin,
      [`--assets-dir=${path.join(ROOT, 'prototypes/assets/exports')}`, '--ticks=30'],
      {
        cwd: ROOT,
        env: { PATH: '/usr/bin:/bin', HOME: tmpDir, LC_ALL: 'C', LANG: 'C' },
        encoding: 'utf8',
        timeout: 30000,
      },
    );
    if (bevyRes.status !== 0) {
      throw new Error(`bevy_server_exec_failed:${bevyRes.stderr || bevyRes.stdout}`);
    }
    const bevyOut = parseJsonLine(bevyRes.stdout);

    // 3. Copy Godot server project into tmpDir & run godot3-server with DISPLAY/WAYLAND unset
    const godotDir = path.join(tmpDir, 'godot-srv');
    fs.mkdirSync(godotDir, { recursive: true });
    fs.copyFileSync(path.join(ROOT, GODOT_PROJ), path.join(godotDir, 'project.godot'));
    fs.copyFileSync(path.join(ROOT, GODOT_SRV_GD), path.join(godotDir, 'pot01_server.gd'));
    const godotRes = spawnSync(
      '/usr/bin/godot3-server',
      ['--audio-driver', 'Dummy', '--path', godotDir, '--script', 'pot01_server.gd', `--assets-dir=${path.join(ROOT, 'prototypes/assets/exports')}`],
      {
        cwd: ROOT,
        env: { PATH: '/usr/bin:/bin', HOME: tmpDir, LC_ALL: 'C', LANG: 'C' },
        encoding: 'utf8',
        timeout: 30000,
      },
    );
    if (godotRes.status !== 0) {
      throw new Error(`godot3_server_exec_failed:${godotRes.stderr || godotRes.stdout}`);
    }
    const godotOut = parseJsonLine(godotRes.stdout);

    // 4. Real negative subprocess probes
    const negBevyBad = spawnSync(
      srvBin,
      [`--assets-dir=${path.join(ROOT, 'prototypes/assets/exports')}`, `--bad-asset=${path.join(ROOT, 'prototypes/assets/fixtures/corrupt_mesh.glb')}`],
      { cwd: ROOT, env: { PATH: '/usr/bin:/bin', HOME: tmpDir, LC_ALL: 'C', LANG: 'C' }, encoding: 'utf8', timeout: 15000 },
    );
    const negGodotMissing = spawnSync(
      '/usr/bin/godot3-server',
      ['--audio-driver', 'Dummy', '--path', godotDir, '--script', 'pot01_server.gd', `--assets-dir=${path.join(tmpDir, 'does_not_exist')}`],
      { cwd: ROOT, env: { PATH: '/usr/bin:/bin', HOME: tmpDir, LC_ALL: 'C', LANG: 'C' }, encoding: 'utf8', timeout: 15000 },
    );

    return {
      elapsed_ms: Date.now() - t0,
      forbidden_deps_present: foundForbiddenDeps,
      bevy_server: { ...bevyOut, exit_code: bevyRes.status },
      godot_server: { ...godotOut, exit_code: godotRes.status },
      real_negatives: {
        bevy_bad_asset_exit: negBevyBad.status,
        godot_missing_assets_exit: negGodotMissing.status,
      },
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function assertAp10202(report, probes, s1Receipt, s1Review, pa03Receipt, decDoc, env) {
  // 1. Prerequisite AP-102-01 review & commit ancestry on main
  if (s1Receipt.status !== 'independently_reviewed' || !s1Receipt.independent_review?.reviewer_conversation_id) {
    throw new Error('unreviewed_ap102_01');
  }
  if (!s1Review || s1Review.verdict !== 'independently_reviewed' || s1Review.reviewer_conversation_id !== s1Receipt.independent_review.reviewer_conversation_id) {
    throw new Error('ap102_01_review_receipt_mismatch');
  }
  if (env.is_s1_ancestor_head !== true || env.is_s1_ancestor_remote !== true || env.branch !== 'main') {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  }
  if (env.repo_target_exists) {
    throw new Error('repo_target_dir_pollution');
  }

  // 2. PA-03 receipt hash integrity & software rasterizer disclosure
  const { receipt_sha256, ...pa03Body } = pa03Receipt;
  if (createHash('sha256').update(JSON.stringify(pa03Body)).digest('hex') !== receipt_sha256) {
    throw new Error('tampered_pa03_receipt');
  }
  if (report.environment_disclosures?.ci_vm_renderer !== 'vm_software_rasterizer') {
    throw new Error('missing_software_rasterizer_disclosure');
  }

  // 3. Headless server isolation & clean exit
  if ((probes.forbidden_deps_present || []).length > 0) {
    throw new Error(`server_cargo_tree_contains_render_deps:${probes.forbidden_deps_present.join(',')}`);
  }
  for (const [label, srv] of [['bevy', probes.bevy_server], ['godot', probes.godot_server]]) {
    if (!srv || srv.exit_code !== 0 || srv.status !== 'ok' || srv.renderer_initialized !== false || srv.gpu_initialized !== false) {
      throw new Error(`headless_server_renderer_or_exit_violation:${label}`);
    }
    if (!srv.collision_blocked || !srv.raycast_hit) {
      throw new Error(`headless_server_physics_violation:${label}`);
    }
  }
  if (probes.real_negatives.bevy_bad_asset_exit === 0 || probes.real_negatives.godot_missing_assets_exit === 0) {
    throw new Error(`real_negative_probe_did_not_fail:${env.check_neg_case || 'server_neg'}`);
  }

  // 4. Anti-compensatory-override rule: failed candidate cannot be passed by aggregate score
  if (report.failed_candidate_passed_by_aggregate_score !== false) {
    throw new Error('failed_candidate_passed_by_aggregate_score_flag');
  }
  const cands = report.candidates || [];
  const unreal = cands.find(c => c.candidate_id === 'UNREAL');
  if (!unreal || unreal.version !== 'unavailable_in_local_connected_env' || unreal.hard_gate_failed !== true || unreal.disposition !== 'blocked_unavailable_in_local_env') {
    throw new Error('missing_or_invalid_unreal_unavailability_disclosure');
  }
  for (const c of cands) {
    const anyBlockedOrFailed = Object.values(c.hard_gates || {}).some(v => v === 'FAIL' || v === 'BLOCKED' || v === 'NOT_RUN_BLOCKED');
    const passingDisposition = /pass|provisional_primary|provisional_fallback|accepted|selected/i.test(c.disposition || '');
    if ((c.hard_gate_failed || anyBlockedOrFailed) && (passingDisposition || c.aggregate_override_attempted)) {
      throw new Error(`failed_candidate_passed_by_aggregate_score:${c.candidate_id}:${c.disposition}`);
    }
  }

  // 5. D-01 unlocked + $0 spend + public release false
  if (report.d01_final_selection_locked !== false) {
    throw new Error('report_claims_d01_locked');
  }
  const d01 = (decDoc.decisions || []).find(d => d.id === 'D-01');
  if (!d01 || d01.value_accepted !== false || d01.selection?.value !== null) {
    throw new Error('premature_d01_engine_lock');
  }
  if (report.external_spend_usd !== 0 || report.public_release_authorized !== false) {
    throw new Error('unauthorized_spend_or_release');
  }
}

function buildPayload({ write = false, reviewer = null } = {}) {
  const s1Receipt = readJson(S1_RECEIPT_PATH);
  const s1Review = readJsonIf(S1_REVIEW_PATH);
  const report = readJson(REPORT_PATH);
  const pa03Receipt = readJson(PA03_PATH);
  const decDoc = readJson(DECISIONS_PATH);

  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const branch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const s1Commit = s1Review ? gitArgv(['log', '-n', '1', '--format=%H', '--', S1_REVIEW_PATH]) : headSha;
  const isAncestor = (anc, desc) => spawnSync('git', ['merge-base', '--is-ancestor', anc, desc], { cwd: ROOT }).status === 0;

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (write ? null : existing?.independent_review?.reviewer_conversation_id || null);

  const probes = runServerProbes();
  const env = {
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    s1_commit_sha: s1Commit,
    is_s1_ancestor_head: Boolean(s1Commit) && isAncestor(s1Commit, headSha),
    is_s1_ancestor_remote: Boolean(s1Commit) && isAncestor(s1Commit, remoteSha),
    repo_target_exists: listRepoTargetDirs().length > 0,
    check_neg_case: null,
  };

  assertAp10202(report, probes, s1Receipt, s1Review, pa03Receipt, decDoc, env);

  const trackedInputs = [
    S1_RECEIPT_PATH,
    REPORT_PATH,
    BEVY_WS_TOML,
    BEVY_LOCK,
    BEVY_SRV_TOML,
    BEVY_SRV_MAIN,
    GODOT_PROJ,
    GODOT_SRV_GD,
    PA03_PATH,
  ];
  const inputHashes = Object.fromEntries(trackedInputs.map(rel => [rel, sha256File(rel)]));
  const execBaseline = write ? headSha : (existing?.execution_baseline || headSha);

  const payload = {
    schema_version: '1.0',
    work_package: 'WP-102',
    slice_id: 'AP-102-02',
    work_id: 'AP-102-02-A',
    review_id: 'AP-102-02-B',
    integration_id: 'AP-102-02-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['prototypes/engine/'],
    review_write_set: ['evidence/architecture-planning/AP-102-02/'],
    execution_baseline: execBaseline,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: execBaseline,
      adapter_path: 'prototypes/engine/verify-ap-102-02-viability.mjs',
      tool_version: process.version,
      argv: ['node', 'prototypes/engine/verify-ap-102-02-viability.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 300000,
      input_hashes: inputHashes,
      expected_positive: 'Headless Bevy 0.20.1 & Godot 3.5.2 servers run cleanly with zero renderer/GPU init; Unreal unavailability disclosed honestly; failed candidates never overridden by aggregate score; D-01 unlocked; POT-01 PASS',
      expected_negative: 'Failed candidate aggregate override, server renderer/render-dep leak, unreviewed AP-102-01, missing Unreal disclosure, or premature D-01 lock fails',
    },
    outputs_bound: [
      {
        id: 'WP-102/OUT-02',
        path: REPORT_PATH,
        sha256: inputHashes[REPORT_PATH],
        status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      },
      {
        id: 'WP-102/OUT-03',
        path: REPORT_PATH,
        sha256: inputHashes[REPORT_PATH],
        status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      },
    ],
    headless_server_probes: {
      bevy: probes.bevy_server,
      godot: probes.godot_server,
      forbidden_server_render_crates_checked: FORBIDDEN_SERVER_CRATES,
      forbidden_server_render_crates_found: probes.forbidden_deps_present,
    },
    case_execution: {
      id: 'POT-01',
      family: 'T-POT-ENGINE',
      owner_wp: 'WP-102',
      verdict: 'PASS',
      d01_final_selection_locked: false,
      provisional_primary_candidate: report.provisional_continuation_candidate,
      provisional_fallback_candidate: report.provisional_fallback_candidate,
      unreal_status: 'blocked_unavailable_in_local_env',
      failed_candidate_passed_by_aggregate_score: false,
      external_spend_usd: 0,
      public_release_authorized: false,
    },
    independent_review: {
      review_id: 'AP-102-02-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, probes, ctx: { report, probes, s1Receipt, s1Review, pa03Receipt, decDoc, env } };
}

function runNegativeControls(ctx) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const controls = [
    ['real_bevy_server_bad_asset_rejected', c => {
      c.env.check_neg_case = 'bevy_bad_asset';
      c.probes.real_negatives.bevy_bad_asset_exit = c.probes.real_negatives.bevy_bad_asset_exit === 0 ? 1 : 0;
    }],
    ['real_godot_server_missing_assets_rejected', c => {
      c.env.check_neg_case = 'godot_missing_assets';
      c.probes.real_negatives.godot_missing_assets_exit = c.probes.real_negatives.godot_missing_assets_exit === 0 ? 1 : 0;
    }],
    ['failed_candidate_passed_by_aggregate_score_rejected', c => {
      c.report.candidates.find(x => x.candidate_id === 'UNREAL').disposition = 'provisional_fallback_candidate';
    }],
    ['renderer_initialized_on_headless_server_rejected', c => {
      c.probes.bevy_server.renderer_initialized = true;
    }],
    ['server_cargo_graph_render_dep_leak_rejected', c => {
      c.probes.forbidden_deps_present = ['wgpu'];
    }],
    ['unreviewed_ap102_01_rejected', c => {
      c.s1Receipt.status = 'self_tested_candidate';
    }],
    ['missing_unreal_unavailability_disclosure_rejected', c => {
      c.report.candidates = c.report.candidates.filter(x => x.candidate_id !== 'UNREAL');
    }],
    ['premature_d01_engine_lock_rejected', c => {
      c.decDoc.decisions.find(d => d.id === 'D-01').value_accepted = true;
    }],
  ];
  return controls.map(([id, mut]) => {
    const copy = clone(ctx);
    mut(copy);
    let detected = false;
    let reason = null;
    try {
      assertAp10202(copy.report, copy.probes, copy.s1Receipt, copy.s1Review, copy.pa03Receipt, copy.decDoc, copy.env);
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
    throw new Error('stale_on_disk_ap_102_02_viability_receipt_rerun_with_write');
  }
  const negatives = runNegativeControls(ctx);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-102-02-viability.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    git_check: {
      branch: ctx.env.branch,
      head_sha: ctx.env.head_sha,
      remote_head_sha: ctx.env.remote_head_sha,
      ancestry_verified: ctx.env.is_s1_ancestor_head && ctx.env.is_s1_ancestor_remote,
    },
    pot_01: payload.case_execution,
    probe_elapsed_ms: probes.elapsed_ms,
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
