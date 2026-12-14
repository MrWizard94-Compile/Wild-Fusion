#!/usr/bin/env node
/**
 * Wild Fusion — PLAN-008 Adopted Execution Graph & M0/M1 Entry Closure Validator
 * Validates the 86-WP DAG, 211 normalized output dispositions, 1,086 obligation packets,
 * 813-node / 1,782-edge deep execution graph, concrete M0/M1 entry packets (WP-000,
 * WP-101..104, G-M1) with PA-03 workstation bounds, zero orphan IDs, zero broken local
 * Markdown links, strict read-only canonical parity, and 16 negative mutation controls.
 */
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const OUT_PATH = path.join(ROOT, 'planning', 'adopted-execution-graph-and-m0-m1-entry.v1.0.json');

const readJson = rel => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const readJsonIf = rel => (fs.existsSync(path.join(ROOT, rel)) ? readJson(rel) : null);
const sha256File = rel => createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');

function kahnTopoSort(items, idFn, depsFn, label) {
  const byId = new Map();
  for (const it of items) {
    const id = idFn(it);
    if (byId.has(id)) throw new Error(`${label}_duplicate_id:${id}`);
    byId.set(id, it);
  }
  const indeg = new Map();
  const children = new Map();
  for (const id of byId.keys()) {
    indeg.set(id, 0);
    children.set(id, []);
  }
  for (const it of items) {
    const id = idFn(it);
    for (const dep of depsFn(it) || []) {
      if (dep === id) throw new Error(`${label}_self_dependency:${id}`);
      if (!byId.has(dep)) throw new Error(`${label}_missing_dependency:${id}->${dep}`);
      indeg.set(id, indeg.get(id) + 1);
      children.get(dep).push(id);
    }
  }
  const queue = [];
  for (const [id, d] of indeg.entries()) {
    if (d === 0) queue.push(id);
  }
  queue.sort();
  const order = [];
  while (queue.length > 0) {
    const cur = queue.shift();
    order.push(cur);
    const nexts = [];
    for (const ch of children.get(cur)) {
      const nd = indeg.get(ch) - 1;
      indeg.set(ch, nd);
      if (nd === 0) nexts.push(ch);
    }
    if (nexts.length) {
      queue.push(...nexts);
      queue.sort();
    }
  }
  if (order.length !== items.length) {
    throw new Error(`${label}_cycle_detected:${order.length}/${items.length}`);
  }
  return order;
}

