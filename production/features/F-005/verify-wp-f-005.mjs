#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M6 (WP-F-005: M6P-F-005-01 & M6P-F-005-02)
 * Verifies M6-007 (valid placement, overlap/range/permission/duplicate denials, dismantle refund & content preservation)
 * and RC-R-115 (M6 bounded hybrid snap/anchor rules, yaw-rotated bounds, bounded support failure, no M7 features).
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const CRATE_DIR = path.join(ROOT, 'production/features/F-005/wf-construction-core');
const MANIFEST = path.join(CRATE_DIR, 'Cargo.toml');
const RECEIPT_REL = 'production/features/F-005/wp-f-005-receipt.v1.0.json';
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

const f004AccPath = path.join(ROOT, 'production/features/F-004/wp-f-004-completion-acceptance.v1.0.json');
requireCond(fs.existsSync(f004AccPath) && JSON.parse(fs.readFileSync(f004AccPath, 'utf8')).status === 'accepted', 'WP-F-004 not accepted');

for (const f of fs.readdirSync(path.join(CRATE_DIR, 'src')).filter((x) => x.endsWith('.rs'))) {
  const m = fs.readFileSync(path.join(CRATE_DIR, 'src', f), 'utf8').match(FORBIDDEN_RE);
  requireCond(!m, `forbidden token in ${f}: ${m?.[0]}`);
}
requireCond(fs.existsSync(path.join(CRATE_DIR, 'Cargo.lock')), 'missing Cargo.lock');

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-f005-verify-'));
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

requireCond(r1Out === r2Out, 'non-deterministic construction_cli output');
const rep = JSON.parse(r1Out);
requireCond(rep.m6_build_catalog_count === 12 && rep.valid_foundation_placed && rep.duplicate_request_idempotent_single_entity_and_cost && rep.idempotency_conflict_rejected && rep.snap_mode_idempotency_conflict_rejected, 'placement/idempotency failed');
requireCond(rep.yaw_rotated_workbench_placed_on_foundation && rep.yaw_rotated_overlap_rejected && rep.out_of_range_rejected && rep.permission_denied_rejected && rep.off_grid_snap_rejected && rep.unsupported_floating_placement_rejected && rep.requires_support_ground_placement_rejected, 'geometry/support denials failed');
requireCond(rep.m7_features_rejected_count === 4 && rep.blueprint_valid_roundtrip_passed && rep.blueprint_digest_mismatch_rejected && rep.blueprint_entity_tamper_rejected, 'RC-R-115 M7/blueprint checks failed');
requireCond(rep.dismantle_foundation_with_dependent_blocked && rep.dismantle_workbench_exact_refund_and_contents_preserved && rep.repeat_dismantle_rejected_no_duplicate_refund && rep.dismantle_foundation_exact_refund, 'dismantle failed');
requireCond(rep.final_wood_conserved === 30 && rep.final_stone_conserved === 20 && rep.final_scrap_conserved === 10 && rep.final_iron_ore_preserved_from_contents_and_res === 5, 'exact refund/conservation failed');

const tracked = [
  'production/features/F-005/wf-construction-core/Cargo.toml',
  'production/features/F-005/wf-construction-core/Cargo.lock',
  'production/features/F-005/wf-construction-core/src/lib.rs',
  'production/features/F-005/wf-construction-core/src/main.rs',
  'production/features/F-005/verify-wp-f-005.mjs',
];
const inputHashes = Object.fromEntries(tracked.map((rel) => [rel, sha256File(path.join(ROOT, rel))]));

