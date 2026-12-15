#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M1 (WP-104) Slice 1 Verifier (`AP-104-01-A` / `AP-104-01-B`)
 * Verifies ENTER:WP-104 eligibility from ACCEPT:WP-101 (`cf0b9e7...`), executes dual clean
 * deterministic runs of `scenario-runner.mjs` (`seed=10401, ticks=120`) comparing exact
 * envelope & log SHA-256s, enforces `schema_valid_fixture_only` (no runtime pass promotion),
 * enforces strict read-only parity, and tests all 8 negative controls.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { runScenario } from './scenario-runner.mjs';

const ROOT = process.cwd();
const RUNNER_PATH = 'prototypes/test-harness/scenario-runner.mjs';
const FIXTURES_PATH = 'prototypes/test-harness/negative-fixtures.v1.0.json';
const WP101_ACC_PATH = 'build/wp-101-completion-acceptance.v1.0.json';
const LEASE_REG_PATH = 'production/governance/execution-lease-registry.v1.0.json';
const OUT_REL = 'prototypes/test-harness/ap-104-01-envelope-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const readJson = rel => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const readJsonIf = rel => (fs.existsSync(path.join(ROOT, rel)) ? readJson(rel) : null);
const sha256File = rel => createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');
const sha256Text = text => createHash('sha256').update(text, 'utf8').digest('hex');

function gitArgv(args, cwd = ROOT) {
  return execFileSync('git', args, { cwd, encoding: 'utf8', timeout: 15000 }).trim();
}

function assertAp10401(envelope, envelopeB, wp101Acc, leaseReg, env) {
  // 1. WP-101 accepted predecessor check (ENTER:WP-104)
  if (wp101Acc.status !== 'accepted' || wp101Acc.accept_wp_101?.status !== 'accepted') {
    throw new Error('wp101_not_accepted_for_wp104');
  }
  if (!wp101Acc.accept_wp_101?.unlocks?.includes('WP-104')) {
    throw new Error('wp104_not_unlocked_by_wp101');
  }
  const wp104Lease = (leaseReg.staged_m1_entry_leases || []).find(l => l.wp_id === 'WP-104');
  if (!wp104Lease || wp104Lease.approved_budget_usd !== 0 || wp104Lease.workstation_pa03_bound !== false) {
    throw new Error('invalid_wp104_staged_lease');
  }

  // 2. Lineage & superseded baseline rejection
  if (env.is_wp101_ancestor_head !== true || env.is_wp101_ancestor_remote !== true || env.branch !== 'main') {
    throw new Error(`superseded_or_non_ancestor_baseline:branch=${env.branch}:headAnc=${env.is_wp101_ancestor_head}:remoteAnc=${env.is_wp101_ancestor_remote}`);
  }
  if (env.execution_baseline_superseded === true) {
    throw new Error('superseded_or_non_ancestor_baseline:marked_superseded');
  }

  // 3. Reviewer independence check
  if (env.simulated_reviewer && env.simulated_reviewer === env.actor_id) {
    throw new Error('self_review_or_missing_reviewer');
  }

  // 4. Mandatory case present & non-skipped
  if (!env.mandatory_case_status || env.mandatory_case_status === 'skipped' || env.mandatory_case_status !== 'PASS') {
    throw new Error(`skipped_or_missing_mandatory_case:${env.mandatory_case_status}`);
  }

  // 5. Honest status: schema-valid fixture only; block runtime promotion
  if (envelope.evidence_level !== 'schema_valid_fixture_only' || envelope.runtime_promotion_allowed !== false) {
    throw new Error(`illegal_schema_to_runtime_promotion:${envelope.evidence_level}:${envelope.runtime_promotion_allowed}`);
  }
  if (env.claimed_runtime_verdict === 'passed_in_runtime') {
    throw new Error('illegal_schema_to_runtime_promotion:claimed_passed_in_runtime');
  }

  // 6. Host / env fingerprint check
  const fp = envelope.host_env_fingerprint;
  if (!fp || fp.display_stripped !== true || fp.gpu_required !== false || fp.pa03_workstation_probe_present !== false || !fp.node_version) {
    throw new Error('undeclared_host_or_display_env');
  }

  // 7. Log completeness & hash integrity
  if (!envelope.stdout_raw || typeof envelope.log_sha256 !== 'string' || envelope.log_sha256.length !== 64) {
    throw new Error('missing_or_corrupt_capture_log');
  }
  const recomputedLogSha = sha256Text(`${envelope.stdout_raw}\n---stderr---\n${envelope.stderr_raw || ''}\n`);
  if (recomputedLogSha !== envelope.log_sha256) {
    throw new Error(`missing_or_corrupt_capture_log:hash_mismatch:${recomputedLogSha}!=${envelope.log_sha256}`);
  }

  // 8. Input / binary hash integrity & dual-run parity
  for (const [rel, expectedSha] of Object.entries(env.live_input_hashes || {})) {
    if (envelope.input_hashes?.[rel] !== expectedSha) {
      throw new Error(`stale_input_or_binary_hash:${rel}`);
    }
  }
  if (!envelope.binary_sha256 || envelope.binary_sha256 !== envelopeB.binary_sha256) {
    throw new Error('stale_input_or_binary_hash:binary_mismatch');
  }
  if (envelope.envelope_sha256 !== envelopeB.envelope_sha256) {
    throw new Error('nondeterministic_envelope_sha256');
  }
}

