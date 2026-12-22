#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M3 Gate (`G-M3`) Slice 2 Verifier (`AP-G-M3-02-A` / `AP-G-M3-02-B`, `G-M3/OUT-02`)
 * Validates AP-G-M3-01 receipt (`validateSliceReceipt`) + `GM3_S1_SHA` ancestry, verifies all 5 M3 decision
 * contract hashes (`D-04`, `D-05`, `D-06`, `D-11`, `D-40`), recomputes every hard gate & weighted score from raw
 * criteria, verifies every evidence bundle SHA-256, checks zero future-scope leakage in FP catalog, checks
 * D-01/D-20/D-21/D-37/D-39 remain unselected, runs 8/8 real assertion-throwing negative controls, and enforces parity.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const GM3_S1_SHA = '79d1e9d3b02de4deb8f5249ad4ff8d868a1189f9';
const S1_RECEIPT_REL = 'evidence/gates/M3/ap-g-m3-01-integration-receipt.v1.0.json';
const RECORD_PATH = 'evidence/gates/M3/m3-industrial-decisions-record.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';
const CATALOG_PATH = 'prototypes/content/fp-catalog.v1.0.json';
const OUT_REL = 'evidence/gates/M3/ap-g-m3-02-decisions-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const M3_DECISION_IDS = ['D-04', 'D-05', 'D-06', 'D-11', 'D-40'];
const FUTURE_UNSELECTED = [['D-01', 'M5'], ['D-20', 'M8'], ['D-21', 'M8'], ['D-37', 'M5'], ['D-39', 'M11']];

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

