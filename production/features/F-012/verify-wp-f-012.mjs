#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M6 (WP-F-012: M6P-F-012-01 & M6P-F-012-02)
 * Verifies:
 *   - M6-014: Starter 4-tier permission matrix (32 cells across storage/machine/placement),
 *             commit-time authorization, mid-action grant revocation with zero mutation & zero leak,
 *             and M8 role hierarchy scope guard.
 *   - M6-017: Controlled non-core outpost damage & idempotent paid repair, protected core immutability,
 *             range/cooldown/permission denials, readable feedback journal, and checked conservation.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const CRATE_DIR = path.join(ROOT, 'production/features/F-012/wf-conflict-core');
const MANIFEST = path.join(CRATE_DIR, 'Cargo.toml');
const RECEIPT_REL = 'production/features/F-012/wp-f-012-receipt.v1.0.json';
const RECEIPT_ABS = path.join(ROOT, RECEIPT_REL);
const FORBIDDEN_RE = /\b(bevy|wgpu|winit|godot|lightyear|tokio|reqwest|hyper|std::net|DefaultHasher|HashMap|HashSet|SystemTime|Instant|rand|unsafe|f32|f64)\b/;

const sha256File = (abs) => createHash('sha256').update(fs.readFileSync(abs)).digest('hex');
const gitOut = (args) => execFileSync('git', args, { cwd: ROOT, encoding: 'utf8' }).trim();
const requireCond = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } };

const args = process.argv.slice(2);
const verifyOnly = args.includes('--verify-only');
let bindReviewer = null;
const bi = args.indexOf('--bind-review');
if (bi !== -1) { bindReviewer = args[bi + 1]; requireCond(bindReviewer && bindReviewer.length >= 8, 'bad reviewer'); }

const f011AccPath = path.join(ROOT, 'production/features/F-011/wp-f-011-completion-acceptance.v1.0.json');
requireCond(fs.existsSync(f011AccPath) && JSON.parse(fs.readFileSync(f011AccPath, 'utf8')).status === 'accepted', 'WP-F-011 not accepted');

