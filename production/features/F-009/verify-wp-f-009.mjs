#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M6 (WP-F-009: M6P-F-009-01 & M6P-F-009-02)
 * Verifies:
 *   - M6-013: All 7 docs/02 §8.2 machine states + denied action, 6 deterministic runtime diagnostic
 *             PNG captures + state logs, redundant non-color shapes/badges/text/recovery hints,
 *             and server-confirmed IF-08 read-only projection.
 *   - RC-R-102 (M6 bounded; M7 extended variants under WP-F-017 remain open): route, buffer, storage,
 *             connection, and permission faults; visible capacity exact ledger parity; all 8 fail-closed
 *             negative controls.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const CRATE_DIR = path.join(ROOT, 'production/features/F-009/wf-diagnostics-core');
const MANIFEST = path.join(CRATE_DIR, 'Cargo.toml');
const RENDERER = path.join(ROOT, 'production/features/F-009/render-captures.py');
const CAPTURES_DIR = path.join(ROOT, 'production/features/F-009/captures');
const RECEIPT_REL = 'production/features/F-009/wp-f-009-receipt.v1.0.json';
const RECEIPT_ABS = path.join(ROOT, RECEIPT_REL);
const FORBIDDEN_RE = /\b(bevy|wgpu|winit|godot|lightyear|tokio|reqwest|hyper|std::net|DefaultHasher|HashMap|HashSet|SystemTime|Instant|rand|unsafe|f32|f64)\b/;

const sha256File = (abs) => createHash('sha256').update(fs.readFileSync(abs)).digest('hex');
const gitOut = (args) => execFileSync('git', args, { cwd: ROOT, encoding: 'utf8' }).trim();
const requireCond = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } };

