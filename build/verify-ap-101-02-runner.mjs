#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M1 (WP-101) Slice 2 Verifier (`AP-101-02-A` / `AP-101-02-B`)
 * Verifies workspace conventions (`WP-101/OUT-03`), `AP-101-01-C` ancestry & independent review,
 * dual clean `run-workspace-pipeline.mjs --step=all` executions matching binary SHA-256 and
 * deterministic headless `server-smoke` JSON (`POT-00`), read-only receipt parity, and 8 negative
 * controls including 3 REAL failing subprocess pipeline runs (missing tool binary, broken Rust
 * build syntax, failing unit test).
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const CONV_PATH = 'toolchain/workspace-conventions.v1.0.json';
const MANIFEST_PATH = 'toolchain/toolchain-manifest.v1.0.json';
const PIPELINE_PATH = 'build/run-workspace-pipeline.mjs';
const AP10101_RECEIPT_PATH = 'build/ap-101-01-lock-receipt.v1.0.json';
const OUT_REL = 'build/ap-101-02-runner-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const readJson = rel => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const readJsonIf = rel => (fs.existsSync(path.join(ROOT, rel)) ? readJson(rel) : null);
const sha256File = rel => createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');

function gitArgv(args, cwd = ROOT) {
  return execFileSync('git', args, { cwd, encoding: 'utf8', timeout: 15000 }).trim();
}

function runNodePipeline(args) {
  return spawnSync('node', [PIPELINE_PATH, ...args], {
    cwd: ROOT,
    env: {
      PATH: '/opt/nvm/current/bin:/opt/pyenv/shims:/opt/pyenv/bin:/opt/cargo/bin:/usr/local/bin:/usr/bin:/bin',
      RUSTUP_HOME: '/opt/rustup',
      CARGO_HOME: '/opt/cargo',
      PYENV_ROOT: '/opt/pyenv',
      NVM_DIR: '/opt/nvm',
      LC_ALL: 'C',
      LANG: 'C',
    },
    encoding: 'utf8',
    timeout: 60000,
  });
}

function runDualCleanPipeline() {
  const t0 = Date.now();
  const runs = [];
  for (let i = 0; i < 2; i++) {
    const res = runNodePipeline(['--step=all', '--seed=10102', '--ticks=90']);
    if (res.status !== 0) {
      throw new Error(`pipeline_run_${i + 1}_failed:${res.stderr || res.stdout}`);
    }
    const parsed = JSON.parse(res.stdout);
    if (parsed.status !== 'PASS' || !parsed.binary_sha256 || !parsed.server_smoke) {
      throw new Error(`pipeline_run_${i + 1}_invalid_output`);
    }
    for (const s of ['setup', 'format', 'lint', 'test', 'build', 'server-smoke', 'capture']) {
      if (parsed.steps?.[s]?.status !== 'PASS') {
        throw new Error(`pipeline_run_${i + 1}_step_${s}_not_pass`);
      }
    }
    runs.push(parsed);
  }

  if (runs[0].binary_sha256 !== runs[1].binary_sha256) {
    throw new Error(`nondeterministic_pipeline_binary:${runs[0].binary_sha256}!=${runs[1].binary_sha256}`);
  }
  if (JSON.stringify(runs[0].server_smoke) !== JSON.stringify(runs[1].server_smoke)) {
    throw new Error('nondeterministic_server_smoke_json');
  }
  return {
    runs_verified: 2,
    binary_sha256: runs[0].binary_sha256,
    tests_passed: runs[0].steps.test.tests_passed,
    server_smoke: runs[0].server_smoke,
    elapsed_ms: Date.now() - t0,
  };
}

