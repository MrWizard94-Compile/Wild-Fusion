#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M7 (WP-F-018: Advanced power)
 * Verifies M7-005, RC-R-104 (M6 carryover), RC-R-125, RC-R-158, and live industrial-catalog.v0.1.json parity.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const CRATE_DIR = path.join(ROOT, 'production/features/F-018/wf-adv-power-core');
const MANIFEST = path.join(CRATE_DIR, 'Cargo.toml');
const RECEIPT_REL = 'production/features/F-018/wp-f-018-receipt.v1.0.json';
const RECEIPT_ABS = path.join(ROOT, RECEIPT_REL);
const FORBIDDEN_RE = /\b(bevy|wgpu|winit|godot|lightyear|tokio|reqwest|hyper|std::net|DefaultHasher|HashMap|HashSet|SystemTime|Instant|rand|unsafe|f32|f64)\b/;
const PANIC_RE = /\.(unwrap|expect)\s*\(|\b(panic|assert|assert_eq|assert_ne|unreachable|todo|unimplemented)!/;

const sha256File = (abs) => createHash('sha256').update(fs.readFileSync(abs)).digest('hex');
const gitOut = (args) => execFileSync('git', args, { cwd: ROOT, encoding: 'utf8' }).trim();
const requireCond = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } };
const canonObj = (obj) => Object.fromEntries(Object.keys(obj).sort().map((k) => [k, obj[k]]));

const args = process.argv.slice(2);
const verifyOnly = args.includes('--verify-only');
let bindReviewer = null;
const bi = args.indexOf('--bind-review');
if (bi !== -1) { bindReviewer = args[bi + 1]; requireCond(bindReviewer && bindReviewer.length >= 8, 'bad reviewer'); }

