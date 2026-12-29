#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M7 (WP-F-015: Industrial research and specialization)
 * Verifies M7-002, RC-R-159, canonical catalog durations/costs, and all 5 D-13 comparator families.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const CRATE_DIR = path.join(ROOT, 'production/features/F-015/wf-research-core');
const MANIFEST = path.join(CRATE_DIR, 'Cargo.toml');
const RECEIPT_REL = 'production/features/F-015/wp-f-015-receipt.v1.0.json';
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
  'production/features/F-010/wp-f-010-completion-acceptance.v1.0.json',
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
    requireCond(!PANIC_RE.test(prodPart), `panic/unwrap/expect/assert forbidden in lib.rs production code`);
  }
}
requireCond(fs.existsSync(path.join(CRATE_DIR, 'Cargo.lock')), 'missing Cargo.lock');

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-f015-verify-'));
let out1 = '';
let out2 = '';
try {
  const env = { ...process.env, CARGO_NET_OFFLINE: 'true', RUSTFLAGS: '-D warnings', CARGO_TARGET_DIR: tmp };
  delete env.DISPLAY; delete env.WAYLAND_DISPLAY;
  const tRes = spawnSync('cargo', ['test', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(tRes.status === 0, `cargo test failed:\n${tRes.stdout}\n${tRes.stderr}`);
  const bRes = spawnSync('cargo', ['build', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(bRes.status === 0, `cargo build failed:\n${bRes.stderr}`);
  const bin = path.join(tmp, 'debug', process.platform === 'win32' ? 'research_cli.exe' : 'research_cli');
  const r1 = spawnSync(bin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  const r2 = spawnSync(bin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  requireCond(r1.status === 0 && r2.status === 0, `cli failed: ${r1.stderr}`);
  out1 = r1.stdout;
  out2 = r2.stdout;
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}

requireCond(out1 === out2, 'non-deterministic research_cli output');
const rep = JSON.parse(out1);
requireCond(rep.m7_technologies_verified === 8, 'expected 8 M7 techs');
requireCond(
  rep.m7_002.dag_acyclic &&
    rep.m7_002.cyclic_bootstrap_rejected &&
    rep.m7_002.zero_forced_pvp_or_rare_loot &&
    rep.m7_002.lab_clearance_conflict_rejected &&
    rep.m7_002.extreme_coord_abs_diff_safe &&
    rep.m7_002.missing_survey_data_rejected &&
    rep.m7_002.premature_unlock_rejected &&
    rep.m7_002.replay_unlock_rejected &&
    rep.m7_002.unauth_lab_access_rejected &&
    rep.m7_002.empty_req_id_rejected &&
    rep.m7_002.idempotency_conflict_rejected &&
    rep.m7_002.unpowered_lab_stalled_under_2kw &&
    rep.m7_002.cancel_returned_reserved_inputs &&
    rep.m7_002.survey_duration_canonical_25 &&
    rep.m7_002.fluids_duration_canonical_50 &&
    rep.m7_002.lab_cost_includes_4_scrap &&
    rep.m7_002.manual_labor_ticks > 0 &&
    rep.m7_002.elapsed_ticks > rep.m7_002.manual_labor_ticks &&
    rep.m7_002.save_reload_hash_match &&
    rep.m7_002.corrupt_snapshot_rejected,
  `M7-002 fail: ${JSON.stringify(rep.m7_002)}`
);
requireCond(
  rep.rc_r_159.paid_scope_specific_unlocks &&
    rep.rc_r_159.m9_technologies_rejected &&
    rep.rc_r_159.research_lab_footprint_and_power_verified,
  `RC-R-159 fail: ${JSON.stringify(rep.rc_r_159)}`
);

const byFam = new Map(rep.d13_comparator.map((r) => [r.family, r]));
requireCond(byFam.size === 5, 'expected 5 distinct D-13 comparator families');
for (const fam of ['PERSONAL', 'GROUP', 'SETTLEMENT', 'SERVER', 'PERSONAL_SHARED']) {
  requireCond(byFam.has(fam), `missing D-13 family: ${fam}`);
}
for (const [fam, row] of byFam.entries()) {
  requireCond(
    row.private_intel_denied_after_leave &&
      row.absent_member_lock_avoided &&
      row.duplicate_debit_prevented &&
      row.single_ledger_no_dual_grant &&
      /^[0-9a-f]{64}$/.test(row.canonical_sha256),
    `D-13 universal invariant fail on ${fam}: ${JSON.stringify(row)}`
  );
}
requireCond(new Set([...byFam.values()].map((r) => r.canonical_sha256)).size === 5, 'expected 5 distinct D-13 canonical hashes');
const pRow = byFam.get('PERSONAL');
const gRow = byFam.get('GROUP');
const stRow = byFam.get('SETTLEMENT');
const svRow = byFam.get('SERVER');
const psRow = byFam.get('PERSONAL_SHARED');
requireCond(gRow.canonical_sha256 !== stRow.canonical_sha256, 'D-13 GROUP and SETTLEMENT hashes must diverge');
requireCond(pRow.retains_personal_unlock_on_group_leave && pRow.retains_personal_unlock_on_group_delete && !pRow.group_member_shared_access, 'D-13 PERSONAL fail');
requireCond(gRow.group_member_shared_access && !gRow.retains_personal_unlock_on_group_leave && !gRow.retains_personal_unlock_on_group_delete, 'D-13 GROUP fail');
requireCond(stRow.group_member_shared_access && !stRow.retains_personal_unlock_on_group_leave && !stRow.retains_personal_unlock_on_group_delete, 'D-13 SETTLEMENT fail');
requireCond(svRow.group_member_shared_access && svRow.retains_personal_unlock_on_group_leave && svRow.retains_personal_unlock_on_group_delete, 'D-13 SERVER fail');
requireCond(
  psRow.group_member_shared_access &&
    psRow.retains_personal_unlock_on_group_leave &&
    psRow.retains_personal_unlock_on_group_delete,
  `D-13 PERSONAL_SHARED fail: ${JSON.stringify(psRow)}`
);

const inputFiles = [
  'production/features/F-015/wf-research-core/Cargo.toml',
  'production/features/F-015/wf-research-core/Cargo.lock',
  'production/features/F-015/wf-research-core/src/lib.rs',
  'production/features/F-015/wf-research-core/src/main.rs',
  'production/features/F-015/verify-wp-f-015.mjs',
];
const inputHashes = {};
for (const rel of inputFiles) inputHashes[rel] = sha256File(path.join(ROOT, rel));

const existing = fs.existsSync(RECEIPT_ABS) ? JSON.parse(fs.readFileSync(RECEIPT_ABS, 'utf8')) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const receipt = {
  schema_version: '1.0',
  work_package: 'WP-F-015',
  milestone: 'M7',
  slice_id: 'M7P-F-015-ALL',
  work_id: 'WP-F-015-A',
  review_id: 'WP-F-015-B',
  integration_id: 'WP-F-015-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m7_feature',
  runtime_promotion_allowed: true,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : gitOut(['rev-parse', 'HEAD']),
  write_set: ['production/features/F-015/'],
  review_write_set: ['evidence/M7/WP-F-015/'],
  consumed_interfaces: ['IF-01', 'IF-02', 'IF-06', 'IF-08'],
  command_binding_protocol: {
    commands: ['node production/features/F-015/verify-wp-f-015.mjs --verify-only'],
    input_hashes: inputHashes,
    cli_report_sha256: createHash('sha256').update(out1).digest('hex'),
  },
  case_execution: { id: 'M7-002', verdict: 'PASS' },
  required_local_cases: [
    { id: 'M7-002', verdict: 'PASS' },
    { id: 'RC-R-159', verdict: 'PASS' },
  ],
  report: rep,
  independent_review: isReviewed
    ? { verdict: 'independently_reviewed', reviewer_conversation_id: reviewerId, review_receipt: 'evidence/M7/WP-F-015/review-receipt.v1.0.json' }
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
const mandatory = ['M7-002', 'RC-R-159'];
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
console.log(JSON.stringify({ tool: 'verify-wp-f-015.mjs', status: 'PASS', mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate', receipt_sha256: sha256File(RECEIPT_ABS), negative_controls_passed: negPassed, adapter_summary: summary }, null, 2));
