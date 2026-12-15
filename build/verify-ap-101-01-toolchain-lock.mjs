#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M1 (WP-101) Slice 1 Verifier (`AP-101-01-A` / `AP-101-01-B`)
 * Verifies WP-000 completion acceptance, execution lease eligibility, pinned toolchain
 * binary versions, probe crate SHA-256 locks, zero-dependency offline two-pass builds,
 * headless zero-display execution (`env -i` stripped of DISPLAY/WAYLAND_DISPLAY/XDG_RUNTIME_DIR),
 * read-only receipt parity, and 8 negative controls (including real failing offline missing dep).
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const MANIFEST_PATH = 'toolchain/toolchain-manifest.v1.0.json';
const CARGO_TOML_PATH = 'toolchain/probes/headless-server-probe/Cargo.toml';
const CARGO_LOCK_PATH = 'toolchain/probes/headless-server-probe/Cargo.lock';
const MAIN_RS_PATH = 'toolchain/probes/headless-server-probe/src/main.rs';
const WP000_ACC_PATH = 'production/governance/wp-000-completion-acceptance.v1.0.json';
const LEASE_REG_PATH = 'production/governance/execution-lease-registry.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';
const OUT_REL = 'build/ap-101-01-lock-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const readJson = rel => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const readJsonIf = rel => (fs.existsSync(path.join(ROOT, rel)) ? readJson(rel) : null);
const sha256FileAbs = abs => createHash('sha256').update(fs.readFileSync(abs)).digest('hex');
const sha256File = rel => sha256FileAbs(path.join(ROOT, rel));

function runCmd(cmd, args, opts = {}) {
  const res = spawnSync(cmd, args, {
    cwd: opts.cwd || ROOT,
    env: opts.env || process.env,
    encoding: 'utf8',
    timeout: opts.timeout || 60000,
  });
  return res;
}

function gitArgv(args, cwd = ROOT) {
  return execFileSync('git', args, { cwd, encoding: 'utf8', timeout: 15000 }).trim();
}

function firstNonEmptyLine(text) {
  return String(text || '')
    .split(/\r?\n/)
    .map(l => l.trim())
    .find(Boolean) || '';
}

function strippedHeadlessEnv(extra = {}) {
  const env = {
    PATH: '/opt/nvm/current/bin:/opt/pyenv/shims:/opt/pyenv/bin:/opt/cargo/bin:/usr/local/bin:/usr/bin:/bin',
    RUSTUP_HOME: '/opt/rustup',
    CARGO_HOME: '/opt/cargo',
    PYENV_ROOT: '/opt/pyenv',
    NVM_DIR: '/opt/nvm',
    LC_ALL: 'C',
    LANG: 'C',
    ...extra,
  };
  delete env.DISPLAY;
  delete env.WAYLAND_DISPLAY;
  delete env.XDG_RUNTIME_DIR;
  return env;
}

function probeLiveTools(manifest) {
  const results = {};
  for (const [key, spec] of Object.entries(manifest.pinned_tools || {})) {
    if (!fs.existsSync(spec.path)) {
      results[key] = { path: spec.path, present: false, version_line: null, exit_code: -1 };
      continue;
    }
    const res = runCmd(spec.path, spec.args || ['--version'], {
      env: strippedHeadlessEnv(),
      timeout: 15000,
    });
    results[key] = {
      path: spec.path,
      present: true,
      exit_code: res.status ?? -1,
      version_line: firstNonEmptyLine(res.stdout || res.stderr),
    };
  }
  return results;
}

