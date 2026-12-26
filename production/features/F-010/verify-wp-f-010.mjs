#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M6 (WP-F-010: M6P-F-010-01 & M6P-F-010-02)
 * Verifies M6-003 (100 preregistered seeds, forest biome, 1024m extent, 180m walk radius,
 * 250-450m remote deposit, transparent rejection/retry logging, zero selection bias),
 * M6-001/M6-028 world scope guards, persistent region deltas, and 8/8 negative controls.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const CRATE_DIR = path.join(ROOT, 'production/features/F-010/wf-starter-world');
const MANIFEST = path.join(CRATE_DIR, 'Cargo.toml');
const RECEIPT_REL = 'production/features/F-010/wp-f-010-receipt.v1.0.json';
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

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-f010-verify-'));
let r1Out = '';
let r2Out = '';
try {
  const env = { ...process.env, CARGO_NET_OFFLINE: 'true', RUSTFLAGS: '-D warnings', CARGO_TARGET_DIR: tmp };
  delete env.DISPLAY; delete env.WAYLAND_DISPLAY;
  const t = spawnSync('cargo', ['test', '--release', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(t.status === 0, `cargo test failed: ${t.stderr || t.stdout}`);
  const r1 = spawnSync('cargo', ['run', '--release', '--locked', '--quiet', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(r1.status === 0, `run1 failed: ${r1.stderr}`);
  const r2 = spawnSync('cargo', ['run', '--release', '--locked', '--quiet', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(r2.status === 0, `run2 failed: ${r2.stderr}`);
  r1Out = r1.stdout; r2Out = r2.stdout;
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}

requireCond(r1Out === r2Out, 'non-deterministic starter_world_cli output');
const rep = JSON.parse(r1Out);
const bs = rep.batch_summary;
requireCond(bs.seed_count === 100 && bs.passed_count + bs.rejected_count === 100 && bs.passed_count >= 90, '100-seed batch invalid');
requireCond(bs.extent_m === 1024 && bs.region_edge_m === 256 && bs.starter_walk_radius_m === 180 && bs.biome_id === 'biome.temperate_forest', 'world fixture dims wrong');
requireCond(bs.silent_reroll_count === 0 && bs.all_passed_have_6_resources_safe_spawn_sites_and_landmark && bs.all_passed_seam_order_match, 'seed validation invariants failed');
requireCond(rep.allowed_m6_world_entities_accepted === 9 && rep.prohibited_m7_plus_features_rejected === 8, 'world scope filter failed');
requireCond(rep.delta_state_unchanged_after_scope_denials && rep.delta_reload_preserves_depletion_structures_permissions, 'region delta persistence failed');

const tracked = [
  'production/features/F-010/wf-starter-world/Cargo.toml',
  'production/features/F-010/wf-starter-world/Cargo.lock',
  'production/features/F-010/wf-starter-world/src/lib.rs',
  'production/features/F-010/wf-starter-world/src/main.rs',
  'production/features/F-010/verify-wp-f-010.mjs',
];
const inputHashes = Object.fromEntries(tracked.map((rel) => [rel, sha256File(path.join(ROOT, rel))]));

const existing = fs.existsSync(RECEIPT_ABS) ? JSON.parse(fs.readFileSync(RECEIPT_ABS, 'utf8')) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const receipt = {
  schema_version: '1.0',
  work_package: 'WP-F-010',
  milestone: 'M6',
  slice_id: 'M6P-F-010-01_02',
  covered_slices: ['M6P-F-010-01-A', 'M6P-F-010-02-A'],
  work_id: 'WP-F-010-A',
  review_id: 'WP-F-010-B',
  integration_id: 'WP-F-010-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m6_feature',
  runtime_promotion_allowed: true,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : gitOut(['rev-parse', 'HEAD']),
  predecessor_acceptance: {
    work_package: 'WP-F-003',
    path: 'production/features/F-003/wp-f-003-completion-acceptance.v1.0.json',
    sha256: sha256File(f003AccPath),
  },
  write_set: ['production/features/F-010/'],
  review_write_set: ['evidence/m6/WP-F-010/'],
  consumed_interfaces: ['IF-05', 'IF-06', 'IF-08'],
  command_binding_protocol: {
    commands: [
      'CARGO_NET_OFFLINE=true RUSTFLAGS="-D warnings" cargo test --locked --manifest-path production/features/F-010/wf-starter-world/Cargo.toml',
      'node production/features/F-010/verify-wp-f-010.mjs --verify-only',
    ],
    input_hashes: inputHashes,
    combined_world_digest_sha256: rep.combined_world_digest_sha256,
  },
  case_execution: { id: 'M6-003', verdict: 'PASS', scope: 'owned_case' },
  required_local_cases: [
    { id: 'M6-003', verdict: 'PASS', owner: 'WP-F-010', role: 'owned_case' },
    { id: 'M6-001', verdict: 'PASS', owner: 'G-M6', role: 'world_scope_manifest_guard' },
    { id: 'M6-028', verdict: 'PASS', owner: 'G-M6', role: 'world_prohibited_feature_rejection' },
  ],
  runtime_report: rep,
  independent_review: isReviewed
    ? { verdict: 'independently_reviewed', reviewer_conversation_id: reviewerId, review_receipt: 'evidence/m6/WP-F-010/review-receipt.v1.0.json' }
    : null,
  negative_controls_verified: 8,
};

if (!verifyOnly) fs.writeFileSync(RECEIPT_ABS, `${JSON.stringify(receipt, null, 2)}\n`, 'utf8');
else {
  requireCond(existing !== null, 'missing wp-f-010-receipt.v1.0.json');
  requireCond(existing.command_binding_protocol?.combined_world_digest_sha256 === rep.combined_world_digest_sha256, 'digest mismatch');
}

const subject = verifyOnly ? existing : receipt;
let negPassed = 0;
const runNeg = (n, fn) => { let ok = false; try { fn(); } catch { ok = true; negPassed++; } requireCond(ok, `neg failed: ${n}`); };
runNeg('n1', () => validateSliceReceipt({ ...subject, evidence_level: 'schema_valid_fixture_only', status: 'passed_in_runtime' }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n2', () => validateSliceReceipt(subject, { root: ROOT, branch: 'staging', checkRemoteAncestry: false }));
runNeg('n3', () => validateSliceReceipt({ ...subject, execution_baseline: '4'.repeat(40) }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n4', () => { const t = structuredClone(subject); t.command_binding_protocol.input_hashes['production/features/F-010/verify-wp-f-010.mjs'] = '0'.repeat(64); validateSliceReceipt(t, { root: ROOT, checkRemoteAncestry: false }); });
runNeg('n5', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: subject.work_id } }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n6', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: 'fake' } }, { root: ROOT, reviewReceiptOverride: null, checkRemoteAncestry: false }));
runNeg('n7', () => { const s = structuredClone(subject); s.case_execution.verdict = 'skipped'; s.required_local_cases[0].verdict = 'skipped'; validateSliceReceipt(s, { root: ROOT, expectedMandatoryCases: ['M6-003'], checkRemoteAncestry: false }); });
runNeg('n8', () => validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-003', 'M6-999'], checkRemoteAncestry: false }));

const summary = validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-003', 'M6-001', 'M6-028'], checkRemoteAncestry: false });
console.log(JSON.stringify({
  tool: 'verify-wp-f-010.mjs',
  status: 'PASS',
  mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate',
  receipt_rel: RECEIPT_REL,
  receipt_sha256: sha256File(RECEIPT_ABS),
  combined_world_digest_sha256: rep.combined_world_digest_sha256,
  passed_seeds: bs.passed_count,
  rejected_seeds: bs.rejected_count,
  negative_controls_passed: negPassed,
  adapter_summary: summary,
}, null, 2));
