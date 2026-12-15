#!/usr/bin/env node
/**
 * Wild Fusion — PLAN-010 Consolidated Freeze Packet & Readiness Verifier
 * Aggregates PLAN-001 through PLAN-009 receipts, verifies independent non-colliding
 * reviewer/agent IDs across all gates & dry-run trials, validates 5 prefreeze bound
 * decisions + 39 non-prefreeze contracts, scans repository for zero game runtime code,
 * preserves freeze.accepted=false / production_authorized=false until Director sign-off,
 * enforces strict read-only parity, and runs 12 negative mutation controls.
 */
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const OUT_PATH = path.join(ROOT, 'planning', 'plan-010-freeze-packet.v1.0.json');

const readJson = rel => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const readJsonIf = rel => (fs.existsSync(path.join(ROOT, rel)) ? readJson(rel) : null);
const sha256File = rel => createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');

const ALLOWED_ROOT_ENTRIES = new Set([
  '.git', '.gitattributes', '.github', '.gitignore',
  'AGENTS.md', 'README.md', 'docs', 'planning',
]);
const RUNTIME_CODE_EXTENSIONS = new Set([
  '.rs', '.gd', '.cpp', '.cc', '.cxx', '.c', '.h', '.hpp', '.cs', '.tscn', '.tres',
]);
const RUNTIME_MANIFEST_NAMES = new Set(['Cargo.toml', 'project.godot']);

function scanRepoForRuntimeCode(overrideEntries = null) {
  const rootEntries = overrideEntries?.rootEntries || fs.readdirSync(ROOT);
  const unexpectedRoot = rootEntries.filter(e => !ALLOWED_ROOT_ENTRIES.has(e));
  const codeFiles = [...(overrideEntries?.extraFiles || [])];

  const walk = relDir => {
    const full = path.join(ROOT, relDir);
    for (const ent of fs.readdirSync(full, { withFileTypes: true })) {
      const rel = relDir ? `${relDir}/${ent.name}` : ent.name;
      if (ent.name === '.git' || ent.name === 'node_modules') continue;
      if (ent.isDirectory()) {
        walk(rel);
      } else {
        const ext = path.extname(ent.name);
        if (RUNTIME_CODE_EXTENSIONS.has(ext) || RUNTIME_MANIFEST_NAMES.has(ent.name)) {
          codeFiles.push(rel);
        }
      }
    }
  };
  walk('');
  return { unexpected_root_entries: unexpectedRoot.sort(), runtime_code_files: codeFiles.sort() };
}

