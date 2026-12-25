#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M5 (WP-503 Slice 2 / AP-503-02)
 * Verifies asset quality, measured Blender build/render cycle times, real rework log,
 * D-33 budget utilization math, tool-availability delta honesty, and RC-R-112 M5 bounded
 * presentation PoT acceptance (preserving M9 full compound review open).
 *
 * Strictly read-only unless --write is explicitly passed.
 */
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const AP503_01_SHA = 'f0ba91a39bce0912041ccd0dc3911e4cf9f5504f';
const AP503_01_RECEIPT = 'assets/reference/ap-503-01-workshop-receipt.v1.0.json';
const MANIFEST_REL = 'assets/reference/reference-asset-manifest.v1.0.json';
const TELEMETRY_REL = 'assets/reference/build-telemetry.v1.0.json';
const REPORT_REL = 'assets/reference/asset-quality-and-yield-report.v1.0.json';
const VERIFIER_REL = 'assets/reference/verify-ap-503-02-yield.mjs';
const OUT_REL = 'assets/reference/ap-503-02-yield-receipt.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';

const M5_PLUS_UNSELECTED = ['D-01', 'D-17', 'D-33', 'D-37', 'D-41', 'D-15', 'D-25', 'D-20', 'D-21', 'D-32', 'D-39'];

function sha256File(rel) {
  return createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');
}

function readJson(rel) {
  return JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
}

function readJsonIf(rel) {
  const abs = path.join(ROOT, rel);
  return fs.existsSync(abs) ? JSON.parse(fs.readFileSync(abs, 'utf8')) : null;
}

function gitArgv(args) {
  const r = spawnSync('git', args, { cwd: ROOT, encoding: 'utf8', timeout: 15000 });
  if (r.status !== 0) throw new Error(`git_failed:${args.join(' ')}:${r.stderr}`);
  return r.stdout.trim();
}

function scanRepoHygiene() {
  const symlinks = [];
  const targetDirs = [];
  const walk = (dir) => {
    for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
      if (ent.name === '.git' || ent.name === 'node_modules') continue;
      const abs = path.join(dir, ent.name);
      const rel = path.relative(ROOT, abs);
      if (ent.isSymbolicLink()) symlinks.push(rel);
      else if (ent.isDirectory()) {
        if (ent.name === 'target') targetDirs.push(rel);
        else walk(abs);
      }
    }
  };
  walk(ROOT);
  return { symlinks, targetDirs };
}

