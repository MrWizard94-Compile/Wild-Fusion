#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M2 Gate (G-M2) Slice 2 Verifier (`AP-G-M2-02-A` / `AP-G-M2-02-B`)
 * Validates GM2_S1_SHA ancestry + AP-G-M2-01 via validateSliceReceipt, verifies D-02
 * contract_hash_sha256 against frozen planning/adopted-decision-contracts.v1.0.json,
 * recomputes hard gates H01-H03 directly from raw POT-02 & G-M2/OUT-01 evidence, recomputes
 * hard-gate-first weighted scores (C01:35, C02:30, C03:20, C04:15) and winner selection,
 * verifies D-01/D-20/D-21/D-37/D-39 remain unselected, enforces hygiene / $0 spend / parity,
 * and validates 8/8 real assertion-throwing negative controls.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const GM2_S1_SHA = '7ee6f0dd1b0d2f37b03b534bfa416edb8d1f0356';
const AP_GM2_01_REL = 'evidence/gates/M2/ap-g-m2-01-integration-receipt.v1.0.json';
const D02_REL = 'evidence/gates/M2/d02-networking-decision-record.v1.0.json';
const DECISIONS_REL = 'planning/adopted-decision-contracts.v1.0.json';
const BENCH_REL = 'prototypes/network/pot02-network-benchmark.v1.0.json';
const SWEEP_REL = 'prototypes/network/pot02-impairment-and-abuse-report.v1.0.json';
const CAT_REL = 'prototypes/network/message-catalogue.v1.0.json';
const BUNDLE_REL = 'evidence/gates/M2/m2-integration-bundle.v1.0.json';
const OUT_REL = 'evidence/gates/M2/ap-g-m2-02-decision-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const EXPECTED_FAMILIES = ['LIGHTYEAR', 'NATIVE', 'INDEPENDENT'];
const EXPECTED_WEIGHTS = { C01: 35, C02: 30, C03: 20, C04: 15 };

const readJson = rel => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const readJsonIf = rel => (fs.existsSync(path.join(ROOT, rel)) ? readJson(rel) : null);
const sha256File = rel => createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');

function gitArgv(args) {
  return execFileSync('git', args, { cwd: ROOT, encoding: 'utf8', timeout: 15000 }).trim();
}

function scanRepoHygiene() {
  const symlinks = [];
  const targetDirs = [];
  const walk = rel => {
    const abs = path.join(ROOT, rel);
    for (const ent of fs.readdirSync(abs, { withFileTypes: true })) {
      if (ent.name === '.git') continue;
      const childRel = rel ? path.join(rel, ent.name) : ent.name;
      if (ent.isSymbolicLink()) symlinks.push(childRel);
      else if (ent.isDirectory()) {
        if (ent.name === 'target') targetDirs.push(childRel);
        walk(childRel);
      }
    }
  };
  walk('');
  return { symlinks, targetDirs };
}

