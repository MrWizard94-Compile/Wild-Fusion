#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M6 (WP-F-001: M6P-F-001-01 & M6P-F-001-02)
 * Verifies authoritative character movement, stamina envelope, reconnect reconciliation,
 * interaction/input accessibility adapter, M6-002, M6-021 (input adapter), and RC-R-093 (M6 bounded).
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const F001_DIR = path.join(ROOT, 'production/features/F-001');
const CRATE_DIR = path.join(F001_DIR, 'wf-character-core');
const MANIFEST = path.join(CRATE_DIR, 'Cargo.toml');
const RECEIPT_REL = 'production/features/F-001/wp-f-001-receipt.v1.0.json';
const RECEIPT_ABS = path.join(ROOT, RECEIPT_REL);
const FORBIDDEN_RE = /\b(bevy|wgpu|winit|godot|lightyear|tokio|reqwest|hyper|std::net|DefaultHasher|f32|f64)\b/;

function sha256File(abs) {
  return createHash('sha256').update(fs.readFileSync(abs)).digest('hex');
}

function sha256Text(text) {
  return createHash('sha256').update(text, 'utf8').digest('hex');
}

function gitOut(args) {
  return execFileSync('git', args, { cwd: ROOT, encoding: 'utf8' }).trim();
}

function fail(msg) {
  console.error('FAIL:', msg);
  process.exit(1);
}

function requireCond(cond, label) {
  if (!cond) fail(label);
}

// Parse optional CLI flags
const args = process.argv.slice(2);
const verifyOnly = args.includes('--verify-only');
let bindReviewer = null;
const bindIdx = args.indexOf('--bind-review');
if (bindIdx !== -1) {
  bindReviewer = args[bindIdx + 1];
  requireCond(bindReviewer && bindReviewer.length >= 8, 'invalid --bind-review conversation id');
}

// 1. Verify M5 predecessor acceptance exists
const gM5Path = path.join(ROOT, 'evidence/gates/M5/g-m5-completion-acceptance.v1.0.json');
requireCond(fs.existsSync(gM5Path), 'missing G-M5 predecessor acceptance');
const gM5 = JSON.parse(fs.readFileSync(gM5Path, 'utf8'));
requireCond(gM5.status === 'accepted', 'G-M5 predecessor not accepted');

// 2. Scan all Rust sources in WP-F-001 for FORBIDDEN_RE (zero engine/net/DefaultHasher/float)
const srcDir = path.join(CRATE_DIR, 'src');
const srcFiles = fs.readdirSync(srcDir).filter((f) => f.endsWith('.rs')).sort();
requireCond(srcFiles.length >= 4, 'missing Rust source files in wf-character-core');
for (const f of srcFiles) {
  const txt = fs.readFileSync(path.join(srcDir, f), 'utf8');
  const m = txt.match(FORBIDDEN_RE);
  requireCond(!m, `forbidden token in ${f}: ${m ? m[0] : ''}`);
}

// 3. Verify Cargo.lock exists and run offline cargo test --locked + dual deterministic character_cli runs
requireCond(fs.existsSync(path.join(CRATE_DIR, 'Cargo.lock')), 'missing wf-character-core/Cargo.lock');
const tmpTarget = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-f001-verify-'));
let run1Raw = '';
let run2Raw = '';
let cargoTestOut = '';
try {
  const env = {
    ...process.env,
    CARGO_NET_OFFLINE: 'true',
    RUSTFLAGS: '-D warnings',
    CARGO_TARGET_DIR: tmpTarget,
  };
  delete env.DISPLAY;
  delete env.WAYLAND_DISPLAY;

  const tRes = spawnSync(
    'cargo',
    ['test', '--locked', '--manifest-path', MANIFEST],
    { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 },
  );
  requireCond(tRes.status === 0, `cargo test failed: ${tRes.stderr || tRes.stdout}`);
  cargoTestOut = `${tRes.stdout}\n${tRes.stderr}`;

  const r1 = spawnSync(
    'cargo',
    ['run', '--locked', '--quiet', '--manifest-path', MANIFEST],
    { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 },
  );
  requireCond(r1.status === 0, `character_cli run1 failed: ${r1.stderr}`);
  run1Raw = r1.stdout;

  const r2 = spawnSync(
    'cargo',
    ['run', '--locked', '--quiet', '--manifest-path', MANIFEST],
    { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 },
  );
  requireCond(r2.status === 0, `character_cli run2 failed: ${r2.stderr}`);
  run2Raw = r2.stdout;
} finally {
  fs.rmSync(tmpTarget, { recursive: true, force: true });
}

requireCond(run1Raw === run2Raw, 'non-deterministic character_cli output between run1 and run2');
const report = JSON.parse(run1Raw);