const existing = fs.existsSync(RECEIPT_ABS) ? JSON.parse(fs.readFileSync(RECEIPT_ABS, 'utf8')) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const receipt = {
  schema_version: '1.0',
  work_package: 'WP-F-005',
  milestone: 'M6',
  slice_id: 'M6P-F-005-01_02',
  covered_slices: ['M6P-F-005-01-A', 'M6P-F-005-02-A'],
  work_id: 'WP-F-005-A',
  review_id: 'WP-F-005-B',
  integration_id: 'WP-F-005-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m6_feature',
  runtime_promotion_allowed: true,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : gitOut(['rev-parse', 'HEAD']),
  predecessor_acceptance: {
    work_package: 'WP-F-004',
    path: 'production/features/F-004/wp-f-004-completion-acceptance.v1.0.json',
    sha256: sha256File(f004AccPath),
  },
  write_set: ['production/features/F-005/'],
  review_write_set: ['evidence/m6/WP-F-005/'],
  consumed_interfaces: ['IF-01', 'IF-02', 'IF-05', 'IF-06', 'IF-08'],
  command_binding_protocol: {
    commands: [
      'CARGO_NET_OFFLINE=true RUSTFLAGS="-D warnings" cargo test --locked --manifest-path production/features/F-005/wf-construction-core/Cargo.toml',
      'node production/features/F-005/verify-wp-f-005.mjs --verify-only',
    ],
    input_hashes: inputHashes,
    world_sha256: rep.world_sha256,
  },
  case_execution: { id: 'M6-007', verdict: 'PASS', scope: 'owned_case' },
  required_local_cases: [
    { id: 'M6-007', verdict: 'PASS', owner: 'WP-F-005', role: 'owned_case' },
    {
      id: 'RC-R-115',
      verdict: 'PASS',
      owner: 'WP-F-005',
      scope: 'M6 starter construction only; later snap/support/blueprint categories verified under M7',
      full_clause_completion_phase: 'M7',
    },
  ],
  runtime_report: rep,
  independent_review: isReviewed
    ? { verdict: 'independently_reviewed', reviewer_conversation_id: reviewerId, review_receipt: 'evidence/m6/WP-F-005/review-receipt.v1.0.json' }
    : null,
  negative_controls_verified: 8,
};

if (!verifyOnly) fs.writeFileSync(RECEIPT_ABS, `${JSON.stringify(receipt, null, 2)}\n`, 'utf8');
else {
  requireCond(existing !== null, 'missing wp-f-005-receipt.v1.0.json');
  requireCond(existing.command_binding_protocol?.world_sha256 === rep.world_sha256, 'world_sha256 mismatch');
}

const subject = verifyOnly ? existing : receipt;
let negPassed = 0;
const runNeg = (n, fn) => { let ok = false; try { fn(); } catch { ok = true; negPassed++; } requireCond(ok, `neg failed: ${n}`); };
runNeg('n1', () => validateSliceReceipt({ ...subject, evidence_level: 'schema_valid_fixture_only', status: 'passed_in_runtime' }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n2', () => validateSliceReceipt(subject, { root: ROOT, branch: 'staging', checkRemoteAncestry: false }));
runNeg('n3', () => validateSliceReceipt({ ...subject, execution_baseline: '5'.repeat(40) }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n4', () => { const t = structuredClone(subject); t.command_binding_protocol.input_hashes['production/features/F-005/verify-wp-f-005.mjs'] = '0'.repeat(64); validateSliceReceipt(t, { root: ROOT, checkRemoteAncestry: false }); });
runNeg('n5', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: subject.work_id } }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n6', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: 'fake' } }, { root: ROOT, reviewReceiptOverride: null, checkRemoteAncestry: false }));
runNeg('n7', () => { const s = structuredClone(subject); s.case_execution.verdict = 'skipped'; s.required_local_cases[0].verdict = 'skipped'; validateSliceReceipt(s, { root: ROOT, expectedMandatoryCases: ['M6-007'], checkRemoteAncestry: false }); });
runNeg('n8', () => validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-007', 'M6-999'], checkRemoteAncestry: false }));

const summary = validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-007', 'RC-R-115'], checkRemoteAncestry: false });
console.log(JSON.stringify({
  tool: 'verify-wp-f-005.mjs',
  status: 'PASS',
  mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate',
  receipt_rel: RECEIPT_REL,
  receipt_sha256: sha256File(RECEIPT_ABS),
  world_sha256: rep.world_sha256,
  negative_controls_passed: negPassed,
  adapter_summary: summary,
}, null, 2));