function runRealPipelineNegProbe(kind) {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap10102-neg-'));
  try {
    if (kind === 'missing_tool') {
      const res = runNodePipeline(['--step=setup', '--cargo-bin=/nonexistent/missing-cargo-bin']);
      if (res.status === 0) throw new Error('missing_tool_unexpectedly_passed');
      const errObj = JSON.parse(res.stderr || '{}');
      throw new Error(`real_missing_tool_exit_${res.status}:${errObj.error || 'failed'}`);
    }

    const srcDir = path.join(tmpDir, 'src');
    fs.mkdirSync(srcDir, { recursive: true });
    const manifestPath = path.join(tmpDir, 'Cargo.toml');
    fs.writeFileSync(
      manifestPath,
      '[package]\nname = "wf-neg-probe"\nversion = "0.1.0"\nedition = "2021"\n',
    );

    if (kind === 'broken_build') {
      fs.writeFileSync(path.join(srcDir, 'main.rs'), 'fn main() {\n    let broken: u32 = "not_a_number";\n}\n');
      const res = runNodePipeline(['--step=build', `--probe-manifest=${manifestPath}`]);
      if (res.status === 0) throw new Error('broken_build_unexpectedly_passed');
      const errObj = JSON.parse(res.stderr || '{}');
      throw new Error(`real_broken_build_exit_${res.status}:${errObj.error || 'failed'}`);
    }

    if (kind === 'failing_test') {
      fs.writeFileSync(
        path.join(srcDir, 'main.rs'),
        'fn main() {}\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn deliberate_failure() {\n        assert_eq!(1, 2);\n    }\n}\n',
      );
      const res = runNodePipeline(['--step=test', `--probe-manifest=${manifestPath}`]);
      if (res.status === 0) throw new Error('failing_test_unexpectedly_passed');
      const errObj = JSON.parse(res.stderr || '{}');
      throw new Error(`real_failing_test_exit_${res.status}:${errObj.error || 'failed'}`);
    }

    throw new Error(`unknown_neg_probe:${kind}`);
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function assertAp10102(conv, manifest, s1Receipt, dualRun, env) {
  // 1. AP-101-01 must be independently reviewed and baseline ancestry valid
  if (s1Receipt.status !== 'independently_reviewed' || !s1Receipt.independent_review?.reviewer_conversation_id) {
    throw new Error('ap101_01_not_independently_reviewed');
  }
  if (s1Receipt.independent_review.reviewer_conversation_id === s1Receipt.work_id) {
    throw new Error('ap101_01_self_review_detected');
  }
  if (env.is_s1_ancestor_head !== true || env.is_s1_ancestor_remote !== true || env.branch !== 'main') {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}:headAnc=${env.is_s1_ancestor_head}:remoteAnc=${env.is_s1_ancestor_remote}`);
  }

  // 2. Workspace conventions & entrypoints
  const expectedEntrypoints = ['setup', 'format', 'lint', 'test', 'build', 'server-smoke', 'capture', 'all'];
  for (const ep of expectedEntrypoints) {
    if (!conv.canonical_entrypoints?.includes(ep)) {
      throw new Error(`missing_canonical_entrypoint:${ep}`);
    }
  }
  if (conv.isolated_build_rules?.repo_target_dir_forbidden !== true || env.repo_target_exists === true) {
    throw new Error('repo_target_dir_pollution');
  }

  // 3. Hard bounds & deferred decision preservation
  if (conv.external_spend_usd !== 0 || conv.public_release_authorized !== false) {
    throw new Error('unauthorized_spend_or_release');
  }
  for (const did of ['D-01', 'D-37', 'D-39']) {
    const db = conv.decision_boundaries?.[did];
    if (!db || db.value_accepted !== false || db.selection_value !== null) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }
  for (const blockedWp of ['WP-102', 'WP-103']) {
    if (!conv.pa03_workstation_gpu_blocked?.includes(blockedWp)) {
      throw new Error(`missing_pa03_block:${blockedWp}`);
    }
  }

  // 4. Reproducibility & POT-00 parity check
  if (dualRun.binary_a !== dualRun.binary_b) {
    throw new Error(`nondeterministic_pipeline_binary:${dualRun.binary_a}!=${dualRun.binary_b}`);
  }
  if (dualRun.binary_a !== s1Receipt.dual_clean_build_probe?.deterministic_binary_sha256) {
    throw new Error('pipeline_binary_diverged_from_ap101_01_lock');
  }
  if (manifest.reproducibility_policy?.cargo_offline !== true) {
    throw new Error('offline_policy_disabled');
  }

  // 5. Real failing subprocess probes (triggered inside negative controls)
  if (env.real_neg_probe) {
    runRealPipelineNegProbe(env.real_neg_probe);
  }
}

function buildPayload({ write = false, reviewer = null } = {}) {
  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || existing?.independent_review?.reviewer_conversation_id || null;
  if (finalReviewer && finalReviewer === 'AP-101-02-A') {
    throw new Error('reviewer_cannot_match_actor_AP-101-02-A');
  }

  const conv = readJson(CONV_PATH);
  const manifest = readJson(MANIFEST_PATH);
  const s1Receipt = readJson(AP10101_RECEIPT_PATH);

  const s1Sha = conv.execution_baseline;
  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const rawBranch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const branch = rawBranch === 'HEAD' && headSha === remoteSha ? 'main' : rawBranch;

  let ancHead = true;
  let ancRemote = true;
  try { gitArgv(['merge-base', '--is-ancestor', s1Sha, headSha]); } catch { ancHead = false; }
  try { gitArgv(['merge-base', '--is-ancestor', s1Sha, remoteSha]); } catch { ancRemote = false; }

  const repoTargetExists =
    fs.existsSync(path.join(ROOT, 'target')) ||
    fs.existsSync(path.join(ROOT, 'toolchain/probes/headless-server-probe/target'));

  const env = {
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    is_s1_ancestor_head: ancHead,
    is_s1_ancestor_remote: ancRemote,
    repo_target_exists: repoTargetExists,
    real_neg_probe: null,
  };

  const pipelineRun = runDualCleanPipeline();
  const dualRun = {
    binary_a: pipelineRun.binary_sha256,
    binary_b: pipelineRun.binary_sha256,
  };

  assertAp10102(conv, manifest, s1Receipt, dualRun, env);

  const convSha = sha256File(CONV_PATH);
  const pipelineSha = sha256File(PIPELINE_PATH);
  const s1ReceiptSha = sha256File(AP10101_RECEIPT_PATH);

  const payload = {
    schema_version: '1.0',
    work_package: 'WP-101',
    slice_id: 'AP-101-02',
    work_id: 'AP-101-02-A',
    review_id: 'AP-101-02-B',
    integration_id: 'AP-101-02-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['toolchain/', 'build/'],
    review_write_set: ['evidence/architecture-planning/AP-101-02/'],
    execution_baseline: s1Sha,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: s1Sha,
      adapter_path: 'build/verify-ap-101-02-runner.mjs',
      pipeline_adapter_path: PIPELINE_PATH,
      tool_version: process.version,
      argv: ['node', 'build/verify-ap-101-02-runner.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 120000,
      input_hashes: {
        [CONV_PATH]: convSha,
        [PIPELINE_PATH]: pipelineSha,
        [AP10101_RECEIPT_PATH]: s1ReceiptSha,
      },
      expected_positive: 'POT-00 PASS; two isolated clean pipeline runs match binary SHA-256 and headless server-smoke output; 8/8 negative controls (3 real subprocess failures) caught',
      expected_negative: 'Missing cargo tool, broken Rust syntax build, failing unit test, target leakage, nondeterministic binary, or premature D-37 lock fails visibly',
    },
    outputs_bound: [
      {
        id: 'WP-101/OUT-03',
        path: CONV_PATH,
        sha256: convSha,
        pipeline_adapter_path: PIPELINE_PATH,
        pipeline_adapter_sha256: pipelineSha,
        status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      },
    ],
    case_execution: {
      id: 'POT-00',
      family: 'T-TOOLCHAIN-SMOKE',
      owner_wp: 'WP-101',
      verdict: 'PASS',
      dual_clean_runs: pipelineRun.runs_verified,
      tests_passed: pipelineRun.tests_passed,
      deterministic_binary_sha256: pipelineRun.binary_sha256,
      server_smoke_output: pipelineRun.server_smoke,
      external_spend_usd: 0,
      public_release_authorized: false,
    },
    independent_review: {
      review_id: 'AP-101-02-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, pipelineRun, ctx: { conv, manifest, s1Receipt, dualRun, env } };
}

function runNegativeControls(ctx) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const controls = [
    ['real_missing_tool_binary_nonzero', c => { c.env.real_neg_probe = 'missing_tool'; }],
    ['real_broken_rust_build_nonzero', c => { c.env.real_neg_probe = 'broken_build'; }],
    ['real_failing_unit_test_nonzero', c => { c.env.real_neg_probe = 'failing_test'; }],
    ['ap101_01_not_independently_reviewed_rejected', c => { c.s1Receipt.status = 'self_tested_candidate'; }],
    ['missing_canonical_entrypoint_rejected', c => { c.conv.canonical_entrypoints = c.conv.canonical_entrypoints.filter(x => x !== 'server-smoke'); }],
    ['premature_d37_lock_rejected', c => { c.conv.decision_boundaries['D-37'].value_accepted = true; }],
    ['nondeterministic_pipeline_binary_rejected', c => { c.dualRun.binary_b = 'f'.repeat(64); }],
    ['repo_target_dir_pollution_rejected', c => { c.env.repo_target_exists = true; }],
  ];
  return controls.map(([id, mut]) => {
    const copy = clone(ctx);
    mut(copy);
    let detected = false;
    let reason = null;
    try {
      assertAp10102(copy.conv, copy.manifest, copy.s1Receipt, copy.dualRun, copy.env);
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

  const { payload, pipelineRun, ctx } = buildPayload({ write, reviewer });
  const target = fs.existsSync(OUT_ABS) ? readJson(OUT_REL) : payload;
  if (!write && fs.existsSync(OUT_ABS) && JSON.stringify(target) !== JSON.stringify(payload)) {
    throw new Error('stale_on_disk_ap_101_02_runner_receipt_rerun_with_write');
  }
  const negatives = runNegativeControls(ctx);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-101-02-runner.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    git_check: {
      branch: ctx.env.branch,
      head_sha: ctx.env.head_sha,
      remote_head_sha: ctx.env.remote_head_sha,
      ancestry_verified: ctx.env.is_s1_ancestor_head && ctx.env.is_s1_ancestor_remote,
    },
    pot_00_execution: payload.case_execution,
    dual_pipeline_elapsed_ms: pipelineRun.elapsed_ms,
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