function scanMarkdownLinks(fixtureOverrides = null) {
  const docsDir = path.join(ROOT, 'docs');
  const docCandidates = fs.readdirSync(docsDir)
    .filter(f => /^16[3-9].*\.md$/.test(f) || /^17[0-3].*\.md$/.test(f))
    .sort()
    .map(f => `docs/${f}`);
  const files = [
    'README.md',
    'AGENTS.md',
    'docs/00_PACKAGE_INDEX_AND_EXECUTION_ORDER.md',
    'docs/README_AND_DOCUMENT_ORDER.md',
    ...docCandidates,
  ].filter(rel => fs.existsSync(path.join(ROOT, rel)));

  const broken = [];
  let checkedLinks = 0;
  for (const rel of files) {
    const content = fixtureOverrides && fixtureOverrides[rel] !== undefined
      ? fixtureOverrides[rel]
      : fs.readFileSync(path.join(ROOT, rel), 'utf8');
    for (const match of content.matchAll(/\[[^\]]+\]\(([^)#\s]+)(?:#[^)]*)?\)/g)) {
      const target = match[1];
      if (/^(https?:|mailto:|file:|#)/.test(target)) continue;
      checkedLinks++;
      const resolved = path.resolve(path.dirname(path.join(ROOT, rel)), target);
      if (!fs.existsSync(resolved)) {
        broken.push({ source: rel, target });
      }
    }
  }
  return { files_scanned: files.length, links_checked: checkedLinks, broken };
}

function buildClosure({ write = false, reviewer = null } = {}) {
  const existingOut = readJsonIf('planning/adopted-execution-graph-and-m0-m1-entry.v1.0.json');
  const finalReviewer = reviewer || existingOut?.independent_review?.reviewer_conversation_id || null;

  const wpDoc = readJson('planning/work-packages.v0.1.json');
  const outDoc = readJson('planning/normalized-output-dispositions.v0.2.json');
  const oblDoc = readJson('planning/obligation-packet-index.v0.1.json');
  const degDoc = readJson('planning/deep-execution-graph.v0.3.json');
  const reqDoc = readJson('planning/adopted-requirements.v1.0.json');
  const decDoc = readJson('planning/adopted-decision-contracts.v1.0.json');
  const verDoc = readJson('planning/adopted-verification-contracts.v1.0.json');
  const capDoc = readJson('planning/evidence/plan-case-05/cap01-16-probe-results.v1.0.json');

  const wps = wpDoc.packages;
  const outputs = outDoc.outputs;
  const rows = oblDoc.rows;

  const pa03Caps = new Set(capDoc.capabilities.filter(c => c.disposition === 'phase_bounded_PA_03').map(c => c.id));
  const cap16 = capDoc.capabilities.find(c => c.id === 'CAP-16');

  const m0m1Ids = ['WP-000', 'WP-101', 'WP-102', 'WP-103', 'WP-104', 'G-M1'];
  const m0m1Packets = m0m1Ids.map(wpId => {
    const wp = wps.find(p => p.id === wpId);
    if (!wp) throw new Error(`missing_m0_m1_wp:${wpId}`);
    const wpRows = rows.filter(r => r.parent === wpId);
    const wpOuts = outputs.filter(o => o.parent === wpId);
    const pa03List = (wp.capabilities || []).filter(c => pa03Caps.has(c)).sort();
    return {
      wp_id: wpId,
      milestone: wp.milestone,
      role: wp.role,
      name: wp.name,
      depends_on: [...(wp.depends_on || [])],
      work_review_packets: wpRows.map(r => ({
        id: r.id,
        kind: r.kind,
        deliverable: r.deliverable,
        depends_on: [...(r.depends_on || [])],
        capabilities: [...(r.capabilities || [])],
        logical_write_set: [...(r.logical_write_set || [])],
        actual_write_lease: r.execution?.actual_write_lease ?? null,
      })),
      normalized_output_ids: wpOuts.map(o => o.id),
      capabilities: [...(wp.capabilities || [])],
      pa03_capabilities: pa03List,
      workstation_pa03_bound: pa03List.length > 0,
      ready_before_freeze: (wp.status === 'ready' || Boolean(wp.entry_policy?.ready_before_freeze)),
      status: 'adopted_prefreeze_blocked_awaiting_director_freeze',
    };
  });

  const payload = {
    schema_version: '1.0',
    gate: 'PLAN-008',
    work_id: 'PF-08-A',
    review_id: 'PF-08-B',
    status: finalReviewer ? 'accepted_prefreeze' : 'candidate_pending_PF_08_B_review',
    source_pins: {
      work_packages_v0_1_sha256: sha256File('planning/work-packages.v0.1.json'),
      normalized_outputs_v0_2_sha256: sha256File('planning/normalized-output-dispositions.v0.2.json'),
      obligation_packet_index_v0_1_sha256: sha256File('planning/obligation-packet-index.v0.1.json'),
      deep_execution_graph_v0_3_sha256: sha256File('planning/deep-execution-graph.v0.3.json'),
      adopted_requirements_v1_0_sha256: sha256File('planning/adopted-requirements.v1.0.json'),
      adopted_decision_contracts_v1_0_sha256: sha256File('planning/adopted-decision-contracts.v1.0.json'),
      adopted_verification_contracts_v1_0_sha256: sha256File('planning/adopted-verification-contracts.v1.0.json'),
      cap01_16_probe_results_v1_0_sha256: sha256File('planning/evidence/plan-case-05/cap01-16-probe-results.v1.0.json'),
    },
    counts: {
      work_packages: wps.length,
      normalized_outputs: outputs.length,
      accepted_outputs: outputs.filter(o => o.status === 'accepted' || o.verdict === 'PASS').length,
      obligation_packet_rows: rows.length,
      obligation_parents: new Set(rows.map(r => r.parent)).size,
      active_write_leases: rows.filter(r => r.execution?.actual_write_lease !== null).length,
      deep_graph_nodes: degDoc.stats.nodes,
      deep_graph_edges: degDoc.stats.edges,
      deep_graph_ready: degDoc.stats.ready,
      ready_before_freeze: wps.filter(p => p.status === 'ready' || p.entry_policy?.ready_before_freeze === true).length,
      adopted_requirements: reqDoc.requirements.length,
      adopted_decisions: decDoc.decisions.length,
      prefreeze_values_accepted: decDoc.decisions.filter(d => d.value_accepted).length,
      test_families: verDoc.test_families.length,
      verification_cases: verDoc.cases.length,
      m0_m1_entry_packages: m0m1Packets.length,
      m0_m1_obligation_rows: m0m1Packets.reduce((s, p) => s + p.work_review_packets.length, 0),
      m0_m1_outputs: m0m1Packets.reduce((s, p) => s + p.normalized_output_ids.length, 0),
    },
    capability_authority_summary: {
      pa03_bounded_capabilities: [...pa03Caps].sort(),
      cap16_disposition: cap16?.disposition || null,
      external_spend_usd: 0,
    },
    m0_m1_entry_packets: m0m1Packets,
    independent_review: {
      review_id: 'PF-08-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'accepted_prefreeze' : 'pending',
    },
    freeze_authorized: false,
  };

  const context = { wps, outputs, rows, degDoc, reqDoc, decDoc, verDoc, capDoc };
  if (write) {
    assertClosure(payload, context);
    fs.writeFileSync(OUT_PATH, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, context };
}

function assertClosure(candidate, ctx, linkFixtures = null) {
  const { wps, outputs, rows, degDoc, reqDoc, decDoc, verDoc, capDoc } = ctx;
  if (candidate.freeze_authorized !== false) throw new Error('false_freeze_authorized');
  if (candidate.independent_review?.reviewer_conversation_id === candidate.work_id) {
    throw new Error('reviewer_cannot_match_actor');
  }
  if (wps.length !== 86) throw new Error(`wp_count_drift:${wps.length}`);
  if (outputs.length !== 211) throw new Error(`output_count_drift:${outputs.length}`);
  if (rows.length !== 1086) throw new Error(`obligation_row_count_drift:${rows.length}`);
  if (candidate.counts.work_packages !== 86 || candidate.counts.normalized_outputs !== 211 || candidate.counts.obligation_packet_rows !== 1086) {
    throw new Error('candidate_summary_count_mismatch');
  }

  // Real Kahn topological sort across all 86 WPs, 1,086 obligation packets, and 813 deep graph nodes
  const wpOrder = kahnTopoSort(wps, p => p.id, p => p.depends_on, 'wp_dag');
  if (wpOrder.length !== 86 || wpOrder[0] !== 'WP-000') throw new Error(`invalid_wp_topo_root:${wpOrder[0]}`);
  const rowOrder = kahnTopoSort(rows, r => r.id, r => r.depends_on, 'obligation_dag');
  if (rowOrder.length !== 1086) throw new Error(`invalid_row_topo:${rowOrder.length}`);
  const degOrder = kahnTopoSort(
    degDoc.nodes,
    n => n.id,
    n => (n.dependencies || []).map(d => (typeof d === 'string' ? d : d.id)),
    'deep_graph_dag',
  );
  const degEdgeCount = degDoc.nodes.reduce((s, n) => s + (n.dependencies || []).length, 0);
  if (degOrder.length !== 813 || degEdgeCount !== 1782 || degDoc.topological_order?.length !== 813) {
    throw new Error(`deep_graph_shape_mismatch:${degOrder.length}:${degEdgeCount}`);
  }

  // Zero premature readiness / output acceptance / active write leases
  for (const p of wps) {
    if (p.status === 'ready' || p.entry_policy?.ready_before_freeze === true) throw new Error(`premature_ready_before_freeze:${p.id}`);
  }
  for (const o of outputs) {
    if (o.status === 'accepted' || o.verdict === 'PASS') throw new Error(`premature_accepted_output:${o.id}`);
  }
  for (const r of rows) {
    if (r.execution?.actual_write_lease !== null) throw new Error(`active_write_lease_prefreeze:${r.id}`);
  }
  if (degDoc.stats.ready !== 0 || degDoc.current_readiness.some(n => n.eligible === true)) {
    throw new Error('premature_deep_graph_ready');
  }

  // Cross-registry orphan check across reqs, decisions, families, capabilities, WPs
  const wpIds = new Set(wps.map(p => p.id));
  const reqIds = new Set(reqDoc.requirements.map(r => r.id));
  const decIds = new Set(decDoc.decisions.map(d => d.id));
  const famIds = new Set(verDoc.test_families.map(t => t.id));
  const caseIds = new Set(verDoc.cases.map(c => c.id));
  const capIds = new Set(capDoc.capabilities.map(c => c.id));
  const pa03Caps = new Set(capDoc.capabilities.filter(c => c.disposition === 'phase_bounded_PA_03').map(c => c.id));

  if (reqIds.size !== 173) throw new Error(`req_count_drift:${reqIds.size}`);
  if (decIds.size !== 44) throw new Error(`dec_count_drift:${decIds.size}`);
  if (famIds.size !== 41) throw new Error(`fam_count_drift:${famIds.size}`);
  if (caseIds.size !== 126 || verDoc.cases.length !== 126) throw new Error(`case_count_drift:${verDoc.cases.length}`);
  if (capIds.size !== 16) throw new Error(`cap_count_drift:${capIds.size}`);

  for (const p of wps) {
    for (const rid of p.requirements || []) if (!reqIds.has(rid)) throw new Error(`orphan_wp_req:${p.id}:${rid}`);
    for (const did of p.decision_ids || []) if (!decIds.has(did)) throw new Error(`orphan_wp_dec:${p.id}:${did}`);
    for (const tid of p.test_families || []) if (!famIds.has(tid)) throw new Error(`orphan_wp_fam:${p.id}:${tid}`);
    for (const cid of p.capabilities || []) if (!capIds.has(cid)) throw new Error(`orphan_wp_cap:${p.id}:${cid}`);
  }
  for (const r of rows) {
    if (!wpIds.has(r.parent)) throw new Error(`orphan_row_parent:${r.id}:${r.parent}`);
    for (const rid of r.requirements || []) if (!reqIds.has(rid)) throw new Error(`orphan_row_req:${r.id}:${rid}`);
    for (const did of r.decisions || []) if (!decIds.has(did)) throw new Error(`orphan_row_dec:${r.id}:${did}`);
    for (const cid of r.capabilities || []) if (!capIds.has(cid)) throw new Error(`orphan_row_cap:${r.id}:${cid}`);
  }
  for (const o of outputs) {
    if (!wpIds.has(o.parent)) throw new Error(`orphan_output_parent:${o.id}:${o.parent}`);
  }
  for (const c of verDoc.cases) {
    if (c.owner_wp && !wpIds.has(c.owner_wp)) throw new Error(`orphan_case_owner:${c.id}:${c.owner_wp}`);
  }

  // CAP-16 external authority block & PA-03 M1 entry packet checks
  const cap16 = capDoc.capabilities.find(c => c.id === 'CAP-16');
  if (!cap16 || cap16.disposition !== 'blocked_awaiting_explicit_authority') {
    throw new Error('cap16_authority_block_missing');
  }
  for (const pid of ['WP-102', 'WP-103']) {
    const pkt = candidate.m0_m1_entry_packets.find(p => p.wp_id === pid);
    if (!pkt || pkt.workstation_pa03_bound !== true || !pkt.pa03_capabilities.some(c => pa03Caps.has(c))) {
      throw new Error(`missing_pa03_bound:${pid}`);
    }
  }
  for (const pkt of candidate.m0_m1_entry_packets) {
    if (pkt.ready_before_freeze !== false || pkt.status !== 'adopted_prefreeze_blocked_awaiting_director_freeze') {
      throw new Error(`premature_entry_packet_ready:${pkt.wp_id}`);
    }
  }

  // Live Markdown link integrity check (separate from persisted JSON hash so future docs/171..173 never break parity)
  const linkCheck = scanMarkdownLinks(linkFixtures);
  if (linkCheck.broken.length > 0) {
    const first = linkCheck.broken[0];
    throw new Error(`broken_markdown_link:${first.source}->${first.target}`);
  }
  return linkCheck;
}

function runNegativeControls(candidate, ctx) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const controls = [
    ['wp_cycle_rejected', (_cand, c) => { c.wps[0].depends_on.push('WP-101'); }],
    ['wp_self_dependency_rejected', (_cand, c) => { c.wps[1].depends_on.push('WP-101'); }],
    ['obligation_packet_cycle_rejected', (_cand, c) => { c.rows[0].depends_on.push(c.rows[1].id); c.rows[1].depends_on.push(c.rows[0].id); }],
    ['missing_work_package_rejected', (_cand, c) => { c.wps.pop(); }],
    ['missing_normalized_output_rejected', (_cand, c) => { c.outputs.pop(); }],
    ['premature_accepted_output_rejected', (_cand, c) => { c.outputs[0].status = 'accepted'; }],
    ['premature_ready_before_freeze_rejected', (_cand, c) => { c.wps[0].status = 'ready'; }],
    ['active_write_lease_rejected', (_cand, c) => { c.rows[0].execution.actual_write_lease = 'LEASE-FAKE-001'; }],
    ['premature_deep_graph_ready_rejected', (_cand, c) => { c.degDoc.stats.ready = 1; }],
    ['orphan_requirement_id_rejected', (_cand, c) => { c.wps[0].requirements.push('R-999'); }],
    ['orphan_decision_id_rejected', (_cand, c) => { c.wps[0].decision_ids.push('D-99'); }],
    ['missing_pa03_bound_on_wp102_rejected', (cand) => { cand.m0_m1_entry_packets.find(p => p.wp_id === 'WP-102').workstation_pa03_bound = false; }],
    ['missing_pa03_bound_on_wp103_rejected', (cand) => { cand.m0_m1_entry_packets.find(p => p.wp_id === 'WP-103').workstation_pa03_bound = false; }],
    ['cap16_block_removed_rejected', (_cand, c) => { c.capDoc.capabilities.find(x => x.id === 'CAP-16').disposition = 'verified_in_prefreeze_vm'; }],
    ['broken_markdown_link_fixture_rejected', null, { 'README.md': '[Broken](docs/NONEXISTENT_PLAN_FILE.md)\n' }],
    ['false_freeze_authorized_rejected', (cand) => { cand.freeze_authorized = true; }],
  ];

  return controls.map(([id, mut, linkFix = null]) => {
    const candCopy = clone(candidate);
    const ctxCopy = clone(ctx);
    if (mut) mut(candCopy, ctxCopy);
    let detected = false;
    let reason = null;
    try {
      assertClosure(candCopy, ctxCopy, linkFix);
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
  if (reviewer && reviewer === 'PF-08-A') throw new Error('reviewer_cannot_match_actor_PF-08-A');

  const { payload, context } = buildClosure({ write, reviewer });
  const target = fs.existsSync(OUT_PATH) ? readJson('planning/adopted-execution-graph-and-m0-m1-entry.v1.0.json') : payload;
  if (!write && fs.existsSync(OUT_PATH) && JSON.stringify(target) !== JSON.stringify(payload)) {
    throw new Error('stale_on_disk_adopted_execution_graph_rerun_with_write');
  }
  const linkSummary = assertClosure(target, context);
  const negatives = runNegativeControls(target, context);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'validate-freeze-candidate-closure.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    counts: target.counts,
    markdown_links: { files_scanned: linkSummary.files_scanned, links_checked: linkSummary.links_checked, broken: linkSummary.broken.length },
    negative_controls: { total: negatives.length, detected: negatives.filter(n => n.detected).length, cases: negatives },
    freeze_authorized: target.freeze_authorized,
  }, null, 2));
  if (!allOk) process.exitCode = 1;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
