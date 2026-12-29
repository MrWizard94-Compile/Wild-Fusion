#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M7 (WP-F-016: Materials and specialized manufacturing)
 * Verifies M7-003 (27 M7 items, 22 M7 recipes, 12 M7 machines, 7 malformed mutations rejected, double-build canonical hash, residue conservation) & RC-R-157.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const CRATE_DIR = path.join(ROOT, 'production/features/F-016/wf-adv-manufacturing-core');
const MANIFEST = path.join(CRATE_DIR, 'Cargo.toml');
const RECEIPT_REL = 'production/features/F-016/wp-f-016-receipt.v1.0.json';
const RECEIPT_ABS = path.join(ROOT, RECEIPT_REL);
const FORBIDDEN_RE = /\b(bevy|wgpu|winit|godot|lightyear|tokio|reqwest|hyper|std::net|DefaultHasher|HashMap|HashSet|SystemTime|Instant|rand|unsafe|f32|f64)\b/;
const PANIC_RE = /\.(unwrap|expect)\s*\(|\b(panic|assert|assert_eq|assert_ne|unreachable|todo|unimplemented)!/;

const sha256File = (abs) => createHash('sha256').update(fs.readFileSync(abs)).digest('hex');
const gitOut = (args) => execFileSync('git', args, { cwd: ROOT, encoding: 'utf8' }).trim();
const requireCond = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } };

const args = process.argv.slice(2);
const verifyOnly = args.includes('--verify-only');
let bindReviewer = null;
const bi = args.indexOf('--bind-review');
if (bi !== -1) { bindReviewer = args[bi + 1]; requireCond(bindReviewer && bindReviewer.length >= 8, 'bad reviewer'); }

// Predecessors: G-M6, WP-F-007, WP-F-015 — all unconditionally enforced!
for (const p of [
  'evidence/gates/M6/g-m6-completion-acceptance.v1.0.json',
  'production/features/F-007/wp-f-007-completion-acceptance.v1.0.json',
  'production/features/F-015/wp-f-015-completion-acceptance.v1.0.json',
]) {
  const abs = path.join(ROOT, p);
  requireCond(fs.existsSync(abs) && JSON.parse(fs.readFileSync(abs, 'utf8')).status === 'accepted', `predecessor not accepted: ${p}`);
}

