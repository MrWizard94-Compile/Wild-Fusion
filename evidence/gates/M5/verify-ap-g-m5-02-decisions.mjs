#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M5 Gate (G-M5 Slice 2 / AP-G-M5-02)
 * Verifies the locked M5 Architecture Decisions Record (D-01, D-17, D-33, D-37, D-41)
 * with strict contract-hash, authority, per-criterion weight, hard-gate-first eligibility,
 * weighted & normalized scoring parity against planning/adopted-decision-contracts.v1.0.json,
 * confirms AP-G-M5-01 integration receipt (SCHEMA_VALID), confirms M9 D-33 & M10 D-41
 * deferred rechecks remain explicitly open, confirms planning/ remains untouched,
 * and runs 8 genuine negative controls.
 *
 * Strictly read-only unless --write is explicitly passed.
 */
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const APGM5_01_SHA = '733687c973ba4df93432e60c9232acbf8db5bf95';
const APGM5_01_RECEIPT = 'evidence/gates/M5/ap-g-m5-01-integration-receipt.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';
const IF_REG_REL = 'architecture/interface-registry.v1.0.json';
const M6_MAP_REL = 'architecture/m6-path-ownership-map.v1.0.json';
const RECORD_REL = 'evidence/gates/M5/m5-architecture-decisions-record.v1.0.json';
const VERIFIER_REL = 'evidence/gates/M5/verify-ap-g-m5-02-decisions.mjs';
const OUT_REL = 'evidence/gates/M5/ap-g-m5-02-decisions-receipt.v1.0.json';

const EXPECTED_SELECTIONS = {
  'D-01': 'BEVY',
  'D-17': 'HYBRID',
  'D-33': 'TIER_SWEEP',
  'D-37': 'STANDALONE',
  'D-41': 'REFERENCE',
};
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

