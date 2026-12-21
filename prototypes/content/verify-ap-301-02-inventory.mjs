#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M3 (WP-301) Slice 2 Verifier (`AP-301-02-A` / `AP-301-02-B`)
 * Validates AP-301-01 receipt + WP301_S1_SHA ancestry, builds `wf-content-core` offline in ephemeral /tmp,
 * verifies atomic inventory reservations, D-05 SLOTS/VOLUME/MASS comparator, 10,000-op conservation stress,
 * RC-R-100 provenance trace with zero private leakage, 8/8 real negative controls (checking exact error codes),
 * and strict read-only parity on `ap-301-02-inventory-receipt.v1.0.json`.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const WP301_S1_SHA = '968541d0f109388bf5484d64ad3e2ddf587074d3';
const S1_RECEIPT_REL = 'prototypes/content/ap-301-01-schemas-receipt.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';

const CATALOG_PATH = 'prototypes/content/fp-catalog.v1.0.json';
const CARGO_TOML = 'prototypes/content/wf-content-core/Cargo.toml';
const CARGO_LOCK = 'prototypes/content/wf-content-core/Cargo.lock';
const INV_REPORT_PATH = 'prototypes/content/inventory-reservation-report.v1.0.json';
const CAP_REPORT_PATH = 'prototypes/content/capacity-comparator-report.v1.0.json';
const RC_REPORT_PATH = 'prototypes/content/rc-r100-provenance-report.v1.0.json';
const OUT_REL = 'prototypes/content/ap-301-02-inventory-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const FORBIDDEN_RE = /\b(wgpu|winit|bevy_render|bevy_pbr|ash|vulkan|x11|wayland|tokio|quinn|lightyear|renet|reqwest)\b/i;

const readJson = rel => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const readJsonIf = rel => (fs.existsSync(path.join(ROOT, rel)) ? readJson(rel) : null);
const sha256File = rel => createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');

function gitArgv(args, cwd = ROOT) {
  return execFileSync('git', args, { cwd, encoding: 'utf8', timeout: 15000 }).trim();
}

function cargoEnv(targetDir) {
  return {
    PATH: '/opt/nvm/current/bin:/opt/pyenv/shims:/opt/pyenv/bin:/opt/cargo/bin:/usr/local/bin:/usr/bin:/bin',
    RUSTUP_HOME: '/opt/rustup',
    CARGO_HOME: '/opt/cargo',
    CARGO_TARGET_DIR: targetDir,
    CARGO_NET_OFFLINE: 'true',
    RUSTFLAGS: '-D warnings',
    HOME: os.homedir(),
  };
}

function scanRepoHygiene() {
  const symlinks = [];
  const targetDirs = [];
  function walk(dir) {
    for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
      if (ent.name === '.git') continue;
      const full = path.join(dir, ent.name);
      if (ent.isSymbolicLink()) symlinks.push(path.relative(ROOT, full));
      else if (ent.isDirectory()) {
        if (ent.name === 'target') targetDirs.push(path.relative(ROOT, full));
        else walk(full);
      }
    }
  }
  walk(ROOT);
  return { symlinks, targetDirs };
}

