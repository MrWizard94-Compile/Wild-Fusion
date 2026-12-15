#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M1 Gate (`G-M1`) Slice 2 Verifier (`AP-G-M1-02-A` / `AP-G-M1-02-B`)
 * Verifies AP-G-M1-01 review & commit ancestry (`aee1839...`), enforces G-M1/OUT-01 provisional
 * candidate continuation invariants (Bevy 0.20.1 primary, Godot 3.5.2 fallback, Unreal blocked,
 * zero silent/premature D-01/D-37/D-39 lock, unknown-threshold/missing-tool fail-closed policy,
 * bounded fallback rules, PA-03 GTX 1660 Ti carry-forward & workstation tool gaps, $0 spend),
 * strict read-only parity, and 8/8 negative controls.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const CONT_PATH = 'evidence/gates/M1/m1-candidate-continuation.v1.0.json';
const S1_RECEIPT_PATH = 'evidence/gates/M1/ap-g-m1-01-bundle-receipt.v1.0.json';
const MATRIX_PATH = 'evidence/gates/M1/m1-gate-matrix.v1.0.json';
const PA03_PATH = 'evidence/gates/M1/workstation-probe-receipt.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';
const GM1_S1_SHA = 'aee1839b1a8e08977fb79c6605bdf732665f79db';
const OUT_REL = 'evidence/gates/M1/ap-g-m1-02-continuation-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const readJson = rel => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const readJsonIf = rel => (fs.existsSync(path.join(ROOT, rel)) ? readJson(rel) : null);
const sha256File = rel => createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');

function gitArgv(args, cwd = ROOT) {
  return execFileSync('git', args, { cwd, encoding: 'utf8', timeout: 15000 }).trim();
}

function scanRepoHygiene() {
  const symlinks = [];
  const targetDirs = [];
  const walk = rel => {
    const abs = path.join(ROOT, rel);
    for (const ent of fs.readdirSync(abs, { withFileTypes: true })) {
      if (ent.name === '.git') continue;
      const childRel = rel ? path.join(rel, ent.name) : ent.name;
      if (ent.isSymbolicLink()) {
        symlinks.push(childRel);
      } else if (ent.isDirectory()) {
        if (ent.name === 'target') targetDirs.push(childRel);
        walk(childRel);
      }
    }
  };
  walk('');
  return { symlinks, targetDirs };
}

