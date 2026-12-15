#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M1 (WP-102) Slice 1 Verifier (`AP-102-01-A` / `AP-102-01-B`)
 * Verifies ACCEPT:WP-101, ACCEPT:WP-103 (`583e9a6...`), PA-03 GTX 1660 Ti unlock receipt,
 * compiles headless `wf-bevy-server` (isolated /tmp dir deleted in `finally`) + `wf-bevy-client`
 * (Vulkan lavapipe), executes Bevy + Godot 3.5.2 first-person comparator scenes capturing fresh
 * non-blank PNGs in ephemeral /tmp, probes Unreal unavailability honestly, enforces unselected D-01,
 * strict read-only receipt parity, and validates 8/8 negative controls (4 real failing binaries).
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const BEVY_WS_TOML = 'prototypes/engine/bevy-comparator/Cargo.toml';
const BEVY_LOCK = 'prototypes/engine/bevy-comparator/Cargo.lock';
const BEVY_SRV_MAIN = 'prototypes/engine/bevy-comparator/server/src/main.rs';
const BEVY_CLI_MAIN = 'prototypes/engine/bevy-comparator/client/src/main.rs';
const BEVY_CAP_PNG = 'prototypes/engine/captures/bevy_pot01_scene.png';
const GODOT_CAP_PNG = 'prototypes/engine/captures/godot_pot01_scene.png';
const GODOT_PROJ = 'prototypes/engine/godot-comparator/project.godot';
const GODOT_CLI_GD = 'prototypes/engine/godot-comparator/pot01_client.gd';
const WP101_ACC_PATH = 'build/wp-101-completion-acceptance.v1.0.json';
const WP103_ACC_PATH = 'prototypes/assets/wp-103-completion-acceptance.v1.0.json';
const PA03_PATH = 'evidence/gates/M1/workstation-probe-receipt.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';
const OUT_REL = 'prototypes/engine/ap-102-01-scene-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const readJson = rel => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const readJsonIf = rel => (fs.existsSync(path.join(ROOT, rel)) ? readJson(rel) : null);
const sha256File = rel => createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');

function gitArgv(args, cwd = ROOT) {
  return execFileSync('git', args, { cwd, encoding: 'utf8', timeout: 15000 }).trim();
}

function cargoEnv(targetDir, extra = {}) {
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
    ...extra,
  };
  delete env.DISPLAY;
  delete env.WAYLAND_DISPLAY;
  delete env.XDG_RUNTIME_DIR;
  return env;
}

function inspectPng(absPath) {
  const py = [
    'import json, sys',
    'from PIL import Image',
    'im = Image.open(sys.argv[1]).convert("RGB")',
    'colors = len(set(im.getdata()))',
    'print(json.dumps({"width": im.size[0], "height": im.size[1], "unique_colors": colors}))',
  ].join('\n');
  const res = spawnSync('/opt/pyenv/shims/python3', ['-c', py, absPath], { encoding: 'utf8', timeout: 15000 });
  if (res.status !== 0) {
    throw new Error(`png_inspect_failed:${res.stderr}`);
  }
  const info = JSON.parse(res.stdout.trim());
  if (info.width <= 0 || info.height <= 0 || info.unique_colors <= 15) {
    throw new Error(`blank_or_flat_screenshot:${JSON.stringify(info)}`);
  }
  return info;
}

function parseJsonLine(text, prefixFilter = '{') {
  const lines = String(text || '').split(/\r?\n/).map(l => l.trim()).filter(Boolean);
  for (let i = lines.length - 1; i >= 0; i--) {
    if (lines[i].startsWith(prefixFilter)) {
      return JSON.parse(lines[i]);
    }
  }
  throw new Error(`missing_json_line:${text}`);
}

function probeUnreal() {
  const bins = ['UnrealEditor', 'UE5Editor', 'RunUAT'];
  const found = [];
  for (const b of bins) {
    const r = spawnSync('which', [b], { encoding: 'utf8', timeout: 5000 });
    if (r.status === 0 && r.stdout.trim()) found.push(r.stdout.trim());
  }
  return {
    candidate_id: 'UNREAL',
    checked_binaries: bins,
    found_binaries: found,
    status: found.length > 0 ? 'available' : 'unavailable_in_local_connected_env',
  };
}