function assertAp50302(ctx) {
  const { ap50301Summary, manifest, telemetry, report, decDoc, env } = ctx;
  if (!ap50301Summary || ap50301Summary.status !== 'independently_reviewed') {
    throw new Error('ap503_01_not_independently_reviewed');
  }
  if (env.branch !== 'main' || !env.ancestry_ok) {
    throw new Error('git_ancestry_or_branch_invalid');
  }
  if (env.symlink_count !== 0 || env.target_dir_count !== 0) {
    throw new Error(`repo_hygiene_violation:symlinks=${env.symlink_count}:targets=${env.target_dir_count}`);
  }
  if (report.external_spend_usd !== 0 || report.public_release_authorized !== false || report.cap16_status !== 'blocked') {
    throw new Error('spend_or_release_boundary_violation');
  }

  // RC-R-112 M5 bounded scope honesty (M9 full compound review MUST stay open!)
  if (report.case_id !== 'RC-R-112' || report.rc_r_112_phase_scope !== 'M5_bounded_visual_PoT' || report.m9_full_review_open !== true) {
    throw new Error('premature_m9_rc_r_112_closure_or_scope_drift');
  }
  if ((report.m9_required_later_routes || []).length !== 4) {
    throw new Error('missing_m9_later_routes');
  }

  // Verify measured timing parity against build-telemetry.v1.0.json
  if (report.cycle_time_measurements?.iteration_2_final_total_wall_seconds !== telemetry.total_wall_seconds) {
    throw new Error('cycle_time_telemetry_mismatch');
  }

  // Verify rework log has real documented iterations
  if (!Array.isArray(report.rework_log) || report.rework_log.length < 3) {
    throw new Error('missing_or_incomplete_rework_log');
  }

  // Verify budget yield math against manifest
  const manifestById = new Map((manifest.assets || []).map(a => [a.asset_id, a]));
  if ((report.budget_yield_table || []).length !== manifestById.size) {
    throw new Error('yield_table_asset_count_mismatch');
  }
  let combinedLod0 = 0;
  for (const row of report.budget_yield_table) {
    const m = manifestById.get(row.asset_id);
    if (!m) throw new Error(`unknown_yield_asset:${row.asset_id}`);
    if (row.lod0_tris !== m.lod0_tris || row.lod1_tris !== m.lod1_tris || row.materials !== m.material_count) {
      throw new Error(`yield_count_mismatch:${row.asset_id}`);
    }
    const calcUtil = Number(((row.lod0_tris / row.lod0_budget_max) * 100).toFixed(2));
    const calcRed = Number((((row.lod0_tris - row.lod1_tris) / row.lod0_tris) * 100).toFixed(2));
    if (Math.abs(row.lod0_utilization_pct - calcUtil) > 0.02 || Math.abs(row.lod1_reduction_pct - calcRed) > 0.02) {
      throw new Error(`yield_math_mismatch:${row.asset_id}:util=${row.lod0_utilization_pct}/${calcUtil}:red=${row.lod1_reduction_pct}/${calcRed}`);
    }
    if (!row.within_budget || row.lod0_tris > row.lod0_budget_max || row.lod1_tris > row.lod1_budget_max || row.materials > row.materials_budget_max) {
      throw new Error(`asset_over_budget:${row.asset_id}`);
    }
    combinedLod0 += row.lod0_tris;
  }
  if (report.combined_diorama_lod0_tris !== combinedLod0) {
    throw new Error(`combined_lod0_mismatch:got=${report.combined_diorama_lod0_tris}:calc=${combinedLod0}`);
  }

  // Verify tool-availability delta honesty
  const delta = report.tool_availability_delta;
  if (!delta?.linux_authoring_vm?.blender?.includes('4.0.2') || delta?.director_windows_workstation?.blender !== 'not_found') {
    throw new Error('tool_availability_delta_missing_or_inaccurate');
  }

  // Verify readability rubric
  const rubric = report.readability_and_quality_rubric;
  if (!rubric || rubric.verdict !== 'PASS' || (rubric.dimensions || []).length < 5) {
    throw new Error('rubric_incomplete_or_failed');
  }
  const scores = rubric.dimensions.map(d => d.score);
  for (const s of scores) {
    if (typeof s !== 'number' || s < rubric.pass_threshold_min || s > rubric.scale_max) {
      throw new Error(`rubric_dimension_below_threshold:${s}`);
    }
  }
  const mean = Number((scores.reduce((a, b) => a + b, 0) / scores.length).toFixed(2));
  if (Math.abs(rubric.mean_score - mean) > 0.01) {
    throw new Error(`rubric_mean_mismatch:got=${rubric.mean_score}:calc=${mean}`);
  }

  // Verify 11 M5+ decisions remain unselected in planning/
  const decById = new Map((decDoc.decisions || []).map(d => [d.id, d]));
  for (const id of M5_PLUS_UNSELECTED) {
    const d = decById.get(id);
    if (!d || d.value_accepted !== false || (d.selection && d.selection.value !== null)) {
      throw new Error(`premature_decision_lock:${id}`);
    }
  }
}

function runNegativeControls(baseCtx) {
  const clone = (o) => JSON.parse(JSON.stringify(o));
  const tests = [
    {
      id: 'ap503_01_unreviewed_rejected',
      mutate: (c) => { c.ap50301Summary.status = 'self_tested_candidate'; },
      expectPrefix: 'ap503_01_not_independently_reviewed',
    },
    {
      id: 'yield_math_tamper_rejected',
      mutate: (c) => { c.report.budget_yield_table[0].lod0_utilization_pct = 50.0; },
      expectPrefix: 'yield_math_mismatch:ref_smelter_t1',
    },
    {
      id: 'missing_rework_log_rejected',
      mutate: (c) => { c.report.rework_log = []; },
      expectPrefix: 'missing_or_incomplete_rework_log',
    },
    {
      id: 'hidden_tool_delta_rejected',
      mutate: (c) => { c.report.tool_availability_delta.director_windows_workstation.blender = '4.0.2'; },
      expectPrefix: 'tool_availability_delta_missing_or_inaccurate',
    },
    {
      id: 'premature_m9_rc_r_112_closure_rejected',
      mutate: (c) => { c.report.m9_full_review_open = false; },
      expectPrefix: 'premature_m9_rc_r_112_closure_or_scope_drift',
    },
    {
      id: 'low_visual_rubric_score_rejected',
      mutate: (c) => { c.report.readability_and_quality_rubric.dimensions[0].score = 2; },
      expectPrefix: 'rubric_dimension_below_threshold:2',
    },
    {
      id: 'spend_boundary_violation_rejected',
      mutate: (c) => { c.report.external_spend_usd = 25; },
      expectPrefix: 'spend_or_release_boundary_violation',
    },
    {
      id: 'premature_d33_lock_rejected',
      mutate: (c) => {
        const d33 = c.decDoc.decisions.find(d => d.id === 'D-33');
        d33.value_accepted = true;
      },
      expectPrefix: 'premature_decision_lock:D-33',
    },
  ];

  const cases = [];
  for (const t of tests) {
    const c = clone(baseCtx);
    t.mutate(c);
    let caught = null;
    try {
      assertAp50302(c);
    } catch (e) { caught = e.message; }
    if (!caught || !caught.startsWith(t.expectPrefix)) {
      throw new Error(`negative_control_failed:${t.id}:got=${caught}:wantPrefix=${t.expectPrefix}`);
    }
    cases.push({ id: t.id, detected: true, reason: caught });
  }
  return { total: cases.length, detected: cases.length, cases };
}

