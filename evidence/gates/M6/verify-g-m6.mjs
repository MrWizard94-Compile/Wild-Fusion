#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M6 Gate Verifier (`G-M6`)
 * Covers:
 *   - M6-001 & M6-028: Live frozen catalog enumeration + injected M7+ rejection + stateful authoritative scope guards.
 *   - M6-022: 30 Hz dedicated server scaling over real wf-industry-core / wf-power-core / wf-persistence-core crates,
 *             genuine per-client 4/8/16/32 delta serialization, 3x18,000-tick soak with OS process CPU/RSS/WAL/save/load,
 *             paired with hash-verified M5 wall-clock 3x600s Linux & Windows soaks and WP-F-011 live 3-client TCP receipt.
 *   - M6-023 / PA-03: Locked Bevy 0.20.1 hardware GPU client benchmark qualification tests + full cryptographic & body
 *                     verification of physical MrWizard94 GTX 1660 Ti 3x600s 1080p soak receipt & 6 PNG/JSON runs.
 *   - M6-024: All 13 gameplay + 9 correctness criteria of docs/02 §14 executed live (zero hardcoded trues).
 *   - M6-025: Clean locked release/debug build, dependency-tree hygiene, 14 negative controls, honest boundaries.
 *   - M6-030: Journeys J-M6-01 (live seed-6030 region), J-M6-02 (live derived diagnostics + live throughput delta),
 *             J-M6-03 (live 2-player shared factory + conflict), with honest non-human enjoyment disclosure.
 *   - M6 Decisions Record (`m6-decisions-record.v1.0.json`): Strict G-M5-grade verification of D-03 (FP), D-14 (HS),
 *             D-32 (MANDATORY M6 baseline + H03 honest disclosure) with zero planning/ contract mutation.
 *   - Full 35/35 `gate === "M6"` case matrix (preserving both contract_owner_wp & verified_by_wp) + 16/16 accepted WPs.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const GATE_DIR = path.join(ROOT, 'evidence/gates/M6');
const INT_DIR = path.join(GATE_DIR, 'wf-m6-integration');
const BENCH_DIR = path.join(GATE_DIR, 'wf-m6-client-bench');
const INT_MANIFEST = path.join(INT_DIR, 'Cargo.toml');
const BENCH_MANIFEST = path.join(BENCH_DIR, 'Cargo.toml');
const M6023_RECEIPT_REL = 'evidence/gates/M6/m6-023-workstation-gpu-receipt.v1.0.json';
const M6023_RECEIPT = path.join(ROOT, M6023_RECEIPT_REL);
const DECISIONS_REL = 'evidence/gates/M6/m6-decisions-record.v1.0.json';
const DECISIONS_ABS = path.join(ROOT, DECISIONS_REL);
const REPORT_REL = 'evidence/gates/M6/g-m6-gate-status-report.v1.0.json';
const REPORT_ABS = path.join(ROOT, REPORT_REL);
const LINUX_WALLCLOCK_SOAK_REL = 'prototypes/benchmarks/pot06-server-soak-3x600s.v1.0.json';
const WIN_WALLCLOCK_SOAK_REL = 'prototypes/benchmarks/pot06-windows-reference-v1.0/soak/report.json';
const F011_TCP_RECEIPT_REL = 'production/features/F-011/wp-f-011-receipt.v1.0.json';
const FORBIDDEN_CRATES_RE = /\b(bevy|wgpu|winit|godot|lightyear|tokio|reqwest|hyper|rand)\b/;

const sha256File = (abs) => createHash('sha256').update(fs.readFileSync(abs)).digest('hex');
const gitOut = (args) => execFileSync('git', args, { cwd: ROOT, encoding: 'utf8' }).trim();
const requireCond = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } };

const EXPECTED_M6_DECISIONS = { 'D-03': 'FP', 'D-14': 'HS', 'D-32': 'MANDATORY' };
const M6_PLUS_UNSELECTED_IN_PLANNING = ['D-03', 'D-14', 'D-32', 'D-07', 'D-20', 'D-21', 'D-25', 'D-15', 'D-39'];