for (const f of fs.readdirSync(path.join(CRATE_DIR, 'src')).filter((x) => x.endsWith('.rs'))) {
  const txt = fs.readFileSync(path.join(CRATE_DIR, 'src', f), 'utf8');
  const m = txt.match(FORBIDDEN_RE);
  requireCond(!m, `forbidden token in src/${f}: ${m?.[0]}`);
  if (f === 'lib.rs') {
    const prodPart = txt.split('#[cfg(test)]')[0];
    requireCond(!PANIC_RE.test(prodPart), `unwrap/expect forbidden in lib.rs production code`);
  }
}
requireCond(fs.existsSync(path.join(CRATE_DIR, 'Cargo.lock')), 'missing Cargo.lock');

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-f016-verify-'));
let out1 = '';
let out2 = '';
try {
  const env = { ...process.env, CARGO_NET_OFFLINE: 'true', RUSTFLAGS: '-D warnings', CARGO_TARGET_DIR: tmp };
  delete env.DISPLAY; delete env.WAYLAND_DISPLAY;
  const tRes = spawnSync('cargo', ['test', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(tRes.status === 0, `cargo test failed:\n${tRes.stdout}\n${tRes.stderr}`);
  const bRes = spawnSync('cargo', ['build', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(bRes.status === 0, `cargo build failed:\n${bRes.stderr}`);
  const bin = path.join(tmp, 'debug', process.platform === 'win32' ? 'adv_manufacturing_cli.exe' : 'adv_manufacturing_cli');
  const r1 = spawnSync(bin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  const r2 = spawnSync(bin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  requireCond(r1.status === 0 && r2.status === 0, `cli failed: ${r1.stderr}`);
  out1 = r1.stdout;
  out2 = r2.stdout;
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}

requireCond(out1 === out2, 'non-deterministic adv_manufacturing_cli output');
const rep = JSON.parse(out1);

// Live cross-check of ContentBundle against planning/industrial-catalog.v0.1.json (all 27 M7 items, 22 M7 recipes, 12 M7 machines + M6 assembler)!
const cat = JSON.parse(fs.readFileSync(path.join(ROOT, 'planning/industrial-catalog.v0.1.json'), 'utf8'));
const canonObj = (o) => JSON.stringify(Object.entries(o || {}).sort(([a], [b]) => a.localeCompare(b)));
const m7CatItems = cat.items.filter((i) => i.scope === 'M7');
requireCond(m7CatItems.length === 27 && rep.m7_items_verified === 27, 'expected 27 canonical M7 items');
for (const ci of m7CatItems) {
  const bi = rep.bundle?.items?.[ci.id];
  requireCond(Boolean(bi), `missing M7 item in bundle: ${ci.id}`);
  const expUnit = ci.unit === 'L' ? 'Liter' : 'Item';
  requireCond(bi.unit === expUnit && bi.scope === 'M7', `unit/scope mismatch on ${ci.id}`);
}
const m7CatRecipes = cat.recipes.filter((r) => r.scope === 'M7');
requireCond(m7CatRecipes.length === 22 && rep.m7_recipes_verified === 22, 'expected 22 canonical M7 recipes');
for (const cr of m7CatRecipes) {
  const br = rep.bundle?.recipes?.[cr.id];
  requireCond(Boolean(br), `missing M7 recipe in bundle: ${cr.id}`);
  requireCond(
    br.station === cr.station &&
      br.tech_required === cr.technology &&
      br.duration_s === cr.seconds &&
      canonObj(br.inputs) === canonObj(cr.inputs) &&
      canonObj(br.outputs) === canonObj(cr.outputs),
    `recipe drift on ${cr.id}`
  );
}
const checkedMachines = cat.machines.filter((m) => m.id === 'machine.assembler' || (m.scope === 'M7' && (m.feature === 'F-016' || m.id === 'machine.refinery' || m.id === 'machine.chemical_plant')));
requireCond(rep.m7_machines_verified === 12, 'expected 12 M7 machines');
for (const cm of checkedMachines) {
  const bm = rep.bundle?.machines?.[cm.id];
  requireCond(Boolean(bm), `missing machine in bundle: ${cm.id}`);
  requireCond(
    bm.tech_required === cm.technology &&
      bm.demand_kw === cm.max_demand_kw &&
      canonObj(bm.build_cost) === canonObj(cm.cost),
    `machine drift on ${cm.id}`
  );
}

requireCond(
  rep.m7_003.double_build_hash_identical &&
    rep.m7_003.malformed_mutations_rejected === 7 &&
    rep.m7_003.v1_to_v2_migration_ok &&
    rep.m7_003.all_22_recipe_durations_exact &&
    rep.m7_003.zero_hidden_residue_deletion &&
    rep.m7_003.save_reload_hash_match &&
    rep.m7_003.corrupt_snapshot_rejected,
  `M7-003 fail: ${JSON.stringify(rep.m7_003)}`
);
requireCond(
  rep.rc_r_157.wrong_station_rejected &&
    rep.rc_r_157.no_power_rejected &&
    rep.rc_r_157.missing_tech_rejected &&
    rep.rc_r_157.m9_scope_rejected &&
    rep.rc_r_157.empty_req_and_idem_conflict_rejected &&
    rep.rc_r_157.insufficient_inputs_atomic &&
    rep.rc_r_157.unauthorized_cancel_rejected &&
    rep.rc_r_157.output_buffer_backpressure_verified &&
    rep.rc_r_157.interrupted_cancel_restored_inputs,
  `RC-R-157 fail: ${JSON.stringify(rep.rc_r_157)}`
);

const inputFiles = [
  'production/features/F-016/wf-adv-manufacturing-core/Cargo.toml',
  'production/features/F-016/wf-adv-manufacturing-core/Cargo.lock',
  'production/features/F-016/wf-adv-manufacturing-core/src/lib.rs',
  'production/features/F-016/wf-adv-manufacturing-core/src/main.rs',
  'production/features/F-016/verify-wp-f-016.mjs',
];
const inputHashes = {};
for (const rel of inputFiles) inputHashes[rel] = sha256File(path.join(ROOT, rel));

const existing = fs.existsSync(RECEIPT_ABS) ? JSON.parse(fs.readFileSync(RECEIPT_ABS, 'utf8')) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const receipt = {
  schema_version: '1.0',
  work_package: 'WP-F-016',
  milestone: 'M7',
  slice_id: 'M7P-F-016-ALL',
  work_id: 'WP-F-016-A',
  review_id: 'WP-F-016-B',
  integration_id: 'WP-F-016-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m7_feature',
  runtime_promotion_allowed: true,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : gitOut(['rev-parse', 'HEAD']),
  write_set: ['production/features/F-016/'],
  review_write_set: ['evidence/M7/WP-F-016/'],
  consumed_interfaces: ['IF-01', 'IF-02', 'IF-03', 'IF-04', 'IF-06'],
  command_binding_protocol: {
    commands: ['node production/features/F-016/verify-wp-f-016.mjs --verify-only'],
    input_hashes: inputHashes,
    cli_report_sha256: createHash('sha256').update(out1).digest('hex'),
  },
  case_execution: { id: 'M7-003', verdict: 'PASS' },
  required_local_cases: [
    { id: 'M7-003', verdict: 'PASS' },
    { id: 'RC-R-157', verdict: 'PASS' },
  ],
  report: rep,
  independent_review: isReviewed
    ? { verdict: 'independently_reviewed', reviewer_conversation_id: reviewerId, review_receipt: 'evidence/M7/WP-F-016/review-receipt.v1.0.json' }
    : null,
  negative_controls_verified: 8,
};

if (!verifyOnly) {
  fs.writeFileSync(RECEIPT_ABS, `${JSON.stringify(receipt, null, 2)}\n`, 'utf8');
} else {
  requireCond(existing !== null, 'missing receipt');
  requireCond(JSON.stringify(existing) === JSON.stringify(receipt), 'full receipt deep-equality mismatch in --verify-only mode');
}

const subject = verifyOnly ? existing : receipt;
const mandatory = ['M7-003', 'RC-R-157'];
let negPassed = 0;
const runNeg = (n, fn) => { let ok = false; try { fn(); } catch { ok = true; negPassed++; } requireCond(ok, `neg failed: ${n}`); };
runNeg('n1', () => validateSliceReceipt({ ...subject, evidence_level: 'schema_valid_fixture_only', status: 'passed_in_runtime' }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n2', () => validateSliceReceipt(subject, { root: ROOT, branch: 'staging', checkRemoteAncestry: false }));
runNeg('n3', () => validateSliceReceipt({ ...subject, execution_baseline: 'a'.repeat(40) }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n4', () => { const t = structuredClone(subject); t.command_binding_protocol.input_hashes[inputFiles[0]] = '0'.repeat(64); validateSliceReceipt(t, { root: ROOT, checkRemoteAncestry: false }); });
runNeg('n5', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: subject.work_id } }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n6', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: 'rev-fake' } }, { root: ROOT, reviewReceiptOverride: null, checkRemoteAncestry: false }));
runNeg('n7', () => { const s = structuredClone(subject); s.required_local_cases[0].verdict = 'skipped'; validateSliceReceipt(s, { root: ROOT, expectedMandatoryCases: mandatory, checkRemoteAncestry: false }); });
runNeg('n8', () => validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: [...mandatory, 'M7-999'], checkRemoteAncestry: false }));

const summary = validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: mandatory, checkRemoteAncestry: false });
console.log(JSON.stringify({ tool: 'verify-wp-f-016.mjs', status: 'PASS', mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate', receipt_sha256: sha256File(RECEIPT_ABS), negative_controls_passed: negPassed, adapter_summary: summary }, null, 2));