for (const p of [
  'evidence/gates/M6/g-m6-completion-acceptance.v1.0.json',
  'production/features/F-008/wp-f-008-completion-acceptance.v1.0.json',
  'production/features/F-016/wp-f-016-completion-acceptance.v1.0.json',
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

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-f018-verify-'));
let out1 = '';
let out2 = '';
try {
  const env = { ...process.env, CARGO_NET_OFFLINE: 'true', RUSTFLAGS: '-D warnings', CARGO_TARGET_DIR: tmp };
  delete env.DISPLAY; delete env.WAYLAND_DISPLAY;
  const tRes = spawnSync('cargo', ['test', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(tRes.status === 0, `cargo test failed:\n${tRes.stdout}\n${tRes.stderr}`);
  const bRes = spawnSync('cargo', ['build', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(bRes.status === 0, `cargo build failed:\n${bRes.stderr}`);
  const bin = path.join(tmp, 'debug', process.platform === 'win32' ? 'adv_power_cli.exe' : 'adv_power_cli');
  const r1 = spawnSync(bin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  const r2 = spawnSync(bin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  requireCond(r1.status === 0 && r2.status === 0, `cli failed: ${r1.stderr}`);
  out1 = r1.stdout;
  out2 = r2.stdout;
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}

requireCond(out1 === out2, 'non-deterministic adv_power_cli output');
const rep = JSON.parse(out1);

// Live cross-check against planning/industrial-catalog.v0.1.json for all 5 F-018 items!
const indCat = JSON.parse(fs.readFileSync(path.join(ROOT, 'planning/industrial-catalog.v0.1.json'), 'utf8'));
const catF018Machines = (indCat.machines || []).filter((x) => x.feature === 'F-018' && x.scope === 'M7');
const catF018Structs = (indCat.structures || []).filter((x) => x.feature === 'F-018' && x.scope === 'M7');
requireCond(catF018Machines.length === 3 && catF018Structs.length === 2, 'unexpected F-018 catalog counts');
for (const entry of [...catF018Machines, ...catF018Structs]) {
  const gotCost = rep.catalog_costs?.[entry.id];
  requireCond(gotCost && JSON.stringify(canonObj(gotCost)) === JSON.stringify(canonObj(entry.cost)), `cost mismatch vs industrial-catalog for ${entry.id}`);
}
for (const m of catF018Machines) {
  const gotRating = rep.machine_power_ratings_kw?.[m.id];
  requireCond(
    Array.isArray(gotRating) && gotRating[0] === m.max_demand_kw && gotRating[1] === m.max_generation_kw,
    `power rating mismatch vs industrial-catalog for ${m.id}`
  );
}
requireCond(Object.keys(rep.catalog_costs || {}).length === 5, 'expected exactly 5 F-018 catalog entries');

requireCond(
  /^[0-9a-f]{64}$/.test(rep.final_canonical_sha256) &&
    rep.m7_005.observed_full_capacity_ws === 36_000_000 &&
    rep.m7_005.battery_capacity_kwh === 10 &&
    rep.m7_005.charge_rate_clamped_4kw &&
    rep.m7_005.zero_overcharge_at_full &&
    rep.m7_005.wind_over_12kw_rejected &&
    rep.m7_005.mutually_exclusive_charge_discharge &&
    rep.m7_005.round_trip_loss_after_clamp_ws === 40_000 &&
    rep.m7_005.round_trip_loss_at_full_ws === 4_000_000 &&
    rep.m7_005.energy_conserved_exact &&
    rep.m7_005.zero_over_allocation &&
    rep.m7_005.priority_shedding_deterministic &&
    rep.m7_005.post_restart_priority_stable &&
    rep.m7_005.zero_free_power_after_depletion &&
    rep.m7_005.network_split_and_rejoin_verified &&
    rep.m7_005.restart_hash_stable &&
    rep.rc_r_104.conserved_energy &&
    rep.rc_r_104.deterministic_priority_no_inversion &&
    rep.rc_r_104.outage_and_recovery_verified &&
    rep.rc_r_125.cross_type_port_rejected &&
    rep.rc_r_125.unauthorized_ops_rejected &&
    rep.rc_r_125.out_of_m7_scope_rejected &&
    rep.rc_r_125.atomic_idempotent_removal_conserved &&
    rep.rc_r_125.zero_free_power_after_depletion &&
    rep.rc_r_125.snapshot_tamper_rejected &&
    rep.rc_r_158.exact_storage_and_shedding_accounting,
  `M7-005 fail: ${JSON.stringify(rep)}`
);

const inputFiles = [
  'production/features/F-018/wf-adv-power-core/Cargo.toml',
  'production/features/F-018/wf-adv-power-core/Cargo.lock',
  'production/features/F-018/wf-adv-power-core/src/lib.rs',
  'production/features/F-018/wf-adv-power-core/src/main.rs',
  'production/features/F-018/verify-wp-f-018.mjs',
];
const inputHashes = {};
for (const rel of inputFiles) inputHashes[rel] = sha256File(path.join(ROOT, rel));

const existing = fs.existsSync(RECEIPT_ABS) ? JSON.parse(fs.readFileSync(RECEIPT_ABS, 'utf8')) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const receipt = {
  schema_version: '1.0',
  work_package: 'WP-F-018',
  milestone: 'M7',
  slice_id: 'M7P-F-018-ALL',
  work_id: 'WP-F-018-A',
  review_id: 'WP-F-018-B',
  integration_id: 'WP-F-018-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m7_feature',
  runtime_promotion_allowed: true,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : gitOut(['rev-parse', 'HEAD']),
  write_set: ['production/features/F-018/'],
  review_write_set: ['evidence/M7/WP-F-018/'],
  consumed_interfaces: ['IF-01', 'IF-02', 'IF-04', 'IF-06'],
  command_binding_protocol: {
    commands: ['node production/features/F-018/verify-wp-f-018.mjs --verify-only'],
    input_hashes: inputHashes,
    cli_report_sha256: createHash('sha256').update(out1).digest('hex'),
  },
  case_execution: { id: 'M7-005', verdict: 'PASS' },
  required_local_cases: [
    { id: 'M7-005', verdict: 'PASS' },
    { id: 'RC-R-104', verdict: 'PASS' },
    { id: 'RC-R-125', verdict: 'PASS' },
    { id: 'RC-R-158', verdict: 'PASS' },
  ],
  report: rep,
  independent_review: isReviewed
    ? { verdict: 'independently_reviewed', reviewer_conversation_id: reviewerId, review_receipt: 'evidence/M7/WP-F-018/review-receipt.v1.0.json' }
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
const mandatory = ['M7-005', 'RC-R-104', 'RC-R-125', 'RC-R-158'];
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
console.log(JSON.stringify({ tool: 'verify-wp-f-018.mjs', status: 'PASS', mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate', receipt_sha256: sha256File(RECEIPT_ABS), negative_controls_passed: negPassed, adapter_summary: summary }, null, 2));