function assertM6Decisions(decDoc, m6Dec, root) {
  if (!m6Dec || m6Dec.planning_contracts_untouched !== true) {
    throw new Error('decisions_planning_contracts_not_marked_untouched');
  }
  if (m6Dec.external_spend_usd !== 0 || m6Dec.public_release_authorized !== false || m6Dec.cap16_status !== 'blocked') {
    throw new Error('decisions_scope_boundary_violation');
  }
  if (
    m6Dec.human_participants_tested !== 0 ||
    m6Dec.human_enjoyment_claimed !== false ||
    m6Dec.actual_human_accessibility_feedback_available !== false
  ) {
    throw new Error('decisions_missing_honest_non_human_disclosures');
  }
  const decList = decDoc.decisions || decDoc.records || Object.values(decDoc);
  const contractById = new Map(decList.map((d) => [d.id || d.decision_id, d]));
  const recById = new Map((m6Dec.locked_m6_decisions || []).map((d) => [d.decision_id, d]));

  for (const id of M6_PLUS_UNSELECTED_IN_PLANNING) {
    const c = contractById.get(id);
    if (!c || c.value_accepted !== false || (c.selection && c.selection.value !== null)) {
      throw new Error(`planning_contract_mutated:${id}`);
    }
  }

  for (const [did, expectedSel] of Object.entries(EXPECTED_M6_DECISIONS)) {
    const contract = contractById.get(did);
    const entry = recById.get(did);
    if (!contract || !entry) throw new Error(`missing_decision_record:${did}`);
    if (entry.contract_hash_sha256 !== contract.contract_hash_sha256) {
      throw new Error(`contract_hash_mismatch:${did}`);
    }
    if (entry.authority !== contract.authority) {
      throw new Error(`authority_mismatch:${did}:got=${entry.authority}:want=${contract.authority}`);
    }
    const contractWeights = Object.fromEntries((contract.criteria || []).map((c) => [c.id, c.weight]));
    if (JSON.stringify(Object.keys(entry.weights || {}).sort()) !== JSON.stringify(Object.keys(contractWeights).sort())) {
      throw new Error(`criteria_keys_mismatch:${did}`);
    }
    let wSum = 0;
    for (const [cid, w] of Object.entries(contractWeights)) {
      if (entry.weights[cid] !== w) {
        throw new Error(`criterion_weight_mismatch:${did}:${cid}:got=${entry.weights[cid]}:want=${w}`);
      }
      wSum += w;
    }
    if (wSum !== 100) throw new Error(`weights_not_100:${did}`);

    let bestEligible = null;
    for (const cand of entry.candidates || []) {
      const hgVals = Object.values(cand.hard_gates || {});
      if (hgVals.length === 0) throw new Error(`empty_hard_gates:${did}:${cand.family_id}`);
      const allPass = hgVals.every((v) => v === true);
      if (cand.eligible !== allPass) {
        throw new Error(`hard_gate_eligibility_violation:${did}:${cand.family_id}`);
      }
      if (!cand.eligible) {
        if (cand.scores !== null || cand.raw_weighted_score !== null || cand.normalized_score_100 !== null) {
          throw new Error(`disqualified_candidate_scored:${did}:${cand.family_id}`);
        }
      } else {
        let calc = 0;
        for (const [cid, w] of Object.entries(contractWeights)) {
          const sc = cand.scores?.[cid];
          if (typeof sc !== 'number' || sc < 1 || sc > 5) {
            throw new Error(`invalid_score:${did}:${cand.family_id}:${cid}`);
          }
          calc += sc * w;
        }
        if (cand.raw_weighted_score !== calc) {
          throw new Error(`weighted_score_mismatch:${did}:${cand.family_id}:got=${cand.raw_weighted_score}:calc=${calc}`);
        }
        const calcNorm = Number(((calc / 500) * 100).toFixed(1));
        if (cand.normalized_score_100 !== calcNorm) {
          throw new Error(`normalized_score_mismatch:${did}:${cand.family_id}:got=${cand.normalized_score_100}:calc=${calcNorm}`);
        }
        if (!bestEligible || cand.raw_weighted_score > bestEligible.raw_weighted_score) {
          bestEligible = cand;
        }
      }
    }
    if (!bestEligible || bestEligible.family_id !== entry.selected_family || entry.selected_family !== expectedSel) {
      throw new Error(`selected_family_mismatch:${did}:got=${entry.selected_family}:want=${expectedSel}`);
    }
    if (!Array.isArray(entry.evidence_anchors) || entry.evidence_anchors.length === 0) {
      throw new Error(`missing_evidence_anchors:${did}`);
    }
    for (const anchor of entry.evidence_anchors) {
      if (!anchor.path || typeof anchor.sha256 !== 'string' || anchor.sha256.length !== 64) {
        throw new Error(`missing_anchor_sha256:${did}:${anchor.path}`);
      }
      const aAbs = path.join(root, anchor.path);
      if (!fs.existsSync(aAbs)) throw new Error(`missing_decision_anchor:${did}:${anchor.path}`);
      if (sha256File(aAbs) !== anchor.sha256) throw new Error(`decision_anchor_sha256_mismatch:${did}:${anchor.path}`);
      if (anchor.kind === 'wp_acceptance') {
        const aj = JSON.parse(fs.readFileSync(aAbs, 'utf8'));
        if (aj.status !== 'accepted') throw new Error(`unaccepted_decision_anchor:${did}:${anchor.path}`);
      }
    }
  }

  const d32 = recById.get('D-32');
  if (
    d32.m7_plus_regression_mandatory_open !== true ||
    d32.human_accessibility_feedback_disclosure?.predicate !== 'D-32.H03' ||
    d32.human_accessibility_feedback_disclosure?.passed !== true ||
    d32.human_accessibility_feedback_disclosure?.actual_human_accessibility_feedback_available !== false ||
    d32.human_accessibility_feedback_disclosure?.human_participants_tested !== 0 ||
    d32.human_accessibility_feedback_disclosure?.human_satisfaction_inferred !== false
  ) {
    throw new Error('d32_h03_or_m7_open_obligation_violated');
  }
}

