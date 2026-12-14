#!/usr/bin/env node
/**
 * Wild Fusion — PLAN-007 Adopted Verification Registry & Case Contracts Builder
 * Consolidates 41 test families (tests.v0.7.json), 126 verification cases
 * (97 existing + 29 direct from prefreeze-phase-case-bindings.v0.3.json),
 * 100% coverage of all 173 adopted requirements (R-001..R-173), 36 launch features,
 * 44 decisions, 12+2 inspector variant pairs, 2 earlier-owner reruns (M7-019/M8-009),
 * 2 foundation interface fixtures (POT-02/R-138, POT-FUEL-R-075), and
 * profile.high_risk / REL-001 deferred exclusion without inventing execution passes.
 */
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const OUT_PATH = path.join(ROOT, 'planning', 'adopted-verification-contracts.v1.0.json');

const readJson = rel => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const readJsonIf = rel => (fs.existsSync(path.join(ROOT, rel)) ? readJson(rel) : null);
const sha256File = rel => createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');

function buildRegistry({ write = false, reviewer = null } = {}) {
  const existingOut = readJsonIf('planning/adopted-verification-contracts.v1.0.json');
  const finalReviewer = reviewer || existingOut?.independent_review?.reviewer_conversation_id || null;

  const adoptedReqs = readJson('planning/adopted-requirements.v1.0.json').requirements;
  const testsV7 = readJson('planning/tests.v0.7.json').tests;
  const pcb = readJson('planning/prefreeze-phase-case-bindings.v0.3.json');
  const rs = readJson('planning/release-scope.v0.2.json');
  const decs = readJson('planning/decisions.v0.1.json').decisions;
  const wps = readJson('planning/work-packages.v0.1.json').packages;

  const validWpIds = new Set(wps.map(p => p.id));
  const reqById = new Map(adoptedReqs.map(r => [r.id, r]));

  // Augment cases with R-171..R-173 declared verification_cases and normalize all 126 cases
  const extraReqByCase = new Map();
  for (const r of adoptedReqs) {
    for (const cid of r.verification_cases || []) {
      if (!extraReqByCase.has(cid)) extraReqByCase.set(cid, new Set());
      extraReqByCase.get(cid).add(r.id);
    }
  }

  const normalizeCase = (c, sourceKind) => {
    if (c.owner_wp && !validWpIds.has(c.owner_wp)) throw new Error(`Invalid case owner_wp ${c.owner_wp} on ${c.id}`);
    if (!c.owner_wp && !c.planning_owner) throw new Error(`Case ${c.id} missing both owner_wp and planning_owner`);
    const reqSet = new Set(c.requirements || []);
    for (const rid of extraReqByCase.get(c.id) || []) reqSet.add(rid);
    return {
      ...c,
      source_kind: sourceKind,
      requirements: [...reqSet].sort(),
      families: c.families ? [...c.families] : [c.family],
      adopted_contract_status: 'adopted_prefreeze_unexecuted_case_contract',
      execution_status: 'not_executed_awaiting_frozen_milestone_gate',
    };
  };

  const cases = [
    ...pcb.existing_cases.map(c => normalizeCase(c, 'existing_97_canonical')),
    ...pcb.additional_direct_cases.map(c => normalizeCase(c, 'direct_29_clause_closure')),
  ];

  // Augment test families with R-171..R-173 declared test_families
  const extraReqByFamily = new Map();
  for (const r of adoptedReqs) {
    for (const tf of r.test_families || []) {
      if (!extraReqByFamily.has(tf)) extraReqByFamily.set(tf, new Set());
      extraReqByFamily.get(tf).add(r.id);
    }
  }

  const testFamilies = testsV7.map(t => {
    const reqSet = new Set(t.requirements || []);
    for (const rid of extraReqByFamily.get(t.id) || []) reqSet.add(rid);
    return {
      ...t,
      requirements: [...reqSet].sort(),
      adopted_status: 'adopted_prefreeze_test_family_contract',
      executed_for_game_runtime: false,
    };
  });

  // Check 100% coverage across requirements, launch features, and decisions
  const caseCoveredReqs = new Set();
  for (const c of cases) for (const rid of c.requirements) caseCoveredReqs.add(rid);
  const famCoveredReqs = new Set();
  const famCoveredFeatures = new Set();
  const famCoveredDecisions = new Set();
  for (const t of testFamilies) {
    for (const rid of t.requirements) famCoveredReqs.add(rid);
    for (const fid of t.features || []) famCoveredFeatures.add(fid);
    for (const did of t.decisions || []) famCoveredDecisions.add(did);
  }

  const launchFeatures = rs.features.filter(f => f.disposition !== 'deferred_candidate').map(f => f.id);
  const missingReqCases = adoptedReqs.filter(r => !caseCoveredReqs.has(r.id)).map(r => r.id);
  const missingReqFams = adoptedReqs.filter(r => !famCoveredReqs.has(r.id)).map(r => r.id);
  const missingFeats = launchFeatures.filter(fid => !famCoveredFeatures.has(fid));
  const missingDecs = decs.filter(d => !famCoveredDecisions.has(d.id)).map(d => d.id);

  if (missingReqCases.length || missingReqFams.length || missingFeats.length || missingDecs.length) {
    throw new Error(`Incomplete coverage: reqCases=${missingReqCases} reqFams=${missingReqFams} feats=${missingFeats} decs=${missingDecs}`);
  }

  const embeddedVariantsAll = rs.embedded_machine_variants.map(v => (typeof v === 'string' ? v : v.id));
  const boundVariantIds = new Set(pcb.inspector_variant_bindings.map(v => v.id));
  const baseControlVariants = embeddedVariantsAll.filter(id => !boundVariantIds.has(id));

  const payload = {
    schema_version: '1.0',
    gate: 'PLAN-007',
    work_id: 'PF-07-A',
    review_id: 'PF-07-B',
    status: finalReviewer ? 'accepted_prefreeze' : 'candidate_pending_PF_07_B_review',
    source_pins: {
      adopted_requirements_sha256: sha256File('planning/adopted-requirements.v1.0.json'),
      tests_v0_7_sha256: sha256File('planning/tests.v0.7.json'),
      prefreeze_phase_case_bindings_v0_3_sha256: sha256File('planning/prefreeze-phase-case-bindings.v0.3.json'),
      release_scope_v0_2_sha256: sha256File('planning/release-scope.v0.2.json'),
    },
    counts: {
      test_families: testFamilies.length,
      verification_cases_total: cases.length,
      existing_cases: pcb.existing_cases.length,
      additional_direct_cases: pcb.additional_direct_cases.length,
      adopted_requirements_covered: caseCoveredReqs.size,
      total_adopted_requirements: adoptedReqs.length,
      launch_features_covered: launchFeatures.length,
      decisions_covered: decs.length,
      inspector_variant_pair_bindings: pcb.inspector_variant_bindings.length,
      base_and_control_variants: baseControlVariants.length,
      total_embedded_variants: embeddedVariantsAll.length,
      earlier_owner_rerun_bindings: pcb.earlier_owner_rerun_bindings.length,
      foundation_fixture_bindings: pcb.foundation_fixture_bindings.length,
      provider_candidate_corrections: pcb.summary.provider_candidate_corrections,
    },
    test_families: testFamilies,
    cases,
    inspector_variants_12_plus_2: {
      m7_variant_pair_bindings: pcb.inspector_variant_bindings.map(v => ({
        ...v,
        upstream_draft_status: v.status,
        status: 'adopted_prefreeze_variant_contract_awaiting_m7_lease',
      })),
      base_and_control_variants: baseControlVariants,
      rule: 'Twelve M7 machine inspector variants bind to explicit logical_work_id / logical_review_id pairs without asset-parent transfer or lease overlap; two base/control variants remain with original owners.',
    },
    earlier_owner_rerun_bindings: pcb.earlier_owner_rerun_bindings.map(r => ({
      ...r,
      upstream_draft_status: r.status,
      status: 'adopted_prefreeze_rerun_contract_awaiting_owner_gate',
    })),
    foundation_fixture_bindings: pcb.foundation_fixture_bindings.map(f => ({
      ...f,
      upstream_draft_status: f.status,
      status: 'adopted_prefreeze_local_fixture_obligation',
    })),
    deferred_exclusion_binding: pcb.deferred_exclusion_binding,
    independent_review: {
      review_id: 'PF-07-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'accepted_prefreeze' : 'pending',
    },
    freeze_authorized: false,
  };

  if (write) {
    fs.writeFileSync(OUT_PATH, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, reqById, launchFeatures, decs };
}

function assertRegistry(reg, reqs, launchFeatures = [], decs = []) {
  if (reg.test_families.length !== 41) throw Error('test_family_count_mismatch');
  if (reg.cases.length !== 126) throw Error('case_count_mismatch');
  if (reg.freeze_authorized !== false) throw Error('false_freeze_authorized');
  if (reg.independent_review?.reviewer_conversation_id === reg.work_id) throw Error('reviewer_cannot_match_actor');
  const seenCaseIds = new Set();
  const caseReqs = new Set();
  for (const c of reg.cases) {
    if (seenCaseIds.has(c.id)) throw Error(`duplicate_case_id:${c.id}`);
    seenCaseIds.add(c.id);
    if (!c.owner_wp && !c.planning_owner) throw Error(`missing_case_owner:${c.id}`);
    if (c.execution_status === 'passed_in_runtime') throw Error(`premature_runtime_pass:${c.id}`);
    for (const rid of c.requirements) caseReqs.add(rid);
  }
  const famReqs = new Set();
  const famFeats = new Set();
  const famDecs = new Set();
  for (const t of reg.test_families) {
    if (t.executed_for_game_runtime !== false) throw Error(`premature_family_runtime_exec:${t.id}`);
    for (const rid of t.requirements || []) famReqs.add(rid);
    for (const fid of t.features || []) famFeats.add(fid);
    for (const did of t.decisions || []) famDecs.add(did);
  }
  for (const r of reqs) {
    if (!caseReqs.has(r.id)) throw Error(`uncovered_requirement_in_cases:${r.id}`);
    if (!famReqs.has(r.id)) throw Error(`uncovered_requirement_in_families:${r.id}`);
  }
  for (const fid of launchFeatures) {
    if (!famFeats.has(fid)) throw Error(`uncovered_launch_feature:${fid}`);
  }
  for (const d of decs) {
    if (!famDecs.has(d.id)) throw Error(`uncovered_decision:${d.id}`);
  }
  if (reg.inspector_variants_12_plus_2.m7_variant_pair_bindings.length !== 12 || reg.inspector_variants_12_plus_2.base_and_control_variants.length !== 2) {
    throw Error('inspector_variant_12_plus_2_mismatch');
  }
  if (reg.earlier_owner_rerun_bindings.length !== 2) throw Error('earlier_owner_rerun_count_mismatch');
  for (const r of reg.earlier_owner_rerun_bindings) {
    if (r.verdict !== null || r.actual_command !== null) throw Error(`premature_rerun_verdict:${r.id}`);
  }
  if (reg.foundation_fixture_bindings.length !== 2) throw Error('foundation_fixture_count_mismatch');
  for (const f of reg.foundation_fixture_bindings) {
    if (f.verdict !== null || f.proof_command !== null) throw Error(`premature_foundation_verdict:${f.id}`);
  }
  if (reg.deferred_exclusion_binding?.id !== 'profile.high_risk' || reg.deferred_exclusion_binding?.base_loader_exclusion?.case_id !== 'REL-001' || reg.deferred_exclusion_binding?.disposition !== 'deferred_candidate') {
    throw Error('deferred_high_risk_exclusion_broken');
  }
}

function runNegativeControls(payload, reqs, launchFeatures, decs) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const controls = [
    ['missing_test_family_rejected', (p) => { p.test_families.pop(); }],
    ['missing_verification_case_rejected', (p) => { p.cases.pop(); }],
    ['duplicate_case_id_rejected', (p) => { p.cases[1].id = p.cases[0].id; }],
    ['uncovered_r173_requirement_rejected', (p) => { for (const c of p.cases) c.requirements = c.requirements.filter(x => x !== 'R-173'); }],
    ['premature_runtime_pass_rejected', (p) => { p.cases[0].execution_status = 'passed_in_runtime'; }],
    ['missing_inspector_variant_pair_rejected', (p) => { p.inspector_variants_12_plus_2.m7_variant_pair_bindings.pop(); }],
    ['missing_earlier_owner_rerun_rejected', (p) => { p.earlier_owner_rerun_bindings.pop(); }],
    ['premature_rerun_verdict_rejected', (p) => { p.earlier_owner_rerun_bindings[0].verdict = 'PASS'; }],
    ['missing_foundation_fixture_rejected', (p) => { p.foundation_fixture_bindings.pop(); }],
    ['premature_foundation_verdict_rejected', (p) => { p.foundation_fixture_bindings[0].verdict = 'PASS'; }],
    ['broken_high_risk_rel001_exclusion_rejected', (p) => { p.deferred_exclusion_binding.base_loader_exclusion.case_id = 'NONE'; }],
    ['false_freeze_authorized_rejected', (p) => { p.freeze_authorized = true; }],
  ];
  return controls.map(([id, mut]) => {
    const c = clone(payload);
    mut(c);
    let detected = false;
    let reason = null;
    try {
      assertRegistry(c, reqs, launchFeatures, decs);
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
  if (reviewer && reviewer === 'PF-07-A') throw new Error('reviewer_cannot_match_actor_PF-07-A');
  const { payload, reqById, launchFeatures, decs } = buildRegistry({ write, reviewer });
  const target = fs.existsSync(OUT_PATH) ? readJson('planning/adopted-verification-contracts.v1.0.json') : payload;
  if (!write && fs.existsSync(OUT_PATH) && JSON.stringify(target) !== JSON.stringify(payload)) {
    throw new Error('stale_on_disk_adopted_verification_contracts_rerun_with_write');
  }
  const reqs = [...reqById.values()];
  assertRegistry(target, reqs, launchFeatures, decs);
  const negatives = runNegativeControls(target, reqs, launchFeatures, decs);
  const allOk = negatives.every(n => n.detected);
  console.log(JSON.stringify({
    tool: 'build-adopted-verification-registry.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    counts: target.counts,
    negative_controls: { total: negatives.length, detected: negatives.filter(n => n.detected).length, cases: negatives },
    freeze_authorized: false,
  }, null, 2));
  if (!allOk) process.exitCode = 1;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
