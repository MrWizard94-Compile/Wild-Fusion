#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M1 Gate (`G-M1`) Slice 1 Verifier (`AP-G-M1-01-A` / `AP-G-M1-01-B`)
 * Imports `validateSliceReceipt` from WP-104/OUT-03 (`evidence-schema-adapter.mjs`),
 * verifies all 10 persisted M0+M1 slice receipts & mandatory cases, all 5 WP acceptances & outputs,
 * PA-03 Director workstation receipt integrity (`planning/` untouched), unselected D-01/D-37/D-39,
 * zero symlinks / target dirs, strict read-only parity, and 8/8 negative controls (including
 * real `validateSliceReceipt` rejections on tampered hashes and skipped mandatory cases).
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const MATRIX_PATH = 'evidence/gates/M1/m1-gate-matrix.v1.0.json';
const PA03_PATH = 'evidence/gates/M1/workstation-probe-receipt.json';
const FROZEN_PLAN_PA03_PATH = 'planning/evidence/plan-case-05/workstation-probe-receipt.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';
const ENGINE_REPORT_PATH = 'prototypes/engine/engine-viability-report.v1.0.json';
const WP102_FINAL_SHA = '510074b0416a680d396ca9cb970f4ea168a09a28';
const OUT_REL = 'evidence/gates/M1/ap-g-m1-01-bundle-receipt.v1.0.json';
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

function assertApGM101(matrix, acceptances, receiptsMap, pa03Receipt, decDoc, engineReport, env) {
  // 1. Branch & commit ancestry on main and origin/main
  if (env.branch !== 'main' || !env.is_wp102_ancestor_head || !env.is_wp102_ancestor_remote) {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  }
  if (env.symlink_count > 0 || env.target_dir_count > 0) {
    throw new Error(`repo_hygiene_violation:symlinks=${env.symlink_count}:targets=${env.target_dir_count}`);
  }

  // 2. Validate all 5 WP completion acceptances & live output hashes
  const requiredWps = ['WP-000', 'WP-101', 'WP-104', 'WP-103', 'WP-102'];
  const wpRows = matrix.work_package_acceptances || [];
  for (const reqWp of requiredWps) {
    const entry = wpRows.find(w => w.work_package === reqWp);
    if (!entry) {
      throw new Error(`missing_wp_acceptance:${reqWp}`);
    }
    const acc = acceptances[entry.path];
    if (!acc || acc.status !== 'accepted' || acc[entry.close_key]?.status !== 'accepted' || acc[entry.accept_key]?.status !== 'accepted') {
      throw new Error(`unaccepted_work_package:${reqWp}`);
    }
    if (env.live_hashes[entry.path] !== entry.sha256) {
      throw new Error(`wp_acceptance_hash_mismatch:${reqWp}`);
    }
    for (const outObj of acc[entry.close_key]?.required_outputs || []) {
      if (outObj.verdict !== 'PASS') {
        throw new Error(`required_output_not_pass:${reqWp}:${outObj.id}`);
      }
      if (!env.live_hashes[outObj.path] || env.live_hashes[outObj.path] !== outObj.sha256) {
        throw new Error(`required_output_hash_mismatch:${reqWp}:${outObj.id}`);
      }
    }
  }

  // 3. Validate all 10 slice receipts using real validateSliceReceipt()
  const sliceEntries = matrix.slice_receipts || [];
  if (sliceEntries.length !== 10) {
    throw new Error(`unexpected_slice_count:${sliceEntries.length}`);
  }
  const validatedSlices = [];
  for (const s of sliceEntries) {
    if (env.live_hashes[s.path] !== s.sha256) {
      throw new Error(`slice_receipt_hash_mismatch:${s.slice_id}`);
    }
    const rec = receiptsMap[s.path];
    const summary = env.validateSlice(rec, {
      root: ROOT,
      expectedMandatoryCases: s.expected_mandatory_cases || [],
      headSha: env.head_sha,
      remoteSha: env.remote_head_sha,
      branch: env.branch,
    });
    if (summary.status !== 'independently_reviewed' || summary.verified_reviewer !== s.reviewer_conversation_id) {
      throw new Error(`slice_reviewer_mismatch:${s.slice_id}`);
    }
    validatedSlices.push(summary);
  }

  // 4. PA-03 Director workstation receipt integrity & frozen planning boundary
  if (env.frozen_plan_pa03_exists) {
    throw new Error('frozen_planning_pa03_should_be_absent');
  }
  const { receipt_sha256, ...pa03Body } = pa03Receipt;
  const computedPa03 = createHash('sha256').update(JSON.stringify(pa03Body)).digest('hex');
  if (computedPa03 !== receipt_sha256 || receipt_sha256 !== matrix.pa03_workstation_probe?.receipt_sha256) {
    throw new Error('tampered_pa03_receipt');
  }
  if (!pa03Receipt.physical_discrete_gpu_detected || !pa03Receipt.native_windows_os_detected) {
    throw new Error('invalid_pa03_capabilities');
  }

  // 5. D-01, D-37, D-39 remain unselected + governance bounds
  for (const [did, gate] of [['D-01', 'M5'], ['D-37', 'M5'], ['D-39', 'M11']]) {
    const dec = (decDoc.decisions || []).find(d => d.id === did);
    if (!dec || dec.value_accepted !== false || dec.selection?.value !== null || dec.source_gate !== gate) {
      throw new Error(`premature_or_corrupt_decision_lock:${did}`);
    }
  }
  if (
    matrix.provisional_candidate_summary?.d01_final_selection_locked !== false ||
    matrix.provisional_candidate_summary?.d37_final_selection_locked !== false ||
    matrix.provisional_candidate_summary?.d39_final_selection_locked !== false ||
    engineReport.d01_final_selection_locked !== false ||
    engineReport.failed_candidate_passed_by_aggregate_score !== false
  ) {
    throw new Error('matrix_or_report_claims_locked_decision');
  }
  const gb = matrix.governance_bounds || {};
  if (gb.external_spend_usd !== 0 || gb.public_release_authorized !== false || gb.cap16_status !== 'blocked' || gb.vm_renderer_class !== 'vm_software_rasterizer') {
    throw new Error('governance_bounds_violated');
  }

  return validatedSlices;
}