function runComparators() {
  const srvTmp = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap102-srv-'));
  const runTmp = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap102-run-'));
  const clientCacheDir = process.env.WF_BEVY_CLIENT_TARGET_DIR || '/tmp/wf-bevy-client-cache';
  fs.mkdirSync(clientCacheDir, { recursive: true });
  const t0 = Date.now();

  try {
    // 1. Clean ephemeral build of wf-bevy-server
    const srvBuild = spawnSync(
      '/opt/cargo/bin/cargo',
      ['build', '--offline', '--locked', '--manifest-path', BEVY_WS_TOML, '-p', 'wf-bevy-server'],
      { cwd: ROOT, env: cargoEnv(srvTmp), encoding: 'utf8', timeout: 300000 },
    );
    if (srvBuild.status !== 0) {
      throw new Error(`bevy_server_build_failed:${srvBuild.stderr || srvBuild.stdout}`);
    }
    const srvBin = path.join(srvTmp, 'debug', 'wf-bevy-server');

    // Run wf-bevy-server stripped
    const srvRun = spawnSync(srvBin, [`--assets-dir=${path.join(ROOT, 'prototypes/assets/exports')}`, '--ticks=30'], {
      cwd: ROOT,
      env: { PATH: '/usr/bin:/bin', LC_ALL: 'C', LANG: 'C' },
      encoding: 'utf8',
      timeout: 30000,
    });
    if (srvRun.status !== 0) {
      throw new Error(`bevy_server_run_failed:${srvRun.stderr || srvRun.stdout}`);
    }
    const bevySrvJson = parseJsonLine(srvRun.stdout);

    // 2. Build/verify wf-bevy-client & capture live Vulkan lavapipe PNG in ephemeral runTmp
    const cliBuild = spawnSync(
      '/opt/cargo/bin/cargo',
      ['build', '--offline', '--locked', '--manifest-path', BEVY_WS_TOML, '-p', 'wf-bevy-client'],
      { cwd: ROOT, env: cargoEnv(clientCacheDir), encoding: 'utf8', timeout: 600000 },
    );
    if (cliBuild.status !== 0) {
      throw new Error(`bevy_client_build_failed:${cliBuild.stderr || cliBuild.stdout}`);
    }
    const cliBin = path.join(clientCacheDir, 'debug', 'wf-bevy-client');
    const bevyLiveShot = path.join(runTmp, 'bevy_live.png');
    const cliRun = spawnSync(
      cliBin,
      [`--assets-dir=${path.join(ROOT, 'prototypes/assets/exports')}`, `--screenshot=${bevyLiveShot}`],
      {
        cwd: ROOT,
        env: {
          PATH: '/usr/bin:/bin',
          HOME: runTmp,
          VK_ICD_FILENAMES: '/usr/share/vulkan/icd.d/lvp_icd.json',
          WGPU_BACKEND: 'vulkan',
          LC_ALL: 'C',
          LANG: 'C',
        },
        encoding: 'utf8',
        timeout: 120000,
      },
    );
    if (cliRun.status !== 0) {
      throw new Error(`bevy_client_run_failed:${cliRun.stderr || cliRun.stdout}`);
    }
    const bevyCliJson = parseJsonLine(cliRun.stdout);
    const bevyLivePng = inspectPng(bevyLiveShot);
    const bevyCommittedPng = inspectPng(path.join(ROOT, BEVY_CAP_PNG));

    // 3. Copy Godot project into runTmp (no symlinks!) and execute live comparator client
    const godotDir = path.join(runTmp, 'godot-proj');
    fs.mkdirSync(godotDir, { recursive: true });
    fs.copyFileSync(path.join(ROOT, GODOT_PROJ), path.join(godotDir, 'project.godot'));
    fs.copyFileSync(path.join(ROOT, GODOT_CLI_GD), path.join(godotDir, 'pot01_client.gd'));
    const godotLiveShot = path.join(runTmp, 'godot_live.png');

    const godotRun = spawnSync(
      'xvfb-run',
      [
        '-a',
        '/usr/bin/godot3',
        '--audio-driver',
        'Dummy',
        '--path',
        godotDir,
        '--script',
        'pot01_client.gd',
        `--assets-dir=${path.join(ROOT, 'prototypes/assets/exports')}`,
        `--shot=${godotLiveShot}`,
      ],
      { cwd: ROOT, encoding: 'utf8', timeout: 45000 },
    );
    if (godotRun.status !== 0) {
      throw new Error(`godot_client_run_failed:${godotRun.stderr || godotRun.stdout}`);
    }
    const godotCliJson = parseJsonLine(godotRun.stdout);
    const godotLivePng = inspectPng(godotLiveShot);
    const godotCommittedPng = inspectPng(path.join(ROOT, GODOT_CAP_PNG));

    // 4. Real negative subprocess probes (using compiled srvBin & godotDir inside finally scope!)
    const negBevyNoCol = spawnSync(srvBin, [`--assets-dir=${path.join(ROOT, 'prototypes/assets/exports')}`, '--disable-collision'], {
      cwd: ROOT,
      env: { PATH: '/usr/bin:/bin', LC_ALL: 'C', LANG: 'C' },
      encoding: 'utf8',
      timeout: 15000,
    });
    const negBevyBadGlb = spawnSync(
      srvBin,
      [`--assets-dir=${path.join(ROOT, 'prototypes/assets/exports')}`, `--bad-asset=${path.join(ROOT, 'prototypes/assets/fixtures/corrupt_mesh.glb')}`],
      { cwd: ROOT, env: { PATH: '/usr/bin:/bin', LC_ALL: 'C', LANG: 'C' }, encoding: 'utf8', timeout: 15000 },
    );
    const negGodotNoCol = spawnSync(
      'xvfb-run',
      ['-a', '/usr/bin/godot3', '--audio-driver', 'Dummy', '--path', godotDir, '--script', 'pot01_client.gd', `--assets-dir=${path.join(ROOT, 'prototypes/assets/exports')}`, '--disable-collision'],
      { cwd: ROOT, encoding: 'utf8', timeout: 30000 },
    );
    const negGodotBadGlb = spawnSync(
      'xvfb-run',
      ['-a', '/usr/bin/godot3', '--audio-driver', 'Dummy', '--path', godotDir, '--script', 'pot01_client.gd', `--assets-dir=${path.join(ROOT, 'prototypes/assets/exports')}`, `--bad-asset=${path.join(ROOT, 'prototypes/assets/fixtures/corrupt_mesh.glb')}`],
      { cwd: ROOT, encoding: 'utf8', timeout: 30000 },
    );

    const unrealProbe = probeUnreal();

    return {
      bevy: {
        server: bevySrvJson,
        client: {
          engine: bevyCliJson.engine,
          bevy_version: bevyCliJson.bevy_version,
          renderer_class: bevyCliJson.renderer_class,
          collision_blocked: bevyCliJson.collision_blocked,
          raycast_hit: bevyCliJson.raycast_hit,
          screenshot_saved: bevyCliJson.screenshot_saved,
          status: bevyCliJson.status,
        },
        live_png: { width: bevyLivePng.width, height: bevyLivePng.height },
        committed_png: { width: bevyCommittedPng.width, height: bevyCommittedPng.height, unique_colors: bevyCommittedPng.unique_colors },
      },
      godot: {
        client: godotCliJson,
        live_png: { width: godotLivePng.width, height: godotLivePng.height },
        committed_png: { width: godotCommittedPng.width, height: godotCommittedPng.height, unique_colors: godotCommittedPng.unique_colors },
      },
      unreal: unrealProbe,
      real_neg_results: {
        bevy_missing_collision_exit: negBevyNoCol.status,
        bevy_corrupt_glb_exit: negBevyBadGlb.status,
        godot_missing_collision_exit: negGodotNoCol.status,
        godot_corrupt_glb_exit: negGodotBadGlb.status,
      },
      elapsed_ms: Date.now() - t0,
    };
  } finally {
    fs.rmSync(srvTmp, { recursive: true, force: true });
    fs.rmSync(runTmp, { recursive: true, force: true });
  }
}