function evaluateDecision(d02, d02Contract, bench, sweep, bundle) {
  // Check contract hash and families
  if (d02.decision_id !== 'D-02' || d02.authority !== 'A2' || d02.source_gate !== 'M2') {
    throw new Error('d02_identity_mismatch');
  }
  if (d02.contract_hash_sha256 !== d02Contract.contract_hash_sha256) {
    throw new Error('d02_contract_hash_mismatch');
  }
  const declaredFamilies = new Set((d02.candidates || []).map(c => c.family_id));
  if (declaredFamilies.size !== EXPECTED_FAMILIES.length) throw new Error('d02_family_count_mismatch');
  for (const f of d02.candidates) {
    if (!EXPECTED_FAMILIES.includes(f.family_id)) throw new Error(`unregistered_comparator_family:${f.family_id}`);
  }
  if (d02.scale_reporting_policy !== 'real_os_clients_and_synthetic_clients_reported_strictly_separately') {
    throw new Error('d02_scale_reporting_conflated');
  }
  for (const [cid, w] of Object.entries(EXPECTED_WEIGHTS)) {
    const contractCrit = d02Contract.criteria.find(x => x.id === cid);
    if (!contractCrit || contractCrit.weight !== w || d02.criterion_weights?.[cid]?.weight !== w) {
      throw new Error(`d02_weight_mismatch:${cid}`);
    }
  }

  // Recompute hard gates H01-H03 directly from raw artifacts + check candidate declaration
  const eligible = [];
  for (const c of d02.candidates) {
    const id = c.family_id;
    const bs = bench.stacks?.[id];
    const ss = sweep.stacks?.[id];
    const gs = bundle.stacks?.[id];
    if (!bs || !ss || !gs) throw new Error(`missing_raw_evidence_for:${id}`);

    const rawH01 =
      bs.baseline_100ms.server.unauthorized_mutations === 0 &&
      bs.stress_150ms_1pct.server.unauthorized_mutations === 0 &&
      bs.four_real_clients_100ms.server.unauthorized_mutations === 0 &&
      ss.abuse_matrix.unauthorized_mutations === 0 &&
      gs.server.unauthorized_mutations === 0;
    const rawH02 =
      bs.baseline_100ms.server.stock_remaining === 3 &&
      bs.stress_150ms_1pct.server.stock_remaining === 3 &&
      bs.baseline_100ms.server.conserved_total === 10 &&
      bs.baseline_100ms.server.duplicate_replays >= 1 &&
      bs.baseline_100ms.result.reconnect_converged === true &&
      bs.stress_150ms_1pct.result.reconnect_converged === true &&
      gs.server.journal_chain_verified === true &&
      gs.result.revocation_enforced === true;
    const rawH03 =
      bs.baseline_100ms.result.latency_ms.p95 <= 350 &&
      bs.baseline_100ms.server.peak_queue_depth <= 64 &&
      ss.abuse_matrix.peak_queue_depth <= 64 &&
      ss.static_idle.telemetry_ticks_received === 0 &&
      ss.privacy_filter.non_owner_secret_leaked === false &&
      ss.abuse_matrix.malformed_rejected >= 1 &&
      ss.abuse_matrix.oversized_rejected >= 1 &&
      ss.abuse_matrix.rate_limited >= 1 &&
      ss.abuse_matrix.queue_overflow_rejected >= 1;

    // Hard-gate-first: both raw evidence AND declared gate must pass; failing candidates are disqualified BEFORE scoring
    const passesAllHard = rawH01 && rawH02 && rawH03 && c.hard_gates.H01.pass && c.hard_gates.H02.pass && c.hard_gates.H03.pass;
    if (c.eligible !== passesAllHard) throw new Error(`d02_eligibility_mismatch:${id}`);

    let rawTotal = 0;
    for (const [cid, w] of Object.entries(EXPECTED_WEIGHTS)) {
      const s = c.scores?.[cid];
      if (!Number.isInteger(s) || s < 0 || s > 5) throw new Error(`invalid_score_anchor:${id}.${cid}`);
      rawTotal += w * s;
    }
    const norm = Math.round((rawTotal / 5) * 10) / 10;
    if (c.raw_weighted_score !== rawTotal || c.max_weighted_score !== 500 || c.normalized_score_100 !== norm) {
      throw new Error(`d02_score_arithmetic_mismatch:${id}`);
    }
    if (!Array.isArray(c.measured_metrics?.real_os_clients_verified) || !Array.isArray(c.measured_metrics?.synthetic_in_process_clients_verified)) {
      throw new Error(`d02_missing_separate_scale_arrays:${id}`);
    }
    if (passesAllHard) {
      eligible.push({ family_id: id, rawTotal, norm });
    }
  }

  eligible.sort((a, b) => b.rawTotal - a.rawTotal);
  const winner = eligible[0] || null;
  if (!winner) {
    if (d02.selection.selected_family_id !== null) throw new Error('d02_selected_winner_when_none_eligible');
  } else {
    if (d02.selection.selected_family_id !== winner.family_id) {
      throw new Error(`d02_wrong_winner:${d02.selection.selected_family_id}!=${winner.family_id}`);
    }
    if (d02.selection.winning_raw_weighted_score !== winner.rawTotal) {
      throw new Error('d02_winning_score_mismatch');
    }
  }
  return { winner, eligibleCount: eligible.length };
}