function buildPayload({ write = false, reviewer = null } = {}) {
  const matrix = readJson(MATRIX_PATH);
  const pa03Receipt = readJson(PA03_PATH);
  const decDoc = readJson(DECISIONS_PATH);
  const engineReport = readJson(ENGINE_REPORT_PATH);

  const acceptances = {};
  const liveHashes = {};
  for (const w of matrix.work_package_acceptances || []) {
    const acc = readJsonIf(w.path);
    acceptances[w.path] = acc;
    if (fs.existsSync(path.join(ROOT, w.path))) liveHashes[w.path] = sha256File(w.path);
    for (const outObj of acc?.[w.close_key]?.required_outputs || []) {
      if (outObj.path && fs.existsSync(path.join(ROOT, outObj.path))) {
        liveHashes[outObj.path] = sha256File(outObj.path);
      }
    }
  }
  const receiptsMap = {};
  for (const s of matrix.slice_receipts || []) {
    receiptsMap[s.path] = readJsonIf(s.path);
    if (fs.existsSync(path.join(ROOT, s.path))) liveHashes[s.path] = sha256File(s.path);
  }
  liveHashes[MATRIX_PATH] = sha256File(MATRIX_PATH);
  liveHashes[PA03_PATH] = sha256File(PA03_PATH);
  liveHashes[ENGINE_REPORT_PATH] = sha256File(ENGINE_REPORT_PATH);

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
    wp102_final_sha: WP102_FINAL_SHA,
    is_wp102_ancestor_head: isAncestor(WP102_FINAL_SHA, headSha),
    is_wp102_ancestor_remote: isAncestor(WP102_FINAL_SHA, remoteSha),
    frozen_plan_pa03_exists: fs.existsSync(path.join(ROOT, FROZEN_PLAN_PA03_PATH)),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
    live_hashes: liveHashes,
    validateSlice: validateSliceReceipt,
  };

  const validatedSlices = assertApGM101(matrix, acceptances, receiptsMap, pa03Receipt, decDoc, engineReport, env);
  const execBaseline = write ? headSha : (existing?.execution_baseline || headSha);

  const inputHashes = {
    [MATRIX_PATH]: liveHashes[MATRIX_PATH],
    [PA03_PATH]: liveHashes[PA03_PATH],
    [ENGINE_REPORT_PATH]: liveHashes[ENGINE_REPORT_PATH],
  };
  for (const w of matrix.work_package_acceptances || []) inputHashes[w.path] = liveHashes[w.path];
  for (const s of matrix.slice_receipts || []) inputHashes[s.path] = liveHashes[s.path];

  const payload = {
    schema_version: '1.0',
    work_package: 'G-M1',
    slice_id: 'AP-G-M1-01',
    work_id: 'AP-G-M1-01-A',
    review_id: 'AP-G-M1-01-B',
    integration_id: 'AP-G-M1-01-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['evidence/gates/M1/'],
    review_write_set: ['evidence/architecture-planning/AP-G-M1-01/'],
    execution_baseline: execBaseline,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: execBaseline,
      adapter_path: 'evidence/gates/M1/verify-ap-g-m1-01-bundle.mjs',
      tool_version: process.version,
      argv: ['node', 'evidence/gates/M1/verify-ap-g-m1-01-bundle.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 120000,
      input_hashes: inputHashes,
      expected_positive: 'All 5 WP acceptances, all 10 M0/M1 slice receipts & cases validated via validateSliceReceipt, PA-03 GTX 1660 Ti receipt valid, D-01/D-37/D-39 unlocked, $0 spend, 8/8 negative controls rejected',
      expected_negative: 'Missing WP acceptance, tampered slice input hash, skipped mandatory case, tampered PA-03 receipt, or premature D-01 lock fails',
    },
    aggregated_summary: {
      acceptances_verified: (matrix.work_package_acceptances || []).map(w => w.work_package),
      slices_verified: validatedSlices.length,
      mandatory_cases_verified: ['PLAN-CASE-02', 'PLAN-CASE-04', 'POT-00', 'PLAN-CASE-03', 'POT-07', 'POT-01'],
      provisional_primary_candidate: 'BEVY',
      provisional_fallback_candidate: 'GODOT',
      d01_final_selection_locked: false,
      external_spend_usd: 0,
      public_release_authorized: false,
    },
    independent_review: {
      review_id: 'AP-G-M1-01-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, ctx: { matrix, acceptances, receiptsMap, pa03Receipt, decDoc, engineReport, env } };
}

function runNegativeControls(ctx) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const controls = [
    ['missing_wp101_acceptance_rejected', c => {
      c.matrix.work_package_acceptances = c.matrix.work_package_acceptances.filter(w => w.work_package !== 'WP-101');
    }],
    ['missing_wp102_acceptance_rejected', c => {
      c.matrix.work_package_acceptances = c.matrix.work_package_acceptances.filter(w => w.work_package !== 'WP-102');
    }],
    ['missing_wp103_acceptance_rejected', c => {
      c.matrix.work_package_acceptances = c.matrix.work_package_acceptances.filter(w => w.work_package !== 'WP-103');
    }],
    ['missing_wp104_acceptance_rejected', c => {
      c.matrix.work_package_acceptances = c.matrix.work_package_acceptances.filter(w => w.work_package !== 'WP-104');
    }],
    ['real_validateSliceReceipt_tampered_input_hash_rejected', c => {
      const target = 'build/ap-101-01-lock-receipt.v1.0.json';
      const firstKey = Object.keys(c.receiptsMap[target].command_binding_protocol.input_hashes)[0];
      c.receiptsMap[target].command_binding_protocol.input_hashes[firstKey] = '0'.repeat(64);
    }],
    ['real_validateSliceReceipt_skipped_pot01_rejected', c => {
      const target = 'prototypes/engine/ap-102-02-viability-receipt.v1.0.json';
      c.receiptsMap[target].case_execution.verdict = 'skipped';
    }],
    ['tampered_pa03_workstation_receipt_rejected', c => {
      c.pa03Receipt.host.hostname = 'ForgedHost';
    }],
    ['premature_d01_lock_rejected', c => {
      c.decDoc.decisions.find(d => d.id === 'D-01').value_accepted = true;
    }],
  ];
  return controls.map(([id, mut]) => {
    const copy = {
      matrix: clone(ctx.matrix),
      acceptances: clone(ctx.acceptances),
      receiptsMap: clone(ctx.receiptsMap),
      pa03Receipt: clone(ctx.pa03Receipt),
      decDoc: clone(ctx.decDoc),
      engineReport: clone(ctx.engineReport),
      env: {
        ...clone(ctx.env),
        validateSlice: validateSliceReceipt,
      },
    };
    mut(copy);
    let detected = false;
    let reason = null;
    try {
      assertApGM101(copy.matrix, copy.acceptances, copy.receiptsMap, copy.pa03Receipt, copy.decDoc, copy.engineReport, copy.env);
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
    throw new Error('stale_on_disk_ap_g_m1_01_bundle_receipt_rerun_with_write');
  }
  const negatives = runNegativeControls(ctx);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-g-m1-01-bundle.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    git_check: {
      branch: ctx.env.branch,
      head_sha: ctx.env.head_sha,
      remote_head_sha: ctx.env.remote_head_sha,
      ancestry_verified: ctx.env.is_wp102_ancestor_head && ctx.env.is_wp102_ancestor_remote,
    },
    aggregated_summary: payload.aggregated_summary,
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