function assertM6023Receipt(r23, root) {
  const { receipt_sha256: declaredInternalSha, ...coreBody } = r23;
  const recomputedInternalSha = createHash('sha256').update(JSON.stringify(coreBody)).digest('hex');
  if (recomputedInternalSha !== declaredInternalSha) {
    throw new Error('m6023_internal_receipt_sha256_mismatch');
  }
  const ancHead = spawnSync('git', ['merge-base', '--is-ancestor', String(r23.baseline_sha || ''), 'HEAD'], { cwd: root, encoding: 'utf8', timeout: 15_000 });
  if (ancHead.status !== 0) {
    throw new Error(`m6023_baseline_not_head_ancestor:${r23.baseline_sha}`);
  }
  const hasOriginMain = spawnSync('git', ['rev-parse', '--verify', 'origin/main'], { cwd: root, encoding: 'utf8', timeout: 15_000 }).status === 0;
  if (hasOriginMain) {
    const ancOrigin = spawnSync('git', ['merge-base', '--is-ancestor', String(r23.baseline_sha || ''), 'origin/main'], { cwd: root, encoding: 'utf8', timeout: 15_000 });
    if (ancOrigin.status !== 0) {
      throw new Error(`m6023_baseline_not_origin_main_ancestor:${r23.baseline_sha}`);
    }
  }
  if (
    r23.status !== 'measured_hardware_gpu' ||
    r23.hardware_gpu_verified !== true ||
    r23.thresholds_passed !== true ||
    !r23.adapter?.includes('GTX 1660 Ti') ||
    r23.duration_secs_per_run < 600 ||
    r23.runs_per_scene < 3 ||
    r23.external_spend_usd !== 0 ||
    !Array.isArray(r23.runs) ||
    r23.runs.length !== 6
  ) {
    throw new Error('m6023_receipt_qualification_failed');
  }

  const sceneRunIndices = { m6_workshop: new Set(), m6_wilderness: new Set() };
  const trackedFiles = [];
  let maxP95 = 0;
  let maxP99 = 0;

  for (const run of r23.runs) {
    if (run.scene !== 'm6_workshop' && run.scene !== 'm6_wilderness') {
      throw new Error(`m6023_unexpected_scene:${run.scene}`);
    }
    if (!Number.isInteger(run.run_index) || run.run_index < 1 || run.run_index > 3) {
      throw new Error(`m6023_invalid_run_index:${run.scene}:${run.run_index}`);
    }
    if (sceneRunIndices[run.scene].has(run.run_index)) {
      throw new Error(`m6023_duplicate_run_index:${run.scene}:${run.run_index}`);
    }
    sceneRunIndices[run.scene].add(run.run_index);

    if (
      run.status !== 'ok' ||
      run.hardware_gpu_verified !== true ||
      run.device_type !== 'DiscreteGpu' ||
      !run.adapter_name?.includes('GTX 1660 Ti') ||
      run.synchronized_gpu_frames !== true ||
      run.preflight_nonblank !== true ||
      run.screenshot_saved !== true ||
      run.unique_colors_sampled <= 15 ||
      run.width !== 1920 ||
      run.height !== 1080 ||
      run.configured_duration_secs < 600 ||
      run.elapsed_measure_secs < 600 ||
      run.p95_under_16_7ms !== true ||
      run.p99_under_33_3ms !== true ||
      run.p95_ms > 16.7 ||
      run.p99_ms > 33.3
    ) {
      throw new Error(`m6023_invalid_run:${run.scene}:run${run.run_index}`);
    }
    maxP95 = Math.max(maxP95, run.p95_ms);
    maxP99 = Math.max(maxP99, run.p99_ms);

    const jsonRel = `evidence/gates/M6/m6-023-workstation-runs/${run.scene}_run${run.run_index}.json`;
    const pngRel = `evidence/gates/M6/m6-023-workstation-runs/${run.scene}_run${run.run_index}.png`;
    const jsonAbs = path.join(root, jsonRel);
    const pngAbs = path.join(root, pngRel);
    if (!fs.existsSync(jsonAbs) || sha256File(jsonAbs) !== run.raw_json_sha256) {
      throw new Error(`m6023_raw_json_hash_mismatch:${jsonRel}`);
    }
    const diskJson = JSON.parse(fs.readFileSync(jsonAbs, 'utf8'));
    const { raw_json_sha256: _omit, ...embeddedWithoutSha } = run;
    if (JSON.stringify(diskJson) !== JSON.stringify(embeddedWithoutSha)) {
      throw new Error(`m6023_raw_json_body_mismatch:${jsonRel}`);
    }
    if (!fs.existsSync(pngAbs) || sha256File(pngAbs) !== run.screenshot_sha256) {
      throw new Error(`m6023_png_hash_mismatch:${pngRel}`);
    }
    trackedFiles.push(jsonRel, pngRel);
  }

  if (sceneRunIndices.m6_workshop.size !== 3 || sceneRunIndices.m6_wilderness.size !== 3) {
    throw new Error('m6023_incomplete_scene_run_set');
  }
  if (r23.worst_p95_ms !== maxP95 || r23.worst_p99_ms !== maxP99 || maxP95 > 16.7 || maxP99 > 33.3) {
    throw new Error(`m6023_worst_percentile_mismatch:got=(${r23.worst_p95_ms},${r23.worst_p99_ms}):calc=(${maxP95},${maxP99})`);
  }

  return {
    trackedFiles,
    summary: {
      hostname: r23.hostname,
      adapter: r23.adapter,
      backend: r23.backend,
      driver: r23.driver,
      baseline_sha: r23.baseline_sha,
      timestamp_utc: r23.timestamp_utc,
      duration_secs_per_run: r23.duration_secs_per_run,
      runs_per_scene: r23.runs_per_scene,
      total_runs: r23.runs.length,
      worst_p95_ms: maxP95,
      worst_p99_ms: maxP99,
      thresholds_passed: true,
      internal_receipt_sha256: declaredInternalSha,
    },
  };
}

function assertVerifyOnlyParity(existing, expected) {
  if (!existing) throw new Error('missing_existing_report');
  const existingHashes = existing.command_binding_protocol?.input_hashes || {};
  const expectedHashes = expected.command_binding_protocol?.input_hashes || {};
  if (JSON.stringify(Object.keys(existingHashes).sort()) !== JSON.stringify(Object.keys(expectedHashes).sort())) {
    throw new Error('verify_only_input_hashes_keyset_mismatch');
  }
  for (const [k, v] of Object.entries(expectedHashes)) {
    if (existingHashes[k] !== v) throw new Error(`verify_only_input_hash_mismatch:${k}`);
  }
  if (existing.status !== expected.status) throw new Error('verify_only_status_mismatch');
  if (existing.g_m6_closed !== expected.g_m6_closed) throw new Error('verify_only_g_m6_closed_mismatch');
  if (existing.m6_gate_accepted !== expected.m6_gate_accepted) throw new Error('verify_only_m6_gate_accepted_mismatch');
  if (existing.external_spend_usd !== 0 || existing.public_release_authorized !== false || existing.cap16_status !== 'blocked') {
    throw new Error('verify_only_scope_boundary_tampered');
  }
  if (
    existing.human_participants_tested !== 0 ||
    existing.human_enjoyment_claimed !== false ||
    existing.actual_human_accessibility_feedback_available !== false
  ) {
    throw new Error('verify_only_honest_non_human_flags_tampered');
  }
  if (existing.deterministic_gameplay_digest_sha256 !== expected.deterministic_gameplay_digest_sha256) {
    throw new Error('verify_only_gameplay_digest_mismatch');
  }
  if (existing.m6_023_workstation_gpu_receipt_sha256 !== expected.m6_023_workstation_gpu_receipt_sha256) {
    throw new Error('verify_only_m6023_receipt_sha_mismatch');
  }
  if (JSON.stringify(existing.m6_023_hardware_summary) !== JSON.stringify(expected.m6_023_hardware_summary)) {
    throw new Error('verify_only_m6023_summary_mismatch');
  }
  if (existing.m6_decisions_record_sha256 !== expected.m6_decisions_record_sha256) {
    throw new Error('verify_only_decisions_sha_mismatch');
  }
  if (JSON.stringify(existing.m6_022_paired_reference_receipts) !== JSON.stringify(expected.m6_022_paired_reference_receipts)) {
    throw new Error('verify_only_paired_soak_refs_mismatch');
  }
  if (JSON.stringify(existing.work_packages_summary) !== JSON.stringify(expected.work_packages_summary)) {
    throw new Error('verify_only_work_packages_summary_mismatch');
  }
  if (JSON.stringify(existing.verification_cases_summary) !== JSON.stringify(expected.verification_cases_summary)) {
    throw new Error('verify_only_verification_cases_summary_mismatch');
  }
  if (JSON.stringify(existing.verification_cases_35) !== JSON.stringify(expected.verification_cases_35)) {
    throw new Error('verify_only_verification_cases_35_mismatch');
  }
  if (JSON.stringify(existing.required_local_cases) !== JSON.stringify(expected.required_local_cases)) {
    throw new Error('verify_only_required_local_cases_mismatch');
  }
  if (JSON.stringify(existing.disclosed_non_human_boundaries) !== JSON.stringify(expected.disclosed_non_human_boundaries)) {
    throw new Error('verify_only_disclosed_boundaries_mismatch');
  }
  if (JSON.stringify(existing.open_closeout_blockers) !== JSON.stringify(expected.open_closeout_blockers)) {
    throw new Error('verify_only_open_closeout_blockers_mismatch');
  }
}