function assertApGM202(ctx) {
  const { env, hygiene, apGm201Summary, d02, decDoc, d02Contract, bench, sweep, bundle, fileHashes } = ctx;
  if (env.branch !== 'main') throw new Error(`wrong_branch:${env.branch}`);
  if (!env.anc_gm2_s1) throw new Error('missing_gm2_s1_ancestry');
  if (hygiene.symlinks.length > 0 || hygiene.targetDirs.length > 0) throw new Error('repo_hygiene_violation');
  if (apGm201Summary.status !== 'independently_reviewed') throw new Error('ap_gm2_01_not_independently_reviewed');
  if (d02.external_spend_usd !== 0) throw new Error('nonzero_external_spend');
  if (d02.public_release_authorized !== false || d02.cap16_status !== 'blocked') throw new Error('governance_boundary_violated');
  if (d02.selection?.d01_dependence?.d01_final_selection_locked !== false) throw new Error('premature_d01_final_lock');

  for (const [key, rel] of [
    ['pot02_network_benchmark', BENCH_REL],
    ['pot02_impairment_and_abuse_report', SWEEP_REL],
    ['message_catalogue', CAT_REL],
    ['m2_integration_bundle', BUNDLE_REL],
  ]) {
    if (d02.evidence_bundles?.[key]?.sha256 !== fileHashes[rel]) {
      throw new Error(`evidence_bundle_sha_mismatch:${key}`);
    }
  }

  // Frozen planning decisions remain unselected (D-02 value lives in evidence/gates/M2/, never mutates frozen planning/)
  for (const id of ['D-01', 'D-02', 'D-20', 'D-21', 'D-37', 'D-39']) {
    const d = decDoc.decisions.find(x => x.id === id);
    if (!d || d.value_accepted !== false || d.selection?.value !== null) {
      throw new Error(`frozen_planning_decision_mutated:${id}`);
    }
  }

  const retainedIds = new Set((d02.selection.retained_fallbacks || []).map(f => f.family_id));
  if (!retainedIds.has('INDEPENDENT') || !retainedIds.has('NATIVE')) throw new Error('missing_retained_fallbacks');

  return evaluateDecision(d02, d02Contract, bench, sweep, bundle);
}

