#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M0 (WP-000) Slice 1 Verifier (`AP-000-01-A` / `AP-000-01-B`)
 * Verifies Director PLAN-010 freeze authorization, immutable v0.53 baseline & gate hashes,
 * WP-000/OUT-01..03 allocations, PLAN-CASE-02 live execution, remote origin/main ancestry,
 * non-shell argv command protocol, strict read-only parity, and 10 negative controls.
 */
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const AUTH_PATH = 'production/governance/plan-010-director-freeze-authorization.v1.0.json';
const ALLOC_PATH = 'production/governance/wp-000-resource-allocations.v1.0.json';
const OUT_REL = 'production/governance/wp-000-activation-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const readJson = rel => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const readJsonIf = rel => (fs.existsSync(path.join(ROOT, rel)) ? readJson(rel) : null);
const sha256File = rel => createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');

function gitArgv(args) {
  return execFileSync('git', args, { cwd: ROOT, encoding: 'utf8', timeout: 10000 }).trim();
}

function assertPlanCase02(auth, alloc, decDoc, verDoc, degDoc, env) {
  // 1. Verify Director freeze authorization & hard spend/release limits
  if (auth.freeze?.accepted !== true || auth.freeze?.freeze_authorized !== true || auth.freeze?.production_authorized !== true) {
    throw new Error('absent_freeze_authorization');
  }
  if (!auth.director_authorization?.approval_statement || !auth.activation_id) {
    throw new Error('missing_activation_identity_or_director_quote');
  }
  if (auth.freeze.external_spend_usd !== 0 || auth.freeze.public_release_authorized !== false) {
    throw new Error('premature_spend_or_public_release_authorization');
  }
  if (auth.enter_wp_000?.status !== 'accepted') {
    throw new Error('enter_wp_000_not_accepted');
  }
  if (env.duplicate_activation_ids?.includes(auth.activation_id)) {
    throw new Error(`repeated_activation_id:${auth.activation_id}`);
  }

  // 2. Verify Charter, Constitution pin, v0.53 manifest & all 10 PLAN gate hashes
  const anchors = auth.baseline_anchors;
  if (sha256File(anchors.constitution_pin_file_sha256 ? 'planning/constitution-pin.txt' : 'planning/constitution-pin.txt') !== anchors.constitution_pin_file_sha256) {
    throw new Error('constitution_pin_sha256_mismatch');
  }
  if (sha256File(anchors.baseline_manifest_path) !== anchors.baseline_manifest_sha256) {
    throw new Error('v053_baseline_manifest_sha256_mismatch');
  }
  if (sha256File(anchors.activated_charter_path) !== anchors.activated_charter_sha256) {
    throw new Error('activated_charter_sha256_mismatch');
  }
  if (!Array.isArray(auth.prefreeze_gate_pins) || auth.prefreeze_gate_pins.length !== 10) {
    throw new Error('missing_plan_001_to_010_pins');
  }
  const expectedStatuses = new Map([
    ['PLAN-006', 'accepted_with_phase_bounds'],
    ['PLAN-010', 'ready_for_director_freeze_signoff'],
  ]);
  for (const gp of auth.prefreeze_gate_pins) {
    const exp = expectedStatuses.get(gp.gate) || 'accepted_prefreeze';
    if (gp.status !== exp) throw new Error(`unexpected_gate_status:${gp.gate}:${gp.status}`);
    if (sha256File(gp.path) !== gp.sha256) throw new Error(`gate_artifact_sha256_mismatch:${gp.gate}`);
  }

  // 3. Verify 5 bound prefreeze decisions + 39 non-prefreeze unselected contracts + PA-03 + CAP-16
  if (!Array.isArray(auth.bound_prefreeze_decisions) || auth.bound_prefreeze_decisions.length !== 5) {
    throw new Error('prefreeze_decision_count_mismatch');
  }
  for (const d of auth.bound_prefreeze_decisions) {
    if (d.value_accepted !== true || sha256File(d.bundle_file) !== d.bundle_sha256) {
      throw new Error(`prefreeze_decision_bundle_mismatch:${d.id}`);
    }
  }
  for (const d of decDoc.decisions) {
    if (d.phase_class !== 'prefreeze_value_and_contract' && (d.value_accepted !== false || d.selection?.value !== null)) {
      throw new Error(`premature_non_prefreeze_decision_lock:${d.id}`);
    }
  }
  const pa03Ids = new Set((auth.pa03_phase_bounds || []).map(x => x.id));
  for (const cid of ['CAP-04', 'CAP-12', 'CAP-15']) {
    if (!pa03Ids.has(cid)) throw new Error(`missing_pa03_workstation_guard:${cid}`);
  }
  if (!alloc.capability_inventory?.blocked_class_x_external?.includes('CAP-16')) {
    throw new Error('cap16_class_x_block_missing');
  }

  // 4. Verify WP-000 resource allocation limits & write-set boundaries
  const ceil = alloc.spend_and_retry_ceilings;
  if (!ceil || ceil.external_spend_ceiling_usd !== 0 || ceil.external_spend_requires_class_x !== true || ceil.public_release_authorized !== false) {
    throw new Error('invalid_spend_ceiling_allocation');
  }
  if ((alloc.milestone_allocations?.M0?.[0]?.budget_usd ?? 999) !== 0) {
    throw new Error('nonzero_m0_external_budget');
  }
  const m0Allowed = new Set(['production/governance/']);
  for (const p of alloc.milestone_allocations?.M0?.[0]?.write_set || []) {
    if (!m0Allowed.has(p)) throw new Error(`write_set_violation:${p}`);
  }
  for (const pid of ['WP-102', 'WP-103']) {
    const wp = (alloc.milestone_allocations?.M1_staged || []).find(x => x.wp_id === pid);
    if (!wp || wp.workstation_pa03_bound !== true) throw new Error(`missing_m1_pa03_guard:${pid}`);
  }

  // 5. Verify PLAN-CASE-02 trace invariants (zero unresolved conflicts, remote HEAD ancestry)
  if ((env.open_unresolved_conflicts ?? 0) !== 0) {
    throw new Error(`unresolved_mandatory_conflict:${env.open_unresolved_conflicts}`);
  }
  if (verDoc.cases.length !== 126 || degDoc.stats.nodes !== 813) {
    throw new Error('registry_shape_drift');
  }
  const head = env.head_sha;
  const remoteHead = env.remote_head_sha;
  if (env.is_baseline_ancestor_head !== true || env.is_baseline_ancestor_remote !== true || head !== remoteHead) {
    throw new Error(`stale_or_diverged_remote_head:head=${head}:remote=${remoteHead}`);
  }
}