function buildPlan010({ write = false, reviewer = null } = {}) {
  const existingOut = readJsonIf('planning/plan-010-freeze-packet.v1.0.json');
  const finalReviewer = reviewer || existingOut?.independent_review?.reviewer_conversation_id || null;

  const gateDefs = [
    { gate: 'PLAN-001', file: 'planning/plan-001-governance-adoption.v1.0.json', doc: 'docs/163_PLAN_001_GOVERNANCE_RECONCILIATION_AND_TIMING_AMENDMENTS_v1.0.md', expected_status: 'accepted_prefreeze' },
    { gate: 'PLAN-002', file: 'planning/source-corpus-semantic-audit.v1.0.json', doc: 'docs/164_PLAN_002_NORMATIVE_SOURCE_AUDIT_AND_APPLICABILITY_ADOPTION_v1.0.md', expected_status: 'accepted_prefreeze' },
    { gate: 'PLAN-003', file: 'planning/plan-003-d35-adoption.v1.0.json', doc: 'docs/165_PLAN_003_CREATIVE_IDENTITY_AND_D35_DECISION_RECORD_v1.0.md', expected_status: 'accepted_prefreeze' },
    { gate: 'PLAN-004', file: 'planning/plan-004-scope-localization-economy.v1.0.json', doc: 'docs/166_PLAN_004_RELEASE_SCOPE_LOCALIZATION_AND_ECONOMY_RULES_v1.0.md', expected_status: 'accepted_prefreeze' },
    { gate: 'PLAN-005', file: 'planning/adopted-decision-contracts.v1.0.json', doc: 'docs/168_PLAN_005_DECISION_CONTRACTS_AND_D44_DECISION_RECORD_v1.0.md', expected_status: 'accepted_prefreeze' },
    { gate: 'PLAN-006', file: 'planning/plan-006-capability-d42-adoption.v1.0.json', doc: 'docs/167_PLAN_006_CAPABILITY_PROBES_AND_D42_DECISION_RECORD_v1.0.md', expected_status: 'accepted_with_phase_bounds' },
    { gate: 'PLAN-007', file: 'planning/adopted-verification-contracts.v1.0.json', doc: 'docs/169_PLAN_007_VERIFICATION_REGISTRY_AND_CASE_CONTRACTS_v1.0.md', expected_status: 'accepted_prefreeze' },
    { gate: 'PLAN-008', file: 'planning/adopted-execution-graph-and-m0-m1-entry.v1.0.json', doc: 'docs/170_PLAN_008_EXECUTABLE_DAG_AND_M0_M1_ENTRY_v1.0.md', expected_status: 'accepted_prefreeze' },
    { gate: 'PLAN-009', file: 'planning/plan-009-autonomy-trials.v1.0.json', doc: 'docs/171_PLAN_009_FRESH_AGENT_AUTONOMY_TRIALS_v1.0.md', expected_status: 'accepted_prefreeze' },
  ];

  const priorGates = gateDefs.map(g => {
    const j = readJson(g.file);
    const revIds = j.independent_review?.reviewer_conversation_ids
      ? [...j.independent_review.reviewer_conversation_ids]
      : [j.independent_review?.reviewer_conversation_id];
    return {
      gate: g.gate,
      artifact: g.file,
      artifact_sha256: sha256File(g.file),
      doc: g.doc,
      expected_status: g.expected_status,
      actual_status: j.status,
      freeze_authorized: j.freeze_authorized,
      reviewer_conversation_ids: revIds.filter(Boolean),
    };
  });

  const decDoc = readJson('planning/adopted-decision-contracts.v1.0.json');
  const reqDoc = readJson('planning/adopted-requirements.v1.0.json');
  const verDoc = readJson('planning/adopted-verification-contracts.v1.0.json');
  const dagDoc = readJson('planning/adopted-execution-graph-and-m0-m1-entry.v1.0.json');
  const g06 = readJson('planning/plan-006-capability-d42-adoption.v1.0.json');
  const g09 = readJson('planning/plan-009-autonomy-trials.v1.0.json');

  const prefreezeDecisions = decDoc.decisions
    .filter(d => d.phase_class === 'prefreeze_value_and_contract')
    .map(d => ({
      id: d.id,
      question: d.question,
      selected_value: d.selection?.value ?? d.selection?.selected_family_id ?? null,
      value_accepted: d.value_accepted,
      contract_accepted: d.contract_accepted,
      bundle_file: d.selection?.bundle_file || null,
      verified_bundle_sha256: d.selection?.bundle_sha256 || null,
    }));

  const runtimeScan = scanRepoForRuntimeCode();

  const payload = {
    schema_version: '1.0',
    gate: 'PLAN-010',
    work_id: 'PF-10-A',
    review_id: 'PF-10-B',
    status: finalReviewer ? 'ready_for_director_freeze_signoff' : 'candidate_pending_PF_10_B_review',
    constitution_pin: fs.readFileSync(path.join(ROOT, 'planning', 'constitution-pin.txt'), 'utf8').trim(),
    freeze: {
      accepted: false,
      freeze_authorized: false,
      production_authorized: false,
      external_spend_usd: 0,
      public_release_authorized: false,
      director_signoff_required: true,
    },
    freeze_authorized: false,
    prior_gates_summary: {
      total_prior_gates: priorGates.length,
      gates_accepted: priorGates.filter(g => g.actual_status === g.expected_status).length,
      distinct_gate_reviewer_ids: [...new Set(priorGates.flatMap(g => g.reviewer_conversation_ids))],
      plan009_trial_subagent_ids: g09.trials.map(t => ({ trial_id: t.trial_id, conversation_id: t.subagent_conversation_id })),
    },
    prior_gates: priorGates,
    scope_and_decisions_summary: {
      adopted_requirements: reqDoc.requirements.length,
      decisions_total: decDoc.decisions.length,
      prefreeze_resolved: prefreezeDecisions.length,
      postfreeze_contract_frozen_unselected: decDoc.decisions.filter(d => d.phase_class === 'postfreeze_value_with_prefreeze_contract' && d.contract_accepted && !d.value_accepted).length,
      deferred_post_1_0: decDoc.decisions.filter(d => d.phase_class === 'deferred_value_no_base_launch_dependency' && d.contract_accepted && !d.value_accepted).length,
      class_x_external_gated: decDoc.decisions.filter(d => d.phase_class === 'external_authority_at_declared_gate' && d.contract_accepted && !d.value_accepted).length,
      prefreeze_decisions: prefreezeDecisions,
    },
    verification_and_dag_summary: {
      test_families: verDoc.counts.test_families,
      verification_cases: verDoc.counts.verification_cases_total,
      work_packages: dagDoc.counts.work_packages,
      normalized_outputs: dagDoc.counts.normalized_outputs,
      obligation_packet_rows: dagDoc.counts.obligation_packet_rows,
      deep_graph_nodes: dagDoc.counts.deep_graph_nodes,
      deep_graph_edges: dagDoc.counts.deep_graph_edges,
      ready_before_freeze: dagDoc.counts.ready_before_freeze,
      active_write_leases: dagDoc.counts.active_write_leases,
      accepted_outputs: dagDoc.counts.accepted_outputs,
    },
    pa03_workstation_disclosure: {
      phase_bounded_capabilities: g06.pa03_phase_bounds,
      optional_windows_probe_command: 'node planning/tools/run-workstation-probes.mjs --write',
      target_windows_workstation_path: 'C:\\WPAI\\Software\\Wild_fusion',
      note: 'Headless Linux VM verified 12/16 capabilities empirically; physical discrete GPU / 24h soak / Windows native installer remain explicitly PA-03 bounded until Director workstation execution or M5/M10 entry.',
    },
    prefreeze_runtime_hygiene: {
      unexpected_root_entries: runtimeScan.unexpected_root_entries,
      runtime_code_files: runtimeScan.runtime_code_files,
      clean_prefreeze_repo: runtimeScan.unexpected_root_entries.length === 0 && runtimeScan.runtime_code_files.length === 0,
    },
    independent_review: {
      review_id: 'PF-10-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'ready_for_director_freeze_signoff' : 'pending',
    },
  };

  if (write) {
    assertPlan010(payload, decDoc);
    fs.writeFileSync(OUT_PATH, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, decDoc };
}

function assertPlan010(doc, decDoc, runtimeOverride = null) {
  if (doc.freeze_authorized !== false) throw new Error('top_level_freeze_authorized_must_be_false');
  if (doc.freeze?.accepted !== false || doc.freeze?.freeze_authorized !== false || doc.freeze?.production_authorized !== false) {
    throw new Error('self_approved_freeze_or_production_forbidden');
  }
  if (doc.freeze?.external_spend_usd !== 0 || doc.freeze?.public_release_authorized !== false) {
    throw new Error('unauthorized_spend_or_public_release');
  }
  if (!Array.isArray(doc.prior_gates) || doc.prior_gates.length !== 9) {
    throw new Error(`prior_gate_count_mismatch:${doc.prior_gates?.length}`);
  }

  const allRevIds = [];
  for (const g of doc.prior_gates) {
    if (g.actual_status !== g.expected_status) throw new Error(`gate_not_accepted:${g.gate}:${g.actual_status}`);
    if (g.freeze_authorized !== false) throw new Error(`premature_gate_freeze:${g.gate}`);
    if (!g.reviewer_conversation_ids?.length) throw new Error(`missing_gate_reviewer:${g.gate}`);
    if (g.gate === 'PLAN-003' && g.reviewer_conversation_ids.length !== 2) throw new Error('d35_requires_two_reviewers');
    allRevIds.push(...g.reviewer_conversation_ids);
  }
  if (new Set(allRevIds).size !== allRevIds.length) throw new Error('duplicate_reviewer_id_across_gates');

  const trialIds = doc.prior_gates_summary?.plan009_trial_subagent_ids?.map(x => x.conversation_id) || [];
  if (new Set(trialIds).size !== 5) throw new Error('plan009_distinct_trial_count_mismatch');

  const pf10b = doc.independent_review?.reviewer_conversation_id;
  if (pf10b) {
    if (pf10b === doc.work_id) throw new Error('pf10b_equals_actor');
    if (allRevIds.includes(pf10b) || trialIds.includes(pf10b)) throw new Error(`pf10b_collides_with_prior_agent:${pf10b}`);
  }

  const s = doc.scope_and_decisions_summary;
  if (s.decisions_total !== 44 || s.prefreeze_resolved !== 5 || s.postfreeze_contract_frozen_unselected !== 37 || s.deferred_post_1_0 !== 1 || s.class_x_external_gated !== 1) {
    throw new Error('decision_partition_count_mismatch');
  }
  for (const pd of s.prefreeze_decisions) {
    if (pd.value_accepted !== true || !pd.selected_value || !pd.bundle_file || !pd.verified_bundle_sha256) {
      throw new Error(`incomplete_prefreeze_decision:${pd.id}`);
    }
    if (!fs.existsSync(path.join(ROOT, pd.bundle_file)) || sha256File(pd.bundle_file) !== pd.verified_bundle_sha256) {
      throw new Error(`prefreeze_bundle_sha256_mismatch:${pd.id}`);
    }
  }
  for (const d of decDoc.decisions) {
    if (d.phase_class !== 'prefreeze_value_and_contract') {
      if (d.value_accepted !== false || d.selection?.value !== null) {
        throw new Error(`premature_non_prefreeze_value:${d.id}`);
      }
    }
    if (d.id === 'D-39' && (d.authority !== 'X' || d.value_accepted !== false)) {
      throw new Error('d39_class_x_weakened');
    }
  }

  const rt = runtimeOverride || doc.prefreeze_runtime_hygiene;
  if (!rt || rt.unexpected_root_entries?.length > 0 || rt.runtime_code_files?.length > 0 || rt.clean_prefreeze_repo !== true) {
    throw new Error(`prefreeze_runtime_code_detected:${JSON.stringify(rt)}`);
  }
}

function runNegativeControls(doc, decDoc) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const controls = [
    ['gate_not_accepted_rejected', (d) => { d.prior_gates[7].actual_status = 'candidate_pending_PF_08_B_review'; }],
    ['duplicate_reviewer_id_rejected', (d) => { d.prior_gates[1].reviewer_conversation_ids[0] = d.prior_gates[0].reviewer_conversation_ids[0]; }],
    ['pf10b_collides_with_prior_reviewer_rejected', (d) => { d.independent_review.reviewer_conversation_id = d.prior_gates[0].reviewer_conversation_ids[0]; }],
    ['pf10b_equals_actor_rejected', (d) => { d.independent_review.reviewer_conversation_id = 'PF-10-A'; }],
    ['missing_prefreeze_value_rejected', (d) => { d.scope_and_decisions_summary.prefreeze_decisions[0].value_accepted = false; }],
    ['premature_postfreeze_value_rejected', (_d, dd) => { dd.decisions.find(x => x.id === 'D-01').value_accepted = true; }],
    ['d39_class_x_authorized_rejected', (_d, dd) => { dd.decisions.find(x => x.id === 'D-39').authority = 'A2'; }],
    ['runtime_code_file_injected_rejected', null, null, { unexpected_root_entries: [], runtime_code_files: ['src/main.rs'], clean_prefreeze_repo: false }],
    ['runtime_root_dir_injected_rejected', null, null, { unexpected_root_entries: ['production'], runtime_code_files: [], clean_prefreeze_repo: false }],
    ['self_approved_freeze_accepted_rejected', (d) => { d.freeze.accepted = true; }],
    ['self_authorized_production_rejected', (d) => { d.freeze.production_authorized = true; }],
    ['nonzero_external_spend_rejected', (d) => { d.freeze.external_spend_usd = 100; }],
  ];
  return controls.map(([id, mutDoc, mutDec, rtOverride = null]) => {
    const dc = clone(doc);
    const ddc = clone(decDoc);
    if (mutDoc) mutDoc(dc, ddc);
    if (mutDec) mutDec(dc, ddc);
    let detected = false;
    let reason = null;
    try {
      assertPlan010(dc, ddc, rtOverride);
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
  if (reviewer && reviewer === 'PF-10-A') throw new Error('reviewer_cannot_match_actor_PF-10-A');

  const { payload, decDoc } = buildPlan010({ write, reviewer });
  const target = fs.existsSync(OUT_PATH) ? readJson('planning/plan-010-freeze-packet.v1.0.json') : payload;
  if (!write && fs.existsSync(OUT_PATH) && JSON.stringify(target) !== JSON.stringify(payload)) {
    throw new Error('stale_on_disk_plan_010_freeze_packet_rerun_with_write');
  }
  assertPlan010(target, decDoc);
  const negatives = runNegativeControls(target, decDoc);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-freeze-readiness.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    prior_gates_accepted: `${target.prior_gates_summary.gates_accepted}/${target.prior_gates_summary.total_prior_gates}`,
    distinct_gate_reviewers: target.prior_gates_summary.distinct_gate_reviewer_ids.length,
    decisions_partition: {
      prefreeze_resolved: target.scope_and_decisions_summary.prefreeze_resolved,
      postfreeze_frozen_contracts: target.scope_and_decisions_summary.postfreeze_contract_frozen_unselected,
      deferred_post_1_0: target.scope_and_decisions_summary.deferred_post_1_0,
      class_x_external_gated: target.scope_and_decisions_summary.class_x_external_gated,
    },
    clean_prefreeze_repo: target.prefreeze_runtime_hygiene.clean_prefreeze_repo,
    freeze: target.freeze,
    negative_controls: { total: negatives.length, detected: negatives.filter(n => n.detected).length, cases: negatives },
  }, null, 2));
  if (!allOk) process.exitCode = 1;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