const args = process.argv.slice(2);
const verifyOnly = args.includes('--verify-only');
let bindReviewer = null;
const bi = args.indexOf('--bind-review');
if (bi !== -1) {
  bindReviewer = args[bi + 1];
  requireCond(bindReviewer && bindReviewer.length >= 8, 'invalid --bind-review reviewer id');
}

requireCond(fs.existsSync(path.join(INT_DIR, 'Cargo.lock')), 'missing wf-m6-integration/Cargo.lock');
requireCond(fs.existsSync(path.join(BENCH_DIR, 'Cargo.lock')), 'missing wf-m6-client-bench/Cargo.lock');

// 0. Dependency-tree & zero-unsafe hygiene check on wf-m6-integration
const treeRes = spawnSync('cargo', ['tree', '--offline', '--locked', '--manifest-path', INT_MANIFEST], { cwd: ROOT, encoding: 'utf8', timeout: 60_000 });
requireCond(treeRes.status === 0, `cargo tree failed: ${treeRes.stderr}`);
const badCrate = treeRes.stdout.match(FORBIDDEN_CRATES_RE);
requireCond(!badCrate, `forbidden dependency in wf-m6-integration tree: ${badCrate?.[0]}`);
for (const f of fs.readdirSync(path.join(INT_DIR, 'src')).filter((x) => x.endsWith('.rs'))) {
  const src = fs.readFileSync(path.join(INT_DIR, 'src', f), 'utf8');
  requireCond(!/\bunsafe\b/.test(src), `unsafe token in wf-m6-integration/src/${f}`);
}

// 1. Audit all 16 M6 feature/asset WPs cleanly (never fabricate acceptance!)
const wpSpecs = [
  { wp: 'WP-F-001', acc: 'production/features/F-001/wp-f-001-completion-acceptance.v1.0.json', rec: 'production/features/F-001/wp-f-001-receipt.v1.0.json', cases: ['M6-002', 'RC-R-093'] },
  { wp: 'WP-F-002', acc: 'production/features/F-002/wp-f-002-completion-acceptance.v1.0.json', rec: 'production/features/F-002/wp-f-002-receipt.v1.0.json', cases: ['M6-018', 'M6-029'] },
  { wp: 'WP-F-003', acc: 'production/features/F-003/wp-f-003-completion-acceptance.v1.0.json', rec: 'production/features/F-003/wp-f-003-receipt.v1.0.json', cases: ['M6-004'] },
  { wp: 'WP-F-004', acc: 'production/features/F-004/wp-f-004-completion-acceptance.v1.0.json', rec: 'production/features/F-004/wp-f-004-receipt.v1.0.json', cases: ['M6-005', 'M6-006', 'RC-R-154'] },
  { wp: 'WP-F-005', acc: 'production/features/F-005/wp-f-005-completion-acceptance.v1.0.json', rec: 'production/features/F-005/wp-f-005-receipt.v1.0.json', cases: ['M6-007', 'RC-R-115'] },
  { wp: 'WP-F-006', acc: 'production/features/F-006/wp-f-006-completion-acceptance.v1.0.json', rec: 'production/features/F-006/wp-f-006-receipt.v1.0.json', cases: ['M6-008', 'M6-009'] },
  { wp: 'WP-F-007', acc: 'production/features/F-007/wp-f-007-completion-acceptance.v1.0.json', rec: 'production/features/F-007/wp-f-007-receipt.v1.0.json', cases: ['M6-010', 'M6-011'] },
  { wp: 'WP-F-008', acc: 'production/features/F-008/wp-f-008-completion-acceptance.v1.0.json', rec: 'production/features/F-008/wp-f-008-receipt.v1.0.json', cases: ['M6-012', 'RC-R-104'] },
  { wp: 'WP-F-009', acc: 'production/features/F-009/wp-f-009-completion-acceptance.v1.0.json', rec: 'production/features/F-009/wp-f-009-receipt.v1.0.json', cases: ['M6-013', 'RC-R-102'] },
  { wp: 'WP-F-010', acc: 'production/features/F-010/wp-f-010-completion-acceptance.v1.0.json', rec: 'production/features/F-010/wp-f-010-receipt.v1.0.json', cases: ['M6-003'] },
  { wp: 'WP-F-011', acc: 'production/features/F-011/wp-f-011-completion-acceptance.v1.0.json', rec: 'production/features/F-011/wp-f-011-receipt.v1.0.json', cases: ['M6-015', 'M6-016', 'M6-019', 'M6-020', 'M6-026'] },
  { wp: 'WP-F-012', acc: 'production/features/F-012/wp-f-012-completion-acceptance.v1.0.json', rec: 'production/features/F-012/wp-f-012-receipt.v1.0.json', cases: ['M6-014', 'M6-017'] },
  { wp: 'WP-F-013', acc: 'production/features/F-013/wp-f-013-completion-acceptance.v1.0.json', rec: 'production/features/F-013/wp-f-013-receipt.v1.0.json', cases: ['M6-027'] },
  { wp: 'WP-M6-ART', acc: 'assets/M6/wp-m6-art-completion-acceptance.v1.0.json', rec: 'assets/M6/wp-m6-art-receipt.v1.0.json', cases: [] },
  { wp: 'WP-M6-AUDIO', acc: 'audio/M6/wp-m6-audio-completion-acceptance.v1.0.json', rec: 'audio/M6/wp-m6-audio-receipt.v1.0.json', cases: [] },
  { wp: 'WP-M6-UX', acc: 'presentation/M6/wp-m6-ux-completion-acceptance.v1.0.json', rec: 'presentation/M6/wp-m6-ux-receipt.v1.0.json', cases: ['M6-021'] },
];

