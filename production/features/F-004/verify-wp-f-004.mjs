#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M6 (WP-F-004: M6P-F-004-01 & M6P-F-004-02)
 * Verifies M6-005, M6-006, RC-R-154 (M6 bounded), and M6-026 (10,000-op conservation rerun),
 * offline locked wf-inventory-core dual-run determinism, zero FORBIDDEN_RE, and 8/8 negative controls.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const CRATE_DIR = path.join(ROOT, 'production/features/F-004/wf-inventory-core');
const MANIFEST = path.join(CRATE_DIR, 'Cargo.toml');
const RECEIPT_REL = 'production/features/F-004/wp-f-004-receipt.v1.0.json';
const RECEIPT_ABS = path.join(ROOT, RECEIPT_REL);
const FORBIDDEN_RE = /\b(bevy|wgpu|winit|godot|lightyear|tokio|reqwest|hyper|std::net|DefaultHasher|f32|f64)\b/;

const sha256File = (abs) => createHash('sha256').update(fs.readFileSync(abs)).digest('hex');
const gitOut = (args) => execFileSync('git', args, { cwd: ROOT, encoding: 'utf8' }).trim();
const requireCond = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } };

const args = process.argv.slice(2);
const verifyOnly = args.includes('--verify-only');
let bindReviewer = null;
const bi = args.indexOf('--bind-review');
if (bi !== -1) { bindReviewer = args[bi + 1]; requireCond(bindReviewer && bindReviewer.length >= 8, 'bad reviewer'); }

const f003AccPath = path.join(ROOT, 'production/features/F-003/wp-f-003-completion-acceptance.v1.0.json');
requireCond(fs.existsSync(f003AccPath) && JSON.parse(fs.readFileSync(f003AccPath, 'utf8')).status === 'accepted', 'WP-F-003 not accepted');