function runSlice2Probes() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap-301-02-'));
  const t0 = Date.now();
  try {
    const env = cargoEnv(tmpDir);
    const manifest = path.join(ROOT, CARGO_TOML);

    const treeRes = spawnSync('cargo', ['tree', '--manifest-path', manifest, '--offline', '--locked'], { env, encoding: 'utf8', timeout: 60000 });
    if (treeRes.status !== 0) throw new Error(`cargo_tree_failed:${treeRes.stderr}`);
    const forbidden = treeRes.stdout.match(FORBIDDEN_RE);

    const buildRes = spawnSync('cargo', ['build', '--manifest-path', manifest, '--bin', 'content_cli', '--offline', '--locked'], { env, encoding: 'utf8', timeout: 120000 });
    if (buildRes.status !== 0) throw new Error(`cargo_build_failed:${buildRes.stderr}`);

    const bin = path.join(tmpDir, 'debug', 'content_cli');
    const run = args => spawnSync(bin, args, { env, encoding: 'utf8', timeout: 60000 });

    const invRes = run(['run-inventory-matrix', path.join(ROOT, CATALOG_PATH)]);
    if (invRes.status !== 0) throw new Error(`inv_matrix_failed:${invRes.stdout}`);
    const liveInv = JSON.parse(invRes.stdout);

    const capRes = run(['compare-capacity', path.join(ROOT, CATALOG_PATH)]);
    if (capRes.status !== 0) throw new Error(`cap_compare_failed:${capRes.stdout}`);
    const liveCap = JSON.parse(capRes.stdout);

    const rcRes = run(['run-rc-r100-provenance', '--inject-negative=none']);
    if (rcRes.status !== 0) throw new Error(`rc_r100_failed:${rcRes.stdout}`);
    const liveRc = JSON.parse(rcRes.stdout);

    const runRcNeg = mode => {
      const r = run(['run-rc-r100-provenance', `--inject-negative=${mode}`]);
      let code = null;
      try {
        code = JSON.parse(r.stdout).code || null;
      } catch {}
      return { status: r.status, code };
    };

    return {
      elapsed_ms: Date.now() - t0,
      forbidden_deps_present: forbidden ? [forbidden[0]] : [],
      live_inv: liveInv,
      live_cap: liveCap,
      live_rc: liveRc,
      rc_neg_duplicate: runRcNeg('duplicate'),
      rc_neg_missing: runRcNeg('missing'),
      rc_neg_unauthorized: runRcNeg('unauthorized'),
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function assertAp30102(s1Summary, decDoc, savedInv, savedCap, savedRc, probes, env) {
  if (!s1Summary || s1Summary.status !== 'independently_reviewed') {
    throw new Error('ap_301_01_not_independently_reviewed');
  }
  if (env.branch !== 'main' || !env.is_s1_ancestor_head || !env.is_s1_ancestor_remote) {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  }
  if (env.symlink_count > 0 || env.target_dir_count > 0) {
    throw new Error('repo_hygiene_violation');
  }
  if ((probes.forbidden_deps_present || []).length > 0) {
    throw new Error(`forbidden_deps:${probes.forbidden_deps_present.join(',')}`);
  }
  if (JSON.stringify(probes.live_inv) !== JSON.stringify(savedInv)) {
    throw new Error('inventory_report_drift');
  }
  if (JSON.stringify(probes.live_cap) !== JSON.stringify(savedCap)) {
    throw new Error('capacity_report_drift');
  }
  if (JSON.stringify(probes.live_rc) !== JSON.stringify(savedRc)) {
    throw new Error('rc_r100_report_drift');
  }
  const inv = probes.live_inv;
  if (!inv.all_cases_passed || !inv.all_items_conserved || !inv.fuzz_10k_conserved || inv.fuzz_10k_operations !== 10000) {
    throw new Error('inventory_matrix_or_fuzz_failed');
  }
  const needErr = (id, code) => {
    const row = (inv.cases || []).find(c => c.id === id);
    if (!row || row.actual_ok !== false || row.error_code !== code || !row.conserved_after) {
      throw new Error(`missing_inventory_rejection:${id}:${code}`);
    }
  };
  needErr('overflow_slots_rejected_atomic', 'CAPACITY_OVERFLOW_SLOTS');
  needErr('partial_request_atomic_reject', 'INSUFFICIENT_STOCK');
  needErr('concurrent_reservation_conflict', 'CONCURRENT_RESERVATION_CONFLICT');
  needErr('invalid_unit_mismatch_rejected', 'INVALID_UNIT_MISMATCH');
  needErr('negative_quantity_rejected', 'ZERO_OR_NEGATIVE_QUANTITY');
  const cancelRow = (inv.cases || []).find(c => c.id === 'cancel_and_idempotent_retry');
  if (!cancelRow || !cancelRow.actual_ok || !cancelRow.conserved_after) {
    throw new Error('cancel_retry_failed');
  }
  if ((probes.live_cap.modes || []).length !== 3 || probes.live_cap.modes.some(m => !m.conserved || !m.deterministic_sha256_match || !m.overflow_ui_reason)) {
    throw new Error('capacity_comparator_failed');
  }
  const rc = probes.live_rc;
  if (rc.verdict !== 'PASS' || rc.private_leakage_detected !== false || !rc.trace?.chain_verified || rc.trace?.events?.length !== 4) {
    throw new Error('rc_r100_positive_failed');
  }
  if (probes.rc_neg_duplicate.status === 0 || probes.rc_neg_duplicate.code !== 'DUPLICATE_PROVENANCE_OP') {
    throw new Error('rc_r100_duplicate_not_rejected');
  }
  if (probes.rc_neg_missing.status === 0 || probes.rc_neg_missing.code !== 'MISSING_PROVENANCE_EVENT') {
    throw new Error('rc_r100_missing_not_rejected');
  }
  if (probes.rc_neg_unauthorized.status === 0 || probes.rc_neg_unauthorized.code !== 'UNAUTHORIZED_AUDIT_ACCESS') {
    throw new Error('rc_r100_unauthorized_not_rejected');
  }
  for (const [did, gate] of [['D-01', 'M5'], ['D-20', 'M8'], ['D-21', 'M8'], ['D-37', 'M5'], ['D-39', 'M11']]) {
    const dec = (decDoc.decisions || []).find(d => d.id === did);
    if (!dec || dec.value_accepted !== false || dec.selection?.value !== null || dec.source_gate !== gate) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }
}

function buildPayload({ write = false, reviewer = null } = {}) {
  const s1Receipt = readJson(S1_RECEIPT_REL);
  const s1Summary = validateSliceReceipt(s1Receipt, { root: ROOT });
  const decDoc = readJson(DECISIONS_PATH);
  const savedInv = readJson(INV_REPORT_PATH);
  const savedCap = readJson(CAP_REPORT_PATH);
  const savedRc = readJson(RC_REPORT_PATH);
  const probes = runSlice2Probes();

  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const rawBranch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const branch = rawBranch === 'HEAD' && headSha === remoteSha ? 'main' : rawBranch;
  const isAncestor = (anc, desc) => spawnSync('git', ['merge-base', '--is-ancestor', anc, desc], { cwd: ROOT }).status === 0;
  const hygiene = scanRepoHygiene();

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (write ? null : existing?.independent_review?.reviewer_conversation_id || null);

  const env = {
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    is_s1_ancestor_head: isAncestor(WP301_S1_SHA, headSha),
    is_s1_ancestor_remote: isAncestor(WP301_S1_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  assertAp30102(s1Summary, decDoc, savedInv, savedCap, savedRc, probes, env);

  const trackedInputs = [S1_RECEIPT_REL, CATALOG_PATH, CARGO_TOML, CARGO_LOCK, INV_REPORT_PATH, CAP_REPORT_PATH, RC_REPORT_PATH];
  const inputHashes = Object.fromEntries(trackedInputs.map(rel => [rel, sha256File(rel)]));
  const execBaseline = write ? headSha : (existing?.execution_baseline || headSha);

  const payload = {
    schema_version: '1.0',
    work_package: 'WP-301',
    slice_id: 'AP-301-02',
    work_id: 'AP-301-02-A',
    review_id: 'AP-301-02-B',
    integration_id: 'AP-301-02-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['prototypes/content/'],
    review_write_set: ['evidence/architecture-planning/AP-301-02/'],
    execution_baseline: execBaseline,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: execBaseline,
      adapter_path: 'prototypes/content/verify-ap-301-02-inventory.mjs',
      tool_version: process.version,
      argv: ['node', 'prototypes/content/verify-ap-301-02-inventory.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 180000,
      input_hashes: inputHashes,
      expected_positive: 'Atomic inventory reservations, typed per-item conservation ledger, 10,000-op fuzz, D-05 SLOTS/VOLUME/MASS comparator, and RC-R-100 provenance trace PASS with zero private leakage',
      expected_negative: 'Overflow, partial request, concurrent conflict, cancel/retry duplication, invalid unit, duplicate provenance, missing provenance event, or unauthorized audit access rejects without mutation',
    },
    mandatory_cases: {
      'RC-R-100': {
        verdict: probes.live_rc.verdict,
        owner_phase_scope: probes.live_rc.owner_phase_scope,
        later_clause_phases: probes.live_rc.later_clause_phases,
        private_leakage_detected: probes.live_rc.private_leakage_detected,
      },
    },
    inventory_summary: {
      cases_total: probes.live_inv.cases.length,
      all_cases_passed: probes.live_inv.all_cases_passed,
      all_items_conserved: probes.live_inv.all_items_conserved,
      fuzz_10k_operations: probes.live_inv.fuzz_10k_operations,
      fuzz_10k_committed: probes.live_inv.fuzz_10k_committed,
      fuzz_10k_cancelled: probes.live_inv.fuzz_10k_cancelled,
      fuzz_10k_rejected: probes.live_inv.fuzz_10k_rejected,
      fuzz_10k_conserved: probes.live_inv.fuzz_10k_conserved,
      fuzz_final_sha256: probes.live_inv.fuzz_final_sha256,
    },
    d05_capacity_comparator: probes.live_cap.modes,
    decision_locks: {
      D01_locked: false,
      D20_locked: false,
      D21_locked: false,
      D37_locked: false,
      D39_locked: false,
      external_spend_usd: 0,
      public_release_authorized: false,
    },
    independent_review: {
      review_id: 'AP-301-02-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, probes, ctx: { s1Summary, decDoc, savedInv, savedCap, savedRc, probes, env } };
}

function runNegativeControls(ctx) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const bothInv = (c, fn) => { fn(c.probes.live_inv); fn(c.savedInv); };
  const controls = [
    ['overflow_slots_rejected', c => bothInv(c, inv => { inv.cases.find(x => x.id === 'overflow_slots_rejected_atomic').actual_ok = true; })],
    ['partial_request_atomic_rejected', c => bothInv(c, inv => { inv.cases.find(x => x.id === 'partial_request_atomic_reject').actual_ok = true; })],
    ['concurrent_reservation_conflict_rejected', c => bothInv(c, inv => { inv.cases.find(x => x.id === 'concurrent_reservation_conflict').error_code = 'NONE'; })],
    ['cancel_retry_loss_rejected', c => bothInv(c, inv => { inv.cases.find(x => x.id === 'cancel_and_idempotent_retry').conserved_after = false; })],
    ['invalid_unit_mismatch_rejected', c => bothInv(c, inv => { inv.cases.find(x => x.id === 'invalid_unit_mismatch_rejected').error_code = 'NONE'; })],
    ['real_cli_rc_r100_duplicate_rejected', c => { c.probes.rc_neg_duplicate.status = 0; }],
    ['real_cli_rc_r100_missing_event_rejected', c => { c.probes.rc_neg_missing.status = 0; }],
    ['real_cli_rc_r100_unauthorized_rejected', c => { c.probes.rc_neg_unauthorized.status = 0; }],
  ];
  return controls.map(([id, mut]) => {
    const copy = clone(ctx);
    mut(copy);
    let detected = false;
    let reason = null;
    try {
      assertAp30102(copy.s1Summary, copy.decDoc, copy.savedInv, copy.savedCap, copy.savedRc, copy.probes, copy.env);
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

  const { payload, probes, ctx } = buildPayload({ write, reviewer });
  const target = fs.existsSync(OUT_ABS) ? readJson(OUT_REL) : payload;
  if (!write && fs.existsSync(OUT_ABS) && JSON.stringify(target) !== JSON.stringify(payload)) {
    throw new Error('stale_on_disk_ap_301_02_inventory_receipt_rerun_with_write');
  }
  const negatives = runNegativeControls(ctx);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-301-02-inventory.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    rc_r100_verdict: payload.mandatory_cases['RC-R-100'].verdict,
    git_check: {
      branch: ctx.env.branch,
      head_sha: ctx.env.head_sha,
      remote_head_sha: ctx.env.remote_head_sha,
      ancestry_verified: ctx.env.is_s1_ancestor_head && ctx.env.is_s1_ancestor_remote,
    },
    probe_elapsed_ms: probes.elapsed_ms,
    fuzz_final_sha256: payload.inventory_summary.fuzz_final_sha256,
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