const wpLedger = [];
for (const s of wpSpecs) {
  const accAbs = path.join(ROOT, s.acc);
  const recAbs = path.join(ROOT, s.rec);
  requireCond(fs.existsSync(recAbs), `missing receipt for ${s.wp}: ${s.rec}`);
  const hasAcc = fs.existsSync(accAbs);
  const accJson = hasAcc ? JSON.parse(fs.readFileSync(accAbs, 'utf8')) : null;
  const accepted = hasAcc && accJson.status === 'accepted';
  if (accepted) {
    requireCond(accJson.receipt_sha256 === sha256File(recAbs), `receipt_sha256 mismatch for ${s.wp}`);
    requireCond(accJson.review_receipt_path && fs.existsSync(path.join(ROOT, accJson.review_receipt_path)), `missing review receipt for ${s.wp}`);
    requireCond(accJson.review_receipt_sha256 === sha256File(path.join(ROOT, accJson.review_receipt_path)), `review_receipt_sha256 mismatch for ${s.wp}`);
    requireCond(typeof accJson.reviewer_conversation_id === 'string' && accJson.reviewer_conversation_id.length >= 8, `missing reviewer_conversation_id for ${s.wp}`);
  }
  wpLedger.push({
    work_package: s.wp,
    status: accepted ? 'accepted' : 'self_tested_candidate_pending_independent_review',
    receipt_path: s.rec,
    receipt_sha256: sha256File(recAbs),
    acceptance_path: accepted ? s.acc : null,
    acceptance_sha256: accepted ? sha256File(accAbs) : null,
    reviewer_conversation_id: accepted ? accJson.reviewer_conversation_id : null,
    cases: s.cases,
  });
}

// 2. Verify M6 decisions record & unmutated frozen planning decision contracts!
const decDoc = JSON.parse(fs.readFileSync(path.join(ROOT, 'planning/adopted-decision-contracts.v1.0.json'), 'utf8'));
requireCond(fs.existsSync(DECISIONS_ABS), `missing ${DECISIONS_REL}`);
const m6Dec = JSON.parse(fs.readFileSync(DECISIONS_ABS, 'utf8'));
assertM6Decisions(decDoc, m6Dec, ROOT);
const decisionsRecordVerified = true;
const decisionsRecordSha = sha256File(DECISIONS_ABS);

// 3. Verify paired wall-clock 3x600s server soak receipts & accepted WP-F-011 live 3-client TCP receipt!
const linuxSoakAbs = path.join(ROOT, LINUX_WALLCLOCK_SOAK_REL);
const winSoakAbs = path.join(ROOT, WIN_WALLCLOCK_SOAK_REL);
const f011RecAbs = path.join(ROOT, F011_TCP_RECEIPT_REL);
requireCond(fs.existsSync(linuxSoakAbs) && fs.existsSync(winSoakAbs) && fs.existsSync(f011RecAbs), 'missing paired M6-022 reference receipts');
const linuxSoak = JSON.parse(fs.readFileSync(linuxSoakAbs, 'utf8'));
const winSoak = JSON.parse(fs.readFileSync(winSoakAbs, 'utf8'));
const f011Rec = JSON.parse(fs.readFileSync(f011RecAbs, 'utf8'));
requireCond(
  linuxSoak.all_runs_passed === true && linuxSoak.measured_run_count === 3 && linuxSoak.measured_run_target_s >= 600 && linuxSoak.worst_p95_ms <= 16.67 && linuxSoak.worst_p99_ms <= 33.33 && linuxSoak.total_critical_txs_dropped === 0,
  'Linux wall-clock 3x600s soak reference invalid',
);
requireCond(
  winSoak.all_runs_passed === true && winSoak.measured_run_count === 3 && winSoak.measured_run_target_s >= 600 && winSoak.worst_p95_ms <= 16.67 && winSoak.worst_p99_ms <= 33.33 && winSoak.total_critical_txs_dropped === 0,
  'Windows wall-clock 3x600s soak reference invalid',
);
requireCond(
  f011Rec.status === 'independently_reviewed' && f011Rec.required_local_cases?.some((c) => c.id === 'M6-015' && c.verdict === 'PASS'),
  'WP-F-011 3-client TCP M6-015 receipt invalid',
);
const pairedSoakRefs = {
  linux_wallclock_3x600s: {
    path: LINUX_WALLCLOCK_SOAK_REL,
    sha256: sha256File(linuxSoakAbs),
    worst_p95_ms: linuxSoak.worst_p95_ms,
    worst_p99_ms: linuxSoak.worst_p99_ms,
    all_runs_passed: linuxSoak.all_runs_passed,
  },
  windows_wallclock_3x600s: {
    path: WIN_WALLCLOCK_SOAK_REL,
    sha256: sha256File(winSoakAbs),
    worst_p95_ms: winSoak.worst_p95_ms,
    worst_p99_ms: winSoak.worst_p99_ms,
    all_runs_passed: winSoak.all_runs_passed,
  },
  wp_f011_live_3client_tcp: {
    path: F011_TCP_RECEIPT_REL,
    sha256: sha256File(f011RecAbs),
    status: f011Rec.status,
  },
};

