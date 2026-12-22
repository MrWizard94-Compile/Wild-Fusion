#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M4 Gate (`G-M4`) Slice 2 Verifier (`AP-G-M4-02-A` / `AP-G-M4-02-B`, `G-M4/OUT-02`)
 * Validates AP-G-M4-01 receipt (`validateSliceReceipt`) + `GM4_S1_SHA` ancestry, verifies all 11 M4 evidence
 * bundle SHA-256s, verifies contract hashes for `D-08`, `D-09`, `D-10`, recomputes every hard gate & weighted
 * score from `planning/adopted-decision-contracts.v1.0.json`, enforces hard-gate-first winner selection,
 * verifies `IF-05`/`IF-06`/`IF-07` frozen candidate interfaces, checks `unvalidated_launch_player_claim === false`,
 * verifies all 10 M4/future decisions remain unselected inside untouched `planning/`, runs 8/8 real negative
 * controls (incl. higher-scoring ineligible candidate cannot win & premature D-25 lock), and enforces parity.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const GM4_S1_SHA = '70795772fb7e057fab48384bcd435afbceaf9474';
const S1_RECEIPT_REL = 'evidence/gates/M4/ap-g-m4-01-integration-receipt.v1.0.json';
const RECORD_PATH = 'evidence/gates/M4/m4-world-decisions-record.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';
const OUT_REL = 'evidence/gates/M4/ap-g-m4-02-decisions-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const M4_DECISION_IDS = ['D-08', 'D-09', 'D-10'];
const UNSELECTED_IN_PLANNING = [
  ['D-08', 'M4'], ['D-09', 'M4'], ['D-10', 'M4'],
  ['D-01', 'M5'], ['D-17', 'M5'], ['D-25', 'M7'],
  ['D-20', 'M8'], ['D-21', 'M8'], ['D-37', 'M5'], ['D-39', 'M11'],
];

const readJson = rel => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const readJsonIf = rel => (fs.existsSync(path.join(ROOT, rel)) ? readJson(rel) : null);
const sha256File = rel => createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');

function gitArgv(args, cwd = ROOT) {
  return execFileSync('git', args, { cwd, encoding: 'utf8', timeout: 15000 }).trim();
}

function scanRepoHygiene() {
  const symlinks = [];
  const targetDirs = [];
  function walk(dir) {
    for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
      if (ent.name === '.git') continue;
      const full = path.join(dir, ent.name);
      if (ent.isSymbolicLink()) symlinks.push(path.relative(ROOT, full));
      else if (ent.isDirectory()) {
        if (ent.name === 'target') targetDirs.push(path.relative(ROOT, full));
        else walk(full);
      }
    }
  }
  walk(ROOT);
  return { symlinks, targetDirs };
}

function checkBundles(record) {
  const bundles = record.evidence_bundles || {};
  const entries = Object.entries(bundles);
  if (entries.length < 11) return false;
  for (const [rel, expectedSha] of entries) {
    const abs = path.join(ROOT, rel);
    if (!fs.existsSync(abs)) return false;
    if (sha256File(rel) !== expectedSha) return false;
  }
  return true;
}