function assertApGM102(cont, s1Receipt, matrix, pa03Receipt, decDoc, env) {
  // 1. Validate AP-G-M1-01 independently reviewed + ancestry
  if (!s1Receipt || s1Receipt.status !== 'independently_reviewed' || !s1Receipt.independent_review?.reviewer_conversation_id) {
    throw new Error('unreviewed_ap_g_m1_01');
  }
  const s1Check = env.validateSlice(s1Receipt, {
    root: ROOT,
    expectedMandatoryCases: [],
    headSha: env.head_sha,
    remoteSha: env.remote_head_sha,
    branch: env.branch,
  });
  if (s1Check.status !== 'independently_reviewed') {
    throw new Error('invalid_ap_g_m1_01_status');
  }
  if (env.branch !== 'main' || !env.is_s1_ancestor_head || !env.is_s1_ancestor_remote) {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  }
  if (env.symlink_count > 0 || env.target_dir_count > 0) {
    throw new Error('repo_hygiene_violation');
  }

  // 2. Hard gate completeness
  for (const wp of ['WP-000', 'WP-101', 'WP-104', 'WP-103', 'WP-102']) {
    const row = cont.hard_gate_status?.[wp];
    if (!row || row.verdict !== 'PASS' || row.acceptance_status !== 'accepted') {
      throw new Error(`hard_gate_not_passed:${wp}`);
    }
  }

  // 3. No silent final engine lock & registry D-01/D-37/D-39 remain unselected
  const route = cont.provisional_continuation_route || {};
  if (
    route.d01_final_selection_locked !== false ||
    route.silent_final_engine_lock !== false ||
    route.d37_final_selection_locked !== false ||
    route.d39_final_selection_locked !== false ||
    route.primary_candidate?.candidate_id !== 'BEVY' ||
    route.fallback_candidate?.candidate_id !== 'GODOT'
  ) {
    throw new Error('silent_or_premature_final_engine_lock');
  }
  for (const [did, gate] of [['D-01', 'M5'], ['D-37', 'M5'], ['D-39', 'M11']]) {
    const dec = (decDoc.decisions || []).find(d => d.id === did);
    if (!dec || dec.value_accepted !== false || dec.selection?.value !== null || dec.source_gate !== gate) {
      throw new Error(`premature_or_corrupt_registry_lock:${did}`);
    }
  }

  // 4. Decision procedure & unknown-threshold / missing-tool rule
  const dp = cont.decision_procedure || {};
  if (
    dp.policy !== 'hard_gate_disqualification_no_compensatory_override' ||
    dp.unknown_threshold_or_missing_tool_policy !== 'inconclusive_or_block_never_pass' ||
    dp.no_compensatory_override_enforced !== true
  ) {
    throw new Error('weakened_unknown_threshold_or_override_policy');
  }

  // 5. Blocked/rejected alternatives (UNREAL honest block without compensatory override)
  const unreal = (cont.rejected_or_blocked_alternatives || []).find(a => a.candidate_id === 'UNREAL');
  if (!unreal || unreal.disposition !== 'blocked_unavailable_in_local_env' || unreal.hard_gate_failed !== true || unreal.aggregate_override_attempted !== false) {
    throw new Error('omitted_or_overridden_unreal_blocker');
  }

  // 6. Bounded fallback rules present
  const fb = cont.bounded_fallback_policy || {};
  if (!Array.isArray(fb.trigger_conditions) || fb.trigger_conditions.length < 2 || fb.fallback_target_candidate !== 'GODOT' || !fb.fallback_action) {
    throw new Error('missing_bounded_fallback_policy');
  }

  // 7. PA-03 integrity, hardware carry-forward, workstation tool gaps
  const { receipt_sha256, ...pa03Body } = pa03Receipt;
  if (createHash('sha256').update(JSON.stringify(pa03Body)).digest('hex') !== receipt_sha256) {
    throw new Error('tampered_pa03_receipt');
  }
  const cf = cont.explicit_capability_blockers_and_carry_forward || {};
  const gaps = cf.workstation_missing_authoring_tools || [];
  if (
    cf.ci_vm_renderer_disclosure !== 'vm_software_rasterizer' ||
    cf.cap_04_hardware_gpu_timing?.target_milestone !== 'M5' ||
    cf.cap_12_gpu_soak?.target_milestone !== 'M5' ||
    cf.cap_16_external_release?.status !== 'blocked' ||
    !['blender', 'ffmpeg', 'sox'].every(t => gaps.includes(t))
  ) {
    throw new Error('missing_pa03_carry_forward_or_tool_gaps');
  }

  // 8. Spend / release ceiling + M2 Director authorization policy
  const m2Pol = cont.m2_entry_authorization_policy || {};
  if (
    cf.external_spend_usd !== 0 ||
    cf.public_release_authorized !== false ||
    m2Pol.m1_gate_ready_for_m2 !== true ||
    m2Pol.m2_execution_requires_director_approval !== true ||
    m2Pol.external_spend_usd !== 0 ||
    m2Pol.public_release_authorized !== false
  ) {
    throw new Error('unauthorized_spend_release_or_m2_bypass');
  }

  return matrix.work_package_acceptances?.length || 0;
}