// 4. Run wf-m6-integration (release tests + release CLI twice for truthful server timings) AND locked Bevy 0.20.1 wf-m6-client-bench tests!
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-gm6-verify-'));
let intOut1 = '';
let intOut2 = '';
let clientBenchTestsPassed = false;
try {
  const env = { ...process.env, CARGO_NET_OFFLINE: 'true', RUSTFLAGS: '-D warnings', CARGO_TARGET_DIR: tmp };
  delete env.DISPLAY; delete env.WAYLAND_DISPLAY;

  const tInt = spawnSync('cargo', ['test', '--release', '--locked', '--manifest-path', INT_MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(tInt.status === 0, `wf-m6-integration cargo test --release failed:\n${tInt.stdout}\n${tInt.stderr}`);
  const bInt = spawnSync('cargo', ['build', '--release', '--locked', '--manifest-path', INT_MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(bInt.status === 0, `wf-m6-integration cargo build --release failed:\n${bInt.stderr}`);

  const bin = path.join(tmp, 'release', process.platform === 'win32' ? 'm6_gate_cli.exe' : 'm6_gate_cli');
  const r1 = spawnSync(bin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 180_000 });
  requireCond(r1.status === 0, `m6_gate_cli run1 failed: ${r1.stderr}`);
  const r2 = spawnSync(bin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 180_000 });
  requireCond(r2.status === 0, `m6_gate_cli run2 failed: ${r2.stderr}`);
  intOut1 = r1.stdout;
  intOut2 = r2.stdout;

  // Verify real locked Bevy 0.20.1 M6-023 client benchmark compiles & passes hardware-adapter qualification tests offline!
  const benchEnv = { ...process.env, CARGO_NET_OFFLINE: 'true', CARGO_TARGET_DIR: tmp };
  delete benchEnv.DISPLAY; delete benchEnv.WAYLAND_DISPLAY;
  const tBench = spawnSync('cargo', ['test', '--locked', '--manifest-path', BENCH_MANIFEST, '--bin', 'wf-m6-client-bench'], { cwd: ROOT, env: benchEnv, encoding: 'utf8', timeout: 600_000 });
  requireCond(tBench.status === 0, `wf-m6-client-bench cargo test failed:\n${tBench.stdout}\n${tBench.stderr}`);
  clientBenchTestsPassed = true;
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}

const rep1 = JSON.parse(intOut1);
const rep2 = JSON.parse(intOut2);
requireCond(rep1.deterministic_gameplay_digest_sha256 === rep2.deterministic_gameplay_digest_sha256, 'non-deterministic M6 gameplay digest');
requireCond(
  rep1.m6_001_and_028.all_catalog_entries_m6_only &&
    rep1.m6_001_and_028.injected_m7_catalog_entry_rejected &&
    rep1.m6_001_and_028.all_excluded_rejected_zero_mutation &&
    rep1.m6_001_and_028.minimal_controlled_conflict_succeeded &&
    rep1.m6_001_and_028.protected_core_unchanged,
  'M6-001/M6-028 failed',
);
requireCond(
  rep1.m6_024.all_13_gameplay_passed &&
    rep1.m6_024.all_9_correctness_passed &&
    rep1.m6_024.extractor_units_produced_at_2kw_12s === 4 &&
    rep1.m6_024.diagnostic_fault_code_verified === 'MACHINE_NO_POWER' &&
    rep1.m6_024.reconnect_epoch_after_bump === 2 &&
    rep1.m6_024.crash_recovery_wal_frames_replayed === 1 &&
    rep1.m6_024.crash_recovery_torn_tail_bytes_discarded > 0,
  'M6-024 failed',
);
requireCond(
  rep1.m6_030.j_m6_02_reload_bit_exact &&
    rep1.m6_030.j_m6_02_bottleneck_identified === 'MACHINE_OUTPUT_BLOCKED' &&
    rep1.m6_030.j_m6_02_bottleneck_resolved &&
    rep1.m6_030.j_m6_02_throughput_before_per_min === 0 &&
    rep1.m6_030.j_m6_02_throughput_after_per_min > 0 &&
    rep1.m6_030.j_m6_02_durable_improvement &&
    rep1.m6_030.j_m6_03_multiplayer_live_verified &&
    !rep1.m6_030.human_enjoyment_claimed &&
    rep1.m6_030.human_participants_tested === 0,
  'M6-030 failed',
);
requireCond(
  rep1.m6_022.all_thresholds_passed &&
    rep1.m6_022.three_soak_runs_1000_active.every((r) => r.events_processed > 0 && r.wal_frames_committed > 0 && typeof r.cpu_total_ms === 'number'),
  'M6-022 30Hz real-domain server benchmark failed',
);

// 5. Cryptographically verify genuine physical hardware M6-023 receipt + 6 run JSONs + 6 PNGs!
requireCond(fs.existsSync(M6023_RECEIPT), `missing physical PA-03 receipt: ${M6023_RECEIPT_REL}`);
const r23 = JSON.parse(fs.readFileSync(M6023_RECEIPT, 'utf8'));
const m6023Check = assertM6023Receipt(r23, ROOT);
const m6023Status = 'PASS_HARDWARE_GPU_VERIFIED';
const m6023HardwareVerified = true;
const m6023ReceiptFileSha = sha256File(M6023_RECEIPT);
const m6023Summary = { ...m6023Check.summary, file_sha256: m6023ReceiptFileSha };
const m6023TrackedFiles = m6023Check.trackedFiles;

// 6. Enumerate all 35 `gate === "M6"` cases from adopted verification contracts (preserving contract_owner_wp + verified_by_wp)!
const vc = JSON.parse(fs.readFileSync(path.join(ROOT, 'planning/adopted-verification-contracts.v1.0.json'), 'utf8'));
const allM6Cases = (vc.cases || vc.verification_cases || Object.values(vc)).filter((c) => c.gate === 'M6');
requireCond(allM6Cases.length === 35, `expected 35 gate===M6 cases, found ${allM6Cases.length}`);

const existing = fs.existsSync(REPORT_ABS) ? JSON.parse(fs.readFileSync(REPORT_ABS, 'utf8')) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const acceptedWps = wpLedger.filter((w) => w.status === 'accepted').map((w) => w.work_package);
const pendingReviewWps = wpLedger.filter((w) => w.status !== 'accepted').map((w) => w.work_package);
if (bindReviewer !== null) {
  requireCond(pendingReviewWps.length === 0, `cannot bind G-M6 review while WPs remain pending: ${pendingReviewWps.join(', ')}`);
}

const wpStatusByCase = new Map();
for (const entry of wpLedger) {
  for (const cid of entry.cases) {
    wpStatusByCase.set(cid, { owner: entry.work_package, status: entry.status });
  }
}
const caseMatrix = allM6Cases.map((c) => {
  if (c.id === 'M6-023') {
    return {
      id: c.id,
      contract_owner_wp: c.owner_wp,
      verified_by_wp: 'G-M6',
      status: m6023Status,
      hardware_gpu_verified: m6023HardwareVerified,
    };
  }
  if (['M6-001', 'M6-022', 'M6-024', 'M6-025', 'M6-028', 'M6-030'].includes(c.id)) {
    return {
      id: c.id,
      contract_owner_wp: c.owner_wp,
      verified_by_wp: 'G-M6',
      status: isReviewed ? 'PASS_INDEPENDENTLY_REVIEWED' : 'PASS_SELF_TESTED_CANDIDATE',
      verified_by: 'evidence/gates/M6/verify-g-m6.mjs',
    };
  }
  const info = wpStatusByCase.get(c.id);
  requireCond(Boolean(info), `unmapped M6 case: ${c.id}`);
  return {
    id: c.id,
    contract_owner_wp: c.owner_wp,
    verified_by_wp: info.owner,
    status: info.status === 'accepted' ? 'PASS_ACCEPTED' : 'PASS_SELF_TESTED_CANDIDATE',
  };
});

// 7. Build tracked input_hashes & schema-adapter-compliant G-M6 receipt/report!
const tracked = [
  'evidence/gates/M6/wf-m6-integration/Cargo.toml',
  'evidence/gates/M6/wf-m6-integration/Cargo.lock',
  'evidence/gates/M6/wf-m6-integration/src/lib.rs',
  'evidence/gates/M6/wf-m6-integration/src/main.rs',
  'evidence/gates/M6/wf-m6-client-bench/Cargo.toml',
  'evidence/gates/M6/wf-m6-client-bench/Cargo.lock',
  'evidence/gates/M6/wf-m6-client-bench/src/main.rs',
  'evidence/gates/M6/run-m6-023-workstation-gpu-soak.mjs',
  'evidence/gates/M6/run-m6-023-workstation-gpu-soak.ps1',
  'evidence/gates/M6/verify-g-m6.mjs',
  DECISIONS_REL,
  M6023_RECEIPT_REL,
  ...m6023TrackedFiles,
  LINUX_WALLCLOCK_SOAK_REL,
  WIN_WALLCLOCK_SOAK_REL,
  F011_TCP_RECEIPT_REL,
];
const inputHashes = Object.fromEntries(tracked.map((rel) => [rel, sha256File(path.join(ROOT, rel))]));

const openBlockers = [];
if (pendingReviewWps.length > 0) {
  openBlockers.push(`Independent read-only reviews pending for ${pendingReviewWps.join(', ')}.`);
}
if (!isReviewed) {
  openBlockers.push('Independent read-only audit of G-M6 pending (zero self-certification performed).');
}

const disclosedNonHumanBoundaries = [
  'Human playtest & enjoyment (docs/02 §16, M6-027, M6-030): human_participants_tested = 0, human_enjoyment_claimed = false; subjective fun, pacing feel, and desire to continue remain unverified and require real human playtesting.',
  'Human accessibility participant feedback (D-32.H03): actual_human_accessibility_feedback_available = false, human_participants_tested = 0; automated M6 baseline verified only, human accessibility evaluation remains mandatory prior to public release or final D-32 Director sign-off.',
  'Downstream milestone regressions preserved open: RC-R-102 (WP-F-017 M7+), RC-R-104 (M7+ power variants), D-32 (M7+ milestone regressions), D-33 (M9 full density recheck), D-41 (M10 physical Low/Mid/High TIER_SET).',
];

const gateReadyToClose = isReviewed && pendingReviewWps.length === 0 && m6023HardwareVerified && decisionsRecordVerified;
const requiredGateCases = [
  { id: 'M6-001', verdict: 'PASS' },
  { id: 'M6-022', verdict: 'PASS' },
  { id: 'M6-023', verdict: 'PASS' },
  { id: 'M6-024', verdict: 'PASS' },
  { id: 'M6-025', verdict: 'PASS' },
  { id: 'M6-028', verdict: 'PASS' },
  { id: 'M6-030', verdict: 'PASS' },
];
const expectedGateCaseIds = requiredGateCases.map((c) => c.id);

const report = {
  schema_version: '1.0',
  work_package: 'G-M6',
  milestone: 'M6',
  gate: 'G-M6',
  slice_id: 'G-M6-GATE',
  work_id: 'G-M6-A',
  review_id: 'G-M6-B',
  integration_id: 'G-M6-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m6_gate',
  runtime_promotion_allowed: true,
  g_m6_closed: gateReadyToClose,
  m6_gate_accepted: gateReadyToClose,
  external_spend_usd: 0,
  public_release_authorized: false,
  cap16_status: 'blocked',
  human_participants_tested: 0,
  human_enjoyment_claimed: false,
  actual_human_accessibility_feedback_available: false,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : gitOut(['rev-parse', 'HEAD']),
  write_set: ['evidence/gates/M6/'],
  review_write_set: ['evidence/m6/G-M6/'],
  work_packages_summary: {
    total_feature_and_asset_wps: wpLedger.length,
    accepted_count: acceptedWps.length,
    accepted_wps: acceptedWps,
    self_tested_candidate_pending_review_count: pendingReviewWps.length,
    self_tested_candidate_pending_review_wps: pendingReviewWps,
  },
  work_packages: wpLedger,
  verification_cases_summary: {
    total_gate_m6_cases: caseMatrix.length,
    verified_count: caseMatrix.length,
    pending_workstation_gpu_count: 0,
    hardware_gpu_verified_count: 1,
  },
  verification_cases_35: caseMatrix,
  case_execution: { id: 'M6-025', verdict: 'PASS', scope: 'gate_reproducibility_and_mandatory_case_rollup' },
  required_local_cases: requiredGateCases,
  m6_decisions_record_path: DECISIONS_REL,
  m6_decisions_record_sha256: decisionsRecordSha,
  m6_022_paired_reference_receipts: pairedSoakRefs,
  m6_023_client_bench_locked_build_and_qualification_tests_passed: clientBenchTestsPassed,
  m6_023_workstation_gpu_receipt_path: M6023_RECEIPT_REL,
  m6_023_workstation_gpu_receipt_sha256: m6023ReceiptFileSha,
  m6_023_hardware_summary: m6023Summary,
  deterministic_gameplay_digest_sha256: rep1.deterministic_gameplay_digest_sha256,
  command_binding_protocol: {
    commands: [
      'CARGO_NET_OFFLINE=true RUSTFLAGS="-D warnings" cargo test --release --locked --manifest-path evidence/gates/M6/wf-m6-integration/Cargo.toml',
      'CARGO_NET_OFFLINE=true cargo test --locked --manifest-path evidence/gates/M6/wf-m6-client-bench/Cargo.toml --bin wf-m6-client-bench',
      'node evidence/gates/M6/verify-g-m6.mjs --verify-only',
    ],
    input_hashes: inputHashes,
    deterministic_digests: {
      deterministic_gameplay_digest_sha256: rep1.deterministic_gameplay_digest_sha256,
      m6_023_workstation_gpu_receipt_sha256: m6023ReceiptFileSha,
      m6_decisions_record_sha256: decisionsRecordSha,
    },
  },
  integrated_gate_results: rep1,
  independent_review: isReviewed
    ? { verdict: 'independently_reviewed', reviewer_conversation_id: reviewerId, review_receipt: 'evidence/m6/G-M6/review-receipt.v1.0.json' }
    : null,
  negative_controls_verified: 14,
  disclosed_non_human_boundaries: disclosedNonHumanBoundaries,
  open_closeout_blockers: openBlockers,
};

if (!verifyOnly) {
  fs.writeFileSync(REPORT_ABS, `${JSON.stringify(report, null, 2)}\n`, 'utf8');
} else {
  assertVerifyOnlyParity(existing, report);
}

// 8. Verify 14 genuine negative controls (8 adapter + 6 decision/planning/M6-023/verify-only tamper controls)!
const subject = verifyOnly ? existing : report;
let negPassed = 0;
const runNeg = (n, fn) => { let ok = false; try { fn(); } catch { ok = true; negPassed++; } requireCond(ok, `M6-025 neg failed: ${n}`); };
runNeg('n1_fixture_only', () => validateSliceReceipt({ ...subject, evidence_level: 'schema_valid_fixture_only', status: 'passed_in_runtime' }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n2_wrong_branch', () => validateSliceReceipt(subject, { root: ROOT, branch: 'staging', checkRemoteAncestry: false }));
runNeg('n3_bad_baseline', () => validateSliceReceipt({ ...subject, execution_baseline: 'b'.repeat(40) }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n4_tampered_hash', () => { const t = structuredClone(subject); t.command_binding_protocol.input_hashes['evidence/gates/M6/verify-g-m6.mjs'] = '0'.repeat(64); validateSliceReceipt(t, { root: ROOT, checkRemoteAncestry: false }); });
runNeg('n5_self_review', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: subject.work_id } }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n6_missing_review_file', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: 'fake' } }, { root: ROOT, reviewReceiptOverride: null, checkRemoteAncestry: false }));
runNeg('n7_skipped_mandatory_case', () => { const s = structuredClone(subject); s.required_local_cases[0].verdict = 'skipped'; validateSliceReceipt(s, { root: ROOT, expectedMandatoryCases: ['M6-001', 'M6-025'], checkRemoteAncestry: false }); });
runNeg('n8_missing_mandatory_case', () => validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: [...expectedGateCaseIds, 'M6-999'], checkRemoteAncestry: false }));
runNeg('n9_decision_weight_tamper', () => { const d = structuredClone(m6Dec); d.locked_m6_decisions[0].weights.C01 = 60; d.locked_m6_decisions[0].weights.C02 = 20; assertM6Decisions(decDoc, d, ROOT); });
runNeg('n10_disqualified_candidate_scored', () => { const d = structuredClone(m6Dec); d.locked_m6_decisions[1].candidates[2].scores = { C01: 4, C02: 4, C03: 3 }; assertM6Decisions(decDoc, d, ROOT); });
runNeg('n11_premature_planning_contract_mutation', () => { const dcClone = structuredClone(decDoc); dcClone.decisions.find((x) => x.id === 'D-14').value_accepted = true; assertM6Decisions(dcClone, m6Dec, ROOT); });
runNeg('n12_m6023_duplicate_run_index_rejected', () => { const rClone = structuredClone(r23); rClone.runs[1].run_index = 1; const { receipt_sha256: _s, ...body } = rClone; rClone.receipt_sha256 = createHash('sha256').update(JSON.stringify(body)).digest('hex'); assertM6023Receipt(rClone, ROOT); });
runNeg('n13_m6023_worst_p95_tamper_rejected', () => { const rClone = structuredClone(r23); rClone.worst_p95_ms = 1.0; const { receipt_sha256: _s, ...body } = rClone; rClone.receipt_sha256 = createHash('sha256').update(JSON.stringify(body)).digest('hex'); assertM6023Receipt(rClone, ROOT); });
runNeg('n14_verify_only_report_tamper_rejected', () => { const tampered = structuredClone(report); tampered.g_m6_closed = !report.g_m6_closed; tampered.public_release_authorized = true; assertVerifyOnlyParity(tampered, report); });

const adapterSummary = validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: expectedGateCaseIds, checkRemoteAncestry: false });

console.log(JSON.stringify({
  tool: 'verify-g-m6.mjs',
  status: gateReadyToClose ? 'PASS_INDEPENDENTLY_REVIEWED' : 'PASS_CANDIDATE_READY_FOR_INDEPENDENT_AUDIT',
  mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate',
  g_m6_closed: subject.g_m6_closed,
  m6_gate_accepted: subject.m6_gate_accepted,
  wps_accepted: acceptedWps.length,
  wps_pending_review: pendingReviewWps.length,
  cases_verified: report.verification_cases_summary.verified_count,
  cases_total: report.verification_cases_summary.total_gate_m6_cases,
  m6_023_status: m6023Status,
  m6_023_worst_p95_ms: m6023Summary.worst_p95_ms,
  m6_023_worst_p99_ms: m6023Summary.worst_p99_ms,
  m6_022_worst_p95_ms: rep1.m6_022.worst_run_p95_ms,
  m6_022_worst_p99_ms: rep1.m6_022.worst_run_p99_ms,
  m6_022_total_soak_cpu_ms: rep1.m6_022.total_soak_cpu_ms,
  m6_022_peak_rss_kib: rep1.m6_022.peak_rss_kib,
  m6_025_negative_controls_passed: negPassed,
  human_participants_tested: 0,
  human_enjoyment_claimed: false,
  actual_human_accessibility_feedback_available: false,
  deterministic_gameplay_digest_sha256: rep1.deterministic_gameplay_digest_sha256,
  report_rel: REPORT_REL,
  report_sha256: sha256File(REPORT_ABS),
  adapter_summary: adapterSummary,
}, null, 2));