function resolvePythonWithPil() {
  const candidates = process.platform === 'win32' ? ['python', 'python3'] : ['python3', 'python'];
  for (const bin of candidates) {
    const probe = spawnSync(bin, ['-B', '-c', 'import PIL'], { cwd: ROOT, encoding: 'utf8', timeout: 10_000 });
    if (probe.status === 0) return bin;
  }
  requireCond(false, 'No Python interpreter with Pillow (PIL) available');
}
const PYTHON_BIN = resolvePythonWithPil();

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
  requireCond(!m, `forbidden token in wf-diagnostics-core/src/${f}: ${m?.[0]}`);
}
requireCond(fs.existsSync(path.join(CRATE_DIR, 'Cargo.lock')), 'missing wf-diagnostics-core/Cargo.lock');

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-f009-verify-'));
let out1 = '';
let out2 = '';
let renderedPixelHashes = {};
let committedCaptureFileHashes = {};
try {
  const env = { ...process.env, CARGO_NET_OFFLINE: 'true', RUSTFLAGS: '-D warnings', CARGO_TARGET_DIR: tmp };
  delete env.DISPLAY; delete env.WAYLAND_DISPLAY;

  const tRes = spawnSync('cargo', ['test', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(tRes.status === 0, `cargo test failed:\n${tRes.stdout}\n${tRes.stderr}`);

  const bRes = spawnSync('cargo', ['build', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(bRes.status === 0, `cargo build failed:\n${bRes.stderr}`);

  const bin = path.join(tmp, 'debug', process.platform === 'win32' ? 'diagnostics_cli.exe' : 'diagnostics_cli');
  const r1 = spawnSync(bin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  requireCond(r1.status === 0, `run1 failed: ${r1.stderr}`);
  const r2 = spawnSync(bin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  requireCond(r2.status === 0, `run2 failed: ${r2.stderr}`);
  out1 = r1.stdout;
  out2 = r2.stdout;

  const targetCapDir = verifyOnly ? path.join(tmp, 'captures-check') : CAPTURES_DIR;
  const py = spawnSync(PYTHON_BIN, ['-B', RENDERER, targetCapDir], { cwd: ROOT, input: out1, encoding: 'utf8', timeout: 30_000 });
  requireCond(py.status === 0, `render-captures.py failed: ${py.stderr}`);
  const renderMeta = JSON.parse(py.stdout);
  const parsed = JSON.parse(out1);
  const committedPaths = parsed.six_captures.map((cap) => path.join(CAPTURES_DIR, cap.filename));
  const pyHash = spawnSync(PYTHON_BIN, ['-B', RENDERER, '--hash-pixels', ...committedPaths], { cwd: ROOT, encoding: 'utf8', timeout: 30_000 });
  requireCond(pyHash.status === 0, `render-captures.py --hash-pixels failed: ${pyHash.stderr}`);
  const committedPixels = JSON.parse(pyHash.stdout);

  for (const cap of parsed.six_captures) {
    const abs = path.join(targetCapDir, cap.filename);
    requireCond(fs.existsSync(abs) && fs.statSync(abs).size > 2000, `missing/tiny capture ${cap.filename}`);
    const rel = `production/features/F-009/captures/${cap.filename}`;
    const renPix = renderMeta.pixel_hashes?.[cap.filename];
    requireCond(Boolean(renPix?.pixel_sha256) && renPix.dimensions?.[0] === 960 && renPix.dimensions?.[1] === 540, `bad rendered pixel digest for ${cap.filename}`);
    renderedPixelHashes[rel] = renPix.pixel_sha256;
    const committedAbs = path.join(CAPTURES_DIR, cap.filename);
    requireCond(fs.existsSync(committedAbs), `missing committed capture ${rel}`);
    committedCaptureFileHashes[rel] = sha256File(committedAbs);
    const comPix = committedPixels[cap.filename];
    requireCond(
      comPix?.pixel_sha256 === renPix.pixel_sha256 && comPix.dimensions?.[0] === 960 && comPix.dimensions?.[1] === 540,
      `capture decoded RGB pixel drift on ${rel}: committed=${comPix?.pixel_sha256} vs rendered=${renPix.pixel_sha256}`,
    );
  }
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}

requireCond(out1 === out2, 'non-deterministic diagnostics_cli output');
const rep = JSON.parse(out1);
const rc = rep.rc_r_102;
requireCond(
  rep.all_seven_machine_states_verified &&
    rep.distinct_non_color_shapes_count === 7 &&
    rep.distinct_non_color_badges_count === 7 &&
    rep.six_captures.length === 6,
  'M6-013 machine states or captures check failed',
);
requireCond(
  rc.route_disconnected_detected &&
    rc.buffer_backpressure_detected &&
    rc.storage_full_detected &&
    rc.connection_degraded_detected &&
    rc.permission_denied_detected &&
    rc.visible_capacity_matches_ledger_exact &&
    rc.negative_misleading_healthy_rejected &&
    rc.negative_unauthorized_inspection_rejected &&
    rc.negative_stale_revision_rejected &&
    rc.negative_digest_tamper_rejected &&
    rc.negative_invented_eta_rejected &&
    rc.negative_optimistic_local_commit_rejected &&
    rc.negative_denied_intent_rolled_back &&
    rc.negative_capacity_mismatch_rejected,
  `RC-R-102 checks failed: ${JSON.stringify(rc)}`,
);

const tracked = [
  'production/features/F-009/wf-diagnostics-core/Cargo.toml',
  'production/features/F-009/wf-diagnostics-core/Cargo.lock',
  'production/features/F-009/wf-diagnostics-core/src/lib.rs',
  'production/features/F-009/wf-diagnostics-core/src/main.rs',
  'production/features/F-009/render-captures.py',
  'production/features/F-009/verify-wp-f-009.mjs',
  ...rep.six_captures.map((c) => `production/features/F-009/captures/${c.filename}`),
];
const inputHashes = Object.fromEntries(tracked.map((rel) => [rel, sha256File(path.join(ROOT, rel))]));

const existing = fs.existsSync(RECEIPT_ABS) ? JSON.parse(fs.readFileSync(RECEIPT_ABS, 'utf8')) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const receipt = {
  schema_version: '1.0',
  work_package: 'WP-F-009',
  milestone: 'M6',
  slice_id: 'M6P-F-009-01_02',
  covered_slices: ['M6P-F-009-01-A', 'M6P-F-009-02-A'],
  work_id: 'WP-F-009-A',
  review_id: 'WP-F-009-B',
  integration_id: 'WP-F-009-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m6_feature',
  runtime_promotion_allowed: true,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : gitOut(['rev-parse', 'HEAD']),
  predecessor_acceptances: [
    { work_package: 'WP-F-006', path: 'production/features/F-006/wp-f-006-completion-acceptance.v1.0.json', sha256: sha256File(f006AccPath) },
    { work_package: 'WP-F-008', path: 'production/features/F-008/wp-f-008-completion-acceptance.v1.0.json', sha256: sha256File(f008AccPath) },
  ],
  write_set: ['production/features/F-009/'],
  review_write_set: ['evidence/m6/WP-F-009/'],
  consumed_interfaces: ['IF-03', 'IF-04', 'IF-08', 'IF-10'],
  command_binding_protocol: {
    commands: [
      'CARGO_NET_OFFLINE=true RUSTFLAGS="-D warnings" cargo test --locked --manifest-path production/features/F-009/wf-diagnostics-core/Cargo.toml',
      'node production/features/F-009/verify-wp-f-009.mjs --verify-only',
    ],
    input_hashes: inputHashes,
    deterministic_digests: {
      diagnostics_sha256: rep.diagnostics_sha256,
      capture_pixel_sha256s: renderedPixelHashes,
      capture_png_sha256s: committedCaptureFileHashes,
    },
  },
  case_execution: { id: 'M6-013', verdict: 'PASS', scope: 'owned_case' },
  required_local_cases: [
    { id: 'M6-013', verdict: 'PASS', owner: 'WP-F-009', role: 'owned_case' },
    { id: 'RC-R-102', verdict: 'PASS', owner: 'WP-F-009', role: 'm6_bounded_m7_wp_f_017_remains_open' },
  ],
  runtime_report: rep,
  independent_review: isReviewed
    ? { verdict: 'independently_reviewed', reviewer_conversation_id: reviewerId, review_receipt: 'evidence/m6/WP-F-009/review-receipt.v1.0.json' }
    : null,
  negative_controls_verified: 8,
};

if (!verifyOnly) fs.writeFileSync(RECEIPT_ABS, `${JSON.stringify(receipt, null, 2)}\n`, 'utf8');
else {
  requireCond(existing !== null, 'missing wp-f-009-receipt.v1.0.json');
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
runNeg('n4', () => { const t = structuredClone(subject); t.command_binding_protocol.input_hashes['production/features/F-009/verify-wp-f-009.mjs'] = '0'.repeat(64); validateSliceReceipt(t, { root: ROOT, checkRemoteAncestry: false }); });
runNeg('n5', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: subject.work_id } }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n6', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: 'fake' } }, { root: ROOT, reviewReceiptOverride: null, checkRemoteAncestry: false }));
runNeg('n7', () => { const s = structuredClone(subject); s.case_execution.verdict = 'skipped'; s.required_local_cases[0].verdict = 'skipped'; validateSliceReceipt(s, { root: ROOT, expectedMandatoryCases: ['M6-013'], checkRemoteAncestry: false }); });
runNeg('n8', () => validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-013', 'M6-999'], checkRemoteAncestry: false }));

const summary = validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-013', 'RC-R-102'], checkRemoteAncestry: false });
console.log(JSON.stringify({
  tool: 'verify-wp-f-009.mjs',
  status: 'PASS',
  mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate',
  receipt_rel: RECEIPT_REL,
  receipt_sha256: sha256File(RECEIPT_ABS),
  diagnostics_sha256: rep.diagnostics_sha256,
  captures_verified: Object.keys(renderedPixelHashes).length,
  negative_controls_passed: negPassed,
  adapter_summary: summary,
}, null, 2));
