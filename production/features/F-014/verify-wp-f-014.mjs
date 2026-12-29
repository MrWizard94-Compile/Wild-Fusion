#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M7 (WP-F-014: Advanced construction kit)
 * Verifies M7-001, M7-013, M7-016, M7-020, RC-R-118, and real 3-mode D-18 comparator (LOCAL/CLUSTER/ANCHOR).
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const CRATE_DIR = path.join(ROOT, 'production/features/F-014/wf-adv-construction-core');
const MANIFEST = path.join(CRATE_DIR, 'Cargo.toml');
const RECEIPT_REL = 'production/features/F-014/wp-f-014-receipt.v1.0.json';
const RECEIPT_ABS = path.join(ROOT, RECEIPT_REL);
const FORBIDDEN_RE = /\b(bevy|wgpu|winit|godot|lightyear|tokio|reqwest|hyper|std::net|DefaultHasher|HashMap|HashSet|SystemTime|Instant|rand|unsafe|f32|f64)\b/;
const PANIC_RE = /\.(unwrap|expect)\s*\(|\b(panic|assert|assert_eq|assert_ne|unreachable|todo|unimplemented)!/;

const CANONICAL_12_STRUCTURES = [
  'build.beam', 'build.catwalk', 'build.column', 'build.gate',
  'build.metal_floor', 'build.metal_wall', 'build.ramp', 'build.reinforced_foundation',
  'build.stone_foundation', 'build.timber_roof', 'build.timber_stairs', 'build.window',
];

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
  'production/features/F-005/wp-f-005-completion-acceptance.v1.0.json',
  'production/features/F-011/wp-f-011-completion-acceptance.v1.0.json',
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

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-f014-verify-'));
let out1 = '';
let out2 = '';
try {
  const env = { ...process.env, CARGO_NET_OFFLINE: 'true', RUSTFLAGS: '-D warnings', CARGO_TARGET_DIR: tmp };
  delete env.DISPLAY; delete env.WAYLAND_DISPLAY;
  const tRes = spawnSync('cargo', ['test', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(tRes.status === 0, `cargo test failed:\n${tRes.stdout}\n${tRes.stderr}`);
  const bRes = spawnSync('cargo', ['build', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(bRes.status === 0, `cargo build failed:\n${bRes.stderr}`);
  const bin = path.join(tmp, 'debug', process.platform === 'win32' ? 'adv_construction_cli.exe' : 'adv_construction_cli');
  const r1 = spawnSync(bin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  const r2 = spawnSync(bin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  requireCond(r1.status === 0 && r2.status === 0, `cli run failed: ${r1.stderr} ${r2.stderr}`);
  out1 = r1.stdout;
  out2 = r2.stdout;
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}

requireCond(out1 === out2, 'non-deterministic adv_construction_cli output');
const rep = JSON.parse(out1);
requireCond(rep.structures_verified === 12, 'expected 12 placed M7 structures');
requireCond(JSON.stringify(rep.canonical_structure_ids) === JSON.stringify(CANONICAL_12_STRUCTURES), 'canonical 12 structure ID mismatch');
requireCond(
  rep.m7_001.unsupported_rejected &&
    rep.m7_001.collision_rejected &&
    rep.m7_001.non_bearing_wall_child_rejected &&
    rep.m7_001.blueprint_over_256_rejected &&
    rep.m7_001.unauthorized_blueprint_start_rejected &&
    rep.m7_001.blueprint_batch_committed === 16 &&
    rep.m7_001.blueprint_cancel_released_stone === 32 &&
    rep.m7_001.stale_blueprint_rejected &&
    rep.m7_001.bounded_collapse_cells === 8,
  `M7-001 fail: ${JSON.stringify(rep.m7_001)}`
);
requireCond(
  rep.m7_013.refund_at_100 === 4 &&
    rep.m7_013.refund_at_50 === 2 &&
    rep.m7_013.refund_at_0 === 0 &&
    rep.m7_013.duplicate_refund_rejected &&
    rep.m7_013.no_free_material_cycle,
  `M7-013 fail: ${JSON.stringify(rep.m7_013)}`
);
requireCond(
  rep.m7_016.multi_cell_load_split_lexical_exact &&
    rep.m7_016.machine_load_stressed_at_80pct &&
    rep.m7_016.machine_load_overload_rejected &&
    rep.m7_016.destroy_support_cascades_to_children &&
    rep.m7_016.resurrection_via_attach_blocked &&
    rep.m7_016.cluster_257_rejected &&
    rep.m7_016.cycle_rejected &&
    rep.m7_016.default_disable_not_global_collapse &&
    rep.m7_016.save_reload_hash_match,
  `M7-016 fail: ${JSON.stringify(rep.m7_016)}`
);
requireCond(
  rep.m7_020.destroyed_repair_rejected &&
    rep.m7_020.emergency_repair_condition_cap === 25 &&
    rep.m7_020.emergency_repair_paid_scrap === 2 &&
    rep.m7_020.emergency_repair_time_s === 3 &&
    rep.m7_020.full_repair_paid_stone === 2 &&
    rep.m7_020.full_repair_time_s === 15 &&
    rep.m7_020.no_retroactive_refund_increase,
  `M7-020 fail: ${JSON.stringify(rep.m7_020)}`
);
requireCond(
  rep.rc_r_118.early_timber_stone_shelter_viable &&
    rep.rc_r_118.no_strictly_dominant_unpriced_tier &&
    rep.rc_r_118.tiers_distinct === 4,
  `RC-R-118 fail: ${JSON.stringify(rep.rc_r_118)}`
);
const d18ByFam = new Map(rep.d18_comparator.map((r) => [r.family, r]));
requireCond(d18ByFam.size === 3 && d18ByFam.has('LOCAL') && d18ByFam.has('CLUSTER') && d18ByFam.has('ANCHOR'), 'D-18 family set mismatch');
requireCond(rep.d18_comparator.every((r) => r.cycle_rejected && r.cluster_257_rejected && r.protected_untouched && r.save_reload_hash_match), 'D-18 hard gate fail');
requireCond(
  d18ByFam.get('LOCAL').recompute_nodes_visited < d18ByFam.get('CLUSTER').recompute_nodes_visited &&
    d18ByFam.get('ANCHOR').anchor_blocks_horizontal_beam_child &&
    !d18ByFam.get('LOCAL').anchor_blocks_horizontal_beam_child,
  'D-18 distinct policy behavior check failed'
);

const inputFiles = [
  'production/features/F-014/wf-adv-construction-core/Cargo.toml',
  'production/features/F-014/wf-adv-construction-core/Cargo.lock',
  'production/features/F-014/wf-adv-construction-core/src/lib.rs',
  'production/features/F-014/wf-adv-construction-core/src/main.rs',
  'production/features/F-014/verify-wp-f-014.mjs',
];
const inputHashes = {};
for (const rel of inputFiles) inputHashes[rel] = sha256File(path.join(ROOT, rel));

const existing = fs.existsSync(RECEIPT_ABS) ? JSON.parse(fs.readFileSync(RECEIPT_ABS, 'utf8')) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const receipt = {
  schema_version: '1.0',
  work_package: 'WP-F-014',
  milestone: 'M7',
  slice_id: 'M7P-F-014-ALL',
  work_id: 'WP-F-014-A',
  review_id: 'WP-F-014-B',
  integration_id: 'WP-F-014-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m7_feature',
  runtime_promotion_allowed: true,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : gitOut(['rev-parse', 'HEAD']),
  write_set: ['production/features/F-014/'],
  review_write_set: ['evidence/M7/WP-F-014/'],
  consumed_interfaces: ['IF-01', 'IF-02', 'IF-05', 'IF-06', 'IF-08'],
  command_binding_protocol: {
    commands: ['node production/features/F-014/verify-wp-f-014.mjs --verify-only'],
    input_hashes: inputHashes,
    cli_report_sha256: createHash('sha256').update(out1).digest('hex'),
  },
  case_execution: { id: 'M7-001', verdict: 'PASS' },
  required_local_cases: [
    { id: 'M7-001', verdict: 'PASS' },
    { id: 'M7-013', verdict: 'PASS' },
    { id: 'M7-016', verdict: 'PASS' },
    { id: 'M7-020', verdict: 'PASS' },
    { id: 'RC-R-118', verdict: 'PASS' },
  ],
  report: rep,
  independent_review: isReviewed
    ? { verdict: 'independently_reviewed', reviewer_conversation_id: reviewerId, review_receipt: 'evidence/M7/WP-F-014/review-receipt.v1.0.json' }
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
const mandatory = ['M7-001', 'M7-013', 'M7-016', 'M7-020', 'RC-R-118'];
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
console.log(JSON.stringify({ tool: 'verify-wp-f-014.mjs', status: 'PASS', mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate', receipt_sha256: sha256File(RECEIPT_ABS), negative_controls_passed: negPassed, adapter_summary: summary }, null, 2));
