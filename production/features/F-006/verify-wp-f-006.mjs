#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M6 (WP-F-006: M6P-F-006-01 & M6P-F-006-02)
 * Verifies M6-008 (powered 2 kW extractor 3s/unit rate, deposit debit, stop on full output/depletion/unpowered/disabled/faulted)
 * and M6-009 (fuel-fired smelter 4 ore + 1 coal -> 4 ingots in 20s, EventScheduler timing, replay/WAL integrity rejection, real OS SIGKILL recovery).
 */
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const CRATE_DIR = path.join(ROOT, 'production/features/F-006/wf-processing-core');
const MANIFEST = path.join(CRATE_DIR, 'Cargo.toml');
const RECEIPT_REL = 'production/features/F-006/wp-f-006-receipt.v1.0.json';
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
const f005AccPath = path.join(ROOT, 'production/features/F-005/wp-f-005-completion-acceptance.v1.0.json');
requireCond(fs.existsSync(f004AccPath) && JSON.parse(fs.readFileSync(f004AccPath, 'utf8')).status === 'accepted', 'WP-F-004 not accepted');
requireCond(fs.existsSync(f005AccPath) && JSON.parse(fs.readFileSync(f005AccPath, 'utf8')).status === 'accepted', 'WP-F-005 not accepted');

for (const f of fs.readdirSync(path.join(CRATE_DIR, 'src')).filter((x) => x.endsWith('.rs'))) {
  const m = fs.readFileSync(path.join(CRATE_DIR, 'src', f), 'utf8').match(FORBIDDEN_RE);
  requireCond(!m, `forbidden token in ${f}: ${m?.[0]}`);
}
requireCond(fs.existsSync(path.join(CRATE_DIR, 'Cargo.lock')), 'missing Cargo.lock');

