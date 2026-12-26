#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M6 (WP-F-008: M6P-F-008-01 & M6P-F-008-02)
 * Verifies M6-012 (10 kW generator, 60s coal cycle, 2 kW extractor, 4 kW assembler, overload priority shedding,
 * breaker isolate/reconnect, restart remaining-fuel preservation, mixed-load zero free power)
 * and RC-R-104 (M6 bounded starter topology; M7 storage/renewable/custom-priority/multi-gen/remote network deferred to M7).
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const CRATE_DIR = path.join(ROOT, 'production/features/F-008/wf-electrical-core');
const MANIFEST = path.join(CRATE_DIR, 'Cargo.toml');
const RECEIPT_REL = 'production/features/F-008/wp-f-008-receipt.v1.0.json';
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

const f005AccPath = path.join(ROOT, 'production/features/F-005/wp-f-005-completion-acceptance.v1.0.json');
requireCond(fs.existsSync(f005AccPath) && JSON.parse(fs.readFileSync(f005AccPath, 'utf8')).status === 'accepted', 'WP-F-005 not accepted');

for (const f of fs.readdirSync(path.join(CRATE_DIR, 'src')).filter((x) => x.endsWith('.rs'))) {
  const m = fs.readFileSync(path.join(CRATE_DIR, 'src', f), 'utf8').match(FORBIDDEN_RE);
  requireCond(!m, `forbidden token in ${f}: ${m?.[0]}`);
}
requireCond(fs.existsSync(path.join(CRATE_DIR, 'Cargo.lock')), 'missing Cargo.lock');

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-f008-verify-'));
let r1Out = '';
let r2Out = '';
try {
  const env = { ...process.env, CARGO_NET_OFFLINE: 'true', RUSTFLAGS: '-D warnings', CARGO_TARGET_DIR: tmp };
  delete env.DISPLAY; delete env.WAYLAND_DISPLAY;
  const t = spawnSync('cargo', ['test', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(t.status === 0, `cargo test failed:\n${t.stdout}\n${t.stderr}`);
  const r1 = spawnSync('cargo', ['run', '--locked', '--quiet', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(r1.status === 0, `run1 failed: ${r1.stderr}`);
  const r2 = spawnSync('cargo', ['run', '--locked', '--quiet', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(r2.status === 0, `run2 failed: ${r2.stderr}`);
  r1Out = r1.stdout; r2Out = r2.stdout;
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}

requireCond(r1Out === r2Out, 'non-deterministic electrical_cli output');
const rep = JSON.parse(r1Out);
requireCond(rep.generator_kw_fixture === 10 && rep.coal_cycle_seconds_fixture === 60 && rep.coal_energy_mj_fixture === '600000000', 'generator/coal balance fixture mismatch');
requireCond(rep.extractor_kw_fixture === 2 && rep.assembler_kw_fixture === 4 && rep.belt_kw_fixture === 0, 'consumer balance fixture mismatch');
requireCond(rep.base_load_6kw_all_supplied && rep.overload_14kw_capped_at_10kw_priority_stable && rep.priority_inversion_negative_control_caught, 'allocation/priority checks failed');
requireCond(rep.breaker_isolate_zeroes_target_and_feeds_tier3 && rep.breaker_reconnect_restores_priority_order && rep.unauthorized_mutation_denied_unchanged, 'breaker/permission checks failed');
requireCond(rep.mid_cycle_30s_snapshot_and_tamper_rejected && rep.snapshot_map_key_rename_tamper_rejected && rep.restart_preserved_exact_remaining_fuel_mj === '300000000' && rep.restart_bit_exact_sha256_match && rep.mixed_load_residual_fuel_drains_zero_free_power && rep.post_depletion_zero_free_power_enforced && rep.fuel_conserved_exact, 'restart/fuel conservation checks failed');
requireCond(rep.multi_generator_component_rejected && rep.m7_features_rejected_count === 5 && rep.gratuitous_cable_prerequisite_rejected && rep.remote_span_m7_guard_rejected, 'RC-R-104 M6 scope guards failed');

const tracked = [
  'production/features/F-008/wf-electrical-core/Cargo.toml',
  'production/features/F-008/wf-electrical-core/Cargo.lock',
  'production/features/F-008/wf-electrical-core/src/lib.rs',
  'production/features/F-008/wf-electrical-core/src/main.rs',
  'production/features/F-008/verify-wp-f-008.mjs',
];
const inputHashes = Object.fromEntries(tracked.map((rel) => [rel, sha256File(path.join(ROOT, rel))]));

const existing = fs.existsSync(RECEIPT_ABS) ? JSON.parse(fs.readFileSync(RECEIPT_ABS, 'utf8')) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const receipt = {
  schema_version: '1.0',
  work_package: 'WP-F-008',
  milestone: 'M6',
  slice_id: 'M6P-F-008-01_02',
  covered_slices: ['M6P-F-008-01-A', 'M6P-F-008-02-A'],
  work_id: 'WP-F-008-A',
  review_id: 'WP-F-008-B',
  integration_id: 'WP-F-008-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m6_feature',
  runtime_promotion_allowed: true,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : gitOut(['rev-parse', 'HEAD']),
  predecessor_acceptance: {
    work_package: 'WP-F-005',
    path: 'production/features/F-005/wp-f-005-completion-acceptance.v1.0.json',
    sha256: sha256File(f005AccPath),
  },
  write_set: ['production/features/F-008/'],
  review_write_set: ['evidence/m6/WP-F-008/'],
  consumed_interfaces: ['IF-01', 'IF-02', 'IF-04', 'IF-06'],
  command_binding_protocol: {
    commands: [
      'CARGO_NET_OFFLINE=true RUSTFLAGS="-D warnings" cargo test --locked --manifest-path production/features/F-008/wf-electrical-core/Cargo.toml',
      'node production/features/F-008/verify-wp-f-008.mjs --verify-only',
    ],
    input_hashes: inputHashes,
    electrical_sha256: rep.electrical_sha256,
  },
  case_execution: { id: 'M6-012', verdict: 'PASS', scope: 'owned_case' },
  required_local_cases: [
    { id: 'M6-012', verdict: 'PASS', owner: 'WP-F-008', role: 'owned_case' },
    {
      id: 'RC-R-104',
      verdict: 'PASS',
      owner: 'WP-F-008',
      scope: 'M6 generator/starter topology only; later storage, renewable, priority, multi-generator and remote network only in M7',
      full_clause_completion_phase: 'M7',
    },
  ],
  runtime_report: rep,
  independent_review: isReviewed
    ? { verdict: 'independently_reviewed', reviewer_conversation_id: reviewerId, review_receipt: 'evidence/m6/WP-F-008/review-receipt.v1.0.json' }
    : null,
  negative_controls_verified: 8,
};

if (!verifyOnly) fs.writeFileSync(RECEIPT_ABS, `${JSON.stringify(receipt, null, 2)}\n`, 'utf8');
else {
  requireCond(existing !== null, 'missing wp-f-008-receipt.v1.0.json');
  requireCond(existing.command_binding_protocol?.electrical_sha256 === rep.electrical_sha256, 'electrical_sha256 mismatch');
  requireCond(JSON.stringify(existing.runtime_report) === JSON.stringify(rep), 'runtime_report drift detected');
  requireCond(existing.predecessor_acceptance?.sha256 === sha256File(f005AccPath), 'predecessor acceptance sha256 drift');
}

const subject = verifyOnly ? existing : receipt;
let negPassed = 0;
const runNeg = (n, fn) => { let ok = false; try { fn(); } catch { ok = true; negPassed++; } requireCond(ok, `neg failed: ${n}`); };
runNeg('n1', () => validateSliceReceipt({ ...subject, evidence_level: 'schema_valid_fixture_only', status: 'passed_in_runtime' }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n2', () => validateSliceReceipt(subject, { root: ROOT, branch: 'staging', checkRemoteAncestry: false }));
runNeg('n3', () => validateSliceReceipt({ ...subject, execution_baseline: '8'.repeat(40) }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n4', () => { const t = structuredClone(subject); t.command_binding_protocol.input_hashes['production/features/F-008/verify-wp-f-008.mjs'] = '0'.repeat(64); validateSliceReceipt(t, { root: ROOT, checkRemoteAncestry: false }); });
runNeg('n5', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: subject.work_id } }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n6', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: 'fake' } }, { root: ROOT, reviewReceiptOverride: null, checkRemoteAncestry: false }));
runNeg('n7', () => { const s = structuredClone(subject); s.case_execution.verdict = 'skipped'; s.required_local_cases[0].verdict = 'skipped'; validateSliceReceipt(s, { root: ROOT, expectedMandatoryCases: ['M6-012'], checkRemoteAncestry: false }); });
runNeg('n8', () => validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-012', 'M6-999'], checkRemoteAncestry: false }));

const summary = validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-012', 'RC-R-104'], checkRemoteAncestry: false });
console.log(JSON.stringify({
  tool: 'verify-wp-f-008.mjs',
  status: 'PASS',
  mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate',
  receipt_rel: RECEIPT_REL,
  receipt_sha256: sha256File(RECEIPT_ABS),
  electrical_sha256: rep.electrical_sha256,
  negative_controls_passed: negPassed,
  adapter_summary: summary,
}, null, 2));