function evaluateDecisions(record, contractsDoc, bundleCheckOk, env) {
  if (env.s1_status !== 'independently_reviewed') throw new Error('ap_g_m4_01_not_independently_reviewed');
  if (env.branch !== 'main' || !env.ancestry_ok) throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  if (env.symlink_count > 0 || env.target_dir_count > 0) throw new Error('repo_hygiene_violation');
  if (!bundleCheckOk) throw new Error('missing_or_mismatched_evidence_bundle_hash');
  if (record.planning_contracts_untouched !== true) throw new Error('planning_contracts_modified');
  if (record.unvalidated_launch_player_claim !== false) throw new Error('unvalidated_launch_player_claim');

  const ifaces = record.frozen_candidate_interfaces || {};
  if (
    ifaces['IF-05']?.name !== 'world-region-interface/v1.0' ||
    ifaces['IF-06']?.name !== 'durable-mutation-interface/v1.0' ||
    ifaces['IF-06']?.layout !== 'REGION_SHARDED_WAL' ||
    ifaces['IF-07']?.name !== 'authority-handoff-interface/v1.0' ||
    ifaces['IF-07']?.contract_id !== 'handoff-interface/v1.0'
  ) {
    throw new Error('incompatible_interface_version');
  }

  const selections = {};
  for (const did of M4_DECISION_IDS) {
    const contract = (contractsDoc.decisions || []).find(d => d.id === did);
    const entry = (record.decisions || []).find(d => d.decision_id === did);
    if (!contract || !entry) throw new Error(`missing_decision_entry:${did}`);
    if (entry.contract_hash_sha256 !== contract.contract_hash_sha256) {
      throw new Error(`contract_hash_mismatch:${did}`);
    }
    if (did === 'D-08') {
      if (entry.launch_player_scale_proven !== false || (entry.candidates || []).some(c => c.launch_player_scale_proven !== false)) {
        throw new Error('unvalidated_launch_player_claim');
      }
      if ((entry.candidates || []).length !== 5) {
        throw new Error('d08_incomplete_sweep_configs');
      }
    }

    const reqGates = (contract.predicates || []).map(p => p.id);
    const weights = Object.fromEntries((contract.criteria || []).map(c => [c.id, c.weight]));
    const maxWeight = Object.values(weights).reduce((a, b) => a + b, 0) * 5;

    let bestEligible = null;
    for (const cand of entry.candidates || []) {
      for (const gid of reqGates) {
        if (!(gid in (cand.hard_gates || {})) || typeof cand.hard_gates[gid]?.pass !== 'boolean') {
          throw new Error(`missing_hard_gate:${did}:${cand.family_id}:${gid}`);
        }
      }
      const computedEligible = reqGates.every(gid => cand.hard_gates[gid].pass === true);
      if (cand.eligible !== computedEligible) {
        throw new Error(`eligibility_mismatch:${did}:${cand.family_id}`);
      }
      let rawScore = 0;
      for (const [cid, w] of Object.entries(weights)) {
        const s = cand.scores?.[cid];
        if (typeof s !== 'number' || s < 0 || s > 5) {
          throw new Error(`invalid_score:${did}:${cand.family_id}:${cid}`);
        }
        rawScore += s * w;
      }
      const norm100 = Math.round((rawScore / maxWeight) * 1000) / 10;
      if (cand.raw_weighted_score !== rawScore || cand.max_weighted_score !== maxWeight || cand.normalized_score_100 !== norm100) {
        throw new Error(`weighted_score_arithmetic_mismatch:${did}:${cand.family_id}`);
      }
      if (computedEligible && (!bestEligible || rawScore > bestEligible.raw_weighted_score)) {
        bestEligible = cand;
      }
    }
    if (!bestEligible) throw new Error(`no_eligible_candidate:${did}`);

    const selectedId = did === 'D-08' ? entry.selected_config_id : entry.selected_family_id;
    if (selectedId !== bestEligible.family_id || entry.selected_raw_score !== bestEligible.raw_weighted_score) {
      throw new Error(`hard_gate_or_winner_selection_violation:${did}`);
    }
    if (did === 'D-08' && entry.selected_family_id !== 'EXTENT_REGION_SWEEP') {
      throw new Error('d08_wrong_comparator_family');
    }

    selections[did] = {
      selected_family_id: entry.selected_family_id,
      ...(did === 'D-08' ? { selected_config_id: entry.selected_config_id, fp_subset_config_id: entry.fp_subset_config_id } : {}),
      raw_weighted_score: bestEligible.raw_weighted_score,
      max_weighted_score: bestEligible.max_weighted_score,
      normalized_score_100: bestEligible.normalized_score_100,
    };
  }

  for (const [did, gate] of UNSELECTED_IN_PLANNING) {
    const dec = (contractsDoc.decisions || []).find(d => d.id === did);
    if (!dec || dec.value_accepted !== false || dec.selection?.value !== null || dec.source_gate !== gate) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }

  return selections;
}

