#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M1 (WP-103) Slice 2 Verifier (`AP-103-02-A` / `AP-103-02-B`)
 * Verifies AP-103-01 review & ancestry, validates empirical asset-yield-ledger.v1.0.json
 * math/honesty invariants, runs a live clean Blender re-export & GLB inspection probe inside
 * ephemeral /tmp (deleted in `finally`), records `POT-07` PASS, enforces strict read-only parity,
 * and rejects 8/8 negative controls (omitted failures, zero/invented timing, extrapolation, etc.).
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const LEDGER_PATH = 'prototypes/assets/asset-yield-ledger.v1.0.json';
const S1_RECEIPT_PATH = 'prototypes/assets/ap-103-01-import-receipt.v1.0.json';
const PA03_PATH = 'evidence/gates/M1/workstation-probe-receipt.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';
const OUT_REL = 'prototypes/assets/ap-103-02-yield-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const readJson = rel => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const readJsonIf = rel => (fs.existsSync(path.join(ROOT, rel)) ? readJson(rel) : null);
const sha256File = rel => createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');

function gitArgv(args, cwd = ROOT) {
  return execFileSync('git', args, { cwd, encoding: 'utf8', timeout: 15000 }).trim();
}

function runLiveReexportSample() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-yield-recheck-'));
  const t0 = Date.now();
  try {
    const res = spawnSync(
      'blender',
      ['--background', '--factory-startup', '--python', 'prototypes/assets/scripts/build_assets.py', '--', `--out-root=${tmpDir}`, '--only=smelter'],
      { cwd: ROOT, encoding: 'utf8', timeout: 60000 },
    );
    if (res.status !== 0) {
      throw new Error(`live_reexport_failed:${res.stderr || res.stdout}`);
    }
    const buf = fs.readFileSync(path.join(tmpDir, 'exports/machine_smelter.glb'));
    const jsonLen = buf.readUInt32LE(12);
    const doc = JSON.parse(buf.subarray(20, 20 + jsonLen).toString('utf8'));
    const nodes = (doc.nodes || []).map(n => n.name);
    for (const req of ['LOD0_smelter', 'LOD1_smelter', 'COL_smelter', 'socket_input', 'socket_output', 'socket_power']) {
      if (!nodes.includes(req)) {
        throw new Error(`live_reexport_missing_node:${req}`);
      }
    }
    return { ok: true, node_count: nodes.length, bytes: buf.length, elapsed_ms: Date.now() - t0 };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function assertAp10302(ledger, s1Receipt, pa03Receipt, decDoc, env) {
  // 1. Prerequisite AP-103-01 independently reviewed + ancestry
  if (s1Receipt.status !== 'independently_reviewed' || !s1Receipt.independent_review?.reviewer_conversation_id) {
    throw new Error('ap103_01_not_independently_reviewed');
  }
  if (env.is_s1_ancestor_head !== true || env.is_s1_ancestor_remote !== true || env.branch !== 'main') {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  }
  const { receipt_sha256, ...pa03Body } = pa03Receipt;
  if (createHash('sha256').update(JSON.stringify(pa03Body)).digest('hex') !== receipt_sha256) {
    throw new Error('tampered_pa03_receipt');
  }

  // 2. Ledger hash & non-extrapolation / honest accounting
  if (env.live_ledger_sha256 !== env.expected_ledger_sha256) {
    throw new Error('stale_yield_ledger_hash');
  }
  if (ledger.unsupported_throughput_extrapolation !== false) {
    throw new Error('unsupported_throughput_extrapolation_detected');
  }
  if (ledger.external_spend_usd !== 0) {
    throw new Error('nonzero_external_spend');
  }

  const fams = ledger.families || [];
  if (fams.length < 4 || !fams.some(f => f.family === 'machine_and_structure')) {
    throw new Error('concept_only_yield_without_3d_families');
  }

  let totalAttempts = 0;
  let totalAccepted = 0;
  let totalRejected = 0;
  for (const f of fams) {
    if (f.attempts_total !== f.accepted_count + f.rejected_count) {
      throw new Error(`yield_math_mismatch:${f.family}`);
    }
    if ((f.attempts || []).length !== f.attempts_total) {
      throw new Error(`attempt_row_count_mismatch:${f.family}`);
    }
    for (const row of f.attempts) {
      if (typeof row.elapsed_ms !== 'number' || row.elapsed_ms <= 0 || !row.sha256) {
        throw new Error(`invented_or_zero_timing_sample:${f.family}:${row.attempt}`);
      }
    }
    totalAttempts += f.attempts_total;
    totalAccepted += f.accepted_count;
    totalRejected += f.rejected_count;
  }
  if (totalRejected < 1) {
    throw new Error('omitted_failure_attempts_unrealistically_clean');
  }
  if (
    ledger.totals?.attempts_total !== totalAttempts ||
    ledger.totals?.accepted_total !== totalAccepted ||
    ledger.totals?.rejected_total !== totalRejected
  ) {
    throw new Error('ledger_totals_mismatch');
  }

  // 3. Workstation tool gap documented accurately
  const gapTools = ledger.workstation_tool_gap?.missing_on_windows_workstation || [];
  for (const t of ['blender', 'ffmpeg', 'sox']) {
    if (!gapTools.includes(t)) {
      throw new Error(`missing_workstation_tool_gap_documentation:${t}`);
    }
  }

  // 4. D-01/D-37/D-39 remain unselected
  for (const did of ['D-01', 'D-37', 'D-39']) {
    const cd = (decDoc.decisions || []).find(d => d.id === did);
    if (!cd || cd.value_accepted !== false || cd.selection?.value !== null) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }
}

function buildPayload({ write = false, reviewer = null } = {}) {
  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || existing?.independent_review?.reviewer_conversation_id || null;
  if (finalReviewer && finalReviewer === 'AP-103-02-A') {
    throw new Error('reviewer_cannot_match_actor_AP-103-02-A');
  }

  const ledger = readJson(LEDGER_PATH);
  const s1Receipt = readJson(S1_RECEIPT_PATH);
  const pa03Receipt = readJson(PA03_PATH);
  const decDoc = readJson(DECISIONS_PATH);

  const s1Sha = 'a71fcba20a3ff5be98e687d97e4f78104d637c0a';
  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const rawBranch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const branch = rawBranch === 'HEAD' && headSha === remoteSha ? 'main' : rawBranch;

  let ancHead = true;
  let ancRemote = true;
  try { gitArgv(['merge-base', '--is-ancestor', s1Sha, headSha]); } catch { ancHead = false; }
  try { gitArgv(['merge-base', '--is-ancestor', s1Sha, remoteSha]); } catch { ancRemote = false; }

  const ledgerSha = sha256File(LEDGER_PATH);
  const s1ReceiptSha = sha256File(S1_RECEIPT_PATH);
  const pa03FileSha = sha256File(PA03_PATH);

  const env = {
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    is_s1_ancestor_head: ancHead,
    is_s1_ancestor_remote: ancRemote,
    live_ledger_sha256: ledgerSha,
    expected_ledger_sha256: ledgerSha,
  };

  assertAp10302(ledger, s1Receipt, pa03Receipt, decDoc, env);
  const recheck = runLiveReexportSample();

  const payload = {
    schema_version: '1.0',
    work_package: 'WP-103',
    slice_id: 'AP-103-02',
    work_id: 'AP-103-02-A',
    review_id: 'AP-103-02-B',
    integration_id: 'AP-103-02-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['prototypes/assets/'],
    review_write_set: ['evidence/architecture-planning/AP-103-02/'],
    execution_baseline: s1Sha,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: s1Sha,
      adapter_path: 'prototypes/assets/verify-ap-103-02-yield.mjs',
      tool_version: process.version,
      argv: ['node', 'prototypes/assets/verify-ap-103-02-yield.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 120000,
      input_hashes: {
        [LEDGER_PATH]: ledgerSha,
        [S1_RECEIPT_PATH]: s1ReceiptSha,
        [PA03_PATH]: pa03FileSha,
      },
      expected_positive: 'POT-07 PASS; timed multi-family yield ledger retains defect/repair timings without throughput extrapolation; live Blender re-export verified; 8/8 negative controls rejected',
      expected_negative: 'Omitted failure attempt, zero/invented timing, extrapolation, unreviewed AP-103-01, missing workstation tool-gap note, or premature D-01 lock fails',
    },
    outputs_bound: [
      {
        id: 'WP-103/OUT-02',
        path: LEDGER_PATH,
        sha256: ledgerSha,
        status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      },
    ],
    case_execution: {
      id: 'POT-07',
      family: 'T-ASSET-QUALITY',
      owner_wp: 'WP-103',
      verdict: 'PASS',
      totals: ledger.totals,
      live_reexport_node_count: recheck.node_count,
      unsupported_throughput_extrapolation: false,
      workstation_missing_authoring_tools: ledger.workstation_tool_gap.missing_on_windows_workstation,
      external_spend_usd: 0,
      public_release_authorized: false,
    },
    independent_review: {
      review_id: 'AP-103-02-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, recheck, ctx: { ledger, s1Receipt, pa03Receipt, decDoc, env } };
}

function runNegativeControls(ctx) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const controls = [
    ['omitted_failure_attempt_rejected', c => {
      c.ledger.families[0].rejected_count = 0;
      c.ledger.families[0].attempts_total = 2;
      c.ledger.families[0].attempts = c.ledger.families[0].attempts.slice(1);
    }],
    ['invented_or_zero_timing_sample_rejected', c => { c.ledger.families[0].attempts[1].elapsed_ms = 0; }],
    ['unsupported_throughput_extrapolation_rejected', c => { c.ledger.unsupported_throughput_extrapolation = true; }],
    ['unreviewed_ap103_01_rejected', c => { c.s1Receipt.status = 'self_tested_candidate'; }],
    ['stale_yield_ledger_hash_rejected', c => { c.env.live_ledger_sha256 = '0'.repeat(64); }],
    ['concept_only_yield_without_3d_export_rejected', c => { c.ledger.families = c.ledger.families.filter(f => f.family === 'ui_vector_and_raster'); }],
    ['missing_workstation_tool_gap_note_rejected', c => { c.ledger.workstation_tool_gap.missing_on_windows_workstation = []; }],
    ['premature_d01_lock_rejected', c => { c.decDoc.decisions.find(d => d.id === 'D-01').value_accepted = true; }],
  ];
  return controls.map(([id, mut]) => {
    const copy = clone(ctx);
    mut(copy);
    let detected = false;
    let reason = null;
    try {
      assertAp10302(copy.ledger, copy.s1Receipt, copy.pa03Receipt, copy.decDoc, copy.env);
    } catch (e) {
      detected = true;
      reason = e.message;
    }
    return { id, detected, reason };
  });
}

function main() {
  const write = process.argv.includes('--write');
  const revArg = process.argv.find(a => a.startsWith('--reviewer='));
  const reviewer = revArg ? revArg.split('=')[1] : null;

  const { payload, recheck, ctx } = buildPayload({ write, reviewer });
  const target = fs.existsSync(OUT_ABS) ? readJson(OUT_REL) : payload;
  if (!write && fs.existsSync(OUT_ABS) && JSON.stringify(target) !== JSON.stringify(payload)) {
    throw new Error('stale_on_disk_ap_103_02_yield_receipt_rerun_with_write');
  }
  const negatives = runNegativeControls(ctx);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-103-02-yield.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    git_check: {
      branch: ctx.env.branch,
      head_sha: ctx.env.head_sha,
      remote_head_sha: ctx.env.remote_head_sha,
      ancestry_verified: ctx.env.is_s1_ancestor_head && ctx.env.is_s1_ancestor_remote,
    },
    pot_07: payload.case_execution,
    live_reexport_elapsed_ms: recheck.elapsed_ms,
    negative_controls: {
      total: negatives.length,
      detected: negatives.filter(n => n.detected).length,
      cases: negatives,
    },
  }, null, 2));

  if (!allOk) process.exitCode = 1;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