function evaluateDecisions(record, contractsDoc, bundleCheckOk, fpCatalog, env) {
  if (env.s1_status !== 'independently_reviewed') throw new Error('ap_g_m3_01_not_independently_reviewed');
  if (env.branch !== 'main' || !env.ancestry_ok) throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  if (env.symlink_count > 0 || env.target_dir_count > 0) throw new Error('repo_hygiene_violation');
  if (!bundleCheckOk) throw new Error('missing_or_mismatched_evidence_bundle_hash');

  const ifaces = record.frozen_candidate_interfaces || {};
  if (
    ifaces.content_schema_interface !== 'content-schema/v1.0' ||
    ifaces.belt_interface !== 'belt-interface/v1.0' ||
    ifaces.power_interface !== 'power-interface/v1.0'
  ) {
    throw new Error('incompatible_interface_version');
  }

  // Zero future-scope M7/Later leakage inside frozen FP catalog
  if (record.future_scope_leakage !== false || record.planning_contracts_untouched !== true) {
    throw new Error('future_scope_or_planning_boundary_violation');
  }
  const hasLateItem = (fpCatalog.items || []).some(i => i.scope !== 'M6');
  const hasLateRecipe = (fpCatalog.recipes || []).some(r => r.scope !== 'M6');
  if (hasLateItem || hasLateRecipe) {
    throw new Error('future_scope_leak_in_fp_catalog');
  }

  const selections = {};
  for (const did of M3_DECISION_IDS) {
    const contract = (contractsDoc.decisions || []).find(d => d.id === did);
    const entry = (record.decisions || []).find(d => d.decision_id === did);
    if (!contract || !entry) throw new Error(`missing_decision_entry:${did}`);
    if (entry.contract_hash_sha256 !== contract.contract_hash_sha256) {
      throw new Error(`contract_hash_mismatch:${did}`);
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
    if (entry.selected_family_id !== bestEligible.family_id || entry.selected_raw_score !== bestEligible.raw_weighted_score) {
      throw new Error(`hard_gate_or_winner_selection_violation:${did}`);
    }
    selections[did] = {
      selected_family_id: bestEligible.family_id,
      raw_weighted_score: bestEligible.raw_weighted_score,
      max_weighted_score: bestEligible.max_weighted_score,
      normalized_score_100: bestEligible.normalized_score_100,
    };
  }

  for (const [did, gate] of FUTURE_UNSELECTED) {
    const dec = (contractsDoc.decisions || []).find(d => d.id === did);
    if (!dec || dec.value_accepted !== false || dec.selection?.value !== null || dec.source_gate !== gate) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }

  return selections;
}

function checkBundles(record) {
  const refs = record.evidence_bundles || {};
  if (Object.keys(refs).length < 13) return false;
  for (const [rel, expectedSha] of Object.entries(refs)) {
    const abs = path.join(ROOT, rel);
    if (!fs.existsSync(abs) || sha256File(rel) !== expectedSha) {
      return false;
    }
  }
  return true;
}

function buildPayload({ write = false, reviewer = null } = {}) {
  const s1Receipt = readJson(S1_RECEIPT_REL);
  const s1Summary = validateSliceReceipt(s1Receipt, { root: ROOT });
  const record = readJson(RECORD_PATH);
  const contractsDoc = readJson(DECISIONS_PATH);
  const fpCatalog = readJson(CATALOG_PATH);
  const bundleCheckOk = checkBundles(record);

  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const rawBranch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const branch = rawBranch === 'HEAD' && headSha === remoteSha ? 'main' : rawBranch;
  const isAnc = (a, d) => spawnSync('git', ['merge-base', '--is-ancestor', a, d], { cwd: ROOT }).status === 0;
  const hygiene = scanRepoHygiene();

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (write ? null : existing?.independent_review?.reviewer_conversation_id || null);

  const env = {
    s1_status: s1Summary.status,
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    ancestry_ok: isAnc(GM3_S1_SHA, headSha) && isAnc(GM3_S1_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  const selections = evaluateDecisions(record, contractsDoc, bundleCheckOk, fpCatalog, env);

  const trackedInputs = [S1_RECEIPT_REL, RECORD_PATH, CATALOG_PATH, ...Object.keys(record.evidence_bundles || {})];
  const uniqueInputs = [...new Set(trackedInputs)];
  const inputHashes = Object.fromEntries(uniqueInputs.map(rel => [rel, sha256File(rel)]));
  const execBaseline = write ? headSha : (existing?.execution_baseline || headSha);

  const payload = {
    schema_version: '1.0',
    work_package: 'G-M3',
    slice_id: 'AP-G-M3-02',
    work_id: 'AP-G-M3-02-A',
    review_id: 'AP-G-M3-02-B',
    integration_id: 'AP-G-M3-02-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['evidence/gates/M3/'],
    review_write_set: ['evidence/architecture-planning/AP-G-M3-02/'],
    execution_baseline: execBaseline,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: execBaseline,
      adapter_path: 'evidence/gates/M3/verify-ap-g-m3-02-decisions.mjs',
      tool_version: process.version,
      argv: ['node', 'evidence/gates/M3/verify-ap-g-m3-02-decisions.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 120000,
      input_hashes: inputHashes,
      expected_positive: 'D-04 (PASSIVE), D-05 (SLOTS), D-06 (WOOD), D-11 (PRIORITY), and D-40 (TYPED) evaluated hard-gate-first with verified contract hashes, exact weighted arithmetic, verified raw evidence digests, frozen v1.0 interfaces, and zero future-scope leakage',
      expected_negative: 'Hard-gate failure disqualifying candidate, missing hard gate, wrong contract hash, tampered weighted score, future-scope M7 leak, premature future decision lock, missing evidence hash, or incompatible interface version fails',
    },
    m3_decision_selections: selections,
    frozen_candidate_interfaces: record.frozen_candidate_interfaces,
    decision_locks: {
      D01_locked: false,
      D20_locked: false,
      D21_locked: false,
      D37_locked: false,
      D39_locked: false,
      external_spend_usd: 0,
      public_release_authorized: false,
    },
    independent_review: {
      review_id: 'AP-G-M3-02-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, ctx: { record, contractsDoc, bundleCheckOk, fpCatalog, env } };
}

function runNegativeControls(ctx) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const controls = [
    ['hard_gate_failure_disqualifies_winner', c => {
      const d = c.record.decisions.find(x => x.decision_id === 'D-04');
      d.candidates[0].hard_gates.H01.pass = false;
      d.candidates[0].eligible = false;
      // Still claims PASSIVE won -> must fail!
    }],
    ['missing_hard_gate_rejected', c => {
      const d = c.record.decisions.find(x => x.decision_id === 'D-05');
      delete d.candidates[0].hard_gates.H03;
    }],
    ['wrong_contract_hash_rejected', c => {
      c.record.decisions.find(x => x.decision_id === 'D-06').contract_hash_sha256 = '0'.repeat(64);
    }],
    ['tampered_weighted_score_rejected', c => {
      c.record.decisions.find(x => x.decision_id === 'D-11').candidates[0].raw_weighted_score = 499;
    }],
    ['future_scope_m7_leak_rejected', c => {
      c.fpCatalog.items[0].scope = 'M7';
    }],
    ['premature_future_decision_lock_rejected', c => {
      c.contractsDoc.decisions.find(d => d.id === 'D-20').value_accepted = true;
    }],
    ['missing_evidence_bundle_hash_rejected', c => {
      c.bundleCheckOk = false;
    }],
    ['incompatible_interface_version_rejected', c => {
      c.record.frozen_candidate_interfaces.power_interface = 'power-interface/v9.9';
    }],
  ];
  return controls.map(([id, mut]) => {
    const copy = clone(ctx);
    mut(copy);
    let detected = false;
    let reason = null;
    try {
      evaluateDecisions(copy.record, copy.contractsDoc, copy.bundleCheckOk, copy.fpCatalog, copy.env);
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
    throw new Error('stale_on_disk_ap_g_m3_02_decisions_receipt_rerun_with_write');
  }
  const negatives = runNegativeControls(ctx);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-g-m3-02-decisions.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    git_check: {
      branch: ctx.env.branch,
      head_sha: ctx.env.head_sha,
      remote_head_sha: ctx.env.remote_head_sha,
      ancestry_verified: ctx.env.ancestry_ok,
    },
    selections: payload.m3_decision_selections,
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