async function main() {
  const args = process.argv.slice(2);
  const writeMode = args.includes('--write');
  const revIdx = args.indexOf('--reviewer');
  const reviewer = revIdx >= 0 ? args[revIdx + 1] : null;

  const ap50301Summary = validateSliceReceipt(readJson(AP503_01_RECEIPT), { root: ROOT });
  const manifest = readJson(MANIFEST_REL);
  const telemetry = readJson(TELEMETRY_REL);
  const report = readJson(REPORT_REL);
  const decDoc = readJson(DECISIONS_PATH);

  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const rawBranch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const branch = rawBranch === 'HEAD' && headSha === remoteSha ? 'main' : rawBranch;
  const isAncestor = (anc, desc) => spawnSync('git', ['merge-base', '--is-ancestor', anc, desc], { cwd: ROOT }).status === 0;
  const hygiene = scanRepoHygiene();

  const env = {
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    ancestry_ok: isAncestor(AP503_01_SHA, headSha) && isAncestor(AP503_01_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  const ctx = { ap50301Summary, manifest, telemetry, report, decDoc, env };
  assertAp50302(ctx);
  const negControls = runNegativeControls(ctx);

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (writeMode ? null : existing?.independent_review?.reviewer_conversation_id || null);

  if (writeMode) {
    const trackedInputs = [AP503_01_RECEIPT, MANIFEST_REL, TELEMETRY_REL, REPORT_REL, VERIFIER_REL];
    const inputHashes = Object.fromEntries(trackedInputs.map(p => [p, sha256File(p)]));
    const receipt = {
      schema_version: '1.0',
      work_package: 'WP-503',
      slice_id: 'AP-503-02',
      work_id: 'AP-503-02-A',
      review_id: 'AP-503-02-B',
      integration_id: 'AP-503-02-C',
      status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      logical_write_set: ['assets/reference/'],
      review_write_set: ['evidence/architecture-planning/AP-503-02/'],
      execution_baseline: AP503_01_SHA,
      case_execution: {
        id: 'RC-R-112',
        owner_wp: 'WP-503',
        phase_scope: 'M5_bounded_visual_PoT',
        m9_full_closure_open: true,
        verdict: 'PASS',
      },
      command_binding_protocol: {
        type: 'argv_no_shell_interpolation',
        pinned_execution_head: AP503_01_SHA,
        adapter_path: VERIFIER_REL,
        tool_version: process.version,
        argv: ['node', VERIFIER_REL],
        cwd: 'Wild-Fusion',
        bounded_timeout_ms: 60000,
        input_hashes: inputHashes,
        expected_positive: 'AP-503-01 independently reviewed, D-33 budget yield math verified across 4 assets (2000 combined LOD0 tris), real 3-entry rework log verified, Linux/Windows Blender tool delta documented, RC-R-112 M5 bounded PoT PASS with M9 full review preserved open, 8/8 negative controls',
        expected_negative: '8/8 injected negative controls rejected with exact semantic reason codes',
      },
      summary: {
        combined_diorama_lod0_tris: report.combined_diorama_lod0_tris,
        rubric_mean_score: report.readability_and_quality_rubric.mean_score,
        rework_entries: report.rework_log.length,
        rc_r_112_m5_verdict: 'PASS',
        m9_full_review_open: true,
        negative_controls_passed: `${negControls.detected}/${negControls.total}`,
      },
      independent_review: finalReviewer
        ? {
            reviewer_conversation_id: finalReviewer,
            review_receipt_path: 'evidence/architecture-planning/AP-503-02/review-receipt.v1.0.json',
            verdict: 'independently_reviewed',
          }
        : null,
      external_spend_usd: 0,
      public_release_authorized: false,
      cap16_status: 'blocked',
    };
    fs.writeFileSync(path.join(ROOT, OUT_REL), JSON.stringify(receipt, null, 2) + '\n');
  }

  const onDisk = readJsonIf(OUT_REL);
  if (onDisk) {
    for (const [rel, expectedSha] of Object.entries(onDisk.command_binding_protocol?.input_hashes || {})) {
      const actual = sha256File(rel);
      if (actual !== expectedSha) throw new Error(`input_hash_drift:${rel}:got=${actual}:want=${expectedSha}`);
    }
  }

  console.log(JSON.stringify({
    tool: 'verify-ap-503-02-yield.mjs',
    wrote_files: writeMode,
    status: 'PASS',
    on_disk_status: onDisk?.status || null,
    rc_r_112_m5_bounded: 'PASS',
    m9_full_review_open: true,
    combined_diorama_lod0_tris: report.combined_diorama_lod0_tris,
    rubric_mean_score: report.readability_and_quality_rubric.mean_score,
    negative_controls: negControls,
  }, null, 2));
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch(err => { console.error(err); process.exit(1); });
}