// 4. Verify all M6-002, M6-021 (input adapter), and RC-R-093 (M6 bounded) runtime assertions
requireCond(report.character_id === 'character.frontier_worker', 'wrong character_id');
requireCond(report.character_height_mm === 1750, 'wrong character_height_mm');
requireCond(report.inventory_slots === 24 && report.hotbar_slots === 8, 'wrong slot limits');
requireCond(report.interaction_range_mm === 3000, 'wrong interaction range');
requireCond(report.walk_ticks_accepted === 30 && report.walk_distance_mm >= 3400 && report.walk_distance_mm <= 3550, 'walk envelope mismatch');
requireCond(report.sprint_ticks_accepted >= 240 && report.sprint_min_stamina_milli >= 0, 'sprint envelope mismatch');
requireCond(report.sprint_exhaustion_rejected === true, 'sprint exhaustion not rejected');
requireCond(report.regen_final_stamina_milli === 100000, 'stamina failed to regen to 100');
requireCond(report.jump_accepted === true && report.air_jump_denied === true && report.landed_grounded === true, 'jump/land failed');
requireCond(report.speed_hack_denied === true && report.teleport_denied === true && report.out_of_bounds_denied === true, 'envelope denials failed');
requireCond(report.veteran_bypass_denied === true && report.cosmetic_advantage_denied === true && report.invalid_capacity_denied === true && report.early_m7_feature_denied === true, 'RC-R-093 M6 bounded denials failed');
requireCond(report.speculative_inventory_grant_denied === true, 'speculative inventory grant not denied');
requireCond(report.idempotent_replay_exact === true, 'idempotent replay failed');
requireCond(report.prediction_misprediction_snaps >= 1, 'misprediction snap not exercised');
requireCond(report.reconnect_position_preserved === true && report.reconnect_epoch_after === 2, 'reconnect failed');
requireCond(report.keybind_conflict_blocked === true && report.remap_primary_accepted === true && report.alternate_binding_accepted === true, 'remap/alternate binding failed');
requireCond(report.toggle_sprint_mode_supported === true && report.focus_ring_cycled_all === true, 'accessibility modes failed');
requireCond(report.legal_interaction_accepted === true, 'legal interaction failed');
requireCond(report.stale_target_denied === true && report.out_of_range_denied === true && report.unauthorized_denied === true && report.disconnected_denied === true && report.out_of_scope_target_denied === true, 'interaction denials failed');
requireCond(report.world_unchanged_across_all_denials === true, 'denied interactions mutated world');

// 5. Build or update receipt & verify 8/8 negative controls on evidence-schema-adapter
const headSha = gitOut(['rev-parse', 'HEAD']);
const trackedFiles = [
  'production/features/F-001/wf-character-core/Cargo.toml',
  'production/features/F-001/wf-character-core/Cargo.lock',
  'production/features/F-001/wf-character-core/src/lib.rs',
  'production/features/F-001/wf-character-core/src/movement.rs',
  'production/features/F-001/wf-character-core/src/interaction.rs',
  'production/features/F-001/wf-character-core/src/main.rs',
  'production/features/F-001/verify-wp-f-001.mjs',
];
const inputHashes = {};
for (const rel of trackedFiles) {
  inputHashes[rel] = sha256File(path.join(ROOT, rel));
}

let existing = fs.existsSync(RECEIPT_ABS) ? JSON.parse(fs.readFileSync(RECEIPT_ABS, 'utf8')) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const receipt = {
  schema_version: '1.0',
  work_package: 'WP-F-001',
  milestone: 'M6',
  slice_id: 'M6P-F-001-01_02',
  covered_slices: ['M6P-F-001-01-A', 'M6P-F-001-02-A'],
  work_id: 'WP-F-001-A',
  review_id: 'WP-F-001-B',
  integration_id: 'WP-F-001-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m6_feature',
  runtime_promotion_allowed: true,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : headSha,
  predecessor_acceptance: {
    work_package: 'G-M5',
    path: 'evidence/gates/M5/g-m5-completion-acceptance.v1.0.json',
    sha256: sha256File(gM5Path),
  },
  write_set: ['production/features/F-001/'],
  review_write_set: ['evidence/m6/WP-F-001/'],
  consumed_interfaces: ['IF-01', 'IF-05', 'IF-08'],
  command_binding_protocol: {
    commands: [
      'CARGO_NET_OFFLINE=true RUSTFLAGS="-D warnings" cargo test --locked --manifest-path production/features/F-001/wf-character-core/Cargo.toml',
      'CARGO_NET_OFFLINE=true RUSTFLAGS="-D warnings" cargo run --locked --quiet --manifest-path production/features/F-001/wf-character-core/Cargo.toml',
      'node production/features/F-001/verify-wp-f-001.mjs --verify-only',
    ],
    input_hashes: inputHashes,
    deterministic_dual_run_parity: true,
    scenario_digest_sha256: report.scenario_digest_sha256,
  },
  case_execution: {
    id: 'M6-002',
    verdict: 'PASS',
    scope: 'full_m6_owned_case',
  },
  required_local_cases: [
    { id: 'M6-002', verdict: 'PASS', owner: 'WP-F-001', role: 'owned_case' },
    { id: 'M6-021', verdict: 'PASS', owner: 'WP-M6-UX', role: 'input_accessibility_adapter_rerun' },
    {
      id: 'RC-R-093',
      verdict: 'PASS',
      owner: 'WP-F-001',
      scope: 'M6 bounded (movement, tools, legal starter interaction only; M7 vehicles, M8 conflict/society, M9 full journey remain open)',
      full_clause_completion_phase: 'M9',
    },
  ],
  runtime_report: report,
  independent_review: isReviewed
    ? {
        verdict: 'independently_reviewed',
        reviewer_conversation_id: reviewerId,
        review_receipt: 'evidence/m6/WP-F-001/review-receipt.v1.0.json',
      }
    : null,
  negative_controls_verified: 8,
  cargo_test_log_sha256: sha256Text(cargoTestOut),
};

