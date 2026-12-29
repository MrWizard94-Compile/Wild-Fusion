#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M7 (WP-F-017: Advanced item logistics)
 * Verifies M7-004, RC-R-102 (M6 carryover), RC-R-125, RC-R-157.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const CRATE_DIR = path.join(ROOT, 'production/features/F-017/wf-adv-logistics-core');
const MANIFEST = path.join(CRATE_DIR, 'Cargo.toml');
const RECEIPT_REL = 'production/features/F-017/wp-f-017-receipt.v1.0.json';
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

for (const p of [
  'evidence/gates/M6/g-m6-completion-acceptance.v1.0.json',
  'production/features/F-007/wp-f-007-completion-acceptance.v1.0.json',
  'production/features/F-009/wp-f-009-completion-acceptance.v1.0.json',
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

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-f017-verify-'));
let out1 = '';
let out2 = '';
try {
  const env = { ...process.env, CARGO_NET_OFFLINE: 'true', RUSTFLAGS: '-D warnings', CARGO_TARGET_DIR: tmp };
  delete env.DISPLAY; delete env.WAYLAND_DISPLAY;
  const tRes = spawnSync('cargo', ['test', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(tRes.status === 0, `cargo test failed:\n${tRes.stdout}\n${tRes.stderr}`);
  const bRes = spawnSync('cargo', ['build', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(bRes.status === 0, `cargo build failed:\n${bRes.stderr}`);
  const bin = path.join(tmp, 'debug', process.platform === 'win32' ? 'adv_logistics_cli.exe' : 'adv_logistics_cli');
  const r1 = spawnSync(bin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  const r2 = spawnSync(bin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  requireCond(r1.status === 0 && r2.status === 0, `cli failed: ${r1.stderr}`);
  out1 = r1.stdout;
  out2 = r2.stdout;
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}

requireCond(out1 === out2, 'non-deterministic adv_logistics_cli output');
const rep = JSON.parse(out1);
const catalog = JSON.parse(fs.readFileSync(path.join(ROOT, 'planning/industrial-catalog.v0.1.json'), 'utf8'));
const expectedF17Specs = catalog.structures.filter((s) => s.scope === 'M7' && s.feature === 'F-017');
const expectedIds = expectedF17Specs.map((s) => s.id).sort();
requireCond(rep.structures_verified === 6 && JSON.stringify([...rep.structure_ids].sort()) === JSON.stringify(expectedIds), `canonical F-017 structure IDs mismatch: ${JSON.stringify(rep.structure_ids)}`);
const canonObj = (o) => JSON.stringify(Object.entries(o || {}).sort(([a], [b]) => a.localeCompare(b)));
for (const s of expectedF17Specs) {
  requireCond(canonObj(rep.m7_004.structure_costs[s.id]) === canonObj(s.cost), `cost mismatch for ${s.id}`);
}
requireCond(
  rep.m7_004.seeded_operations_executed >= 1000 &&
    rep.m7_004.escrows_in_flight_at_unload >= 1 &&
    rep.m7_004.repeat_unload_idempotent &&
    rep.m7_004.conserved_while_unloaded &&
    rep.m7_004.conserved_after_restore &&
    rep.m7_004.removed_segment_items_recovered >= 2 &&
    rep.m7_004.idempotent_removal &&
    rep.m7_004.post_removal_reconnect_ok &&
    rep.m7_004.conserved_final &&
    rep.m7_004.save_reload_hash_match &&
    rep.m7_004.filter_1out_blocks_nonmatch &&
    rep.m7_004.filter_2out_separates_items,
  `M7-004 fail: ${JSON.stringify(rep.m7_004)}`
);
requireCond(rep.rc_r_102.six_machine_route_faults_verified && rep.rc_r_102.visible_capacity_and_occupancy_matched && rep.rc_r_102.unauthorized_inspection_rejected, 'RC-R-102 fail');
requireCond(rep.rc_r_125.cross_type_port_rejected && rep.rc_r_125.support_route_rejected && rep.rc_r_125.overflow_rejected && rep.rc_r_125.rejected_op_atomic_hash && rep.rc_r_125.atomic_paid_removal_conserved, 'RC-R-125 fail');
requireCond(rep.rc_r_157.early_or_m9_machine_rejected && rep.rc_r_157.unauthorized_route_rejected && rep.rc_r_157.empty_req_and_idem_conflict_rejected && rep.rc_r_157.deterministic_backpressure_verified, 'RC-R-157 fail');

const inputFiles = [
  'production/features/F-017/wf-adv-logistics-core/Cargo.toml',
  'production/features/F-017/wf-adv-logistics-core/Cargo.lock',
  'production/features/F-017/wf-adv-logistics-core/src/lib.rs',
  'production/features/F-017/wf-adv-logistics-core/src/main.rs',
  'production/features/F-017/verify-wp-f-017.mjs',
];
const inputHashes = {};
for (const rel of inputFiles) inputHashes[rel] = sha256File(path.join(ROOT, rel));

const existing = fs.existsSync(RECEIPT_ABS) ? JSON.parse(fs.readFileSync(RECEIPT_ABS, 'utf8')) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const receipt = {
  schema_version: '1.0',
  work_package: 'WP-F-017',
  milestone: 'M7',
  slice_id: 'M7P-F-017-ALL',
  work_id: 'WP-F-017-A',
  review_id: 'WP-F-017-B',
  integration_id: 'WP-F-017-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m7_feature',
  runtime_promotion_allowed: true,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : gitOut(['rev-parse', 'HEAD']),
  write_set: ['production/features/F-017/'],
  review_write_set: ['evidence/M7/WP-F-017/'],
  consumed_interfaces: ['IF-01', 'IF-02', 'IF-03', 'IF-06', 'IF-07'],
  command_binding_protocol: {
    commands: ['node production/features/F-017/verify-wp-f-017.mjs --verify-only'],
    input_hashes: inputHashes,
    cli_report_sha256: createHash('sha256').update(out1).digest('hex'),
  },
  case_execution: { id: 'M7-004', verdict: 'PASS' },
  required_local_cases: [
    { id: 'M7-004', verdict: 'PASS' },
    { id: 'RC-R-102', verdict: 'PASS' },
    { id: 'RC-R-125', verdict: 'PASS' },
    { id: 'RC-R-157', verdict: 'PASS' },
  ],
  report: rep,
  independent_review: isReviewed
    ? { verdict: 'independently_reviewed', reviewer_conversation_id: reviewerId, review_receipt: 'evidence/M7/WP-F-017/review-receipt.v1.0.json' }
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
const mandatory = ['M7-004', 'RC-R-102', 'RC-R-125', 'RC-R-157'];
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
console.log(JSON.stringify({ tool: 'verify-wp-f-017.mjs', status: 'PASS', mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate', receipt_sha256: sha256File(RECEIPT_ABS), negative_controls_passed: negPassed, adapter_summary: summary }, null, 2));