function runSigkillBoundary(binPath, env, crashDir, boundary) {
  return new Promise((resolve, reject) => {
    const child = spawn(binPath, ['--mode=crash-step', `--dir=${crashDir}`, `--boundary=${boundary}`], {
      cwd: ROOT,
      env,
      stdio: ['ignore', 'pipe', 'pipe'],
    });
    let buf = '';
    let killedPid = null;
    const timer = setTimeout(() => {
      try { child.kill('SIGKILL'); } catch {}
      reject(new Error(`timeout waiting ready_for_sigkill for ${boundary}`));
    }, 15_000);

    child.stdout.on('data', (chunk) => {
      buf += chunk.toString('utf8');
      let nl = buf.indexOf('\n');
      while (nl !== -1) {
        const line = buf.slice(0, nl).trim();
        buf = buf.slice(nl + 1);
        if (line.includes('"ready_for_sigkill"') && killedPid === null) {
          const ev = JSON.parse(line);
          killedPid = ev.pid;
          child.kill('SIGKILL');
        }
        nl = buf.indexOf('\n');
      }
    });
    child.on('exit', (code, signal) => {
      clearTimeout(timer);
      if (signal !== 'SIGKILL' || !killedPid) {
        return reject(new Error(`expected SIGKILL on ${boundary}, got code=${code} signal=${signal}`));
      }
      const rec = spawnSync(binPath, ['--mode=recover', `--dir=${crashDir}`, `--boundary=${boundary}`], {
        cwd: ROOT,
        env,
        encoding: 'utf8',
        timeout: 30_000,
      });
      if (rec.status !== 0) {
        return reject(new Error(`recover failed for ${boundary}: ${rec.stderr || rec.stdout}`));
      }
      const report = JSON.parse(rec.stdout);
      resolve({ boundary, killed_pid: killedPid, signal, recovery: report });
    });
  });
}

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-f006-verify-'));
let r1Out = '';
let r2Out = '';
const crashResults = [];
try {
  const env = { ...process.env, CARGO_NET_OFFLINE: 'true', RUSTFLAGS: '-D warnings', CARGO_TARGET_DIR: tmp };
  delete env.DISPLAY; delete env.WAYLAND_DISPLAY;
  const t = spawnSync('cargo', ['test', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(t.status === 0, `cargo test failed: ${t.stderr || t.stdout}`);
  const b = spawnSync('cargo', ['build', '--locked', '--manifest-path', MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(b.status === 0, `cargo build failed: ${b.stderr || b.stdout}`);

  const binPath = path.join(tmp, 'debug', process.platform === 'win32' ? 'processing_cli.exe' : 'processing_cli');
  const r1 = spawnSync(binPath, ['--mode=scenario'], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  requireCond(r1.status === 0, `run1 failed: ${r1.stderr}`);
  const r2 = spawnSync(binPath, ['--mode=scenario'], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  requireCond(r2.status === 0, `run2 failed: ${r2.stderr}`);
  r1Out = r1.stdout; r2Out = r2.stdout;

  for (const boundary of ['pre_reserve', 'post_debit_pre_output', 'post_output_pre_ack']) {
    const cdir = path.join(tmp, `crash-${boundary}`);
    const res = await runSigkillBoundary(binPath, env, cdir, boundary);
    crashResults.push(res);
  }
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}

requireCond(r1Out === r2Out, 'non-deterministic processing_cli output');
const rep = JSON.parse(r1Out);
requireCond(rep.extractor_kw_fixture === 2 && rep.extractor_cycle_ms_fixture === 3000, 'extractor balance fixture mismatch');
requireCond(rep.smelter_kw_fixture === 0 && rep.smelter_cycle_ms_fixture === 20000, 'smelter balance fixture mismatch');
requireCond(rep.ineligible_wood_deposit_rejected && rep.extractor_unpowered_and_underpowered_zero_output && rep.extractor_active_disabled_and_faulted_zero_debit && rep.extractor_exact_2999_plus_1ms_rate_boundary && rep.extractor_powered_2kw_rate_exact, 'M6-008 extraction failed');
requireCond(rep.extractor_output_blocked_zero_debit && rep.extractor_depletion_halts_exact && rep.extractor_conserved, 'M6-008 stop/conservation failed');
requireCond(rep.smelter_no_input_disabled_faulted_verified && rep.smelter_pre_output_cancel_refund_verified && rep.smelter_scheduler_20000ms_exact && rep.smelter_iron_exact_4_ingots && rep.smelter_copper_exact_4_ingots && rep.smelter_duplicate_reserve_idempotent, 'M6-009 smelter recipes/timing/idempotency failed');
requireCond(rep.smelter_stale_rev_discarded && rep.smelter_replay_completion_blocked && rep.smelter_refund_after_output_forbidden && rep.smelter_refund_while_output_blocked_forbidden && rep.smelter_output_blocked_then_flushed && rep.smelter_conserved && rep.wal_integrity_negative_controls_verified, 'M6-009 transaction/WAL safety failed');
requireCond(rep.all_seven_machine_states_verified && rep.observed_states.length === 7, 'all 7 machine states not verified');

const byBoundary = Object.fromEntries(crashResults.map((c) => [c.boundary, c]));
requireCond(byBoundary.pre_reserve.signal === 'SIGKILL' && byBoundary.pre_reserve.recovery.ore_in_buf === 4 && byBoundary.pre_reserve.recovery.coal_in_buf === 1 && byBoundary.pre_reserve.recovery.ingots_in_output === 0 && byBoundary.pre_reserve.recovery.torn_tail_discarded > 0 && byBoundary.pre_reserve.recovery.uncommitted_op_rejected === true && byBoundary.pre_reserve.recovery.replay_duplicate_blocked === null && byBoundary.pre_reserve.recovery.refund_after_output_forbidden === null && byBoundary.pre_reserve.recovery.conserved_exact, 'pre_reserve SIGKILL recovery failed');
requireCond(byBoundary.post_debit_pre_output.signal === 'SIGKILL' && byBoundary.post_debit_pre_output.recovery.ingots_in_output === 4 && byBoundary.post_debit_pre_output.recovery.completed_batches === 1 && byBoundary.post_debit_pre_output.recovery.replay_duplicate_blocked === true && byBoundary.post_debit_pre_output.recovery.refund_after_output_forbidden === true && byBoundary.post_debit_pre_output.recovery.conserved_exact, 'post_debit_pre_output SIGKILL recovery failed');
requireCond(byBoundary.post_output_pre_ack.signal === 'SIGKILL' && byBoundary.post_output_pre_ack.recovery.ingots_in_output === 4 && byBoundary.post_output_pre_ack.recovery.completed_batches === 1 && byBoundary.post_output_pre_ack.recovery.replay_duplicate_blocked === true && byBoundary.post_output_pre_ack.recovery.refund_after_output_forbidden === true && byBoundary.post_output_pre_ack.recovery.conserved_exact, 'post_output_pre_ack SIGKILL recovery failed');
requireCond(byBoundary.post_debit_pre_output.recovery.smelter_sha256 === byBoundary.post_output_pre_ack.recovery.smelter_sha256, 'recovered post-commit state hashes diverged');

const tracked = [
  'production/features/F-006/wf-processing-core/Cargo.toml',
  'production/features/F-006/wf-processing-core/Cargo.lock',
  'production/features/F-006/wf-processing-core/src/lib.rs',
  'production/features/F-006/wf-processing-core/src/main.rs',
  'production/features/F-006/verify-wp-f-006.mjs',
];
const inputHashes = Object.fromEntries(tracked.map((rel) => [rel, sha256File(path.join(ROOT, rel))]));

const existing = fs.existsSync(RECEIPT_ABS) ? JSON.parse(fs.readFileSync(RECEIPT_ABS, 'utf8')) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const receipt = {
  schema_version: '1.0',
  work_package: 'WP-F-006',
  milestone: 'M6',
  slice_id: 'M6P-F-006-01_02',
  covered_slices: ['M6P-F-006-01-A', 'M6P-F-006-02-A'],
  work_id: 'WP-F-006-A',
  review_id: 'WP-F-006-B',
  integration_id: 'WP-F-006-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m6_feature',
  runtime_promotion_allowed: true,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : gitOut(['rev-parse', 'HEAD']),
  predecessor_acceptances: [
    { work_package: 'WP-F-004', path: 'production/features/F-004/wp-f-004-completion-acceptance.v1.0.json', sha256: sha256File(f004AccPath) },
    { work_package: 'WP-F-005', path: 'production/features/F-005/wp-f-005-completion-acceptance.v1.0.json', sha256: sha256File(f005AccPath) },
  ],
  write_set: ['production/features/F-006/'],
  review_write_set: ['evidence/m6/WP-F-006/'],
  consumed_interfaces: ['IF-02', 'IF-03', 'IF-04', 'IF-06'],
  command_binding_protocol: {
    commands: [
      'CARGO_NET_OFFLINE=true RUSTFLAGS="-D warnings" cargo test --locked --manifest-path production/features/F-006/wf-processing-core/Cargo.toml',
      'node production/features/F-006/verify-wp-f-006.mjs --verify-only',
    ],
    input_hashes: inputHashes,
    processing_sha256: rep.processing_sha256,
    sigkill_recovery_digests: {
      pre_reserve: byBoundary.pre_reserve.recovery.smelter_sha256,
      post_debit_pre_output: byBoundary.post_debit_pre_output.recovery.smelter_sha256,
      post_output_pre_ack: byBoundary.post_output_pre_ack.recovery.smelter_sha256,
    },
  },
  case_execution: { id: 'M6-008', verdict: 'PASS', scope: 'owned_case' },
  required_local_cases: [
    { id: 'M6-008', verdict: 'PASS', owner: 'WP-F-006', role: 'owned_case' },
    { id: 'M6-009', verdict: 'PASS', owner: 'WP-F-006', role: 'owned_case' },
  ],
  runtime_report: rep,
  sigkill_crash_recovery: crashResults,
  independent_review: isReviewed
    ? { verdict: 'independently_reviewed', reviewer_conversation_id: reviewerId, review_receipt: 'evidence/m6/WP-F-006/review-receipt.v1.0.json' }
    : null,
  negative_controls_verified: 8,
};

if (!verifyOnly) fs.writeFileSync(RECEIPT_ABS, `${JSON.stringify(receipt, null, 2)}\n`, 'utf8');
else {
  requireCond(existing !== null, 'missing wp-f-006-receipt.v1.0.json');
  requireCond(existing.command_binding_protocol?.processing_sha256 === rep.processing_sha256, 'processing_sha256 mismatch');
  requireCond(existing.command_binding_protocol?.sigkill_recovery_digests?.pre_reserve === byBoundary.pre_reserve.recovery.smelter_sha256, 'pre_reserve digest mismatch');
  requireCond(existing.command_binding_protocol?.sigkill_recovery_digests?.post_debit_pre_output === byBoundary.post_debit_pre_output.recovery.smelter_sha256, 'post_debit_pre_output digest mismatch');
  requireCond(existing.command_binding_protocol?.sigkill_recovery_digests?.post_output_pre_ack === byBoundary.post_output_pre_ack.recovery.smelter_sha256, 'post_output_pre_ack digest mismatch');
}

const subject = verifyOnly ? existing : receipt;
let negPassed = 0;
const runNeg = (n, fn) => { let ok = false; try { fn(); } catch { ok = true; negPassed++; } requireCond(ok, `neg failed: ${n}`); };
runNeg('n1', () => validateSliceReceipt({ ...subject, evidence_level: 'schema_valid_fixture_only', status: 'passed_in_runtime' }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n2', () => validateSliceReceipt(subject, { root: ROOT, branch: 'staging', checkRemoteAncestry: false }));
runNeg('n3', () => validateSliceReceipt({ ...subject, execution_baseline: '6'.repeat(40) }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n4', () => { const t = structuredClone(subject); t.command_binding_protocol.input_hashes['production/features/F-006/verify-wp-f-006.mjs'] = '0'.repeat(64); validateSliceReceipt(t, { root: ROOT, checkRemoteAncestry: false }); });
runNeg('n5', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: subject.work_id } }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n6', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: 'fake' } }, { root: ROOT, reviewReceiptOverride: null, checkRemoteAncestry: false }));
runNeg('n7', () => { const s = structuredClone(subject); s.case_execution.verdict = 'skipped'; s.required_local_cases[0].verdict = 'skipped'; validateSliceReceipt(s, { root: ROOT, expectedMandatoryCases: ['M6-008'], checkRemoteAncestry: false }); });
runNeg('n8', () => validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-008', 'M6-999'], checkRemoteAncestry: false }));

const summary = validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-008', 'M6-009'], checkRemoteAncestry: false });
console.log(JSON.stringify({
  tool: 'verify-wp-f-006.mjs',
  status: 'PASS',
  mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate',
  receipt_rel: RECEIPT_REL,
  receipt_sha256: sha256File(RECEIPT_ABS),
  processing_sha256: rep.processing_sha256,
  sigkill_boundaries_verified: crashResults.map((c) => ({ boundary: c.boundary, pid: c.killed_pid, signal: c.signal, smelter_sha256: c.recovery.smelter_sha256 })),
  negative_controls_passed: negPassed,
  adapter_summary: summary,
}, null, 2));