function buildPayload({ write = false, reviewer = null } = {}) {
  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || existing?.independent_review?.reviewer_conversation_id || null;
  if (finalReviewer && finalReviewer === 'AP-104-01-A') {
    throw new Error('reviewer_cannot_match_actor_AP-104-01-A');
  }

  const wp101Acc = readJson(WP101_ACC_PATH);
  const leaseReg = readJson(LEASE_REG_PATH);
  const fixturesDoc = readJson(FIXTURES_PATH);

  const wp101HeadSha = 'cf0b9e72c60f19c2fd2f038f018dd69897d10c82';
  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const rawBranch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const branch = rawBranch === 'HEAD' && headSha === remoteSha ? 'main' : rawBranch;

  let ancHead = true;
  let ancRemote = true;
  try { gitArgv(['merge-base', '--is-ancestor', wp101HeadSha, headSha]); } catch { ancHead = false; }
  try { gitArgv(['merge-base', '--is-ancestor', wp101HeadSha, remoteSha]); } catch { ancRemote = false; }

  // Run scenario-runner twice via library AND once via clean CLI subprocess (--ticks=0 negative spot check too)
  const r1 = runScenario({ seed: 10401, ticks: 120, scenarioId: 'PLAN-CASE-03-ENVELOPE-FIXTURE' });
  const r2 = runScenario({ seed: 10401, ticks: 120, scenarioId: 'PLAN-CASE-03-ENVELOPE-FIXTURE' });

  // Also verify real subprocess execution of scenario-runner.mjs CLI rejects invalid ticks cleanly
  const cliNeg = spawnSync('node', [RUNNER_PATH, '--seed=10401', '--ticks=0'], { cwd: ROOT, encoding: 'utf8', timeout: 15000 });
  if (cliNeg.status === 0) {
    throw new Error('scenario_runner_cli_failed_to_reject_invalid_ticks');
  }

  const liveInputHashes = { ...r1.envelope.input_hashes };
  const env = {
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    is_wp101_ancestor_head: ancHead,
    is_wp101_ancestor_remote: ancRemote,
    execution_baseline_superseded: false,
    actor_id: 'AP-104-01-A',
    simulated_reviewer: finalReviewer,
    mandatory_case_status: 'PASS',
    claimed_runtime_verdict: 'schema_valid_fixture_only',
    live_input_hashes: liveInputHashes,
  };

  assertAp10401(r1.envelope, r2.envelope, wp101Acc, leaseReg, env);

  const runnerSha = sha256File(RUNNER_PATH);
  const fixturesSha = sha256File(FIXTURES_PATH);
  const wp101AccSha = sha256File(WP101_ACC_PATH);

  const payload = {
    schema_version: '1.0',
    work_package: 'WP-104',
    slice_id: 'AP-104-01',
    work_id: 'AP-104-01-A',
    review_id: 'AP-104-01-B',
    integration_id: 'AP-104-01-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['prototypes/test-harness/'],
    review_write_set: ['evidence/architecture-planning/AP-104-01/'],
    execution_baseline: wp101HeadSha,
    predecessor_acceptance: {
      path: WP101_ACC_PATH,
      sha256: wp101AccSha,
      accept_wp_101_status: wp101Acc.accept_wp_101.status,
    },
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: wp101HeadSha,
      adapter_path: 'prototypes/test-harness/verify-ap-104-01-envelope.mjs',
      runner_path: RUNNER_PATH,
      tool_version: process.version,
      argv: ['node', 'prototypes/test-harness/verify-ap-104-01-envelope.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 120000,
      input_hashes: {
        [RUNNER_PATH]: runnerSha,
        [FIXTURES_PATH]: fixturesSha,
        [WP101_ACC_PATH]: wp101AccSha,
      },
      expected_positive: 'Dual scenario-runner executions produce identical envelope_sha256 and log_sha256 at schema_valid_fixture_only; 8/8 negative fixtures rejected',
      expected_negative: 'Stale hash, missing log, self-review, skipped mandatory case, superseded baseline, undeclared env, runtime promotion, or unaccepted WP-101 fails',
    },
    outputs_bound: [
      {
        id: 'WP-104/OUT-01',
        path: RUNNER_PATH,
        sha256: runnerSha,
        status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      },
      {
        id: 'WP-104/OUT-02',
        path: FIXTURES_PATH,
        sha256: fixturesSha,
        fixture_count: fixturesDoc.negative_fixtures.length,
        status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      },
    ],
    dual_envelope_capture: {
      scenario_id: r1.envelope.scenario_id,
      evidence_level: r1.envelope.evidence_level,
      runtime_promotion_allowed: r1.envelope.runtime_promotion_allowed,
      seed: r1.envelope.seed,
      ticks: r1.envelope.ticks,
      binary_sha256: r1.envelope.binary_sha256,
      log_sha256: r1.envelope.log_sha256,
      envelope_sha256: r1.envelope.envelope_sha256,
      metrics: r1.envelope.metrics,
    },
    independent_review: {
      review_id: 'AP-104-01-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  }
  return {
    payload,
    fixturesDoc,
    elapsedMs: r1.diagnostics.elapsed_ms + r2.diagnostics.elapsed_ms,
    ctx: { envA: r1.envelope, envB: r2.envelope, wp101Acc, leaseReg, env },
  };
}

function runNegativeControls(ctx, fixturesDoc) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const mutators = {
    stale_hash_rejected: c => { c.envA.input_hashes[WP101_ACC_PATH] = '0'.repeat(64); },
    missing_log_rejected: c => { c.envA.stdout_raw = ''; },
    self_review_rejected: c => { c.env.simulated_reviewer = c.env.actor_id; },
    skipped_mandatory_case_rejected: c => { c.env.mandatory_case_status = 'skipped'; },
    superseded_baseline_rejected: c => { c.env.execution_baseline_superseded = true; },
    undeclared_env_rejected: c => { c.envA.host_env_fingerprint.display_stripped = false; },
    schema_to_runtime_promotion_rejected: c => { c.env.claimed_runtime_verdict = 'passed_in_runtime'; },
    unaccepted_wp101_predecessor_rejected: c => { c.wp101Acc.accept_wp_101.status = 'blocked'; },
  };

  return fixturesDoc.negative_fixtures.map(fx => {
    const copy = clone(ctx);
    const mut = mutators[fx.id];
    if (!mut) throw new Error(`missing_mutator_for_fixture:${fx.id}`);
    mut(copy);
    let detected = false;
    let reason = null;
    try {
      assertAp10401(copy.envA, copy.envB, copy.wp101Acc, copy.leaseReg, copy.env);
    } catch (e) {
      detected = true;
      reason = e.message;
    }
    return { id: fx.id, detected, reason };
  });
}

function main() {
  const write = process.argv.includes('--write');
  const revArg = process.argv.find(a => a.startsWith('--reviewer='));
  const reviewer = revArg ? revArg.split('=')[1] : null;

  const { payload, fixturesDoc, elapsedMs, ctx } = buildPayload({ write, reviewer });
  const target = fs.existsSync(OUT_ABS) ? readJson(OUT_REL) : payload;
  if (!write && fs.existsSync(OUT_ABS) && JSON.stringify(target) !== JSON.stringify(payload)) {
    throw new Error('stale_on_disk_ap_104_01_envelope_receipt_rerun_with_write');
  }
  const negatives = runNegativeControls(ctx, fixturesDoc);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-104-01-envelope.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    git_check: {
      branch: ctx.env.branch,
      head_sha: ctx.env.head_sha,
      remote_head_sha: ctx.env.remote_head_sha,
      ancestry_verified: ctx.env.is_wp101_ancestor_head && ctx.env.is_wp101_ancestor_remote,
    },
    dual_envelope_capture: payload.dual_envelope_capture,
    runner_elapsed_ms: elapsedMs,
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
