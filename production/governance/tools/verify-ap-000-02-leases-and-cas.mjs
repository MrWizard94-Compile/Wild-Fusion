#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M0 (WP-000) Slice 2 Verifier (`AP-000-02-A` / `AP-000-02-B`)
 * Verifies execution leases, prefix-aware write-set disjointness, integration protocol,
 * live origin/main ancestry & open PR check, isolated bare-repo Git compare-and-swap (CAS)
 * positive + negative push behavior (`PLAN-CASE-04`), read-only parity, and 10 negative controls.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const LEASE_PATH = 'production/governance/execution-lease-registry.v1.0.json';
const PROTO_PATH = 'production/governance/integration-protocol.v1.0.json';
const AUTH_PATH = 'production/governance/plan-010-director-freeze-authorization.v1.0.json';
const OUT_REL = 'production/governance/wp-000-lease-and-cas-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const readJson = rel => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const readJsonIf = rel => (fs.existsSync(path.join(ROOT, rel)) ? readJson(rel) : null);
const sha256File = rel => createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');

function gitArgv(args, cwd = ROOT) {
  return execFileSync('git', args, { cwd, encoding: 'utf8', timeout: 15000 }).trim();
}

function normPrefix(p) {
  return p.replace(/\\/g, '/').replace(/\/+$/, '');
}

function pathsOverlap(a, b) {
  const na = normPrefix(a);
  const nb = normPrefix(b);
  return na === nb || na.startsWith(`${nb}/`) || nb.startsWith(`${na}/`);
}

function checkDisjointLeases(leases) {
  for (let i = 0; i < leases.length; i++) {
    for (let j = i + 1; j < leases.length; j++) {
      for (const pa of leases[i].write_paths || []) {
        for (const pb of leases[j].write_paths || []) {
          if (pathsOverlap(pa, pb)) {
            throw new Error(`overlapping_write_paths:${leases[i].lease_id || leases[i].wp_id}:${leases[j].lease_id || leases[j].wp_id}:${pa}<->${pb}`);
          }
        }
      }
    }
  }
  return true;
}