function buildPayload({ write = false, reviewer = null } = {}) {
  const cont = readJson(CONT_PATH);
  const s1Receipt = readJson(S1_RECEIPT_PATH);
  const matrix = readJson(MATRIX_PATH);
  const pa03Receipt = readJson(PA03_PATH);
  const decDoc = readJson(DECISIONS_PATH);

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
    gm1_s1_sha: GM1_S1_SHA,
    is_s1_ancestor_head: isAncestor(GM1_S1_SHA, headSha),
    is_s1_ancestor_remote: isAncestor(GM1_S1_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
    validateSlice: validateSliceReceipt,
  };

  assertApGM102(cont, s1Receipt, matrix, pa03Receipt, decDoc, env);

  const inputHashes = {
    [CONT_PATH]: sha256File(CONT_PATH),
    [S1_RECEIPT_PATH]: sha256File(S1_RECEIPT_PATH),
    [MATRIX_PATH]: sha256File(MATRIX_PATH),
    [PA03_PATH]: sha256File(PA03_PATH),
  };
  const execBaseline = write ? headSha : (existing?.execution_baseline || headSha);

  const payload = {
    schema_version: '1.0',
    work_package: 'G-M1',
    slice_id: 'AP-G-M1-02',
    work_id: 'AP-G-M1-02-A',
    review_id: 'AP-G-M1-02-B',
    integration_id: 'AP-G-M1-02-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['evidence/gates/M1/'],
    review_write_set: ['evidence/architecture-planning/AP-G-M1-02/'],
    execution_baseline: execBaseline,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: execBaseline,
      adapter_path: 'evidence/gates/M1/verify-ap-g-m1-02-continuation.mjs',
      tool_version: process.version,
      argv: ['node', 'evidence/gates/M1/verify-ap-g-m1-02-continuation.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 60000,
      input_hashes: inputHashes,
      expected_positive: 'AP-G-M1-01 validated, G-M1/OUT-01 routes provisional BEVY 0.20.1 / GODOT 3.5.2 fallback to M2 with D-01/D-37/D-39 unlocked, Unreal blocked honestly, PA-03 carry-forward + workstation tool gaps recorded, $0 spend, 8/8 negative controls rejected',
      expected_negative: 'Unreviewed AP-G-M1-01, silent/premature D-01 lock, unknown threshold passed, omitted Unreal blocker, missing fallback policy, missing PA-03 carry-forward, or nonzero spend fails',
    },
    outputs_bound: [
      {
        id: 'G-M1/OUT-01',
        path: CONT_PATH,
        sha256: inputHashes[CONT_PATH],
        status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      },
    ],
    continuation_summary: {
      m1_gate_ready_for_m2: true,
      m2_execution_requires_director_approval: true,
      provisional_primary_candidate: 'BEVY',
      provisional_fallback_candidate: 'GODOT',
      unreal_status: 'blocked_unavailable_in_local_env',
      d01_final_selection_locked: false,
      external_spend_usd: 0,
      public_release_authorized: false,
    },
    independent_review: {
      review_id: 'AP-G-M1-02-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, ctx: { cont, s1Receipt, matrix, pa03Receipt, decDoc, env } };
}

function runNegativeControls(ctx) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const controls = [
    ['unreviewed_ap_g_m1_01_rejected', c => { c.s1Receipt.status = 'self_tested_candidate'; }],
    ['silent_final_engine_lock_rejected', c => { c.cont.provisional_continuation_route.silent_final_engine_lock = true; }],
    ['premature_d01_registry_lock_rejected', c => { c.decDoc.decisions.find(d => d.id === 'D-01').value_accepted = true; }],
    ['unknown_threshold_passed_rejected', c => { c.cont.decision_procedure.unknown_threshold_or_missing_tool_policy = 'assume_pass'; }],
    ['omitted_unreal_blocker_or_override_rejected', c => { c.cont.rejected_or_blocked_alternatives[0].aggregate_override_attempted = true; }],
    ['missing_bounded_fallback_policy_rejected', c => { c.cont.bounded_fallback_policy.trigger_conditions = []; }],
    ['missing_pa03_carry_forward_or_tool_gaps_rejected', c => { c.cont.explicit_capability_blockers_and_carry_forward.workstation_missing_authoring_tools = []; }],
    ['nonzero_spend_or_public_release_rejected', c => { c.cont.explicit_capability_blockers_and_carry_forward.external_spend_usd = 50; }],
  ];
  return controls.map(([id, mut]) => {
    const copy = {
      cont: clone(ctx.cont),
      s1Receipt: clone(ctx.s1Receipt),
      matrix: clone(ctx.matrix),
      pa03Receipt: clone(ctx.pa03Receipt),
      decDoc: clone(ctx.decDoc),
      env: {
        ...clone(ctx.env),
        validateSlice: validateSliceReceipt,
      },
    };
    mut(copy);
    let detected = false;
    let reason = null;
    try {
      assertApGM102(copy.cont, copy.s1Receipt, copy.matrix, copy.pa03Receipt, copy.decDoc, copy.env);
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

  const { payload, ctx } = buildPayload({ write, reviewer });
  const target = fs.existsSync(OUT_ABS) ? readJson(OUT_REL) : payload;
  if (!write && fs.existsSync(OUT_ABS) && JSON.stringify(target) !== JSON.stringify(payload)) {
    throw new Error('stale_on_disk_ap_g_m1_02_continuation_receipt_rerun_with_write');
  }
  const negatives = runNegativeControls(ctx);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-g-m1-02-continuation.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    git_check: {
      branch: ctx.env.branch,
      head_sha: ctx.env.head_sha,
      remote_head_sha: ctx.env.remote_head_sha,
      ancestry_verified: ctx.env.is_s1_ancestor_head && ctx.env.is_s1_ancestor_remote,
    },
    continuation_summary: payload.continuation_summary,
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
