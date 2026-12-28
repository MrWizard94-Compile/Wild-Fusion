#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M6 (WP-F-007: M6P-F-007-01 & M6P-F-007-02)
 * Verifies:
 *   - M6-010: Directed 0 kW conveyor belt (2 items/s = 500 ms/cell), cross-region boundary escrow handoff,
 *             full-destination backpressure, deterministic removal returning all in-transit & boundary-escrow
 *             items to owner inventory, and read-only visual projection non-authority.
 *   - M6-011: Electric assembler (4 kW on real wf-power-core 10 kW generator grid) executing
 *             recipe.mechanical_parts (6s) and recipe.basic_circuit (8s), strictly zero progress while
 *             NoPower or OutputBlocked, plus paid expansion consuming manufactured outputs.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const CRATE_DIR = path.join(ROOT, 'production/features/F-007/wf-automation-core');
const MANIFEST = path.join(CRATE_DIR, 'Cargo.toml');
const RECEIPT_REL = 'production/features/F-007/wp-f-007-receipt.v1.0.json';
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

const f006AccPath = path.join(ROOT, 'production/features/F-006/wp-f-006-completion-acceptance.v1.0.json');
const f008AccPath = path.join(ROOT, 'production/features/F-008/wp-f-008-completion-acceptance.v1.0.json');
requireCond(fs.existsSync(f006AccPath) && JSON.parse(fs.readFileSync(f006AccPath, 'utf8')).status === 'accepted', 'WP-F-006 not accepted');
requireCond(fs.existsSync(f008AccPath) && JSON.parse(fs.readFileSync(f008AccPath, 'utf8')).status === 'accepted', 'WP-F-008 not accepted');

