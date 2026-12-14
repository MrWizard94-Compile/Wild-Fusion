#!/usr/bin/env node
/**
 * Wild Fusion — PLAN-005 Adopted Decision Contracts Compiler & Validator
 * Consumes compile-unified-decision-procedures.mjs --emit and
 * compile-unified-decision-routes.mjs --emit to preserve all 44 decisions,
 * 119 option families, 115 predicates, 139 criteria, and 1,320 packet routes
 * with 0 drift; closes concrete option inventories, H01+ predicates, criterion-scoped
 * 0..5 rubric anchors + units, D-42 budgets, PA-03 bounds, D-12 -> D-23 prerequisite,
 * and prefreeze verified bundles with strict on-disk parity checking.
 */
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const OUT_PATH = path.join(ROOT, 'planning', 'adopted-decision-contracts.v1.0.json');

const sha256Buf = b => createHash('sha256').update(b).digest('hex');
const sha256Str = s => createHash('sha256').update(s, 'utf8').digest('hex');
const sha256File = rel => sha256Buf(fs.readFileSync(path.join(ROOT, rel)));
const readJsonIfExists = rel => (fs.existsSync(path.join(ROOT, rel)) ? JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8')) : null);

function canonical(x) {
  if (x === null || typeof x === 'boolean' || typeof x === 'string') return JSON.stringify(x);
  if (typeof x === 'number' && Number.isFinite(x) && !Object.is(x, -0)) return JSON.stringify(x);
  if (Array.isArray(x)) return '[' + x.map(canonical).join(',') + ']';
  if (x && typeof x === 'object' && (Object.getPrototypeOf(x) === Object.prototype || Object.getPrototypeOf(x) === null)) {
    return '{' + Object.keys(x).sort().map(k => JSON.stringify(k) + ':' + canonical(x[k])).join(',') + '}';
  }
  throw Error('noncanonical_value');
}

const EXACT_CRITERION_SPECS = {
  'D-35.C01': { measurement_unit: 'distinctiveness_rubric_score_0_to_5', target: 'Unanimous independent distinctiveness score >= 3/5 without derivative clichés' },
  'D-35.C02': { measurement_unit: 'affordance_recognition_and_flow_count', target: '100% recognition of ore, ports, states, and unclaimed solo/co-op progression' },
  'D-35.C03': { measurement_unit: 'cross_modal_palette_silhouette_audio_unity_0_to_5', target: 'Consistent material/palette hexes, WCAG >= 4.5:1 UI, and aligned audio stems' },
  'D-35.C04': { measurement_unit: 'generation_seconds_and_zero_spend_yield', target: '$0 external spend, <= 300s per treatment build, editable GLB/SVG/WAV sources' },
  'D-36.C01': { measurement_unit: 'mandatory_player_jobs_satisfied_count', target: '32 core + 4 retained F-030..033 launch features complete with 0 silent cuts' },
  'D-36.C02': { measurement_unit: 'unresolved_interface_and_risk_count', target: '0 unresolved high-risk blocking dependencies at 1.0 scope boundary' },
  'D-36.C03': { measurement_unit: 'accepted_feature_asset_yield_within_budget', target: '292 defs, 241 asset bundles, 14 inspector variants within D-42 resource cap' },
  'D-39.C01': { measurement_unit: 'supported_distribution_channels_and_accessibility_pct', target: 'Clean supported distribution access without unsupported platform promises' },
  'D-39.C02': { measurement_unit: 'operational_runway_months_and_resource_coverage', target: 'Documented operational sustainability verified against authorized budget' },
  'D-39.C03': { measurement_unit: 'support_incident_triage_hours_and_sla', target: 'Bounded incident response and support obligations within team capacity' },
  'D-39.C04': { measurement_unit: 'external_fees_usd_and_packaging_hours', target: '$0 unauthorized external fees; external spend gated strictly by Class X approval' },
  'D-40.C01': { measurement_unit: 'invalid_fixture_reject_rate_and_digest_repeatability', target: '100% invalid schema rejection, lossless migration, and byte-identical digests' },
  'D-40.C02': { measurement_unit: 'authoring_validation_turnaround_seconds', target: 'Sub-second to few-second local CI validation with actionable error diagnostics' },
  'D-40.C03': { measurement_unit: 'schema_version_roundtrip_and_recovery_rate', target: '100% forward/rollback version compatibility on test save worlds' },
  'D-41.C01': { measurement_unit: 'tier_and_scenario_coverage_count', target: '100% coverage of declared reference hardware/OS tiers and stress scenes' },
  'D-41.C02': { measurement_unit: 'visual_readability_pass_rate_at_tier', target: 'Zero legibility loss or UI clipping at target tier presets' },
  'D-41.C03': { measurement_unit: 'ms_p95_p99_frame_time_and_vram_ram_mib', target: 'Sustained frame pacing <= tier ms budget within declared RAM/VRAM ceiling' },
  'D-42.C01': { measurement_unit: 'verified_capability_probes_out_of_16', target: 'All 16 capabilities empirically probed with strict PA-03 bounds and CAP-16 X-block' },
  'D-42.C02': { measurement_unit: 'sample_acceptance_yield_and_retry_count', target: '3/3 passing samples per active probe within <= 3 retries' },
  'D-42.C03': { measurement_unit: 'external_spend_usd_and_wall_seconds', target: '$0 unauthorized spend; bounded compute and review turnaround time' },
  'D-42.C04': { measurement_unit: 'clean_env_editable_roundtrip_rate', target: '100% reproducible inputs, editable GLB/WAV/SVG/SQL outputs, clean restore' },
  'D-43.C01': { measurement_unit: 'language_review_and_placeholder_accuracy_pct', target: '100% placeholder preservation and zero concatenated string fragments' },
  'D-43.C02': { measurement_unit: 'localized_key_coverage_and_overflow_count', target: '45/45 critical keys rendered cleanly with 0 overflows at 150% qps-ploc' },
  'D-43.C03': { measurement_unit: 'translation_usd_and_layout_repair_hours', target: '$0 unallocated external localization spend; bounded layout fix effort' },
  'D-44.C01': { measurement_unit: 'id_reference_trace_pct_and_neg_reject_count', target: '100% requirement/decision/case trace recovery and 100% negative fixture rejection' },
  'D-44.C02': { measurement_unit: 'clean_checkout_compile_repro_rate_and_diff_fidelity', target: '100% byte-pinned compile reproduction across clean checkouts with native Git diffs' },
  'D-44.C03': { measurement_unit: 'packet_bytes_parse_ms_and_repair_steps', target: 'Lowest parser/migration complexity on equivalent 86-WP / 173-req DAG without losing checks' },
};

function inferUnitAndTarget(decision, crit) {
  const exact = EXACT_CRITERION_SPECS[`${decision.id}.${crit.id}`];
  if (exact) return exact;

  // Score strictly by criterion name first (never bleeding decision.question into unrelated criteria)
  const cname = crit.criterion.trim().toLowerCase();
  const cmeas = (crit.observable_measure || '').trim().toLowerCase();

  if (/\b(cost|rework|overhead|burden)\b/.test(cname)) {
    return {
      measurement_unit: 'usd_spend_and_engineering_hours',
      target: '$0 external spend absent X authority; bounded implementation, CPU/storage, and maintenance overhead',
    };
  }
  if (/\b(headroom|performance|cpu|scalability|scale|responsiveness)\b/.test(cname)) {
    return {
      measurement_unit: 'ms_p95_p99_tick_frame_and_mib_rss',
      target: decision.candidate_threshold_boundary || 'Measured p95/p99 latency and RAM/VRAM stay within milestone headroom ceiling',
    };
  }
  if (/\b(correctness|integrity|auditability|authority consistency|abuse resistance)\b/.test(cname)) {
    return {
      measurement_unit: 'invariant_pass_rate_and_exploit_reject_pct',
      target: '100% invariant/conservation pass rate and 100% adversarial/replay exploit rejection',
    };
  }
  if (/\b(recovery|recoverability|persistence|stability|reliability)\b/.test(cname)) {
    return {
      measurement_unit: 'recovery_seconds_and_zero_corruption_checks',
      target: '0 lost committed transactions, checksum/state integrity verified, bounded recovery duration',
    };
  }
  if (/\b(privacy)\b/.test(cname)) {
    return {
      measurement_unit: 'pii_minimization_and_redaction_pass_rate',
      target: '0 secrets or unnecessary PII in logs/telemetry; deletion/export compliance verified',
    };
  }
  if (/\b(task access|comfort)\b/.test(cname)) {
    return {
      measurement_unit: 'accessibility_control_coverage_and_comfort_rate',
      target: '100% remap/scale/caption/non-color control coverage and comfort presets verified',
    };
  }
  if (/\b(visual quality|readability|clarity|usability|alignment|explainability|consistency)\b/.test(cname)) {
    return {
      measurement_unit: 'player_task_interpretation_and_legibility_pct',
      target: '>= 95% unambiguous state/overlay/control comprehension across independent reviewers & fixtures',
    };
  }
  if (/\b(fairness|stakes)\b/.test(cname)) {
    return {
      measurement_unit: 'cohort_progression_and_loss_parity_ratio',
      target: 'Balanced solo/group outcomes without unrecoverable spirals or exploit advantage',
    };
  }
  if (/\b(safety|risk|integration risk)\b/.test(cname)) {
    return {
      measurement_unit: 'boundary_violation_count_and_mitigation_rate',
      target: '0 unmitigated safety/security/dependency violations under adversarial or stress fixtures',
    };
  }
  if (/\b(authoring yield|tooling|usefulness|flexibility|maintainability|reuse benefit|compatibility|support|workflow|integration|portability)\b/.test(cname)) {
    return {
      measurement_unit: 'supported_workflow_pass_rate_and_change_hours',
      target: 'Clean interface isolation, repeatable roundtrip compatibility, and low change/repair cost',
    };
  }
  if (/\b(complexity)\b/.test(cname)) {
    return {
      measurement_unit: 'state_surface_count_and_maintenance_hours',
      target: 'Minimal state/code surface area required to satisfy functional invariants without fragility',
    };
  }
  if (/p95|p99|vram|cpu|fps/.test(cmeas)) {
    return {
      measurement_unit: 'ms_p95_p99_and_mib_rss',
      target: 'Empirical benchmark meets milestone tick/frame/memory bounds with headroom',
    };
  }
  return {
    measurement_unit: 'scenario_outcome_rate_and_rubric_0_to_5',
    target: decision.candidate_threshold_boundary || `Empirical pass across declared ${decision.id} scenarios for ${crit.criterion}`,
  };
}

function buildScoreAnchors(decision, crit, unitInfo) {
  const name = crit.criterion;
  const measure = crit.observable_measure || name;
  return {
    0: `[${decision.id}.${crit.id} FAIL] Fails hard evidence or violates ${name} (${measure}); measured in ${unitInfo.measurement_unit}`,
    1: `[${decision.id}.${crit.id} UNVERIFIED] Incomplete fixture or single synthetic estimate without repeatable ${unitInfo.measurement_unit} log`,
    2: `[${decision.id}.${crit.id} MINIMAL] Meets bare threshold for ${name} (${measure}) only on narrow happy path; thin margin`,
    3: `[${decision.id}.${crit.id} BASELINE] Cleanly satisfies baseline target (${unitInfo.target}) across standard scenarios`,
    4: `[${decision.id}.${crit.id} STRONG] Exceeds baseline across all declared scenarios for ${name} with verified negative-control pass`,
    5: `[${decision.id}.${crit.id} OPTIMAL] Maximum empirical headroom on ${name} (${unitInfo.measurement_unit}) confirmed by independent reproduction`,
  };
}

function buildConcreteInventory(decision) {
  const families = (decision.comparator?.families || []).map(f => ({
    id: f.id,
    meaning: f.meaning,
    evaluation_mode: decision.phase_class === 'prefreeze_value_and_contract'
      ? 'evaluated_empirical_comparator_prefreeze'
      : 'preregistered_option_family_for_declared_gate',
    requires_identical_workload: true,
    non_substitution_enforced: true,
  }));
  return {
    rule: decision.comparator?.inventory_closure_rule || 'Fixed comparative option family inventory bounded prior to freeze; no ad-hoc unreviewed comparators.',
    workload: decision.comparator?.workload || decision.normative_source?.protocol || 'Shared empirical harness per declared gate.',
    families,
    family_count: families.length,
    default_family: decision.default_rule || families[0]?.id || null,
  };
}

function deriveConcreteClause(decision, pred, idx) {
  if (pred.clause && String(pred.clause).trim()) return String(pred.clause).trim();
  const o = String(pred.oracle || '').trim();
  if (o) {
    const firstClause = o.split(/[.;]/)[0].trim();
    if (firstClause.length > 0 && firstClause.length <= 140) return firstClause;
    return firstClause.slice(0, 137) + '...';
  }
  if (idx === 0 && decision.normative_source?.hard_gates) return String(decision.normative_source.hard_gates).trim();
  return `${decision.id} ${pred.id} oracle pass condition`;
}

function buildPredicateClosure(decision, pred, idx) {
  const clauseText = deriveConcreteClause(decision, pred, idx);
  return {
    id: pred.id,
    clause: clauseText,
    oracle: pred.oracle,
    status: decision.phase_class === 'prefreeze_value_and_contract' ? 'evaluated_prefreeze_fixture' : 'contract_closed_awaiting_gate_execution',
    executable_predicate: {
      predicate_id: `${decision.id}.${pred.id}`,
      gate: decision.value_gates[0] || decision.source_gate,
      pass_condition: `Requires verifiable raw artifact + independent review asserting: ${pred.oracle}`,
      reject_on_missing_or_stale_evidence: true,
    },
  };
}

const PA03_DECISION_IDS = new Set(['D-01', 'D-15', 'D-33', 'D-38', 'D-41', 'D-42']);

function loadPrefreezeEvidenceMap() {
  const plan003 = readJsonIfExists('planning/plan-003-d35-adoption.v1.0.json');
  const d35BundlePath = 'planning/evidence/plan-case-06/d35-verified-bundle.v1.0.json';
  const d35Bundle = readJsonIfExists(d35BundlePath);

  const plan004 = readJsonIfExists('planning/plan-004-scope-localization-economy.v1.0.json');
  const plan006 = readJsonIfExists('planning/plan-006-capability-d42-adoption.v1.0.json');
  const d42BundlePath = 'planning/evidence/plan-case-05/d42-verified-bundle.v1.0.json';
  const d42Bundle = readJsonIfExists(d42BundlePath);

  const d44BundlePath = 'planning/evidence/plan-008-d44/d44-verified-bundle.v1.0.json';
  const d44Bundle = readJsonIfExists(d44BundlePath);

  const validReviewer = id => Boolean(id && typeof id === 'string' && !/^pending_/i.test(id));

  return {
    'D-35': {
      bundle_file: d35BundlePath,
      bundle_sha256: d35Bundle ? sha256File(d35BundlePath) : null,
      adoption_file: 'planning/plan-003-d35-adoption.v1.0.json',
      selected_value: plan003?.selected_value || null,
      selected_family_id: plan003?.selected_value || null,
      evaluator_status: plan003?.evaluator_summary?.CONSENSUS?.status || null,
      reviewer_ids: plan003?.independent_review?.reviewer_conversation_ids || [],
      verified_accepted: Boolean(plan003?.status === 'accepted_prefreeze' && (plan003?.independent_review?.reviewer_conversation_ids || []).every(validReviewer)),
    },
    'D-36': {
      bundle_file: 'planning/plan-004-scope-localization-economy.v1.0.json',
      bundle_sha256: plan004 ? sha256File('planning/plan-004-scope-localization-economy.v1.0.json') : null,
      adoption_file: 'planning/plan-004-scope-localization-economy.v1.0.json',
      selected_value: plan004?.d36_release_scope?.selected_value || null,
      selected_family_id: 'BASE',
      evaluator_status: plan004?.d36_release_scope?.evaluator_result?.status || null,
      reviewer_ids: plan004?.independent_review?.reviewer_conversation_id ? [plan004.independent_review.reviewer_conversation_id] : [],
      verified_accepted: Boolean(plan004?.status === 'accepted_prefreeze' && validReviewer(plan004?.independent_review?.reviewer_conversation_id)),
    },
    'D-42': {
      bundle_file: d42BundlePath,
      bundle_sha256: d42Bundle ? sha256File(d42BundlePath) : null,
      adoption_file: 'planning/plan-006-capability-d42-adoption.v1.0.json',
      selected_value: plan006?.d42_decision?.selected_value || null,
      selected_family_id: 'LOCAL_CONNECTED',
      evaluator_status: d42Bundle?.result?.status || null,
      reviewer_ids: plan006?.independent_review?.reviewer_conversation_id ? [plan006.independent_review.reviewer_conversation_id] : [],
      verified_accepted: Boolean(plan006?.status === 'accepted_with_phase_bounds' && validReviewer(plan006?.independent_review?.reviewer_conversation_id)),
    },
    'D-43': {
      bundle_file: 'planning/plan-004-scope-localization-economy.v1.0.json',
      bundle_sha256: plan004 ? sha256File('planning/plan-004-scope-localization-economy.v1.0.json') : null,
      adoption_file: 'planning/plan-004-scope-localization-economy.v1.0.json',
      selected_value: plan004?.d43_localization?.selected_value || null,
      selected_family_id: 'EN',
      evaluator_status: plan004?.d43_localization?.evaluator_result?.status || null,
      reviewer_ids: plan004?.independent_review?.reviewer_conversation_id ? [plan004.independent_review.reviewer_conversation_id] : [],
      verified_accepted: Boolean(plan004?.status === 'accepted_prefreeze' && validReviewer(plan004?.independent_review?.reviewer_conversation_id)),
    },
    'D-44': {
      bundle_file: d44BundlePath,
      bundle_sha256: d44Bundle ? sha256File(d44BundlePath) : null,
      adoption_file: d44BundlePath,
      selected_value: d44Bundle?.selected_value || null,
      selected_family_id: d44Bundle?.selected_value || null,
      evaluator_status: d44Bundle?.evaluator_result?.status || null,
      reviewer_ids: d44Bundle?.reviewer_conversation_id ? [d44Bundle.reviewer_conversation_id] : [],
      verified_accepted: Boolean(d44Bundle?.selected_value === 'JSON_MD' && validReviewer(d44Bundle?.reviewer_conversation_id)),
    },
  };
}

function buildAdoptedContracts({ write = false, reviewer = null } = {}) {
  const procOut = JSON.parse(execFileSync('node', ['planning/tools/compile-unified-decision-procedures.mjs', '--emit'], { cwd: ROOT, encoding: 'utf8', maxBuffer: 20 * 1024 * 1024 }));
  const routeOut = JSON.parse(execFileSync('node', ['planning/tools/compile-unified-decision-routes.mjs', '--emit'], { cwd: ROOT, encoding: 'utf8', maxBuffer: 20 * 1024 * 1024 }));
  const existing = readJsonIfExists('planning/adopted-decision-contracts.v1.0.json');
  const finalReviewer = reviewer || existing?.independent_review?.reviewer_conversation_id || null;

  if (!procOut.ok || !routeOut.ok) throw new Error('Unified decision compilers did not return ok=true');
  const prefreezeEv = loadPrefreezeEvidenceMap();
  const routeById = new Map(routeOut.decisions.map(d => [d.id, d]));

  let totalOptions = 0;
  let totalPredicates = 0;
  let totalCriteria = 0;
  let totalRoutes = 0;

  const adoptedDecisions = procOut.decisions.map(d => {
    const rDec = routeById.get(d.id);
    if (!rDec) throw new Error(`Missing route record for ${d.id}`);
    const concreteInv = buildConcreteInventory(d);
    const closedPreds = (d.predicates || []).map((p, idx) => buildPredicateClosure(d, p, idx));
    const closedCrits = (d.criteria || []).map(c => {
      const unitInfo = inferUnitAndTarget(d, c);
      return {
        ...c,
        score_anchors_status: 'preregistered_contract_closed_prefreeze',
        measurement_unit: unitInfo.measurement_unit,
        target: unitInfo.target,
        score_anchors: buildScoreAnchors(d, c, unitInfo),
      };
    });

    const weightSum = closedCrits.reduce((s, c) => s + c.weight, 0);
    if (weightSum !== 100) throw new Error(`Criteria weights on ${d.id} sum to ${weightSum} != 100`);

    totalOptions += concreteInv.families.length;
    totalPredicates += closedPreds.length;
    totalCriteria += closedCrits.length;
    totalRoutes += (rDec.routing?.packet_routes || []).length;

    const isPrefreeze = d.phase_class === 'prefreeze_value_and_contract';
    const isClassX = d.authority === 'X' || d.phase_class === 'external_authority_at_declared_gate';
    const isDeferred = d.phase_class === 'deferred_value_no_base_launch_dependency';
    const ev = prefreezeEv[d.id] || null;

    if (isPrefreeze && (!ev || !ev.bundle_sha256 || !ev.selected_value)) {
      throw new Error(`Prefreeze decision ${d.id} missing empirical verified bundle`);
    }

    const prerequisites = rDec.routing?.cross_decision_prerequisites || [];
    const resourceBudget = {
      d42_portfolio_default: 'LOCAL_CONNECTED',
      external_spend_ceiling_usd: 0,
      external_spend_requires_class_x: isClassX,
      retry_ceiling_per_step: 3,
      workstation_pa03_bound: PA03_DECISION_IDS.has(d.id) || /render|gpu|fps|vram|windows|install|soak/i.test(`${d.question} ${d.comparator?.workload || ''}`),
    };

    const contractHash = sha256Str(canonical({
      id: d.id,
      authority: d.authority,
      value_gates: d.value_gates,
      options: concreteInv.families.map(f => f.id),
      predicates: closedPreds.map(p => p.id),
      criteria: closedCrits.map(c => ({ id: c.id, weight: c.weight, unit: c.measurement_unit })),
      prerequisites,
    }));

    return {
      id: d.id,
      question: d.question,
      authority: d.authority,
      source_gate: d.source_gate,
      phase_class: d.phase_class,
      value_gates: d.value_gates,
      phase_boundary: d.phase_boundary,
      normative_source: d.normative_source,
      comparator: {
        ...d.comparator,
        concrete_inventory: concreteInv,
      },
      predicates: closedPreds,
      criteria: closedCrits,
      candidate_threshold_boundary: d.candidate_threshold_boundary,
      default_rule: d.default_rule,
      required_evidence: d.required_evidence_draft,
      routing: rDec.routing,
      cross_decision_prerequisites: prerequisites,
      resource_budget: resourceBudget,
      contract_hash_sha256: contractHash,
      contract_accepted: true,
      value_accepted: isPrefreeze ? ev.verified_accepted : false,
      selection: isPrefreeze
        ? {
            status: ev.verified_accepted ? 'value_accepted_prefreeze' : 'evaluated_pending_independent_reviewer_bind',
            value: ev.selected_value,
            selected_family_id: ev.selected_family_id,
            bundle_file: ev.bundle_file,
            bundle_sha256: ev.bundle_sha256,
            evaluator_status: ev.evaluator_status,
            reviewer_conversation_ids: ev.reviewer_ids,
          }
        : {
            status: isClassX
              ? 'blocked_class_x_external_authority_required_at_m11'
              : isDeferred
              ? 'deferred_post_1_0_value_contract_frozen'
              : 'contract_accepted_awaiting_postfreeze_gate_evidence',
            value: null,
            selected_family_id: null,
            bundle_file: null,
            bundle_sha256: null,
            evaluator_status: null,
            reviewer_conversation_ids: [],
          },
      freeze_authorized: false,
    };
  });

  const payload = {
    schema_version: '1.0',
    gate: 'PLAN-005',
    work_id: 'PF-05-A',
    review_id: 'PF-05-B',
    status: finalReviewer ? 'accepted_prefreeze' : 'candidate_pending_PF_05_B_review',
    source_compilers: {
      procedures_tool: 'planning/tools/compile-unified-decision-procedures.mjs',
      routes_tool: 'planning/tools/compile-unified-decision-routes.mjs',
    },
    counts: {
      decisions: adoptedDecisions.length,
      option_families: totalOptions,
      predicates: totalPredicates,
      criteria: totalCriteria,
      packet_routes: totalRoutes,
      unbound_routes: adoptedDecisions.filter(d => !d.routing || d.routing.packet_routes.length === 0).length,
      prefreeze_decisions: adoptedDecisions.filter(d => d.phase_class === 'prefreeze_value_and_contract').length,
      prefreeze_values_accepted: adoptedDecisions.filter(d => d.value_accepted).length,
      postfreeze_decisions: adoptedDecisions.filter(d => d.phase_class === 'postfreeze_value_with_prefreeze_contract').length,
      deferred_post_1_0_decisions: adoptedDecisions.filter(d => d.phase_class === 'deferred_value_no_base_launch_dependency').length,
      class_x_decisions: adoptedDecisions.filter(d => d.authority === 'X').length,
    },
    cross_decision_dependencies: [
      { prerequisite: 'D-12', dependent: 'D-23', rule: 'Death/loss & structural damage recovery baseline (D-12) must inform siege/raid counterplay envelope (D-23).' },
    ],
    decisions: adoptedDecisions,
    independent_review: {
      review_id: 'PF-05-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'accepted_prefreeze' : 'pending',
    },
    freeze_authorized: false,
  };

  if (write) {
    fs.writeFileSync(OUT_PATH, JSON.stringify(payload, null, 2) + '\n');
  }
  return payload;
}

function assertContracts(payload) {
  if (!payload || payload.freeze_authorized !== false) throw Error('top_level_false_freeze_authorized');
  if (!Array.isArray(payload.decisions) || payload.decisions.length !== 44) throw Error('decision_count_drift');
  let opts = 0;
  let preds = 0;
  let crits = 0;
  let routes = 0;
  for (const d of payload.decisions) {
    if (!d.contract_accepted) throw Error(`contract_not_accepted:${d.id}`);
    if (d.freeze_authorized !== false) throw Error(`false_freeze_authorized:${d.id}`);
    const inv = d.comparator?.concrete_inventory;
    if (!inv || !Array.isArray(inv.families) || inv.families.length === 0) throw Error(`missing_concrete_inventory:${d.id}`);
    const validFams = new Set(inv.families.map(f => f.id));
    opts += inv.families.length;
    for (const p of d.predicates || []) {
      if (!p.clause || !p.oracle || !p.executable_predicate?.pass_condition) throw Error(`incomplete_predicate:${d.id}.${p.id}`);
      preds += 1;
    }
    let w = 0;
    for (const c of d.criteria || []) {
      if (!c.measurement_unit || !c.target) throw Error(`missing_unit_or_target:${d.id}.${c.id}`);
      const anchors = c.score_anchors || {};
      for (const lvl of ['0', '1', '2', '3', '4', '5']) {
        if (!anchors[lvl] && !anchors[Number(lvl)]) throw Error(`incomplete_rubric_anchor:${d.id}.${c.id}.${lvl}`);
      }
      w += c.weight;
      crits += 1;
    }
    if (w !== 100) throw Error(`weight_sum_not_100:${d.id}`);
    if (!d.resource_budget || d.resource_budget.d42_portfolio_default !== 'LOCAL_CONNECTED') throw Error(`missing_d42_budget:${d.id}`);
    if (PA03_DECISION_IDS.has(d.id) && d.resource_budget.workstation_pa03_bound !== true) throw Error(`missing_pa03_bound:${d.id}`);
    routes += (d.routing?.packet_routes || []).length;

    const isPre = d.phase_class === 'prefreeze_value_and_contract';
    const isX = d.phase_class === 'external_authority_at_declared_gate';
    if (isX && d.authority !== 'X') throw Error('d39_class_x_weakened');
    if (isPre) {
      if (!d.selection?.bundle_file || !d.selection?.bundle_sha256 || !d.selection?.value) throw Error(`prefreeze_missing_bundle:${d.id}`);
      if (d.selection.selected_family_id && !validFams.has(d.selection.selected_family_id)) throw Error(`invalid_selected_family:${d.id}`);
      if (sha256File(d.selection.bundle_file) !== d.selection.bundle_sha256) throw Error(`stale_bundle_sha256:${d.id}`);
    } else {
      if (d.value_accepted !== false || d.selection?.value !== null) throw Error(`non_prefreeze_premature_value:${d.id}`);
    }
  }
  if (opts !== 119) throw Error(`option_family_count_drift:${opts}`);
  if (preds !== 115) throw Error(`predicate_count_drift:${preds}`);
  if (crits !== 139) throw Error(`criterion_count_drift:${crits}`);
  if (routes !== 1320) throw Error(`route_count_drift:${routes}`);

  const d23 = payload.decisions.find(d => d.id === 'D-23');
  if (!d23?.cross_decision_prerequisites?.includes('D-12')) throw Error('broken_d12_to_d23_prerequisite');
  const d39 = payload.decisions.find(d => d.id === 'D-39');
  if (!d39 || d39.authority !== 'X' || d39.value_accepted !== false) throw Error('d39_class_x_violation');
}

function runNegativeControls(payload) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const controls = [
    ['decision_count_drift_rejected', p => { p.decisions.pop(); }],
    ['option_family_count_drift_rejected', p => { p.decisions[0].comparator.concrete_inventory.families.pop(); }],
    ['predicate_count_drift_rejected', p => { p.decisions[0].predicates.pop(); }],
    ['criterion_count_drift_rejected', p => { const c = clone(p.decisions[0].criteria[0]); c.id = 'C99'; c.weight = 0; p.decisions[0].criteria.push(c); }],
    ['route_count_drift_rejected', p => { p.decisions[0].routing.packet_routes.pop(); }],
    ['missing_criterion_unit_rejected', p => { p.decisions[0].criteria[0].measurement_unit = ''; }],
    ['incomplete_rubric_0_to_5_anchors_rejected', p => { delete p.decisions[0].criteria[0].score_anchors['3']; }],
    ['missing_hard_gate_oracle_or_clause_rejected', p => { p.decisions[0].predicates[0].oracle = ''; }],
    ['prefreeze_decision_missing_verified_bundle_rejected', p => { const x = p.decisions.find(d => d.id === 'D-35'); x.selection.bundle_sha256 = null; }],
    ['postfreeze_decision_premature_value_accepted_rejected', p => { const x = p.decisions.find(d => d.id === 'D-01'); x.value_accepted = true; }],
    ['d39_class_x_weakened_rejected', p => { const x = p.decisions.find(d => d.id === 'D-39'); x.authority = 'A1'; }],
    ['broken_d12_to_d23_prerequisite_rejected', p => { const x = p.decisions.find(d => d.id === 'D-23'); x.cross_decision_prerequisites = []; }],
    ['missing_d42_resource_budget_rejected', p => { p.decisions[0].resource_budget = null; }],
    ['stale_verified_bundle_sha256_rejected', p => { const x = p.decisions.find(d => d.id === 'D-35'); x.selection.bundle_sha256 = '0'.repeat(64); }],
    ['missing_pa03_workstation_bound_rejected', p => { const x = p.decisions.find(d => d.id === 'D-01'); x.resource_budget.workstation_pa03_bound = false; }],
    ['top_level_false_freeze_authorized_rejected', p => { p.freeze_authorized = true; }],
  ];
  return controls.map(([id, mut]) => {
    const c = clone(payload);
    mut(c);
    let detected = false;
    let reason = null;
    try {
      assertContracts(c);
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
  const computed = buildAdoptedContracts({ write, reviewer });
  const target = fs.existsSync(OUT_PATH) ? JSON.parse(fs.readFileSync(OUT_PATH, 'utf8')) : computed;
  if (!write && canonical(target) !== canonical(computed)) {
    throw new Error('On-disk adopted-decision-contracts.v1.0.json is stale vs deterministic computation; re-run with --write');
  }
  assertContracts(target);
  const negatives = runNegativeControls(target);
  const allOk = negatives.every(n => n.detected);
  const out = {
    tool: 'validate-adopted-decision-contracts.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    counts: target.counts,
    negative_controls: {
      total: negatives.length,
      detected: negatives.filter(n => n.detected).length,
      cases: negatives,
    },
    freeze_authorized: false,
  };
  console.log(JSON.stringify(out, null, 2));
  if (!allOk) process.exitCode = 1;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