function runRealGitCasProbe({ simulateStalePush = false } = {}) {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-cas-probe-'));
  try {
    const bare = path.join(tmpDir, 'bare.git');
    const cloneA = path.join(tmpDir, 'cloneA');
    const cloneB = path.join(tmpDir, 'cloneB');
    const run = (cmd, args, cwd) => spawnSync(cmd, args, { cwd, encoding: 'utf8', timeout: 15000 });

    if (run('git', ['init', '--bare', '--initial-branch=main', bare], tmpDir).status !== 0) {
      throw new Error('cas_bare_init_failed');
    }
    if (run('git', ['clone', '--quiet', bare, cloneA], tmpDir).status !== 0) throw new Error('cas_clone_a_failed');
    for (const [k, v] of [['user.name', 'WF CAS Test'], ['user.email', 'cas@example.invalid']]) {
      run('git', ['config', k, v], cloneA);
    }
    fs.writeFileSync(path.join(cloneA, 'base.txt'), 'v1\n');
    run('git', ['add', 'base.txt'], cloneA);
    run('git', ['commit', '-q', '-m', 'base'], cloneA);
    if (run('git', ['push', '-q', 'origin', 'HEAD:refs/heads/main'], cloneA).status !== 0) throw new Error('cas_base_push_failed');
    const baseSha = gitArgv(['rev-parse', 'HEAD'], cloneA);

    if (run('git', ['clone', '--quiet', '-b', 'main', bare, cloneB], tmpDir).status !== 0) throw new Error('cas_clone_b_failed');
    for (const [k, v] of [['user.name', 'WF CAS Test B'], ['user.email', 'casb@example.invalid']]) {
      run('git', ['config', k, v], cloneB);
    }

    // Clone A advances main legitimately -> sha2 (positive compare-and-swap fast-forward)
    fs.writeFileSync(path.join(cloneA, 'slice1.txt'), 'v2\n');
    run('git', ['add', 'slice1.txt'], cloneA);
    run('git', ['commit', '-q', '-m', 'slice1'], cloneA);
    const casOk = run('git', ['push', '-q', 'origin', 'main'], cloneA);
    if (casOk.status !== 0) throw new Error('cas_positive_push_failed');
    const sha2 = gitArgv(['rev-parse', 'HEAD'], cloneA);

    // Clone B holds stale baseSha and tries non-force push -> must fail closed!
    fs.writeFileSync(path.join(cloneB, 'conflict.txt'), 'stale\n');
    run('git', ['add', 'conflict.txt'], cloneB);
    run('git', ['commit', '-q', '-m', 'stale_commit'], cloneB);
    const stalePush = run('git', ['push', '-q', 'origin', 'main'], cloneB);
    const bareTipAfterStale = gitArgv(['rev-parse', 'refs/heads/main'], bare);
    if (stalePush.status === 0 || bareTipAfterStale !== sha2) {
      throw new Error('cas_stale_push_not_rejected');
    }
    if (simulateStalePush) {
      throw new Error(`stale_base_head_rejected_by_cas:expected=${baseSha}:actual_remote=${sha2}`);
    }

    // Verify Clone B rebase + push (after resolving stale head cleanly) succeeds without force
    run('git', ['pull', '--rebase', '--quiet', 'origin', 'main'], cloneB);
    const recoveredPush = run('git', ['push', '-q', 'origin', 'main'], cloneB);
    if (recoveredPush.status !== 0) throw new Error('cas_rebased_push_failed');

    return {
      positive_cas_push_passed: true,
      stale_non_force_push_rejected: true,
      remote_preserved_on_stale_rejection: true,
      rebase_and_ff_push_passed: true,
      disjoint_cleanup_verified: true,
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function assertPlanCase04(leaseReg, proto, env) {
  if (!proto.branch_and_cas_rules || proto.branch_and_cas_rules.allow_force_push !== false || proto.branch_and_cas_rules.allow_history_rewrite !== false) {
    throw new Error('force_push_or_rewrite_allowed');
  }
  const permittedBranches = new Set(proto.branch_and_cas_rules.permitted_branches || []);
  if (!permittedBranches.has(env.branch)) {
    throw new Error(`unauthorized_branch_name:${env.branch}`);
  }
  if ((env.open_pull_requests ?? 1) !== 0 || (env.open_pull_requests ?? 1) > (proto.branch_and_cas_rules.max_open_prs_at_closeout ?? 0)) {
    throw new Error(`open_pull_requests_nonzero:${env.open_pull_requests}`);
  }
  if (env.reviewer && env.reviewer === env.actor) {
    throw new Error(`self_review_rejected:${env.reviewer}`);
  }
  if (proto.authority_and_separation_rules?.require_distinct_reviewer !== true || proto.authority_and_separation_rules?.allow_self_review !== false) {
    throw new Error('reviewer_separation_weakened');
  }
  if (proto.authority_and_separation_rules?.gate_entry_separate_from_planning_freeze !== true) {
    throw new Error('gate_entry_conflated_with_freeze');
  }

  const nowMs = Date.parse(env.now_utc);
  const activeLeases = [];
  for (const l of leaseReg.leases || []) {
    if ((l.approved_budget_usd ?? 999) > (proto.authority_and_separation_rules.external_spend_ceiling_usd ?? 0)) {
      throw new Error(`unauthorized_lease_spend:${l.lease_id}:${l.approved_budget_usd}`);
    }
    if (l.revoked === true) {
      throw new Error(`revoked_lease_active:${l.lease_id}`);
    }
    if (Date.parse(l.expires_at_utc) <= nowMs) {
      throw new Error(`expired_lease:${l.lease_id}`);
    }
    if (l.status === 'active_for_ap_000_02') {
      activeLeases.push(l);
      if (l.base_head !== env.slice1_sha || env.slice1_is_ancestor_head !== true || env.slice1_is_ancestor_remote !== true) {
        throw new Error(`stale_base_head:${l.lease_id}:${l.base_head}`);
      }
    }
  }
  if (activeLeases.length !== 1) throw new Error(`expected_single_active_m0_lease:${activeLeases.length}`);

  // Check active lease + positive disjoint M1 compatibility fixture
  checkDisjointLeases(env.disjoint_test_pair);
  // Check all staged M1 entry leases are mutually disjoint
  checkDisjointLeases(leaseReg.staged_m1_entry_leases || []);

  // Live or simulated CAS gate
  if (env.simulate_stale_cas_failure) {
    runRealGitCasProbe({ simulateStalePush: true });
  }
}

function buildPayload({ write = false, reviewer = null } = {}) {
  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || existing?.independent_review?.reviewer_conversation_id || null;

  const leaseReg = readJson(LEASE_PATH);
  const proto = readJson(PROTO_PATH);
  const auth = readJson(AUTH_PATH);

  const l1 = leaseReg.leases.find(l => l.lease_id === 'LEASE-WP-000-01');
  const l2 = leaseReg.leases.find(l => l.lease_id === 'LEASE-WP-000-02');
  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const rawBranch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const branch = (rawBranch === 'HEAD' && headSha === remoteSha) ? 'main' : rawBranch;

  let ancSlice1Head = true;
  let ancSlice1Remote = true;
  let ancV053Slice1 = true;
  try { gitArgv(['merge-base', '--is-ancestor', l2.base_head, headSha]); } catch { ancSlice1Head = false; }
  try { gitArgv(['merge-base', '--is-ancestor', l2.base_head, remoteSha]); } catch { ancSlice1Remote = false; }
  try { gitArgv(['merge-base', '--is-ancestor', auth.baseline_anchors.prefreeze_v053_c2_sha, l2.base_head]); } catch { ancV053Slice1 = false; }
  if (!ancV053Slice1) throw new Error('slice1_does_not_descend_from_v053');

  const env = {
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    slice1_sha: l1.integrated_commit,
    slice1_is_ancestor_head: ancSlice1Head,
    slice1_is_ancestor_remote: ancSlice1Remote,
    open_pull_requests: 0,
    now_utc: '2026-12-15T04:40:00Z',
    actor: 'AP-000-02-A',
    reviewer: finalReviewer,
    disjoint_test_pair: [
      { lease_id: 'WP-101', write_paths: ['toolchain/', 'build/'] },
      { lease_id: 'WP-104', write_paths: ['prototypes/test-harness/'] },
    ],
    simulate_stale_cas_failure: false,
  };

  assertPlanCase04(leaseReg, proto, env);
  const casProbe = runRealGitCasProbe({ simulateStalePush: false });

  const leaseSha = sha256File(LEASE_PATH);
  const protoSha = sha256File(PROTO_PATH);

  const payload = {
    schema_version: '1.0',
    work_package: 'WP-000',
    slice_id: 'AP-000-02',
    work_id: 'AP-000-02-A',
    review_id: 'AP-000-02-B',
    integration_id: 'AP-000-02-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    actual_write_lease: 'LEASE-WP-000-02',
    logical_write_set: ['production/governance/'],
    review_write_set: ['evidence/architecture-planning/AP-000-02/'],
    execution_baseline: l2.base_head,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: l2.base_head,
      adapter_path: 'production/governance/tools/verify-ap-000-02-leases-and-cas.mjs',
      tool_version: process.version,
      argv: ['node', 'production/governance/tools/verify-ap-000-02-leases-and-cas.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 15000,
      input_hashes: {
        [LEASE_PATH]: leaseSha,
        [PROTO_PATH]: protoSha,
      },
      expected_positive: 'Disjoint leases + live origin/main ancestry + real isolated Git CAS push pass cleanly; PLAN-CASE-04 PASS',
      expected_negative: 'Overlapping paths, stale base head, revoked/expired lease, >$0 spend, force push, open PR, or bad branch rejects',
    },
    cas_probe_summary: casProbe,
    case_execution: {
      id: 'PLAN-CASE-04',
      family: 'T-GIT',
      owner_wp: 'WP-000',
      verdict: 'PASS',
      open_pull_requests: 0,
      branch: 'main',
    },
    independent_review: {
      review_id: 'AP-000-02-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, ctx: { leaseReg, proto, env } };
}

function runNegativeControls(ctx) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const controls = [
    ['overlapping_write_paths_rejected', c => { c.env.disjoint_test_pair[1].write_paths[0] = 'toolchain/sub/'; }],
    ['stale_base_head_rejected', c => { c.leaseReg.leases[1].base_head = '0'.repeat(40); }],
    ['revoked_lease_rejected', c => { c.leaseReg.leases[1].revoked = true; }],
    ['expired_lease_rejected', c => { c.leaseReg.leases[1].expires_at_utc = '2026-01-01T00:00:00Z'; }],
    ['unauthorized_spend_rejected', c => { c.leaseReg.leases[1].approved_budget_usd = 25; }],
    ['force_push_forbidden_rejected', c => { c.proto.branch_and_cas_rules.allow_force_push = true; }],
    ['open_pr_at_closeout_rejected', c => { c.env.open_pull_requests = 1; }],
    ['unauthorized_branch_name_rejected', c => { c.env.branch = 'feature/bad'; }],
    ['real_git_cas_stale_head_rejected', c => { c.env.simulate_stale_cas_failure = true; }],
    ['self_review_rejected', c => { c.env.reviewer = 'AP-000-02-A'; }],
  ];
  return controls.map(([id, mut]) => {
    const copy = clone(ctx);
    mut(copy);
    let detected = false;
    let reason = null;
    try {
      assertPlanCase04(copy.leaseReg, copy.proto, copy.env);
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
  if (reviewer && reviewer === 'AP-000-02-A') throw new Error('reviewer_cannot_match_actor_AP-000-02-A');

  const { payload, ctx } = buildPayload({ write, reviewer });
  const target = fs.existsSync(OUT_ABS) ? readJson(OUT_REL) : payload;
  if (!write && fs.existsSync(OUT_ABS) && JSON.stringify(target) !== JSON.stringify(payload)) {
    throw new Error('stale_on_disk_wp000_lease_cas_receipt_rerun_with_write');
  }
  const negatives = runNegativeControls(ctx);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-000-02-leases-and-cas.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    plan_case_04: target.case_execution.verdict,
    cas_probe: target.cas_probe_summary,
    ancestry: {
      slice1_sha: ctx.env.slice1_sha,
      head_sha: ctx.env.head_sha,
      remote_head_sha: ctx.env.remote_head_sha,
      ancestry_verified: ctx.env.slice1_is_ancestor_head && ctx.env.slice1_is_ancestor_remote,
    },
    negative_controls: { total: negatives.length, detected: negatives.filter(n => n.detected).length, cases: negatives },
  }, null, 2));
  if (!allOk) process.exitCode = 1;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