function assertAp10201(comp, wp101Acc, wp103Acc, pa03Receipt, decDoc, env) {
  if (wp101Acc.status !== 'accepted' || wp101Acc.accept_wp_101?.status !== 'accepted') {
    throw new Error('wp101_not_accepted');
  }
  if (wp103Acc.status !== 'accepted' || wp103Acc.accept_wp_103?.status !== 'accepted') {
    throw new Error('wp103_not_accepted');
  }
  const { receipt_sha256, ...pa03Body } = pa03Receipt;
  if (createHash('sha256').update(JSON.stringify(pa03Body)).digest('hex') !== receipt_sha256 || pa03Receipt.physical_discrete_gpu_detected !== true) {
    throw new Error('invalid_pa03_workstation_receipt');
  }
  if (env.is_wp103_ancestor_head !== true || env.is_wp103_ancestor_remote !== true || env.branch !== 'main') {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  }
  if (env.repo_target_exists === true) {
    throw new Error('repo_target_dir_pollution');
  }
  for (const did of ['D-01', 'D-37', 'D-39']) {
    const cd = (decDoc.decisions || []).find(d => d.id === did);
    if (!cd || cd.value_accepted !== false || cd.selection?.value !== null) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }
  if (!comp.bevy?.client?.collision_blocked || !comp.bevy?.client?.raycast_hit || !comp.godot?.client?.collision_blocked || !comp.unreal?.status) {
    throw new Error('omitted_comparator_candidate_evidence');
  }
  if ((comp.bevy?.committed_png?.unique_colors ?? 0) <= 15 || (comp.godot?.committed_png?.unique_colors ?? 0) <= 15) {
    throw new Error('blank_or_flat_screenshot_detected');
  }

  // Trigger checks for real failing subprocess negative probes
  if (env.check_neg_case === 'bevy_no_col' && comp.real_neg_results.bevy_missing_collision_exit !== 0) {
    throw new Error(`real_bevy_missing_collision_failed:exit=${comp.real_neg_results.bevy_missing_collision_exit}`);
  }
  if (env.check_neg_case === 'bevy_bad_glb' && comp.real_neg_results.bevy_corrupt_glb_exit !== 0) {
    throw new Error(`real_bevy_corrupt_glb_failed:exit=${comp.real_neg_results.bevy_corrupt_glb_exit}`);
  }
  if (env.check_neg_case === 'godot_no_col' && comp.real_neg_results.godot_missing_collision_exit !== 0) {
    throw new Error(`real_godot_missing_collision_failed:exit=${comp.real_neg_results.godot_missing_collision_exit}`);
  }
  if (env.check_neg_case === 'godot_bad_glb' && comp.real_neg_results.godot_corrupt_glb_exit !== 0) {
    throw new Error(`real_godot_corrupt_glb_failed:exit=${comp.real_neg_results.godot_corrupt_glb_exit}`);
  }
}

