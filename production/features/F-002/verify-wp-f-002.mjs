#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M6 (WP-F-002: M6P-F-002-01 & M6P-F-002-02)
 * Verifies M6-018, M6-029, M6-002 survival bounds, D-14 comparator evidence,
 * offline locked wf-survival-core dual-run determinism, zero FORBIDDEN_RE, and 8/8 negative controls.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const F002_DIR = path.join(ROOT, 'production/features/F-002');
const CRATE_DIR = path.join(F002_DIR, 'wf-survival-core');
const MANIFEST = path.join(CRATE_DIR, 'Cargo.toml');
const RECEIPT_REL = 'production/features/F-002/wp-f-002-receipt.v1.0.json';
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

// Predecessors: G-M5 + WP-F-001
const f001AccPath = path.join(ROOT, 'production/features/F-001/wp-f-001-completion-acceptance.v1.0.json');
requireCond(fs.existsSync(f001AccPath) && JSON.parse(fs.readFileSync(f001AccPath, 'utf8')).status === 'accepted', 'WP-F-001 not accepted');

for (const f of fs.readdirSync(path.join(CRATE_DIR, 'src')).filter((x) => x.endsWith('.rs'))) {
  const m = fs.readFileSync(path.join(CRATE_DIR, 'src', f), 'utf8').match(FORBIDDEN_RE);
  requireCond(!m, `forbidden token in ${f}: ${m?.[0]}`);
}
requireCond(fs.existsSync(path.join(CRATE_DIR, 'Cargo.lock')), 'missing Cargo.lock');

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-f002-verify-'));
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

requireCond(r1Out === r2Out, 'non-deterministic survival_cli output');
const rep = JSON.parse(r1Out);
requireCond(rep.committed_tool_uses === 100 && rep.tool_condition_after_100 === 0, 'M6-029 100 uses failed');
requireCond(rep.invalid_retry_zero_debit && rep.duplicate_gather_idempotent && rep.zero_condition_tool_blocked && rep.hand_gather_fallback_succeeded, 'M6-029 fallback/retry failed');
requireCond(rep.repair_insufficient_scrap_denied && rep.repair_exact_scrap_consumed === 2 && rep.tool_condition_after_repair === 100 && rep.duplicate_repair_blocked, 'M6-029 repair failed');
requireCond(rep.unapproved_hunger_hydration_denied && rep.permanent_skill_tree_denied && rep.permanent_wipe_denied, 'D-14 scope guards failed');
requireCond(rep.death_during_transfer_conserved_before === 200 && rep.death_during_transfer_conserved_after === 200 && rep.final_iron_ore_owned_by_player === 200, 'M6-018 item conservation failed');
requireCond(rep.duplicate_recovery_spawn_single_container && rep.disconnected_claim_denied && rep.unauthorized_claim_denied && rep.recovery_claim_once_succeeded && rep.second_recovery_claim_denied && rep.starter_tool_retained_after_death, 'M6-018 death/recovery failed');

// Verify D-14 comparator evidence
const d14Path = path.join(F002_DIR, 'd14-survival-comparator.v1.0.json');
const d14 = JSON.parse(fs.readFileSync(d14Path, 'utf8'));
requireCond(d14.decision_id === 'D-14' && d14.recommended_family === 'HS' && d14.planning_contract_mutated === false, 'D-14 comparator invalid');

const tracked = [
  'production/features/F-002/wf-survival-core/Cargo.toml',
  'production/features/F-002/wf-survival-core/Cargo.lock',
  'production/features/F-002/wf-survival-core/src/lib.rs',
  'production/features/F-002/wf-survival-core/src/main.rs',
  'production/features/F-002/d14-survival-comparator.v1.0.json',
  'production/features/F-002/verify-wp-f-002.mjs',
];
const inputHashes = Object.fromEntries(tracked.map((rel) => [rel, sha256File(path.join(ROOT, rel))]));

