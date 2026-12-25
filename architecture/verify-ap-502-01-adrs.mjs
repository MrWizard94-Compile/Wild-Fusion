#!/usr/bin/env node
/**
 * Wild Fusion — Milestone `M5` / `WP-502` Slice 1 Verifier (`AP-502-01-A` / `AP-502-01-B`)
 * Validates `ACCEPT:WP-501` (`ddba24d2cf8edb7acea9257c47173fe466cfffa0`), recomputes every weighted score
 * in `architecture/architecture-adr-matrix.v1.0.json` enforcing hard-gates-first disqualification,
 * verifies exact contract SHA-256 parity against untouched `planning/adopted-decision-contracts.v1.0.json`,
 * validates `dependency-lock-and-invalidation-map.v1.0.json` ($0 spend, 0 GPL runtime crates, 0 vendored CMSP),
 * confirms all 11 M5+ decisions remain unselected in `planning/`, and executes 8/8 negative controls.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const WP501_SHA = 'ddba24d2cf8edb7acea9257c47173fe466cfffa0';
const WP501_ACC = 'prototypes/benchmarks/wp-501-completion-acceptance.v1.0.json';
const AP501_02_RECEIPT = 'prototypes/benchmarks/ap-501-02-envelope-receipt.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';

const ADR_REL = 'architecture/architecture-adr-matrix.v1.0.json';
const LOCK_REL = 'architecture/dependency-lock-and-invalidation-map.v1.0.json';
const VERIFIER_REL = 'architecture/verify-ap-502-01-adrs.mjs';
const OUT_REL = 'architecture/ap-502-01-adr-receipt.v1.0.json';

const EXPECTED_RECS = {
  'D-01': 'BEVY',
  'D-17': 'HYBRID',
  'D-33': 'TIER_SWEEP',
  'D-37': 'STANDALONE',
  'D-41': 'REFERENCE',
};

const UNSELECTED_DECISIONS = [
  ['D-01', 'M5'], ['D-17', 'M5'], ['D-33', 'M5/M9'], ['D-37', 'M5'], ['D-41', 'M5/M10'],
  ['D-15', 'M10'], ['D-25', 'M7'], ['D-20', 'M8'], ['D-21', 'M8'], ['D-32', 'M6+'], ['D-39', 'M11'],
];

const readJson = rel => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const readJsonIf = rel => (fs.existsSync(path.join(ROOT, rel)) ? readJson(rel) : null);
const sha256File = rel => createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');
const gitArgv = (args, cwd = ROOT) => execFileSync('git', args, { cwd, encoding: 'utf8', timeout: 15000 }).trim();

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

function assertAp50201(ctx) {
  const { wp501Acc, ap50102Summary, decDoc, adrDoc, lockDoc, env } = ctx;
  if (wp501Acc?.status !== 'accepted' || wp501Acc?.accept_wp_501?.status !== 'accepted') {
    throw new Error('wp501_not_accepted');
  }
  if (ap50102Summary?.status !== 'independently_reviewed') {
    throw new Error('ap501_02_not_reviewed');
  }
  if (env.branch !== 'main' || !env.ancestry_ok) {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  }
  if (env.symlink_count > 0 || env.target_dir_count > 0) {
    throw new Error('repo_hygiene_violation');
  }
  if (adrDoc.status !== 'candidate_adr_awaiting_G_M5_acceptance' || adrDoc.planning_contracts_untouched !== true) {
    throw new Error('adr_status_or_boundary_invalid');
  }
  if ((adrDoc.decisions || []).length !== 5) {
    throw new Error('adr_decision_count_mismatch');
  }

  for (const [did, expectedRec] of Object.entries(EXPECTED_RECS)) {
    const planDec = (decDoc.decisions || []).find(d => d.id === did);
    const adr = (adrDoc.decisions || []).find(d => d.decision_id === did);
    if (!planDec || !adr) throw new Error(`missing_decision:${did}`);
    if (adr.contract_hash_sha256 !== planDec.contract_hash_sha256) {
      throw new Error(`contract_hash_mismatch:${did}`);
    }
    if (adr.recommended_family !== expectedRec) {
      throw new Error(`unexpected_recommendation:${did}:${adr.recommended_family}`);
    }
    const weightSum = Object.values(adr.weights || {}).reduce((a, b) => a + b, 0);
    if (weightSum !== 100) throw new Error(`weights_not_100:${did}`);

    let bestScore = -1;
    let bestId = null;
    for (const c of adr.candidates || []) {
      const allPass = Object.values(c.hard_gates || {}).every(g => g.pass === true);
      if (c.eligible !== allPass) {
        throw new Error(`hard_gate_eligibility_violation:${did}:${c.family_id}`);
      }
      if (!c.eligible) {
        if (c.raw_weighted_score !== null || c.scores !== null) {
          throw new Error(`disqualified_candidate_scored:${did}:${c.family_id}`);
        }
        continue;
      }
      let calc = 0;
      for (const [cid, w] of Object.entries(adr.weights)) {
        const s = c.scores?.[cid];
        if (!Number.isInteger(s) || s < 0 || s > 5) throw new Error(`invalid_score:${did}:${c.family_id}:${cid}`);
        calc += s * w;
      }
      if (calc !== c.raw_weighted_score) {
        throw new Error(`weighted_score_mismatch:${did}:${c.family_id}:got=${c.raw_weighted_score}:calc=${calc}`);
      }
      if (calc > bestScore) {
        bestScore = calc;
        bestId = c.family_id;
      }
    }
    if (bestId !== adr.recommended_family) {
      throw new Error(`recommended_not_top_eligible:${did}:rec=${adr.recommended_family}:best=${bestId}`);
    }
  }

  // Verify hard-gate disqualifications explicitly enforced
  const d01Unreal = adrDoc.decisions.find(d => d.decision_id === 'D-01').candidates.find(c => c.family_id === 'UNREAL');
  const d37Full = adrDoc.decisions.find(d => d.decision_id === 'D-37').candidates.find(c => c.family_id === 'FULL');
  const d41Tier = adrDoc.decisions.find(d => d.decision_id === 'D-41').candidates.find(c => c.family_id === 'TIER_SET');
  if (d01Unreal?.eligible !== false || d37Full?.eligible !== false || d41Tier?.eligible !== false) {
    throw new Error('expected_hard_gate_disqualification_missing');
  }

  // Verify dependency lock & invalidation map
  if (
    lockDoc.license_and_spend_boundary?.external_spend_usd !== 0 ||
    lockDoc.license_and_spend_boundary?.gpl_or_copyleft_runtime_crates !== 0 ||
    lockDoc.external_reference_not_vendored?.vendored_files_count !== 0 ||
    (lockDoc.invalidation_map || []).length < 6
  ) {
    throw new Error('dependency_lock_or_invalidation_map_invalid');
  }

  for (const [did, gate] of UNSELECTED_DECISIONS) {
    const dec = (decDoc.decisions || []).find(x => x.id === did);
    if (!dec || dec.value_accepted !== false || dec.selection?.value !== null || dec.source_gate !== gate) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }
}

function runNegativeControls(ctx) {
  const clone = v => JSON.parse(JSON.stringify(v));
  const cases = [
    {
      id: 'wp501_unaccepted_rejected',
      fn: () => { const c = clone(ctx); c.wp501Acc.status = 'draft'; assertAp50201(c); },
      expect: 'wp501_not_accepted',
    },
    {
      id: 'contract_hash_drift_rejected',
      fn: () => { const c = clone(ctx); c.adrDoc.decisions[0].contract_hash_sha256 = '0000'; assertAp50201(c); },
      expect: 'contract_hash_mismatch:D-01',
    },
    {
      id: 'failed_hard_gate_promoted_rejected',
      fn: () => { const c = clone(ctx); c.adrDoc.decisions.find(d => d.decision_id === 'D-01').candidates.find(x => x.family_id === 'UNREAL').eligible = true; assertAp50201(c); },
      expect: 'hard_gate_eligibility_violation:D-01:UNREAL',
    },
    {
      id: 'disqualified_scored_rejected',
      fn: () => { const c = clone(ctx); c.adrDoc.decisions.find(d => d.decision_id === 'D-37').candidates.find(x => x.family_id === 'FULL').raw_weighted_score = 100; assertAp50201(c); },
      expect: 'disqualified_candidate_scored:D-37:FULL',
    },
    {
      id: 'weighted_arithmetic_tamper_rejected',
      fn: () => { const c = clone(ctx); c.adrDoc.decisions.find(d => d.decision_id === 'D-17').candidates.find(x => x.family_id === 'HYBRID').raw_weighted_score = 499; assertAp50201(c); },
      expect: 'weighted_score_mismatch:D-17:HYBRID:got=499:calc=480',
    },
    {
      id: 'gpl_runtime_dep_rejected',
      fn: () => { const c = clone(ctx); c.lockDoc.license_and_spend_boundary.gpl_or_copyleft_runtime_crates = 1; assertAp50201(c); },
      expect: 'dependency_lock_or_invalidation_map_invalid',
    },
    {
      id: 'vendored_cmsp_rejected',
      fn: () => { const c = clone(ctx); c.lockDoc.external_reference_not_vendored.vendored_files_count = 1; assertAp50201(c); },
      expect: 'dependency_lock_or_invalidation_map_invalid',
    },
    {
      id: 'premature_d37_lock_rejected',
      fn: () => { const c = clone(ctx); c.decDoc.decisions.find(x => x.id === 'D-37').value_accepted = true; assertAp50201(c); },
      expect: 'premature_decision_lock:D-37',
    },
  ];
  const results = [];
  for (const tc of cases) {
    let reason = null;
    try { tc.fn(); } catch (e) { reason = String(e.message || e); }
    if (reason !== tc.expect) throw new Error(`negative_control_mismatch:${tc.id}:got=${reason}:want=${tc.expect}`);
    results.push({ id: tc.id, detected: true, reason });
  }
  return { total: cases.length, detected: results.length, cases: results };
}

async function main() {
  const args = process.argv.slice(2);
  const writeMode = args.includes('--write');
  const revIdx = args.indexOf('--reviewer');
  const reviewer = revIdx >= 0 ? args[revIdx + 1] : null;

  const wp501Acc = readJson(WP501_ACC);
  const ap50102Summary = validateSliceReceipt(readJson(AP501_02_RECEIPT), { root: ROOT });
  const decDoc = readJson(DECISIONS_PATH);
  const adrDoc = readJson(ADR_REL);
  const lockDoc = readJson(LOCK_REL);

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
    ancestry_ok: isAncestor(WP501_SHA, headSha) && isAncestor(WP501_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  const ctx = { wp501Acc, ap50102Summary, decDoc, adrDoc, lockDoc, env };
  assertAp50201(ctx);
  const negControls = runNegativeControls(ctx);

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (writeMode ? null : existing?.independent_review?.reviewer_conversation_id || null);

  if (writeMode) {
    const trackedInputs = [WP501_ACC, AP501_02_RECEIPT, ADR_REL, LOCK_REL, VERIFIER_REL];
    const inputHashes = Object.fromEntries(trackedInputs.map(p => [p, sha256File(p)]));
    const receipt = {
      schema_version: '1.0',
      work_package: 'WP-502',
      slice_id: 'AP-502-01',
      work_id: 'AP-502-01-A',
      review_id: 'AP-502-01-B',
      integration_id: 'AP-502-01-C',
      status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      logical_write_set: ['architecture/'],
      review_write_set: ['evidence/architecture-planning/AP-502-01/'],
      execution_baseline: WP501_SHA,
      command_binding_protocol: {
        type: 'argv_no_shell_interpolation',
        pinned_execution_head: WP501_SHA,
        adapter_path: VERIFIER_REL,
        tool_version: process.version,
        argv: ['node', VERIFIER_REL],
        cwd: 'Wild-Fusion',
        bounded_timeout_ms: 60000,
        input_hashes: inputHashes,
        expected_positive: 'ACCEPT:WP-501 valid, all 5 M5 ADRs (D-01/D-17/D-33/D-37/D-41) contract-hash verified & hard-gate-first scored, dependency lock & invalidation map valid ($0 spend, 0 GPL, 0 vendored CMSP), 11 M5+ decisions unselected in planning/, 8/8 negative controls',
        expected_negative: '8/8 injected negative controls rejected with exact semantic reason codes',
      },
      summary: {
        recommendations_awaiting_gm5: EXPECTED_RECS,
        invalidation_triggers_count: lockDoc.invalidation_map.length,
        negative_controls_passed: `${negControls.detected}/${negControls.total}`,
      },
      independent_review: finalReviewer
        ? {
            reviewer_conversation_id: finalReviewer,
            review_receipt_path: 'evidence/architecture-planning/AP-502-01/review-receipt.v1.0.json',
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
    tool: 'verify-ap-502-01-adrs.mjs',
    wrote_files: writeMode,
    status: 'PASS',
    on_disk_status: onDisk?.status || null,
    git_check: { branch: env.branch, head_sha: env.head_sha, remote_head_sha: env.remote_head_sha, ancestry_verified: env.ancestry_ok },
    recommendations: EXPECTED_RECS,
    negative_controls: negControls,
  }, null, 2));
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch(err => { console.error(err); process.exit(1); });
}