if (!verifyOnly) {
  fs.writeFileSync(RECEIPT_ABS, `${JSON.stringify(receipt, null, 2)}\n`, 'utf8');
} else {
  requireCond(existing !== null, 'missing wp-f-001-receipt.v1.0.json in --verify-only mode');
  requireCond(
    existing.command_binding_protocol?.scenario_digest_sha256 === report.scenario_digest_sha256,
    'recorded scenario_digest_sha256 differs from live run',
  );
}

// 6. Execute 8/8 negative controls on evidence-schema-adapter
const subject = verifyOnly ? existing : receipt;
const negResults = [];
function runNeg(name, fn) {
  let caught = false;
  try {
    fn();
  } catch (e) {
    caught = true;
    negResults.push({ name, rejected: true, error: e.message });
  }
  requireCond(caught, `negative control failed to reject: ${name}`);
}

runNeg('neg1_illegal_fixture_promotion', () => {
  validateSliceReceipt(
    { ...subject, evidence_level: 'schema_valid_fixture_only', status: 'passed_in_runtime' },
    { root: ROOT, checkRemoteAncestry: false },
  );
});
runNeg('neg2_wrong_branch', () => {
  validateSliceReceipt(subject, { root: ROOT, branch: 'feature/rogue', checkRemoteAncestry: false });
});
runNeg('neg3_unknown_baseline_sha', () => {
  validateSliceReceipt(
    { ...subject, execution_baseline: 'deadbeef'.repeat(5) },
    { root: ROOT, checkRemoteAncestry: false },
  );
});
runNeg('neg4_tampered_input_hash', () => {
  const tampered = structuredClone(subject);
  tampered.command_binding_protocol.input_hashes['production/features/F-001/verify-wp-f-001.mjs'] = '0'.repeat(64);
  validateSliceReceipt(tampered, { root: ROOT, checkRemoteAncestry: false });
});
runNeg('neg5_self_review_rejected', () => {
  validateSliceReceipt(
    {
      ...subject,
      status: 'independently_reviewed',
      independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: subject.work_id },
    },
    { root: ROOT, checkRemoteAncestry: false },
  );
});
runNeg('neg6_missing_review_record_rejected', () => {
  validateSliceReceipt(
    {
      ...subject,
      status: 'independently_reviewed',
      independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: 'fake-reviewer-999' },
    },
    { root: ROOT, reviewReceiptOverride: null, checkRemoteAncestry: false },
  );
});
runNeg('neg7_skipped_mandatory_case_rejected', () => {
  const skipped = structuredClone(subject);
  skipped.required_local_cases[0].verdict = 'skipped';
  skipped.case_execution.verdict = 'skipped';
  validateSliceReceipt(skipped, { root: ROOT, expectedMandatoryCases: ['M6-002'], checkRemoteAncestry: false });
});
runNeg('neg8_missing_mandatory_case_rejected', () => {
  validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-002', 'M6-999'], checkRemoteAncestry: false });
});

// Positive schema adapter validation
const adapterSummary = validateSliceReceipt(subject, {
  root: ROOT,
  expectedMandatoryCases: ['M6-002', 'M6-021', 'RC-R-093'],
  checkRemoteAncestry: false,
});

console.log(
  JSON.stringify(
    {
      tool: 'verify-wp-f-001.mjs',
      status: 'PASS',
      mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate',
      receipt_rel: RECEIPT_REL,
      receipt_sha256: sha256File(RECEIPT_ABS),
      scenario_digest_sha256: report.scenario_digest_sha256,
      negative_controls_passed: negResults.length,
      adapter_summary: adapterSummary,
    },
    null,
    2,
  ),
);