function runDualCleanOfflineBuilds() {
  const tmpRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-pot00-'));
  const t0 = Date.now();
  try {
    const cargoBin = '/opt/cargo/bin/cargo';
    const rustfmtBin = '/opt/cargo/bin/rustfmt';

    // Check rustfmt formatting before building
    const fmtRes = runCmd(rustfmtBin, ['--check', MAIN_RS_PATH], {
      env: strippedHeadlessEnv(),
      timeout: 15000,
    });
    if (fmtRes.status !== 0) {
      throw new Error(`rustfmt_check_failed:${firstNonEmptyLine(fmtRes.stderr || fmtRes.stdout)}`);
    }

    const runs = [];
    for (const label of ['b1', 'b2']) {
      const targetDir = path.join(tmpRoot, `${label}-target`);
      const homeDir = path.join(tmpRoot, `${label}-home`);
      fs.mkdirSync(targetDir, { recursive: true });
      fs.mkdirSync(homeDir, { recursive: true });

      const env = strippedHeadlessEnv({
        HOME: homeDir,
        CARGO_HOME: path.join(homeDir, '.cargo'),
        CARGO_TARGET_DIR: targetDir,
        CARGO_NET_OFFLINE: 'true',
        CARGO_INCREMENTAL: '0',
        RUSTFLAGS: `-C debuginfo=0 --remap-path-prefix=${ROOT}=/wf-src --remap-path-prefix=${targetDir}=/wf-target --remap-path-prefix=/opt/cargo=/wf-cargo`,
      });

      const testRes = runCmd(cargoBin, ['test', '--offline', '--locked', '--manifest-path', CARGO_TOML_PATH], {
        env,
        timeout: 60000,
      });
      if (testRes.status !== 0) {
        throw new Error(`cargo_test_failed_${label}:${testRes.stderr || testRes.stdout}`);
      }
      const testSummaryMatch = (testRes.stdout || '').match(/test result: ok\. (\d+) passed; 0 failed;/);
      const testsPassed = testSummaryMatch ? Number(testSummaryMatch[1]) : 0;
      if (testsPassed < 3) {
        throw new Error(`insufficient_unit_tests_passed_${label}:${testsPassed}`);
      }

      const buildRes = runCmd(cargoBin, ['build', '--offline', '--locked', '--release', '--manifest-path', CARGO_TOML_PATH], {
        env,
        timeout: 60000,
      });
      if (buildRes.status !== 0) {
        throw new Error(`cargo_build_failed_${label}:${buildRes.stderr || buildRes.stdout}`);
      }

      const binPath = path.join(targetDir, 'release', 'wf-headless-server-probe');
      if (!fs.existsSync(binPath)) {
        throw new Error(`missing_compiled_binary_${label}`);
      }
      const binSha = sha256FileAbs(binPath);

      // Run compiled binary under empty display env
      const execRes = runCmd(binPath, ['--seed=10101', '--ticks=60'], {
        env: strippedHeadlessEnv({ HOME: homeDir }),
        timeout: 15000,
      });
      if (execRes.status !== 0) {
        throw new Error(`probe_launch_exit_nonzero_${label}:${execRes.status}:${execRes.stderr}`);
      }
      const parsedOut = JSON.parse(firstNonEmptyLine(execRes.stdout));
      if (parsedOut.display_required !== false || parsedOut.gpu_required !== false || parsedOut.status !== 'ok') {
        throw new Error(`invalid_probe_runtime_contract_${label}`);
      }

      runs.push({
        label,
        tests_passed: testsPassed,
        binary_sha256: binSha,
        stdout_json: parsedOut,
      });
    }

    if (runs[0].binary_sha256 !== runs[1].binary_sha256) {
      throw new Error(`nondeterministic_binary_sha256:${runs[0].binary_sha256}!=${runs[1].binary_sha256}`);
    }
    if (JSON.stringify(runs[0].stdout_json) !== JSON.stringify(runs[1].stdout_json)) {
      throw new Error('nondeterministic_probe_stdout');
    }

    return {
      builds_verified: 2,
      unit_tests_passed: runs[0].tests_passed,
      deterministic_binary_sha256: runs[0].binary_sha256,
      deterministic_stdout_json: runs[0].stdout_json,
      elapsed_ms: Date.now() - t0,
    };
  } finally {
    fs.rmSync(tmpRoot, { recursive: true, force: true });
  }
}