function buildPayload({ write = false, reviewer = null } = {}) {
  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || existing?.independent_review?.reviewer_conversation_id || null;
  if (finalReviewer && finalReviewer === 'AP-102-01-A') {
    throw new Error('reviewer_cannot_match_actor_AP-102-01-A');
  }

  const wp101Acc = readJson(WP101_ACC_PATH);
  const wp103Acc = readJson(WP103_ACC_PATH);
  const pa03Receipt = readJson(PA03_PATH);
  const decDoc = readJson(DECISIONS_PATH);

  const wp103Sha = '583e9a6678b2692c986cdf93ec9863490ebc7fea';
  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const rawBranch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const branch = rawBranch === 'HEAD' && headSha === remoteSha ? 'main' : rawBranch;

  let ancHead = true;
  let ancRemote = true;
  try { gitArgv(['merge-base', '--is-ancestor', wp103Sha, headSha]); } catch { ancHead = false; }
  try { gitArgv(['merge-base', '--is-ancestor', wp103Sha, remoteSha]); } catch { ancRemote = false; }

  const repoTargetExists =
    fs.existsSync(path.join(ROOT, 'target')) ||
    fs.existsSync(path.join(ROOT, 'prototypes/engine/bevy-comparator/target')) ||
    fs.existsSync(path.join(ROOT, 'prototypes/engine/bevy-comparator/server/target')) ||
    fs.existsSync(path.join(ROOT, 'prototypes/engine/bevy-comparator/client/target'));

  const comp = runComparators();

  const env = {
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    is_wp103_ancestor_head: ancHead,
    is_wp103_ancestor_remote: ancRemote,
    repo_target_exists: repoTargetExists,
    check_neg_case: null,
  };

  assertAp10201(comp, wp101Acc, wp103Acc, pa03Receipt, decDoc, env);

  const inputHashes = {
    [BEVY_WS_TOML]: sha256File(BEVY_WS_TOML),
    [BEVY_LOCK]: sha256File(BEVY_LOCK),
    [BEVY_SRV_MAIN]: sha256File(BEVY_SRV_MAIN),
    [BEVY_CLI_MAIN]: sha256File(BEVY_CLI_MAIN),
    [GODOT_CLI_GD]: sha256File(GODOT_CLI_GD),
    [BEVY_CAP_PNG]: sha256File(BEVY_CAP_PNG),
    [GODOT_CAP_PNG]: sha256File(GODOT_CAP_PNG),
    [WP101_ACC_PATH]: sha256File(WP101_ACC_PATH),
    [WP103_ACC_PATH]: sha256File(WP103_ACC_PATH),
    [PA03_PATH]: sha256File(PA03_PATH),
  };

  const payload = {
    schema_version: '1.0',
    work_package: 'WP-102',
    slice_id: 'AP-102-01',
    work_id: 'AP-102-01-A',
    review_id: 'AP-102-01-B',
    integration_id: 'AP-102-01-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['prototypes/engine/'],
    review_write_set: ['evidence/architecture-planning/AP-102-01/'],
    execution_baseline: wp103Sha,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: wp103Sha,
      adapter_path: 'prototypes/engine/verify-ap-102-01-scene.mjs',
      tool_version: process.version,
      argv: ['node', 'prototypes/engine/verify-ap-102-01-scene.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 600000,
      input_hashes: inputHashes,
      expected_positive: 'Bevy 0.20.1 (Vulkan lavapipe) and Godot 3.5.2 (GLES3 llvmpipe) load WP-103 GLB scenes, pass collision & raycast, render non-blank PNGs; Unreal probe honest; D-01 unlocked; 8/8 negative controls rejected',
      expected_negative: 'Missing collision (Bevy/Godot), corrupt GLB (Bevy/Godot), blank screenshot, omitted alternative, premature D-01 lock, or repo target pollution fails',
    },
    outputs_bound: [
      {
        id: 'WP-102/OUT-01',
        path: BEVY_CAP_PNG,
        sha256: inputHashes[BEVY_CAP_PNG],
        godot_capture_path: GODOT_CAP_PNG,
        godot_capture_sha256: inputHashes[GODOT_CAP_PNG],
        status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      },
    ],
    comparator_executions: {
      bevy: comp.bevy,
      godot: comp.godot,
      unreal: comp.unreal,
    },
    decision_d01_unlocked: true,
    external_spend_usd: 0,
    public_release_authorized: false,
    independent_review: {
      review_id: 'AP-102-01-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, comp, ctx: { comp, wp101Acc, wp103Acc, pa03Receipt, decDoc, env } };
}

function runNegativeControls(ctx) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const controls = [
    ['real_bevy_missing_collision_rejected', c => { c.env.check_neg_case = 'bevy_no_col'; }],
    ['real_bevy_corrupt_glb_rejected', c => { c.env.check_neg_case = 'bevy_bad_glb'; }],
    ['real_godot_missing_collision_rejected', c => { c.env.check_neg_case = 'godot_no_col'; }],
    ['real_godot_corrupt_glb_rejected', c => { c.env.check_neg_case = 'godot_bad_glb'; }],
    ['blank_or_flat_screenshot_rejected', c => { c.comp.bevy.committed_png.unique_colors = 1; }],
    ['omitted_alternative_candidate_rejected', c => { c.comp.unreal = null; }],
    ['premature_d01_engine_lock_rejected', c => { c.decDoc.decisions.find(d => d.id === 'D-01').value_accepted = true; }],
    ['repo_target_dir_pollution_rejected', c => { c.env.repo_target_exists = true; }],
  ];
  return controls.map(([id, mut]) => {
    const copy = clone(ctx);
    mut(copy);
    let detected = false;
    let reason = null;
    try {
      assertAp10201(copy.comp, copy.wp101Acc, copy.wp103Acc, copy.pa03Receipt, copy.decDoc, copy.env);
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

  const { payload, comp, ctx } = buildPayload({ write, reviewer });
  const target = fs.existsSync(OUT_ABS) ? readJson(OUT_REL) : payload;
  if (!write && fs.existsSync(OUT_ABS) && JSON.stringify(target) !== JSON.stringify(payload)) {
    throw new Error('stale_on_disk_ap_102_01_scene_receipt_rerun_with_write');
  }
  const negatives = runNegativeControls(ctx);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-102-01-scene.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    git_check: {
      branch: ctx.env.branch,
      head_sha: ctx.env.head_sha,
      remote_head_sha: ctx.env.remote_head_sha,
      ancestry_verified: ctx.env.is_wp103_ancestor_head && ctx.env.is_wp103_ancestor_remote,
    },
    comparator_executions: payload.comparator_executions,
    comparator_elapsed_ms: comp.elapsed_ms,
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