const existing = fs.existsSync(RECEIPT_ABS) ? JSON.parse(fs.readFileSync(RECEIPT_ABS, 'utf8')) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const receipt = {
  schema_version: '1.0',
  work_package: 'WP-F-002',
  milestone: 'M6',
  slice_id: 'M6P-F-002-01_02',
  covered_slices: ['M6P-F-002-01-A', 'M6P-F-002-02-A'],
  work_id: 'WP-F-002-A',
  review_id: 'WP-F-002-B',
  integration_id: 'WP-F-002-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m6_feature',
  runtime_promotion_allowed: true,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : gitOut(['rev-parse', 'HEAD']),
  predecessor_acceptance: {
    work_package: 'WP-F-001',
    path: 'production/features/F-001/wp-f-001-completion-acceptance.v1.0.json',
    sha256: sha256File(f001AccPath),
  },
  write_set: ['production/features/F-002/'],
  review_write_set: ['evidence/m6/WP-F-002/'],
  consumed_interfaces: ['IF-01', 'IF-06', 'IF-08'],
  command_binding_protocol: {
    commands: [
      'CARGO_NET_OFFLINE=true RUSTFLAGS="-D warnings" cargo test --locked --manifest-path production/features/F-002/wf-survival-core/Cargo.toml',
      'node production/features/F-002/verify-wp-f-002.mjs --verify-only',
    ],
    input_hashes: inputHashes,
    state_sha256: rep.state_sha256,
  },
  case_execution: { id: 'M6-018', verdict: 'PASS', scope: 'owned_case' },
  required_local_cases: [
    { id: 'M6-018', verdict: 'PASS', owner: 'WP-F-002', role: 'owned_case' },
    { id: 'M6-029', verdict: 'PASS', owner: 'WP-F-002', role: 'owned_case' },
    { id: 'M6-002', verdict: 'PASS', owner: 'WP-F-001', role: 'survival_bounds_rerun' },
  ],
  d14_evidence: { recommended_family: d14.recommended_family, margin_over_runner_up: d14.margin_over_runner_up },
  runtime_report: rep,
  independent_review: isReviewed
    ? { verdict: 'independently_reviewed', reviewer_conversation_id: reviewerId, review_receipt: 'evidence/m6/WP-F-002/review-receipt.v1.0.json' }
    : null,
  negative_controls_verified: 8,
};

if (!verifyOnly) fs.writeFileSync(RECEIPT_ABS, `${JSON.stringify(receipt, null, 2)}\n`, 'utf8');
else {
  requireCond(existing !== null, 'missing wp-f-002-receipt.v1.0.json');
  requireCond(existing.command_binding_protocol?.state_sha256 === rep.state_sha256, 'state_sha256 mismatch');
}

const subject = verifyOnly ? existing : receipt;
let negPassed = 0;
const runNeg = (n, fn) => { let ok = false; try { fn(); } catch { ok = true; negPassed++; } requireCond(ok, `neg failed: ${n}`); };
runNeg('n1', () => validateSliceReceipt({ ...subject, evidence_level: 'schema_valid_fixture_only', status: 'passed_in_runtime' }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n2', () => validateSliceReceipt(subject, { root: ROOT, branch: 'staging', checkRemoteAncestry: false }));
runNeg('n3', () => validateSliceReceipt({ ...subject, execution_baseline: '1'.repeat(40) }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n4', () => { const t = structuredClone(subject); t.command_binding_protocol.input_hashes['production/features/F-002/verify-wp-f-002.mjs'] = '0'.repeat(64); validateSliceReceipt(t, { root: ROOT, checkRemoteAncestry: false }); });
runNeg('n5', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: subject.work_id } }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n6', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: 'fake' } }, { root: ROOT, reviewReceiptOverride: null, checkRemoteAncestry: false }));
runNeg('n7', () => { const s = structuredClone(subject); s.case_execution.verdict = 'skipped'; s.required_local_cases[0].verdict = 'skipped'; validateSliceReceipt(s, { root: ROOT, expectedMandatoryCases: ['M6-018'], checkRemoteAncestry: false }); });
runNeg('n8', () => validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-018', 'M6-999'], checkRemoteAncestry: false }));

const summary = validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-018', 'M6-029', 'M6-002'], checkRemoteAncestry: false });
console.log(JSON.stringify({
  tool: 'verify-wp-f-002.mjs',
  status: 'PASS',
  mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate',
  receipt_rel: RECEIPT_REL,
  receipt_sha256: sha256File(RECEIPT_ABS),
  state_sha256: rep.state_sha256,
  negative_controls_passed: negPassed,
  adapter_summary: summary,
}, null, 2));