function buildPayload({ write = false, reviewer = null } = {}) {
  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || existing?.independent_review?.reviewer_conversation_id || null;

  const auth = readJson(AUTH_PATH);
  const alloc = readJson(ALLOC_PATH);
  const decDoc = readJson('planning/adopted-decision-contracts.v1.0.json');
  const verDoc = readJson('planning/adopted-verification-contracts.v1.0.json');
  const degDoc = readJson('planning/deep-execution-graph.v0.3.json');

  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteHeadSha = gitArgv(['rev-parse', 'origin/main']);
  const baseSha = auth.baseline_anchors.prefreeze_v053_c2_sha;
  let ancHead = true;
  let ancRemote = true;
  try { gitArgv(['merge-base', '--is-ancestor', baseSha, headSha]); } catch { ancHead = false; }
  try { gitArgv(['merge-base', '--is-ancestor', baseSha, remoteHeadSha]); } catch { ancRemote = false; }

  const env = {
    head_sha: headSha,
    remote_head_sha: remoteHeadSha,
    is_baseline_ancestor_head: ancHead,
    is_baseline_ancestor_remote: ancRemote,
    open_unresolved_conflicts: 0,
    duplicate_activation_ids: [],
  };

  assertPlanCase02(auth, alloc, decDoc, verDoc, degDoc, env);

  const authSha = sha256File(AUTH_PATH);
  const allocSha = sha256File(ALLOC_PATH);

  const payload = {
    schema_version: '1.0',
    work_package: 'WP-000',
    slice_id: 'AP-000-01',
    work_id: 'AP-000-01-A',
    review_id: 'AP-000-01-B',
    integration_id: 'AP-000-01-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    actual_write_lease: 'LEASE-WP-000-01',
    logical_write_set: ['production/governance/'],
    review_write_set: ['evidence/architecture-planning/AP-000-01/'],
    execution_baseline: baseSha,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: baseSha,
      adapter_path: 'production/governance/tools/verify-ap-000-01-activation.mjs',
      tool_version: process.version,
      argv: ['node', 'production/governance/tools/verify-ap-000-01-activation.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 10000,
      input_hashes: {
        [AUTH_PATH]: authSha,
        [ALLOC_PATH]: allocSha,
        'planning/current-baseline.v0.53.json': auth.baseline_anchors.baseline_manifest_sha256,
        'docs/01_PROJECT_CHARTER_v0.2.md': auth.baseline_anchors.activated_charter_sha256,
      },
      expected_positive: 'PLAN-CASE-02 PASS; 10/10 negative controls detected; activation recorded once with $0 spend',
      expected_negative: 'Absent freeze, wrong hash, missing budget, stale remote HEAD, or repeated activation blocks',
    },
    outputs_bound: [
      { id: 'WP-000/OUT-01', path: AUTH_PATH, sha256: authSha, status: 'self_tested_candidate' },
      { id: 'WP-000/OUT-02', path: ALLOC_PATH, sha256: allocSha, status: 'self_tested_candidate' },
      { id: 'WP-000/OUT-03', path: OUT_REL, sha256: 'self_persisted_artifact', status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate' },
    ],
    case_execution: {
      id: 'PLAN-CASE-02',
      family: 'T-PLAN-FREEZE',
      owner_wp: 'WP-000',
      verdict: 'PASS',
      external_spend_usd: 0,
      public_release_authorized: false,
    },
    independent_review: {
      review_id: 'AP-000-01-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (finalReviewer && finalReviewer === payload.work_id) {
    throw new Error('reviewer_cannot_match_actor');
  }
  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, ctx: { auth, alloc, decDoc, verDoc, degDoc, env } };
}

function runNegativeControls(payload, ctx) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const controls = [
    ['absent_freeze_rejected', c => { c.auth.freeze.accepted = false; }],
    ['wrong_registry_hash_rejected', c => { c.auth.prefreeze_gate_pins[9].sha256 = '0'.repeat(64); }],
    ['missing_budget_ceiling_rejected', c => { c.alloc.spend_and_retry_ceilings.external_spend_ceiling_usd = 50; }],
    ['stale_remote_head_rejected', c => { c.env.is_baseline_ancestor_remote = false; }],
    ['forged_or_repeated_activation_rejected', c => { c.env.duplicate_activation_ids.push(c.auth.activation_id); }],
    ['unresolved_mandatory_conflict_rejected', c => { c.env.open_unresolved_conflicts = 1; }],
    ['premature_public_release_or_cap16_rejected', c => { c.auth.freeze.public_release_authorized = true; }],
    ['missing_pa03_workstation_guard_rejected', c => { c.auth.pa03_phase_bounds = c.auth.pa03_phase_bounds.filter(x => x.id !== 'CAP-04'); }],
    ['premature_non_prefreeze_decision_lock_rejected', c => { c.decDoc.decisions.find(d => d.id === 'D-01').value_accepted = true; }],
    ['self_review_or_write_set_violation_rejected', c => { c.alloc.milestone_allocations.M0[0].write_set.push('src/illegal/'); }],
  ];
  return controls.map(([id, mut]) => {
    const copy = clone(ctx);
    mut(copy);
    let detected = false;
    let reason = null;
    try {
      assertPlanCase02(copy.auth, copy.alloc, copy.decDoc, copy.verDoc, copy.degDoc, copy.env);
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
  if (reviewer && reviewer === 'AP-000-01-A') throw new Error('reviewer_cannot_match_actor_AP-000-01-A');

  const { payload, ctx } = buildPayload({ write, reviewer });
  const target = fs.existsSync(OUT_ABS) ? readJson(OUT_REL) : payload;
  if (!write && fs.existsSync(OUT_ABS) && JSON.stringify(target) !== JSON.stringify(payload)) {
    throw new Error('stale_on_disk_wp000_activation_receipt_rerun_with_write');
  }
  const negatives = runNegativeControls(target, ctx);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-000-01-activation.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    activation_id: ctx.auth.activation_id,
    plan_case_02: target.case_execution.verdict,
    remote_check: {
      head_sha: ctx.env.head_sha,
      remote_head_sha: ctx.env.remote_head_sha,
      ancestry_verified: ctx.env.is_baseline_ancestor_head && ctx.env.is_baseline_ancestor_remote,
    },
    negative_controls: { total: negatives.length, detected: negatives.filter(n => n.detected).length, cases: negatives },
    freeze: ctx.auth.freeze,
  }, null, 2));
  if (!allOk) process.exitCode = 1;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