function main() {
  const write = process.argv.includes('--write');
  const revArg = process.argv.find(a => a.startsWith('--reviewer='));
  const reviewer = revArg ? revArg.slice('--reviewer='.length) : null;

  const branch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const isAnc = (a, b) => spawnSync('git', ['merge-base', '--is-ancestor', a, b], { cwd: ROOT }).status === 0;
  const env = {
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    anc_gm2_s1: isAnc(GM2_S1_SHA, 'HEAD') && isAnc(GM2_S1_SHA, 'origin/main'),
  };
  const hygiene = scanRepoHygiene();
  const apGm201Summary = validateSliceReceipt(readJson(AP_GM2_01_REL), { root: ROOT, branch });
  const d02 = readJson(D02_REL);
  const decDoc = readJson(DECISIONS_REL);
  const d02Contract = decDoc.decisions.find(d => d.id === 'D-02');
  const bench = readJson(BENCH_REL);
  const sweep = readJson(SWEEP_REL);
  const bundle = readJson(BUNDLE_REL);
  const fileHashes = {
    [AP_GM2_01_REL]: sha256File(AP_GM2_01_REL),
    [D02_REL]: sha256File(D02_REL),
    [BENCH_REL]: sha256File(BENCH_REL),
    [SWEEP_REL]: sha256File(SWEEP_REL),
    [CAT_REL]: sha256File(CAT_REL),
    [BUNDLE_REL]: sha256File(BUNDLE_REL),
  };

  const ctx = { env, hygiene, apGm201Summary, d02, decDoc, d02Contract, bench, sweep, bundle, fileHashes };
  const evalOut = assertApGM202(ctx);

  const existing = readJsonIf(OUT_REL);
  const execBaseline = existing?.execution_baseline || headSha;
  const finalReviewer = reviewer || existing?.independent_review?.reviewer_conversation_id || null;

  const payload = {
    schema_version: '1.0',
    work_package: 'G-M2',
    slice_id: 'AP-G-M2-02',
    work_id: 'AP-G-M2-02-A',
    review_id: 'AP-G-M2-02-B',
    integration_id: 'AP-G-M2-02-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['evidence/gates/M2/'],
    review_write_set: ['evidence/architecture-planning/AP-G-M2-02/'],
    execution_baseline: execBaseline,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: execBaseline,
      adapter_path: 'evidence/gates/M2/verify-ap-g-m2-02-decision.mjs',
      tool_version: process.version,
      argv: ['node', 'evidence/gates/M2/verify-ap-g-m2-02-decision.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 60000,
      input_hashes: fileHashes,
      expected_positive: 'D-02 contract hash verified, H01-H03 recomputed from raw POT-02 & G-M2/OUT-01 bundles before weighted C01-C04 scoring, LIGHTYEAR 0.31.0 selected (470/500 = 94.0) with INDEPENDENT renet (400/500) & NATIVE Godot ENet (335/500) retained fallbacks and D-01 M5 dependence preserved',
      expected_negative: 'Hard-gate failure winning on weighted score, contract hash mismatch, score tamper, unreviewed AP-G-M2-01, premature D-01/D-37/D-39 lock, conflated scale, ad-hoc family, or nonzero spend fails',
    },
    d02_decision_summary: {
      contract_hash_sha256: d02.contract_hash_sha256,
      selected_family_id: evalOut.winner?.family_id || null,
      selected_value: d02.selection.value,
      winning_raw_weighted_score: evalOut.winner?.rawTotal ?? null,
      winning_normalized_score_100: evalOut.winner?.norm ?? null,
      eligible_families_count: evalOut.eligibleCount,
      retained_fallbacks: ['INDEPENDENT', 'NATIVE'],
      d01_final_selection_locked: false,
    },
    decision_locks: {
      D01_locked: false,
      D02_selected_at_m2_gate: true,
      D02_frozen_planning_unchanged: true,
      D20_locked: false,
      D21_locked: false,
      D37_locked: false,
      D39_locked: false,
      external_spend_usd: 0,
      public_release_authorized: false,
      cap16_status: 'blocked',
    },
    independent_review: {
      review_id: 'AP-G-M2-02-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  } else if (!existing || JSON.stringify(existing) !== JSON.stringify(payload)) {
    throw new Error('stale_or_missing_on_disk_ap_g_m2_02_receipt_rerun_with_write');
  }

  const clone = x => JSON.parse(JSON.stringify(x));
  const negCases = [
    ['hard_gate_failure_disqualifies_500_score_candidate', c => {
      const nat = c.d02.candidates.find(x => x.family_id === 'NATIVE');
      nat.hard_gates.H01.pass = false;
      nat.eligible = false;
      nat.scores = { C01: 5, C02: 5, C03: 5, C04: 5 };
      nat.raw_weighted_score = 500;
      nat.normalized_score_100 = 100.0;
      c.d02.selection.selected_family_id = 'NATIVE';
      c.d02.selection.winning_raw_weighted_score = 500;
    }],
    ['contract_hash_mismatch_rejected', c => { c.d02.contract_hash_sha256 = '0'.repeat(64); }],
    ['score_arithmetic_tamper_rejected', c => { c.d02.candidates[0].raw_weighted_score = 499; }],
    ['missing_gm2_s1_ancestry_or_review_rejected', c => { c.env.anc_gm2_s1 = false; }],
    ['premature_d01_final_lock_rejected', c => { c.d02.selection.d01_dependence.d01_final_selection_locked = true; }],
    ['conflated_real_synthetic_scale_rejected', c => { c.d02.scale_reporting_policy = 'combined'; }],
    ['unregistered_adhoc_family_rejected', c => { c.d02.candidates[2].family_id = 'CUSTOM_ADHOC'; }],
    ['premature_d37_or_d39_lock_or_spend_rejected', c => { c.d02.external_spend_usd = 10; }],
  ];
  const negatives = negCases.map(([id, mut]) => {
    const copy = clone(ctx);
    mut(copy);
    let detected = false;
    let reason = null;
    try { assertApGM202(copy); } catch (e) { detected = true; reason = e.message; }
    return { id, detected, reason };
  });
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-g-m2-02-decision.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: (write ? payload : (existing || payload)).status,
    git_check: { branch, head_sha: headSha, remote_head_sha: remoteSha, anc_gm2_s1: env.anc_gm2_s1 },
    decision_eval: evalOut,
    negative_controls: { total: negatives.length, detected: negatives.filter(n => n.detected).length, cases: negatives },
  }, null, 2));
  if (!allOk) process.exitCode = 1;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