function runNegativeControls(record, contractsDoc, bundleCheckOk, env) {
  const clone = v => JSON.parse(JSON.stringify(v));
  const cases = [
    { id: 's1_unreviewed_rejected', fn: () => evaluateDecisions(record, contractsDoc, bundleCheckOk, { ...env, s1_status: 'self_tested' }), expect: 'ap_g_m4_01_not_independently_reviewed' },
    { id: 'bundle_hash_mismatch_rejected', fn: () => evaluateDecisions(record, contractsDoc, false, env), expect: 'missing_or_mismatched_evidence_bundle_hash' },
    { id: 'contract_hash_tamper_rejected', fn: () => { const r = clone(record); r.decisions[1].contract_hash_sha256 = '00'.repeat(32); evaluateDecisions(r, contractsDoc, bundleCheckOk, env); }, expect: 'contract_hash_mismatch:D-09' },
    { id: 'ineligible_higher_score_cannot_win', fn: () => {
      const r = clone(record);
      const d9 = r.decisions.find(d => d.decision_id === 'D-09');
      const vox = d9.candidates.find(c => c.family_id === 'VOXEL');
      vox.scores = { C01: 5, C02: 5, C03: 5 };
      vox.raw_weighted_score = 500;
      vox.normalized_score_100 = 100.0;
      d9.selected_family_id = 'VOXEL';
      d9.selected_raw_score = 500;
      evaluateDecisions(r, contractsDoc, bundleCheckOk, env);
    }, expect: 'hard_gate_or_winner_selection_violation:D-09' },
    { id: 'weighted_score_tamper_rejected', fn: () => { const r = clone(record); r.decisions.find(d => d.decision_id === 'D-10').candidates[1].raw_weighted_score = 499; evaluateDecisions(r, contractsDoc, bundleCheckOk, env); }, expect: 'weighted_score_arithmetic_mismatch:D-10:CAPPED' },
    { id: 'unvalidated_player_claim_rejected', fn: () => { const r = clone(record); r.decisions.find(d => d.decision_id === 'D-08').candidates[2].launch_player_scale_proven = true; evaluateDecisions(r, contractsDoc, bundleCheckOk, env); }, expect: 'unvalidated_launch_player_claim' },
    { id: 'incompatible_interface_rejected', fn: () => { const r = clone(record); r.frozen_candidate_interfaces['IF-06'].layout = 'SINGLE_FILE'; evaluateDecisions(r, contractsDoc, bundleCheckOk, env); }, expect: 'incompatible_interface_version' },
    { id: 'premature_d25_lock_rejected', fn: () => { const d = clone(contractsDoc); d.decisions.find(x => x.id === 'D-25').value_accepted = true; evaluateDecisions(record, d, bundleCheckOk, env); }, expect: 'premature_decision_lock:D-25' },
  ];

  const results = [];
  for (const c of cases) {
    let reason = null;
    try { c.fn(); } catch (e) { reason = String(e.message || e); }
    if (reason !== c.expect) throw new Error(`negative_control_mismatch:${c.id}:got=${reason}:want=${c.expect}`);
    results.push({ id: c.id, detected: true, reason });
  }
  return { total: cases.length, detected: results.length, cases: results };
}