for (const f of fs.readdirSync(path.join(CRATE_DIR, 'src')).filter((x) => x.endsWith('.rs'))) {
  const m = fs.readFileSync(path.join(CRATE_DIR, 'src', f), 'utf8').match(FORBIDDEN_RE);
  requireCond(!m, `forbidden token in wf-conflict-core/src/${f}: ${m?.[0]}`);
}
requireCond(fs.existsSync(path.join(CRATE_DIR, 'Cargo.lock')), 'missing wf-conflict-core/Cargo.lock');

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-f012-verify-'));
let out1 = '';
let out2 = '';
try {
  const env = { ...process.env, CARGO_NET_OFFLINE: 'true', RUSTFLAGS: '-D warnings', CARGO_TARGET_DIR: tmp };
  delete env.DISPLAY; delete env.WAYLAND_DISPLAY;

  const tRes = spawnSync('cargo', ['test', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(tRes.status === 0, `cargo test failed:\n${tRes.stdout}\n${tRes.stderr}`);

  const bRes = spawnSync('cargo', ['build', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(bRes.status === 0, `cargo build failed:\n${bRes.stderr}`);

  const bin = path.join(tmp, 'debug', process.platform === 'win32' ? 'conflict_cli.exe' : 'conflict_cli');
  const r1 = spawnSync(bin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  requireCond(r1.status === 0, `run1 failed: ${r1.stderr}`);
  const r2 = spawnSync(bin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  requireCond(r2.status === 0, `run2 failed: ${r2.stderr}`);
  out1 = r1.stdout;
  out2 = r2.stdout;
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}

requireCond(out1 === out2, 'non-deterministic conflict_cli output');
const rep = JSON.parse(out1);
const { m6_014, m6_017 } = rep;

requireCond(
  m6_014.m8_role_hierarchy_rejected &&
    m6_014.matrix_cells_checked === 32 &&
    m6_014.all_matrix_cells_exact &&
    m6_014.zero_leaked_private_state &&
    m6_014.mid_action_revocation_denied_at_commit &&
    m6_014.mid_action_revocation_zero_state_mutation &&
    m6_014.mid_action_revocation_zero_leak,
  `M6-014 failed: ${JSON.stringify(m6_014)}`,
);
requireCond(
  m6_017.protected_core_attack_denied &&
    m6_017.protected_core_hp_unchanged &&
    m6_017.unauthorized_attacker_denied &&
    m6_017.out_of_range_attack_denied &&
    m6_017.legal_damage_applied &&
    m6_017.idempotent_damage_replay_zero_double_hit &&
    m6_017.cooldown_attack_denied &&
    m6_017.unauthorized_repair_denied &&
    m6_017.paid_repair_succeeded &&
    m6_017.idempotent_repair_zero_double_charge &&
    m6_017.repair_cost_consumed_once_wood === 2 &&
    m6_017.repair_cost_consumed_once_scrap === 1 &&
    m6_017.feedback_events_count === 2 &&
    m6_017.snapshot_roundtrip_bit_exact &&
    m6_017.snapshot_tamper_rejected &&
    m6_017.conserved_final,
  `M6-017 failed: ${JSON.stringify(m6_017)}`,
);

const tracked = [
  'production/features/F-012/wf-conflict-core/Cargo.toml',
  'production/features/F-012/wf-conflict-core/Cargo.lock',
  'production/features/F-012/wf-conflict-core/src/lib.rs',
  'production/features/F-012/wf-conflict-core/src/main.rs',
  'production/features/F-012/verify-wp-f-012.mjs',
];
const inputHashes = Object.fromEntries(tracked.map((rel) => [rel, sha256File(path.join(ROOT, rel))]));

const existing = fs.existsSync(RECEIPT_ABS) ? JSON.parse(fs.readFileSync(RECEIPT_ABS, 'utf8')) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const receipt = {
  schema_version: '1.0',
  work_package: 'WP-F-012',
  milestone: 'M6',
  slice_id: 'M6P-F-012-01_02',
  covered_slices: ['M6P-F-012-01-A', 'M6P-F-012-02-A'],
  work_id: 'WP-F-012-A',
  review_id: 'WP-F-012-B',
  integration_id: 'WP-F-012-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m6_feature',
  runtime_promotion_allowed: true,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : gitOut(['rev-parse', 'HEAD']),
  predecessor_acceptances: [
    { work_package: 'WP-F-011', path: 'production/features/F-011/wp-f-011-completion-acceptance.v1.0.json', sha256: sha256File(f011AccPath) },
  ],
  write_set: ['production/features/F-012/'],
  review_write_set: ['evidence/m6/WP-F-012/'],
  consumed_interfaces: ['IF-01', 'IF-06', 'IF-07'],
  command_binding_protocol: {
    commands: [
      'CARGO_NET_OFFLINE=true RUSTFLAGS="-D warnings" cargo test --locked --manifest-path production/features/F-012/wf-conflict-core/Cargo.toml',
      'node production/features/F-012/verify-wp-f-012.mjs --verify-only',
    ],
    input_hashes: inputHashes,
    deterministic_digests: {
      conflict_sha256: rep.conflict_sha256,
    },
  },
  case_execution: { id: 'M6-014', verdict: 'PASS', scope: 'owned_case' },
  required_local_cases: [
    { id: 'M6-014', verdict: 'PASS', owner: 'WP-F-012', role: 'owned_case' },
    { id: 'M6-017', verdict: 'PASS', owner: 'WP-F-012', role: 'owned_case' },
  ],
  runtime_report: rep,
  independent_review: isReviewed
    ? { verdict: 'independently_reviewed', reviewer_conversation_id: reviewerId, review_receipt: 'evidence/m6/WP-F-012/review-receipt.v1.0.json' }
    : null,
  negative_controls_verified: 8,
};

if (!verifyOnly) fs.writeFileSync(RECEIPT_ABS, `${JSON.stringify(receipt, null, 2)}\n`, 'utf8');
else {
  requireCond(existing !== null, 'missing wp-f-012-receipt.v1.0.json');
  requireCond(JSON.stringify(existing.command_binding_protocol?.input_hashes) === JSON.stringify(receipt.command_binding_protocol.input_hashes), 'input_hashes keyset/digest mismatch');
  requireCond(JSON.stringify(existing.command_binding_protocol?.deterministic_digests) === JSON.stringify(receipt.command_binding_protocol.deterministic_digests), 'deterministic digests mismatch');
  requireCond(JSON.stringify(existing.runtime_report) === JSON.stringify(rep), 'runtime_report drift');
  requireCond(JSON.stringify(existing.predecessor_acceptances) === JSON.stringify(receipt.predecessor_acceptances), 'predecessor_acceptances mismatch');
}

const subject = verifyOnly ? existing : receipt;
let negPassed = 0;
const runNeg = (n, fn) => { let ok = false; try { fn(); } catch { ok = true; negPassed++; } requireCond(ok, `neg failed: ${n}`); };
runNeg('n1', () => validateSliceReceipt({ ...subject, evidence_level: 'schema_valid_fixture_only', status: 'passed_in_runtime' }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n2', () => validateSliceReceipt(subject, { root: ROOT, branch: 'staging', checkRemoteAncestry: false }));
runNeg('n3', () => validateSliceReceipt({ ...subject, execution_baseline: 'b'.repeat(40) }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n4', () => { const t = structuredClone(subject); t.command_binding_protocol.input_hashes['production/features/F-012/verify-wp-f-012.mjs'] = '0'.repeat(64); validateSliceReceipt(t, { root: ROOT, checkRemoteAncestry: false }); });
runNeg('n5', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: subject.work_id } }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n6', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: 'fake' } }, { root: ROOT, reviewReceiptOverride: null, checkRemoteAncestry: false }));
runNeg('n7', () => { const s = structuredClone(subject); s.case_execution.verdict = 'skipped'; s.required_local_cases[0].verdict = 'skipped'; validateSliceReceipt(s, { root: ROOT, expectedMandatoryCases: ['M6-014'], checkRemoteAncestry: false }); });
runNeg('n8', () => validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-014', 'M6-999'], checkRemoteAncestry: false }));

const summary = validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-014', 'M6-017'], checkRemoteAncestry: false });
console.log(JSON.stringify({
  tool: 'verify-wp-f-012.mjs',
  status: 'PASS',
  mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate',
  receipt_rel: RECEIPT_REL,
  receipt_sha256: sha256File(RECEIPT_ABS),
  conflict_sha256: rep.conflict_sha256,
  negative_controls_passed: negPassed,
  adapter_summary: summary,
}, null, 2));