for (const f of fs.readdirSync(path.join(CRATE_DIR, 'src')).filter((x) => x.endsWith('.rs'))) {
  const m = fs.readFileSync(path.join(CRATE_DIR, 'src', f), 'utf8').match(FORBIDDEN_RE);
  requireCond(!m, `forbidden token in ${f}: ${m?.[0]}`);
}
requireCond(fs.existsSync(path.join(CRATE_DIR, 'Cargo.lock')), 'missing Cargo.lock');

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-f004-verify-'));
let r1Out = '';
let r2Out = '';
try {
  const env = { ...process.env, CARGO_NET_OFFLINE: 'true', RUSTFLAGS: '-D warnings', CARGO_TARGET_DIR: tmp };
  delete env.DISPLAY; delete env.WAYLAND_DISPLAY;
  const t = spawnSync('cargo', ['test', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(t.status === 0, `cargo test failed: ${t.stderr || t.stdout}`);
  const r1 = spawnSync('cargo', ['run', '--locked', '--quiet', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(r1.status === 0, `run1 failed: ${r1.stderr}`);
  const r2 = spawnSync('cargo', ['run', '--locked', '--quiet', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(r2.status === 0, `run2 failed: ${r2.stderr}`);
  r1Out = r1.stdout; r2Out = r2.stdout;
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}

requireCond(r1Out === r2Out, 'non-deterministic inventory_cli output');
const rep = JSON.parse(r1Out);
requireCond(rep.m6_item_count === 12 && rep.m6_recipe_count === 7, 'wrong catalog counts');
requireCond(rep.canonical_wood_alias_resolved && rep.alias_collision_rejected && rep.wrong_resource_class_rejected && rep.unapproved_m7_items_rejected === 4, 'RC-R-154 failed');
requireCond(rep.last_item_race_single_winner && rep.last_item_replay_idempotent, 'M6-005 failed');
requireCond(rep.invalid_recipe_denied_unchanged && rep.wrong_station_denied_unchanged && rep.insufficient_inputs_denied_unchanged && rep.full_output_buffer_blocked_unchanged && rep.bootstrap_craft_chain_completed, 'M6-006 failed');
requireCond(rep.m6_026_seeded_ops_executed === 10000 && rep.m6_026_duplicate_replays_injected >= 100 && rep.m6_026_illegal_quantities_rejected >= 100 && rep.m6_026_zero_imbalance_conserved, 'M6-026 failed');

const tracked = [
  'production/features/F-004/wf-inventory-core/Cargo.toml',
  'production/features/F-004/wf-inventory-core/Cargo.lock',
  'production/features/F-004/wf-inventory-core/src/lib.rs',
  'production/features/F-004/wf-inventory-core/src/main.rs',
  'production/features/F-004/verify-wp-f-004.mjs',
];
const inputHashes = Object.fromEntries(tracked.map((rel) => [rel, sha256File(path.join(ROOT, rel))]));

const existing = fs.existsSync(RECEIPT_ABS) ? JSON.parse(fs.readFileSync(RECEIPT_ABS, 'utf8')) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const receipt = {
  schema_version: '1.0',
  work_package: 'WP-F-004',
  milestone: 'M6',
  slice_id: 'M6P-F-004-01_02',
  covered_slices: ['M6P-F-004-01-A', 'M6P-F-004-02-A'],
  work_id: 'WP-F-004-A',
  review_id: 'WP-F-004-B',
  integration_id: 'WP-F-004-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m6_feature',
  runtime_promotion_allowed: true,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : gitOut(['rev-parse', 'HEAD']),
  predecessor_acceptance: {
    work_package: 'WP-F-003',
    path: 'production/features/F-003/wp-f-003-completion-acceptance.v1.0.json',
    sha256: sha256File(f003AccPath),
  },
  write_set: ['production/features/F-004/'],
  review_write_set: ['evidence/m6/WP-F-004/'],
  consumed_interfaces: ['IF-01', 'IF-02', 'IF-06', 'IF-08'],
  command_binding_protocol: {
    commands: [
      'CARGO_NET_OFFLINE=true RUSTFLAGS="-D warnings" cargo test --locked --manifest-path production/features/F-004/wf-inventory-core/Cargo.toml',
      'node production/features/F-004/verify-wp-f-004.mjs --verify-only',
    ],
    input_hashes: inputHashes,
    ledger_sha256: rep.ledger_sha256,
  },
  case_execution: { id: 'M6-005', verdict: 'PASS', scope: 'owned_case' },
  required_local_cases: [
    { id: 'M6-005', verdict: 'PASS', owner: 'WP-F-004', role: 'owned_case' },
    { id: 'M6-006', verdict: 'PASS', owner: 'WP-F-004', role: 'owned_case' },
    { id: 'M6-026', verdict: 'PASS', owner: 'WP-301', role: 'm6_10000_op_conservation_rerun' },
    {
      id: 'RC-R-154',
      verdict: 'PASS',
      owner: 'WP-F-004',
      scope: 'M6 exact starter catalog and canonical wood alias; later resource/manufacturing classes verified M7',
      full_clause_completion_phase: 'M7',
    },
  ],
  runtime_report: rep,
  independent_review: isReviewed
    ? { verdict: 'independently_reviewed', reviewer_conversation_id: reviewerId, review_receipt: 'evidence/m6/WP-F-004/review-receipt.v1.0.json' }
    : null,
  negative_controls_verified: 8,
};

if (!verifyOnly) fs.writeFileSync(RECEIPT_ABS, `${JSON.stringify(receipt, null, 2)}\n`, 'utf8');
else {
  requireCond(existing !== null, 'missing wp-f-004-receipt.v1.0.json');
  requireCond(existing.command_binding_protocol?.ledger_sha256 === rep.ledger_sha256, 'ledger_sha256 mismatch');
}

const subject = verifyOnly ? existing : receipt;
let negPassed = 0;
const runNeg = (n, fn) => { let ok = false; try { fn(); } catch { ok = true; negPassed++; } requireCond(ok, `neg failed: ${n}`); };
runNeg('n1', () => validateSliceReceipt({ ...subject, evidence_level: 'schema_valid_fixture_only', status: 'passed_in_runtime' }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n2', () => validateSliceReceipt(subject, { root: ROOT, branch: 'staging', checkRemoteAncestry: false }));
runNeg('n3', () => validateSliceReceipt({ ...subject, execution_baseline: '3'.repeat(40) }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n4', () => { const t = structuredClone(subject); t.command_binding_protocol.input_hashes['production/features/F-004/verify-wp-f-004.mjs'] = '0'.repeat(64); validateSliceReceipt(t, { root: ROOT, checkRemoteAncestry: false }); });
runNeg('n5', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: subject.work_id } }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n6', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: 'fake' } }, { root: ROOT, reviewReceiptOverride: null, checkRemoteAncestry: false }));
runNeg('n7', () => { const s = structuredClone(subject); s.case_execution.verdict = 'skipped'; s.required_local_cases[0].verdict = 'skipped'; validateSliceReceipt(s, { root: ROOT, expectedMandatoryCases: ['M6-005'], checkRemoteAncestry: false }); });
runNeg('n8', () => validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-005', 'M6-999'], checkRemoteAncestry: false }));

const summary = validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-005', 'M6-006', 'M6-026', 'RC-R-154'], checkRemoteAncestry: false });
console.log(JSON.stringify({
  tool: 'verify-wp-f-004.mjs',
  status: 'PASS',
  mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate',
  receipt_rel: RECEIPT_REL,
  receipt_sha256: sha256File(RECEIPT_ABS),
  ledger_sha256: rep.ledger_sha256,
  negative_controls_passed: negPassed,
  adapter_summary: summary,
}, null, 2));