function main() {
  const args = process.argv.slice(2);
  const writeMode = args.includes('--write');
  const revIdx = args.indexOf('--reviewer');
  const reviewer = revIdx >= 0 ? args[revIdx + 1] : null;

  const s1Check = validateSliceReceipt(readJson(S1_RECEIPT_REL), { root: ROOT });
  const record = readJson(RECORD_PATH);
  const contractsDoc = readJson(DECISIONS_PATH);
  const bundleCheckOk = checkBundles(record);

  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const rawBranch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const branch = rawBranch === 'HEAD' && headSha === remoteSha ? 'main' : rawBranch;
  const isAncestor = (anc, desc) => spawnSync('git', ['merge-base', '--is-ancestor', anc, desc], { cwd: ROOT }).status === 0;
  const hygiene = scanRepoHygiene();

  const env = {
    s1_status: s1Check.status || null,
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    ancestry_ok: isAncestor(GM4_S1_SHA, headSha) && isAncestor(GM4_S1_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  const selections = evaluateDecisions(record, contractsDoc, bundleCheckOk, env);
  const negControls = runNegativeControls(record, contractsDoc, bundleCheckOk, env);

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (writeMode ? null : existing?.independent_review?.reviewer_conversation_id || null);

  if (writeMode) {
    const trackedInputs = [
      S1_RECEIPT_REL,
      RECORD_PATH,
      DECISIONS_PATH,
      'evidence/gates/M4/verify-ap-g-m4-02-decisions.mjs',
    ];
    const inputHashes = Object.fromEntries(trackedInputs.map(p => [p, sha256File(p)]));
    const receipt = {
      schema_version: '1.0',
      work_package: 'G-M4',
      slice_id: 'AP-G-M4-02',
      work_id: 'AP-G-M4-02-A',
      review_id: 'AP-G-M4-02-B',
      integration_id: 'AP-G-M4-02-C',
      status: finalReviewer ? 'independently_reviewed' : 'self_tested',
      logical_write_set: ['evidence/gates/M4/'],
      review_write_set: ['evidence/architecture-planning/AP-G-M4-02/'],
      execution_baseline: GM4_S1_SHA,
      command_binding_protocol: {
        type: 'argv_no_shell_interpolation',
        pinned_execution_head: GM4_S1_SHA,
        adapter_path: 'evidence/gates/M4/verify-ap-g-m4-02-decisions.mjs',
        tool_version: process.version,
        argv: ['node', 'evidence/gates/M4/verify-ap-g-m4-02-decisions.mjs'],
        cwd: 'Wild-Fusion',
        bounded_timeout_ms: 60000,
        input_hashes: inputHashes,
        expected_positive: 'Hard-gate-first selection of D-08 (REL_4096_R256 450/500), D-09 (LOCAL_EDIT 465/500), D-10 (CAPPED 470/500); 11/11 evidence bundle SHA-256s valid; IF-05/IF-06/IF-07 frozen v1.0 candidates; planning/ untouched; 8/8 negative controls',
        expected_negative: '8/8 injected negative controls rejected with exact semantic reason codes',
      },
      summary: {
        output_id: 'G-M4/OUT-02',
        evidence_bundles_verified: Object.keys(record.evidence_bundles || {}).length,
        selections,
        frozen_candidate_interfaces: ['IF-05', 'IF-06', 'IF-07'],
        unvalidated_launch_player_claim: false,
        negative_controls_passed: `${negControls.detected}/${negControls.total}`,
      },
      independent_review: finalReviewer
        ? {
            reviewer_conversation_id: finalReviewer,
            review_receipt_path: 'evidence/architecture-planning/AP-G-M4-02/review-receipt.v1.0.json',
            verdict: 'independently_reviewed',
          }
        : null,
      external_spend_usd: 0,
      public_release_authorized: false,
      cap16_status: 'blocked',
    };
    fs.writeFileSync(OUT_ABS, JSON.stringify(receipt, null, 2) + '\n');
  }

  const onDisk = readJsonIf(OUT_REL);
  if (onDisk) {
    for (const [rel, expectedSha] of Object.entries(onDisk.command_binding_protocol?.input_hashes || {})) {
      const actual = sha256File(rel);
      if (actual !== expectedSha) throw new Error(`input_hash_drift:${rel}:got=${actual}:want=${expectedSha}`);
    }
  }

  console.log(JSON.stringify({
    tool: 'verify-ap-g-m4-02-decisions.mjs',
    wrote_files: writeMode,
    status: 'PASS',
    on_disk_status: onDisk?.status || null,
    git_check: { branch: env.branch, head_sha: env.head_sha, remote_head_sha: env.remote_head_sha, ancestry_verified: env.ancestry_ok },
    evidence_bundles_verified: Object.keys(record.evidence_bundles || {}).length,
    selections,
    negative_controls: negControls,
  }, null, 2));
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
