#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M7 (WP-F-020: Multi-biome world)
 * Verifies M7-007, M7-021, RC-R-097, RC-R-131, and D-07 comparator (FINITE/REGEN/MIXED).
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const CRATE_DIR = path.join(ROOT, 'production/features/F-020/wf-multibiome-world-core');
const MANIFEST = path.join(CRATE_DIR, 'Cargo.toml');
const RECEIPT_REL = 'production/features/F-020/wp-f-020-receipt.v1.0.json';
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
  'production/features/F-010/wp-f-010-completion-acceptance.v1.0.json',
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
    requireCond(!PANIC_RE.test(prodPart), `unwrap/expect forbidden in lib.rs production code`);
  }
}
requireCond(fs.existsSync(path.join(CRATE_DIR, 'Cargo.lock')), 'missing Cargo.lock');

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-f020-verify-'));
let out1 = '';
let out2 = '';
try {
  const env = { ...process.env, CARGO_NET_OFFLINE: 'true', RUSTFLAGS: '-D warnings', CARGO_TARGET_DIR: tmp };
  delete env.DISPLAY; delete env.WAYLAND_DISPLAY;
  const tRes = spawnSync('cargo', ['test', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(tRes.status === 0, `cargo test failed:\n${tRes.stdout}\n${tRes.stderr}`);
  const bRes = spawnSync('cargo', ['build', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(bRes.status === 0, `cargo build failed:\n${bRes.stderr}`);
  const bin = path.join(tmp, 'debug', process.platform === 'win32' ? 'multibiome_world_cli.exe' : 'multibiome_world_cli');
  const r1 = spawnSync(bin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  const r2 = spawnSync(bin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  requireCond(r1.status === 0 && r2.status === 0, `cli failed: ${r1.stderr}`);
  out1 = r1.stdout;
  out2 = r2.stdout;
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}

requireCond(out1 === out2, 'non-deterministic multibiome_world_cli output');
const rep = JSON.parse(out1);
// Cross-check ALL 5 biome templates (IDs, resources, hazards) directly against planning/world-catalog.v0.1.json!
const worldCat = JSON.parse(fs.readFileSync(path.join(ROOT, 'planning/world-catalog.v0.1.json'), 'utf8'));
const tmplByBiome = new Map((rep.habitat_templates_v1 || []).map((t) => [t.biome_id, t]));
requireCond(worldCat.biomes.length === 5 && tmplByBiome.size === 5, 'expected 5 canonical biomes in templates');
for (const b of worldCat.biomes) {
  const t = tmplByBiome.get(b.id);
  requireCond(Boolean(t), `missing template for canonical biome ${b.id}`);
  requireCond(JSON.stringify([...t.allowed_resources].sort()) === JSON.stringify([...b.resources].sort()), `resource mismatch for ${b.id}`);
  requireCond(JSON.stringify([...t.allowed_hazards].sort()) === JSON.stringify([...b.hazards].sort()), `hazard mismatch for ${b.id}`);
}
requireCond(rep.biomes_verified === 5 && rep.m7_deposits_verified === 8, 'expected 5 biomes & 8 M7 deposits');
requireCond(
  rep.m7_007.preregistered_seeds_evaluated === 100 &&
    rep.m7_007.seeds_with_safe_spawn_and_dual_sites === 100 &&
    rep.m7_007.region_load_order_invariant_seeds === 100 &&
    rep.m7_007.all_16_disjoint_and_biome_matched_seeds === 100 &&
    rep.m7_007.all_8_alt_monopoly_blocked_seeds === 100 &&
    rep.m7_007.monopoly_blocked &&
    rep.m7_007.save_reload_hash_match &&
    rep.m7_007.corrupt_snapshot_rejected &&
    rep.m7_007.failed_config_explicitly_recorded_no_silent_reroll,
  `M7-007 fail: ${JSON.stringify(rep.m7_007)}`
);
requireCond(
  rep.m7_021.two_comparable_start_pads_seeds === 100 &&
    rep.m7_021.two_comparable_start_pads_verified &&
    rep.m7_021.obstructed_corridor_alternate_sulfur_seeds === 100 &&
    rep.m7_021.zero_unavoidable_gear_lock_seeds === 100 &&
    rep.m7_021.zero_unavoidable_gear_lock,
  'M7-021 fail'
);
requireCond(
  rep.rc_r_097.no_universally_superior_biome &&
    rep.rc_r_097.dominated_biome_negative_control_rejected &&
    rep.rc_r_097.missing_biome_negative_control_rejected &&
    rep.rc_r_097.all_5_biomes_present_seeds === 100 &&
    rep.rc_r_097.seam_blended_le_400mm_seeds === 100 &&
    rep.rc_r_097.zero_seam_mismatch_across_100_seeds &&
    Array.isArray(rep.rc_r_097.biome_tradeoffs) &&
    rep.rc_r_097.biome_tradeoffs.length === 5,
  'RC-R-097 fail'
);
requireCond(
  rep.rc_r_131.habitat_templates_v1_v2_valid &&
    rep.rc_r_131.migration_v1_to_v2_diff_verified &&
    rep.rc_r_131.unstable_identity_rejected &&
    rep.rc_r_131.missing_habitat_field_rejected &&
    rep.rc_r_131.unknown_hazard_rejected &&
    rep.rc_r_131.scope_leak_rejected &&
    rep.rc_r_131.unapproved_migration_rejected,
  'RC-R-131 fail'
);
const d07ByFam = new Map(rep.d07_comparator.map((r) => [r.family, r]));
requireCond(d07ByFam.size === 3 && d07ByFam.has('FINITE') && d07ByFam.has('REGEN') && d07ByFam.has('MIXED'), 'D-07 family set mismatch');
requireCond(new Set([...d07ByFam.values()].map((r) => r.canonical_sha256)).size === 3, 'expected 3 distinct D-07 hashes');
for (const [fam, row] of d07ByFam.entries()) {
  requireCond(row.monopoly_blocked && /^[0-9a-f]{64}$/.test(row.canonical_sha256), `D-07 invariant fail on ${fam}`);
}
const mixed = d07ByFam.get('MIXED');
const fin = d07ByFam.get('FINITE');
const reg = d07ByFam.get('REGEN');
requireCond(fin.finite_sulfur_stays_depleted && !fin.water_accessible_after_30_days && !fin.biomass_accessible_after_30_days, 'D-07 FINITE expected water & biomass depletion over 30d');
requireCond(!reg.finite_sulfur_stays_depleted && reg.water_accessible_after_30_days && reg.biomass_accessible_after_30_days, 'D-07 REGEN expected sulfur auto-regen');
requireCond(mixed.finite_sulfur_stays_depleted && mixed.water_accessible_after_30_days && mixed.biomass_accessible_after_30_days, 'D-07 MIXED fail');

const inputFiles = [
  'production/features/F-020/wf-multibiome-world-core/Cargo.toml',
  'production/features/F-020/wf-multibiome-world-core/Cargo.lock',
  'production/features/F-020/wf-multibiome-world-core/src/lib.rs',
  'production/features/F-020/wf-multibiome-world-core/src/main.rs',
  'production/features/F-020/verify-wp-f-020.mjs',
];
const inputHashes = {};
for (const rel of inputFiles) inputHashes[rel] = sha256File(path.join(ROOT, rel));

const existing = fs.existsSync(RECEIPT_ABS) ? JSON.parse(fs.readFileSync(RECEIPT_ABS, 'utf8')) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const receipt = {
  schema_version: '1.0',
  work_package: 'WP-F-020',
  milestone: 'M7',
  slice_id: 'M7P-F-020-ALL',
  work_id: 'WP-F-020-A',
  review_id: 'WP-F-020-B',
  integration_id: 'WP-F-020-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m7_feature',
  runtime_promotion_allowed: true,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : gitOut(['rev-parse', 'HEAD']),
  write_set: ['production/features/F-020/'],
  review_write_set: ['evidence/M7/WP-F-020/'],
  consumed_interfaces: ['IF-01', 'IF-05', 'IF-06', 'IF-07'],
  command_binding_protocol: {
    commands: ['node production/features/F-020/verify-wp-f-020.mjs --verify-only'],
    input_hashes: inputHashes,
    cli_report_sha256: createHash('sha256').update(out1).digest('hex'),
  },
  case_execution: { id: 'M7-007', verdict: 'PASS' },
  required_local_cases: [
    { id: 'M7-007', verdict: 'PASS' },
    { id: 'M7-021', verdict: 'PASS' },
    { id: 'RC-R-097', verdict: 'PASS' },
    { id: 'RC-R-131', verdict: 'PASS' },
  ],
  report: rep,
  independent_review: isReviewed
    ? { verdict: 'independently_reviewed', reviewer_conversation_id: reviewerId, review_receipt: 'evidence/M7/WP-F-020/review-receipt.v1.0.json' }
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
const mandatory = ['M7-007', 'M7-021', 'RC-R-097', 'RC-R-131'];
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
console.log(JSON.stringify({ tool: 'verify-wp-f-020.mjs', status: 'PASS', mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate', receipt_sha256: sha256File(RECEIPT_ABS), negative_controls_passed: negPassed, adapter_summary: summary }, null, 2));