function assertApGM502(ctx) {
  const { apgm501Summary, decDoc, record, ifReg, m6Map, env } = ctx;
  if (!apgm501Summary || apgm501Summary.status !== 'independently_reviewed') {
    throw new Error('apgm5_01_not_independently_reviewed');
  }
  if (env.branch !== 'main' || !env.ancestry_ok) {
    throw new Error('git_ancestry_or_branch_invalid');
  }
  if (env.symlink_count !== 0 || env.target_dir_count !== 0) {
    throw new Error(`repo_hygiene_violation:symlinks=${env.symlink_count}:targets=${env.target_dir_count}`);
  }
  if (record.external_spend_usd !== 0 || record.public_release_authorized !== false || record.cap16_status !== 'blocked') {
    throw new Error('spend_or_release_boundary_violation');
  }
  if (record.mandatory_m5_cases?.['POT-06']?.verdict !== 'PASS' || record.mandatory_m5_cases?.['RC-R-112']?.verdict !== 'PASS' || record.mandatory_m5_cases?.['RC-R-112']?.m9_full_closure_open !== true) {
    throw new Error('mandatory_cases_invalid');
  }
  if ((ifReg.interfaces || []).length !== 10 || (m6Map.m6_work_packages || []).length !== 17) {
    throw new Error('interface_or_m6_map_incomplete');
  }

  const contractById = new Map((decDoc.decisions || []).map(d => [d.id, d]));
  const recById = new Map((record.locked_m5_decisions || []).map(d => [d.decision_id, d]));

  for (const [did, expectedSel] of Object.entries(EXPECTED_SELECTIONS)) {
    const contract = contractById.get(did);
    const entry = recById.get(did);
    if (!contract || !entry) throw new Error(`missing_decision_record:${did}`);
    if (entry.contract_hash_sha256 !== contract.contract_hash_sha256) {
      throw new Error(`contract_hash_mismatch:${did}`);
    }
    if (entry.authority !== contract.authority) {
      throw new Error(`authority_mismatch:${did}:got=${entry.authority}:want=${contract.authority}`);
    }

    // Strict per-criterion weights check against frozen contract
    const contractWeights = Object.fromEntries((contract.criteria || []).map(c => [c.id, c.weight]));
    if (JSON.stringify(Object.keys(entry.weights).sort()) !== JSON.stringify(Object.keys(contractWeights).sort())) {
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

    // Hard-gate-first eligibility, null-score check for disqualified, exact arithmetic & normalized score
    let bestEligible = null;
    for (const cand of entry.candidates || []) {
      const hgVals = Object.values(cand.hard_gates || {});
      if (hgVals.length === 0) throw new Error(`empty_hard_gates:${did}:${cand.family_id}`);
      const allPass = hgVals.every(v => v === true);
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
      throw new Error(`selected_family_mismatch:${did}:got=${entry.selected_family}:best=${bestEligible?.family_id}:want=${expectedSel}`);
    }
    for (const evPath of entry.evidence_anchors || []) {
      if (!fs.existsSync(path.join(ROOT, evPath))) {
        throw new Error(`missing_evidence_anchor:${did}:${evPath}`);
      }
    }
  }

  // Deferred M9 (D-33) & M10 (D-41) recheck obligations + 0 vendored CMSP (D-37)
  if (recById.get('D-33').m9_recheck_mandatory !== true) {
    throw new Error('d33_m9_recheck_must_remain_open');
  }
  if (recById.get('D-41').m10_tier_set_recheck_open !== true) {
    throw new Error('d41_m10_tier_set_recheck_must_remain_open');
  }
  if (recById.get('D-37').vendored_cmsp_files !== 0) {
    throw new Error('d37_vendored_cmsp_files_nonzero');
  }

  // Confirm frozen planning/adopted-decision-contracts.v1.0.json untouched (11 M5+ decisions unselected)
  for (const id of M5_PLUS_UNSELECTED) {
    const d = contractById.get(id);
    if (!d || d.value_accepted !== false || (d.selection && d.selection.value !== null)) {
      throw new Error(`planning_contract_mutated:${id}`);
    }
  }
}

function runNegativeControls(baseCtx) {
  const clone = (o) => JSON.parse(JSON.stringify(o));
  const tests = [
    {
      id: 'apgm5_01_unreviewed_rejected',
      mutate: (c) => { c.apgm501Summary.status = 'self_tested_candidate'; },
      expectPrefix: 'apgm5_01_not_independently_reviewed',
    },
    {
      id: 'contract_hash_drift_rejected',
      mutate: (c) => { c.record.locked_m5_decisions[0].contract_hash_sha256 = '0'.repeat(64); },
      expectPrefix: 'contract_hash_mismatch:D-01',
    },
    {
      id: 'per_criterion_weight_tamper_rejected',
      mutate: (c) => {
        c.record.locked_m5_decisions[0].weights.C01 = 40;
        c.record.locked_m5_decisions[0].weights.C02 = 20;
      },
      expectPrefix: 'criterion_weight_mismatch:D-01:C01',
    },
    {
      id: 'disqualified_unreal_selected_rejected',
      mutate: (c) => { c.record.locked_m5_decisions[0].selected_family = 'UNREAL'; },
      expectPrefix: 'selected_family_mismatch:D-01',
    },
    {
      id: 'normalized_score_tamper_rejected',
      mutate: (c) => { c.record.locked_m5_decisions[1].candidates[0].normalized_score_100 = 99.9; },
      expectPrefix: 'normalized_score_mismatch:D-17:HYBRID',
    },
    {
      id: 'premature_m9_d33_closure_rejected',
      mutate: (c) => { c.record.locked_m5_decisions[2].m9_recheck_mandatory = false; },
      expectPrefix: 'd33_m9_recheck_must_remain_open',
    },
    {
      id: 'premature_m10_d41_tier_set_closure_rejected',
      mutate: (c) => { c.record.locked_m5_decisions[4].m10_tier_set_recheck_open = false; },
      expectPrefix: 'd41_m10_tier_set_recheck_must_remain_open',
    },
    {
      id: 'premature_planning_file_mutation_rejected',
      mutate: (c) => {
        const d37 = c.decDoc.decisions.find(d => d.id === 'D-37');
        d37.value_accepted = true;
      },
      expectPrefix: 'planning_contract_mutated:D-37',
    },
  ];

  const cases = [];
  for (const t of tests) {
    const c = clone(baseCtx);
    t.mutate(c);
    let caught = null;
    try {
      assertApGM502(c);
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

  const apgm501Summary = validateSliceReceipt(readJson(APGM5_01_RECEIPT), { root: ROOT });
  const decDoc = readJson(DECISIONS_PATH);
  const record = readJson(RECORD_REL);
  const ifReg = readJson(IF_REG_REL);
  const m6Map = readJson(M6_MAP_REL);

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
    ancestry_ok: isAncestor(APGM5_01_SHA, headSha) && isAncestor(APGM5_01_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  const ctx = { apgm501Summary, decDoc, record, ifReg, m6Map, env };
  assertApGM502(ctx);
  const negControls = runNegativeControls(ctx);

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (writeMode ? null : existing?.independent_review?.reviewer_conversation_id || null);

  if (writeMode) {
    const trackedInputs = [
      APGM5_01_RECEIPT,
      DECISIONS_PATH,
      IF_REG_REL,
      M6_MAP_REL,
      RECORD_REL,
      VERIFIER_REL,
    ];
    const inputHashes = Object.fromEntries(trackedInputs.map(p => [p, sha256File(p)]));
    const receipt = {
      schema_version: '1.0',
      work_package: 'G-M5',
      slice_id: 'AP-G-M5-02',
      work_id: 'AP-G-M5-02-A',
      review_id: 'AP-G-M5-02-B',
      integration_id: 'AP-G-M5-02-C',
      status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      logical_write_set: ['evidence/gates/M5/'],
      review_write_set: ['evidence/architecture-planning/AP-G-M5-02/'],
      execution_baseline: APGM5_01_SHA,
      required_local_cases: [
        { id: 'POT-06', owner_wp: 'WP-501', verdict: 'PASS' },
        { id: 'RC-R-112', owner_wp: 'WP-503', phase_scope: 'M5_bounded_visual_plus_wp504_audio_PoT', m9_full_closure_open: true, verdict: 'PASS' },
      ],
      command_binding_protocol: {
        type: 'argv_no_shell_interpolation',
        pinned_execution_head: APGM5_01_SHA,
        adapter_path: VERIFIER_REL,
        tool_version: process.version,
        argv: ['node', VERIFIER_REL],
        cwd: 'Wild-Fusion',
        bounded_timeout_ms: 60000,
        input_hashes: inputHashes,
        expected_positive: 'AP-G-M5-01 SCHEMA_VALID, all 5 M5 decisions locked (D-01: BEVY 0.20.1, D-17: HYBRID, D-33: TIER_SWEEP/M5_REFERENCE_BUDGET_v1.0 w/ M9 open, D-37: STANDALONE, D-41: REFERENCE w/ M10 open) with contract-hash, authority, per-criterion weight & scoring parity, IF-01..IF-10 & M6 17-WP map locked, planning/ untouched, 8/8 negative controls',
        expected_negative: '8/8 injected negative controls rejected with exact semantic reason codes',
      },
      summary: {
        locked_m5_decisions: EXPECTED_SELECTIONS,
        m9_d33_recheck_open: true,
        m10_d41_tier_set_open: true,
        planning_contracts_untouched: true,
        negative_controls_passed: `${negControls.detected}/${negControls.total}`,
      },
      independent_review: finalReviewer
        ? {
            reviewer_conversation_id: finalReviewer,
            review_receipt_path: 'evidence/architecture-planning/AP-G-M5-02/review-receipt.v1.0.json',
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
    tool: 'verify-ap-g-m5-02-decisions.mjs',
    wrote_files: writeMode,
    status: 'PASS',
    on_disk_status: onDisk?.status || null,
    locked_m5_decisions: EXPECTED_SELECTIONS,
    m9_d33_recheck_open: true,
    m10_d41_tier_set_open: true,
    negative_controls: negControls,
  }, null, 2));
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch(err => { console.error(err); process.exit(1); });
}