for (const f of fs.readdirSync(path.join(CRATE_DIR, 'src')).filter((x) => x.endsWith('.rs'))) {
  const m = fs.readFileSync(path.join(CRATE_DIR, 'src', f), 'utf8').match(FORBIDDEN_RE);
  requireCond(!m, `forbidden token in wf-automation-core/src/${f}: ${m?.[0]}`);
}
requireCond(fs.existsSync(path.join(CRATE_DIR, 'Cargo.lock')), 'missing wf-automation-core/Cargo.lock');

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-f007-verify-'));
let out1 = '';
let out2 = '';
try {
  const env = { ...process.env, CARGO_NET_OFFLINE: 'true', RUSTFLAGS: '-D warnings', CARGO_TARGET_DIR: tmp };
  delete env.DISPLAY; delete env.WAYLAND_DISPLAY;

  const tRes = spawnSync('cargo', ['test', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(tRes.status === 0, `cargo test failed:\n${tRes.stdout}\n${tRes.stderr}`);

  const bRes = spawnSync('cargo', ['build', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(bRes.status === 0, `cargo build failed:\n${bRes.stderr}`);

  const bin = path.join(tmp, 'debug', process.platform === 'win32' ? 'automation_cli.exe' : 'automation_cli');
  const r1 = spawnSync(bin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  requireCond(r1.status === 0, `run1 failed: ${r1.stderr}`);
  const r2 = spawnSync(bin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  requireCond(r2.status === 0, `run2 failed: ${r2.stderr}`);
  out1 = r1.stdout;
  out2 = r2.stdout;
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}

requireCond(out1 === out2, 'non-deterministic automation_cli output');
const rep = JSON.parse(out1);
const { m6_010, m6_011 } = rep;

requireCond(rep.recipes_verified === 3, 'expected 3 recipes verified');
requireCond(
  m6_010.belt_items_per_sec === 2 &&
    m6_010.belt_power_kw === 0 &&
    m6_010.belt_timing_boundary_verified &&
    m6_010.same_tick_escrow_pacing_enforced &&
    m6_010.backpressure_release_clamped &&
    m6_010.wrong_direction_rejected &&
    m6_010.boundary_items_delivered_to_dst === 4 &&
    m6_010.settled_boundary_tx_count === 6 &&
    m6_010.upstream_full_belt_rejected_zero_debit &&
    m6_010.escrow_settled_after_dest_drain &&
    m6_010.backpressure_events >= 1 &&
    m6_010.in_transit_before_removal === 3 &&
    m6_010.active_escrow_before_removal === 1 &&
    m6_010.recovered_to_owner_inventory === 4 &&
    m6_010.idempotent_removal_no_double_return &&
    m6_010.visual_projection_mutation_zero_effect &&
    m6_010.visual_as_authority_rejected &&
    m6_010.conserved_after_m6_010,
  `M6-010 verification failed: ${JSON.stringify(m6_010)}`,
);
requireCond(
  m6_011.assembler_demand_kw === 4 &&
    m6_011.allocated_kw_when_powered === 4 &&
    m6_011.unpowered_start_rejected &&
    m6_011.mid_run_outage_zero_progress_ms === 10000 &&
    m6_011.mechanical_parts_exact_6000ms &&
    m6_011.blocked_output_zero_progress_ms === 15000 &&
    m6_011.blocked_output_start_rejected &&
    m6_011.unblocked_emitted_once &&
    m6_011.basic_circuit_exact_8000ms &&
    m6_011.paid_conveyor_segment_crafted &&
    m6_011.paid_expansion_belt_operational &&
    m6_011.expansion_belt_delivered_items === 2 &&
    m6_011.paid_circuit_expansion_unlocked &&
    m6_011.snapshot_roundtrip_bit_exact &&
    m6_011.snapshot_tamper_rejected &&
    m6_011.snapshot_key_identity_mismatch_rejected &&
    m6_011.conserved_final &&
    m6_011.recipe_completions['recipe.mechanical_parts'] === 2 &&
    m6_011.recipe_completions['recipe.basic_circuit'] === 1,
  `M6-011 verification failed: ${JSON.stringify(m6_011)}`,
);

const tracked = [
  'production/features/F-007/wf-automation-core/Cargo.toml',
  'production/features/F-007/wf-automation-core/Cargo.lock',
  'production/features/F-007/wf-automation-core/src/lib.rs',
  'production/features/F-007/wf-automation-core/src/main.rs',
  'production/features/F-007/verify-wp-f-007.mjs',
];
const inputHashes = Object.fromEntries(tracked.map((rel) => [rel, sha256File(path.join(ROOT, rel))]));

const existing = fs.existsSync(RECEIPT_ABS) ? JSON.parse(fs.readFileSync(RECEIPT_ABS, 'utf8')) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const receipt = {
  schema_version: '1.0',
  work_package: 'WP-F-007',
  milestone: 'M6',
  slice_id: 'M6P-F-007-01_02',
  covered_slices: ['M6P-F-007-01-A', 'M6P-F-007-02-A'],
  work_id: 'WP-F-007-A',
  review_id: 'WP-F-007-B',
  integration_id: 'WP-F-007-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m6_feature',
  runtime_promotion_allowed: true,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : gitOut(['rev-parse', 'HEAD']),
  predecessor_acceptances: [
    { work_package: 'WP-F-006', path: 'production/features/F-006/wp-f-006-completion-acceptance.v1.0.json', sha256: sha256File(f006AccPath) },
    { work_package: 'WP-F-008', path: 'production/features/F-008/wp-f-008-completion-acceptance.v1.0.json', sha256: sha256File(f008AccPath) },
  ],
  write_set: ['production/features/F-007/'],
  review_write_set: ['evidence/m6/WP-F-007/'],
  consumed_interfaces: ['IF-02', 'IF-03', 'IF-04', 'IF-06', 'IF-07'],
  command_binding_protocol: {
    commands: [
      'CARGO_NET_OFFLINE=true RUSTFLAGS="-D warnings" cargo test --locked --manifest-path production/features/F-007/wf-automation-core/Cargo.toml',
      'node production/features/F-007/verify-wp-f-007.mjs --verify-only',
    ],
    input_hashes: inputHashes,
    deterministic_digests: {
      automation_sha256: rep.automation_sha256,
      m6_010_sha256: m6_010.m6_010_sha256,
      m6_011_sha256: m6_011.m6_011_sha256,
    },
  },
  case_execution: { id: 'M6-010', verdict: 'PASS', scope: 'owned_case' },
  required_local_cases: [
    { id: 'M6-010', verdict: 'PASS', owner: 'WP-F-007', role: 'owned_case' },
    { id: 'M6-011', verdict: 'PASS', owner: 'WP-F-007', role: 'owned_case' },
  ],
  runtime_report: rep,
  independent_review: isReviewed
    ? { verdict: 'independently_reviewed', reviewer_conversation_id: reviewerId, review_receipt: 'evidence/m6/WP-F-007/review-receipt.v1.0.json' }
    : null,
  negative_controls_verified: 8,
};

if (!verifyOnly) fs.writeFileSync(RECEIPT_ABS, `${JSON.stringify(receipt, null, 2)}\n`, 'utf8');
else {
  requireCond(existing !== null, 'missing wp-f-007-receipt.v1.0.json');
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
runNeg('n4', () => { const t = structuredClone(subject); t.command_binding_protocol.input_hashes['production/features/F-007/verify-wp-f-007.mjs'] = '0'.repeat(64); validateSliceReceipt(t, { root: ROOT, checkRemoteAncestry: false }); });
runNeg('n5', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: subject.work_id } }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n6', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: 'fake' } }, { root: ROOT, reviewReceiptOverride: null, checkRemoteAncestry: false }));
runNeg('n7', () => { const s = structuredClone(subject); s.case_execution.verdict = 'skipped'; s.required_local_cases[0].verdict = 'skipped'; validateSliceReceipt(s, { root: ROOT, expectedMandatoryCases: ['M6-010'], checkRemoteAncestry: false }); });
runNeg('n8', () => validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-010', 'M6-999'], checkRemoteAncestry: false }));

const summary = validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-010', 'M6-011'], checkRemoteAncestry: false });
console.log(JSON.stringify({
  tool: 'verify-wp-f-007.mjs',
  status: 'PASS',
  mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate',
  receipt_rel: RECEIPT_REL,
  receipt_sha256: sha256File(RECEIPT_ABS),
  automation_sha256: rep.automation_sha256,
  m6_010_sha256: m6_010.m6_010_sha256,
  m6_011_sha256: m6_011.m6_011_sha256,
  negative_controls_passed: negPassed,
  adapter_summary: summary,
}, null, 2));