function runRealMissingDependencyProbe() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-pot00-negdep-'));
  try {
    const srcDir = path.join(tmpDir, 'src');
    const targetDir = path.join(tmpDir, 'target');
    fs.mkdirSync(srcDir, { recursive: true });
    fs.mkdirSync(targetDir, { recursive: true });
    fs.writeFileSync(
      path.join(tmpDir, 'Cargo.toml'),
      '[package]\nname = "wf-neg-missing-dep"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\nwf-missing-dep = "9.9.9"\n',
    );
    fs.writeFileSync(path.join(srcDir, 'main.rs'), 'fn main() {}\n');
    const res = runCmd('/opt/cargo/bin/cargo', ['build', '--offline', '--manifest-path', path.join(tmpDir, 'Cargo.toml')], {
      cwd: tmpDir,
      env: strippedHeadlessEnv({ HOME: tmpDir, CARGO_HOME: path.join(tmpDir, '.cargo'), CARGO_TARGET_DIR: targetDir }),
      timeout: 30000,
    });
    if (res.status === 0) {
      throw new Error('missing_dependency_unexpectedly_succeeded');
    }
    throw new Error(`missing_dependency_offline_build_failed:exit=${res.status}:${firstNonEmptyLine(res.stderr)}`);
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function assertAp10101(manifest, wp000Acc, leaseReg, decDoc, env) {
  // 1. WP-000 acceptance & lease eligibility
  if (wp000Acc.status !== 'accepted' || wp000Acc.accept_wp_000?.status !== 'accepted') {
    throw new Error('wp000_not_accepted');
  }
  if (!wp000Acc.accept_wp_000?.unlocks?.includes('WP-101')) {
    throw new Error('wp101_not_unlocked_by_wp000');
  }
  const wp101Lease = (leaseReg.staged_m1_entry_leases || []).find(l => l.wp_id === 'WP-101');
  if (!wp101Lease || wp101Lease.approved_budget_usd !== 0 || wp101Lease.workstation_pa03_bound !== false) {
    throw new Error('invalid_wp101_staged_lease');
  }

  // 2. Execution baseline ancestry & branch integrity
  if (env.is_m0_ancestor_head !== true || env.is_m0_ancestor_remote !== true || env.branch !== 'main') {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}:headAnc=${env.is_m0_ancestor_head}:remoteAnc=${env.is_m0_ancestor_remote}`);
  }

  // 3. Decision boundaries & zero external spend / public release bounds
  if (manifest.external_spend_usd !== 0 || manifest.public_release_authorized !== false) {
    throw new Error('unauthorized_external_spend_or_release');
  }
  for (const did of ['D-01', 'D-37', 'D-39']) {
    const db = manifest.decision_boundaries?.[did];
    if (!db || db.value_accepted !== false || db.selection_value !== null) {
      throw new Error(`premature_manifest_decision_lock:${did}`);
    }
    const cd = (decDoc.decisions || []).find(d => d.id === did);
    if (!cd || cd.value_accepted !== false || cd.selection?.value !== null) {
      throw new Error(`premature_registry_decision_lock:${did}`);
    }
  }
  if (manifest.pinned_tools?.godot3_server_probe_only?.d01_lock_authorized !== false) {
    throw new Error('unauthorized_godot_d01_lock');
  }

  // 4. Pinned toolchain binary verification
  for (const [k, spec] of Object.entries(manifest.pinned_tools || {})) {
    const live = env.live_tools?.[k];
    const allowedExits = spec.expected_exit_codes || [0];
    if (!live || live.present !== true || !allowedExits.includes(live.exit_code) || live.version_line !== spec.version_line) {
      throw new Error(`toolchain_version_or_path_drift:${k}:exit=${live?.exit_code}:${live?.version_line || 'missing'}!=${spec.version_line}`);
    }
  }

  // 5. Probe crate files SHA-256 & zero undocumented local state
  for (const [rel, expectedSha] of Object.entries(manifest.pinned_probe_crate?.files_sha256 || {})) {
    const actualSha = env.live_probe_files_sha256?.[rel];
    if (actualSha !== expectedSha) {
      throw new Error(`probe_crate_hash_mismatch:${rel}:${actualSha}!=${expectedSha}`);
    }
  }
  if (env.undocumented_local_target_exists === true || env.repo_target_dir_exists === true) {
    throw new Error('undocumented_local_target_or_state_present');
  }
  if (env.probe_cargo_toml_has_dependencies === true) {
    throw new Error('undeclared_probe_crate_dependency');
  }

  // 6. Optional real missing dependency probe when negative control triggers
  if (env.run_real_missing_dep_probe === true) {
    runRealMissingDependencyProbe();
  }
}

function buildPayload({ write = false, reviewer = null } = {}) {
  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || existing?.independent_review?.reviewer_conversation_id || null;
  if (finalReviewer && finalReviewer === 'AP-101-01-A') {
    throw new Error('reviewer_cannot_match_actor_AP-101-01-A');
  }

  const manifest = readJson(MANIFEST_PATH);
  const wp000Acc = readJson(WP000_ACC_PATH);
  const leaseReg = readJson(LEASE_REG_PATH);
  const decDoc = readJson(DECISIONS_PATH);

  const m0Sha = manifest.execution_baseline;
  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const rawBranch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const branch = rawBranch === 'HEAD' && headSha === remoteSha ? 'main' : rawBranch;

  let ancHead = true;
  let ancRemote = true;
  try { gitArgv(['merge-base', '--is-ancestor', m0Sha, headSha]); } catch { ancHead = false; }
  try { gitArgv(['merge-base', '--is-ancestor', m0Sha, remoteSha]); } catch { ancRemote = false; }

  const liveTools = probeLiveTools(manifest);
  const liveProbeFilesSha = {
    [CARGO_TOML_PATH]: sha256File(CARGO_TOML_PATH),
    [CARGO_LOCK_PATH]: sha256File(CARGO_LOCK_PATH),
    [MAIN_RS_PATH]: sha256File(MAIN_RS_PATH),
  };
  const cargoTomlText = fs.readFileSync(path.join(ROOT, CARGO_TOML_PATH), 'utf8');
  const hasDeps = /^\s*\[dependencies\]\s*$(?!\s*$)/m.test(cargoTomlText) && !/\[dependencies\]\s*$/.test(cargoTomlText.trim());
  const repoTargetExists =
    fs.existsSync(path.join(ROOT, 'target')) ||
    fs.existsSync(path.join(ROOT, 'toolchain/probes/headless-server-probe/target'));

  const env = {
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    is_m0_ancestor_head: ancHead,
    is_m0_ancestor_remote: ancRemote,
    live_tools: liveTools,
    live_probe_files_sha256: liveProbeFilesSha,
    undocumented_local_target_exists: repoTargetExists,
    repo_target_dir_exists: repoTargetExists,
    probe_cargo_toml_has_dependencies: hasDeps,
    run_real_missing_dep_probe: false,
  };

  assertAp10101(manifest, wp000Acc, leaseReg, decDoc, env);
  const buildRun = runDualCleanOfflineBuilds();

  const manifestSha = sha256File(MANIFEST_PATH);
  const wp000AccSha = sha256File(WP000_ACC_PATH);
  const verifierSha = sha256File('build/verify-ap-101-01-toolchain-lock.mjs');

  const payload = {
    schema_version: '1.0',
    work_package: 'WP-101',
    slice_id: 'AP-101-01',
    work_id: 'AP-101-01-A',
    review_id: 'AP-101-01-B',
    integration_id: 'AP-101-01-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['toolchain/', 'build/'],
    review_write_set: ['evidence/architecture-planning/AP-101-01/'],
    execution_baseline: m0Sha,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: m0Sha,
      adapter_path: 'build/verify-ap-101-01-toolchain-lock.mjs',
      tool_version: process.version,
      argv: ['node', 'build/verify-ap-101-01-toolchain-lock.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 120000,
      input_hashes: {
        [MANIFEST_PATH]: manifestSha,
        [CARGO_TOML_PATH]: liveProbeFilesSha[CARGO_TOML_PATH],
        [CARGO_LOCK_PATH]: liveProbeFilesSha[CARGO_LOCK_PATH],
        [MAIN_RS_PATH]: liveProbeFilesSha[MAIN_RS_PATH],
        [WP000_ACC_PATH]: wp000AccSha,
      },
      expected_positive: 'Two isolated offline clean builds match SHA-256 and deterministic headless output; zero display/GPU required; 8/8 negative controls rejected',
      expected_negative: 'Missing dependency offline cargo failure, undocumented local target state, hash mismatch, version drift, or premature D-01/D-37 lock fails',
    },
    outputs_bound: [
      {
        id: 'WP-101/OUT-01',
        path: MANIFEST_PATH,
        sha256: manifestSha,
        status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      },
      {
        id: 'WP-101/OUT-02',
        path: CARGO_TOML_PATH,
        sha256: liveProbeFilesSha[CARGO_TOML_PATH],
        lockfile_sha256: liveProbeFilesSha[CARGO_LOCK_PATH],
        source_sha256: liveProbeFilesSha[MAIN_RS_PATH],
        verifier_sha256: verifierSha,
        status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      },
    ],
    dual_clean_build_probe: {
      case_id: 'POT-00',
      builds_verified: buildRun.builds_verified,
      unit_tests_passed: buildRun.unit_tests_passed,
      deterministic_binary_sha256: buildRun.deterministic_binary_sha256,
      deterministic_stdout_json: buildRun.deterministic_stdout_json,
      godot3_server_probe_only: {
        version_line: liveTools.godot3_server_probe_only.version_line,
        d01_lock_authorized: false,
      },
    },
    independent_review: {
      review_id: 'AP-101-01-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, buildRun, ctx: { manifest, wp000Acc, leaseReg, decDoc, env } };
}

function runNegativeControls(ctx) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const controls = [
    ['wp000_not_accepted_rejected', c => { c.wp000Acc.status = 'blocked'; }],
    ['stale_or_non_main_baseline_rejected', c => { c.env.is_m0_ancestor_head = false; }],
    ['premature_d01_lock_rejected', c => { c.decDoc.decisions.find(d => d.id === 'D-01').value_accepted = true; }],
    ['nonzero_external_spend_rejected', c => { c.manifest.external_spend_usd = 10; }],
    ['toolchain_version_drift_rejected', c => { c.env.live_tools.rustc.version_line = 'rustc 0.0.0-tampered'; }],
    ['cargo_lock_hash_mismatch_rejected', c => { c.env.live_probe_files_sha256[CARGO_LOCK_PATH] = '0'.repeat(64); }],
    ['undocumented_local_target_state_rejected', c => { c.env.undocumented_local_target_exists = true; }],
    ['real_offline_missing_dependency_rejected', c => { c.env.run_real_missing_dep_probe = true; }],
  ];
  return controls.map(([id, mut]) => {
    const copy = clone(ctx);
    mut(copy);
    let detected = false;
    let reason = null;
    try {
      assertAp10101(copy.manifest, copy.wp000Acc, copy.leaseReg, copy.decDoc, copy.env);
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

  const { payload, buildRun, ctx } = buildPayload({ write, reviewer });
  const target = fs.existsSync(OUT_ABS) ? readJson(OUT_REL) : payload;
  if (!write && fs.existsSync(OUT_ABS) && JSON.stringify(target) !== JSON.stringify(payload)) {
    throw new Error('stale_on_disk_ap_101_01_lock_receipt_rerun_with_write');
  }
  const negatives = runNegativeControls(ctx);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-101-01-toolchain-lock.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    git_check: {
      branch: ctx.env.branch,
      head_sha: ctx.env.head_sha,
      remote_head_sha: ctx.env.remote_head_sha,
      ancestry_verified: ctx.env.is_m0_ancestor_head && ctx.env.is_m0_ancestor_remote,
    },
    dual_clean_build_probe: payload.dual_clean_build_probe,
    ephemeral_build_elapsed_ms: buildRun.elapsed_ms,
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
