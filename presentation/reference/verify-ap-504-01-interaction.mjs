#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M5 (WP-504 Slice 1 / AP-504-01)
 * Verifies the real two-player cross-seam factory vertical slice (`wf-vertical-slice`):
 * - Predecessor ACCEPT:WP-502 & ACCEPT:WP-503 (SCHEMA_VALID)
 * - Offline pure-Rust build & test (`CARGO_NET_OFFLINE=true`, `-D warnings`, 0 FORBIDDEN_RE)
 * - Real OS SIGKILL mid-loop crash & dual idempotent restart recovery (`0` dupes, `second_recover_wal_replayed === 0`)
 * - Shared 30 Hz clock, p1 Owner + p2 GroupMember + p3 Visitor denied, D-17 concurrent overlap refusal + blueprint roundtrip
 * - Active production (2 parts) -> power cut fault (0 kW + p2 predicted intent rolled back) -> positive power restoration (10 kW + 2 more parts = 4 total) -> cross-seam escrow settlement (4/4 conserved)
 * - Read-only IF-08 projections across p1 & p2 with stale-revision discard
 * - 4 live headless Chromium HUD/accessibility captures (1280x720 & 1920x1080, 100% & 150% scale, 0 overflow, WCAG-AAA >= 7:1, non-color icons, keyboard remap conflict block)
 * - 11 unselected M5+ decisions in planning/ + 8/8 negative controls.
 *
 * Strictly read-only unless --write is explicitly passed.
 */
import { spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../../prototypes/test-harness/evidence-schema-adapter.mjs';
import { renderAllHudCaptures } from './scripts/render_if08_hud_captures.mjs';

const ROOT = process.cwd();
const WP503_SHA = '476a353432a7509c6d8774351d89fafe12456004';
const WP502_ACC = 'architecture/wp-502-completion-acceptance.v1.0.json';
const WP503_ACC = 'assets/reference/wp-503-completion-acceptance.v1.0.json';
const AP502_02_RECEIPT = 'architecture/ap-502-02-interfaces-receipt.v1.0.json';
const AP503_02_RECEIPT = 'assets/reference/ap-503-02-yield-receipt.v1.0.json';
const CATALOG_REL = 'prototypes/content/fp-catalog.v1.0.json';
const CRATE_DIR_REL = 'presentation/reference/wf-vertical-slice';
const CRATE_TOML_REL = `${CRATE_DIR_REL}/Cargo.toml`;
const CRATE_LOCK_REL = `${CRATE_DIR_REL}/Cargo.lock`;
const RENDERER_REL = 'presentation/reference/scripts/render_if08_hud_captures.mjs';
const TRACE_REL = 'presentation/reference/vertical-slice-interaction-trace.v1.0.json';
const UI_MANIFEST_REL = 'presentation/reference/ui-capture-manifest.v1.0.json';
const VERIFIER_REL = 'presentation/reference/verify-ap-504-01-interaction.mjs';
const OUT_REL = 'presentation/reference/ap-504-01-interaction-receipt.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';

const FORBIDDEN_RE = /\b(bevy|wgpu|winit|godot|lightyear|tokio|reqwest|hyper|std::net|DefaultHasher)\b/;
const M5_PLUS_UNSELECTED = ['D-01', 'D-17', 'D-33', 'D-37', 'D-41', 'D-15', 'D-25', 'D-20', 'D-21', 'D-32', 'D-39'];

function sha256File(rel) {
  return createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');
}

function readJson(rel) {
  return JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
}

function readJsonIf(rel) {
  const abs = path.join(ROOT, rel);
  return fs.existsSync(abs) ? JSON.parse(fs.readFileSync(abs, 'utf8')) : null;
}

function gitArgv(args) {
  const r = spawnSync('git', args, { cwd: ROOT, encoding: 'utf8', timeout: 15000 });
  if (r.status !== 0) throw new Error(`git_failed:${args.join(' ')}:${r.stderr}`);
  return r.stdout.trim();
}

function scanRepoHygiene() {
  const symlinks = [];
  const targetDirs = [];
  const walk = (dir) => {
    for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
      if (ent.name === '.git' || ent.name === 'node_modules') continue;
      const abs = path.join(dir, ent.name);
      const rel = path.relative(ROOT, abs);
      if (ent.isSymbolicLink()) symlinks.push(rel);
      else if (ent.isDirectory()) {
        if (ent.name === 'target') targetDirs.push(rel);
        else walk(abs);
      }
    }
  };
  walk(ROOT);
  return { symlinks, targetDirs };
}

function scanCrateSourcesForForbidden(crateRel) {
  const matches = [];
  const srcAbs = path.join(ROOT, crateRel, 'src');
  for (const ent of fs.readdirSync(srcAbs, { withFileTypes: true })) {
    if (!ent.isFile() || !ent.name.endsWith('.rs')) continue;
    const text = fs.readFileSync(path.join(srcAbs, ent.name), 'utf8');
    const m = text.match(FORBIDDEN_RE);
    if (m) matches.push(`${ent.name}:${m[0]}`);
  }
  return matches;
}

function runRealSigkillChild(binPath, stateDir) {
  return new Promise((resolve, reject) => {
    const child = spawn(binPath, ['crash-mid-loop', path.join(ROOT, CATALOG_REL), stateDir, '--block'], {
      cwd: ROOT,
      stdio: ['ignore', 'pipe', 'pipe'],
    });
    let stdout = '';
    let stderr = '';
    let killed = false;
    const timer = setTimeout(() => {
      try { child.kill('SIGKILL'); } catch {}
      reject(new Error('sigkill_child_timeout'));
    }, 30000);

    child.stdout.on('data', (chunk) => {
      stdout += chunk.toString('utf8');
      if (!killed && stdout.includes('KILL_NOW')) {
        killed = true;
        child.kill('SIGKILL');
      }
    });
    child.stderr.on('data', (chunk) => { stderr += chunk.toString('utf8'); });
    child.on('error', (err) => { clearTimeout(timer); reject(err); });
    child.on('close', (code, signal) => {
      clearTimeout(timer);
      if (!killed || signal !== 'SIGKILL') {
        reject(new Error(`expected_real_sigkill:killed=${killed}:code=${code}:signal=${signal}:stderr=${stderr}`));
      } else {
        resolve({ pid: child.pid, signal, exit_code: code, marker_seen: true });
      }
    });
  });
}

async function runLiveVerticalSliceCrate() {
  const tmpRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap504-01-'));
  const tmpTarget = path.join(tmpRoot, 'target');
  const tmpState = path.join(tmpRoot, 'state');
  try {
    const env = {
      ...process.env,
      CARGO_NET_OFFLINE: 'true',
      CARGO_TARGET_DIR: tmpTarget,
      RUSTFLAGS: '-D warnings',
    };
    const lockExists = fs.existsSync(path.join(ROOT, CRATE_LOCK_REL));
    const treeRes = spawnSync('cargo', ['tree', '--offline', '--locked', '--manifest-path', CRATE_TOML_REL], {
      cwd: ROOT, env, encoding: 'utf8', timeout: 60000,
    });
    if (treeRes.status !== 0) throw new Error(`cargo_tree_failed:${treeRes.stderr}`);
    const treeForbidden = [];
    for (const line of treeRes.stdout.split('\n')) {
      const m = line.match(FORBIDDEN_RE);
      if (m) treeForbidden.push(m[0]);
    }
    const sourceForbidden = scanCrateSourcesForForbidden(CRATE_DIR_REL);

    const testRes = spawnSync('cargo', ['test', '--offline', '--locked', '--manifest-path', CRATE_TOML_REL], {
      cwd: ROOT, env, encoding: 'utf8', timeout: 240000,
    });
    if (testRes.status !== 0) throw new Error(`cargo_test_failed:${testRes.stdout}\n${testRes.stderr}`);

    const buildRes = spawnSync('cargo', ['build', '--offline', '--locked', '--manifest-path', CRATE_TOML_REL, '--bin', 'vslice_cli'], {
      cwd: ROOT, env, encoding: 'utf8', timeout: 240000,
    });
    if (buildRes.status !== 0) throw new Error(`cargo_build_failed:${buildRes.stderr}`);

    const binPath = path.join(tmpTarget, 'debug', process.platform === 'win32' ? 'vslice_cli.exe' : 'vslice_cli');
    const sigkillMeta = await runRealSigkillChild(binPath, tmpState);

    const rec1Res = spawnSync(binPath, ['recover-and-project', tmpState], { cwd: ROOT, encoding: 'utf8', timeout: 30000 });
    if (rec1Res.status !== 0) throw new Error(`recover_1_failed:${rec1Res.stderr}`);
    const report1 = JSON.parse(rec1Res.stdout);

    const rec2Res = spawnSync(binPath, ['recover-and-project', tmpState, '--expect-already-settled'], { cwd: ROOT, encoding: 'utf8', timeout: 30000 });
    if (rec2Res.status !== 0) throw new Error(`recover_2_failed:${rec2Res.stderr}`);
    const report2 = JSON.parse(rec2Res.stdout);

    if (report1.recovered_state_sha256 !== report2.recovered_state_sha256 || report2.first_recover_wal_replayed !== 0) {
      throw new Error('external_dual_recovery_not_idempotent');
    }

    return {
      crateCheck: {
        lock_exists: lockExists,
        tests_passed: true,
        forbidden_source_matches: sourceForbidden,
        forbidden_tree_matches: treeForbidden,
      },
      sigkillMeta,
      report: report1,
      externalSecondRunReplayed: report2.first_recover_wal_replayed,
    };
  } finally {
    fs.rmSync(tmpRoot, { recursive: true, force: true });
  }
}

function inspectPngsWithPillow(pathsRel) {
  const py = `
import json, sys
from PIL import Image
out = {}
for p in sys.argv[1:]:
    im = Image.open(p).convert("RGB")
    w, h = im.size
    small = im.resize((320, 180))
    px = list(small.getdata())
    out[p] = {"width": w, "height": h, "unique_rgb_sampled": len(set(px))}
print(json.dumps(out))
`;
  const r = spawnSync('python3', ['-c', py, ...pathsRel.map(p => path.join(ROOT, p))], {
    cwd: ROOT, encoding: 'utf8', timeout: 30000,
  });
  if (r.status !== 0) throw new Error(`pillow_inspect_failed:${r.stderr}`);
  const raw = JSON.parse(r.stdout);
  return Object.fromEntries(pathsRel.map(p => [p, raw[path.join(ROOT, p)]]));
}

function assertAp50401(ctx) {
  const { wp502Acc, wp503Acc, ap50202Summary, ap50302Summary, crateCheck, sigkillMeta, liveReport, savedTrace, uiManifest, pngStats, decDoc, env } = ctx;
  if (!wp502Acc || wp502Acc.status !== 'accepted' || !wp503Acc || wp503Acc.status !== 'accepted') {
    throw new Error('predecessor_wp502_or_wp503_not_accepted');
  }
  if (ap50202Summary?.status !== 'independently_reviewed' || ap50302Summary?.status !== 'independently_reviewed') {
    throw new Error('predecessor_slice_not_independently_reviewed');
  }
  if (env.branch !== 'main' || !env.ancestry_ok) {
    throw new Error('git_ancestry_or_branch_invalid');
  }
  if (env.symlink_count !== 0 || env.target_dir_count !== 0) {
    throw new Error(`repo_hygiene_violation:symlinks=${env.symlink_count}:targets=${env.target_dir_count}`);
  }
  if (!crateCheck.lock_exists || !crateCheck.tests_passed) {
    throw new Error('vslice_crate_build_or_test_failed');
  }
  if ((crateCheck.forbidden_source_matches || []).length > 0 || (crateCheck.forbidden_tree_matches || []).length > 0) {
    throw new Error(`forbidden_dependency_detected:${[...crateCheck.forbidden_source_matches, ...crateCheck.forbidden_tree_matches].join(',')}`);
  }
  if (!sigkillMeta?.marker_seen || sigkillMeta.signal !== 'SIGKILL') {
    throw new Error('missing_real_os_sigkill_evidence');
  }

  const r = liveReport;
  const p = r.pre_crash;
  if (!r.all_invariants_passed || !p.p1_owner_authorized || !p.p2_collaborator_authorized || !p.p3_visitor_denied || !p.p3_private_telemetry_denied) {
    throw new Error('two_player_auth_or_visitor_denial_failed');
  }
  if (p.d17_overlap_rejected_code !== 'CONCURRENT_OVERLAP_REJECTED' || !p.d17_p2_zero_double_debit || !p.d17_bit_exact_reload) {
    throw new Error('d17_placement_invariant_failed');
  }
  if (p.power_cut_allocated_kw !== 0 || p.restored_allocated_kw !== 10 || p.pre_fault_parts_produced !== 2 || p.post_restore_parts_produced !== 2 || p.total_parts_produced !== 4 || !p.fuel_conserved_active_and_restored) {
    throw new Error('power_cut_or_positive_restoration_invariant_failed');
  }
  if (p.p2_client_local_commit_rejected_code !== 'CLIENT_PREDICTION_CANNOT_COMMIT' || p.p2_predicted_intent_rollback_reason !== 'POWER_CUT_OVERLOAD') {
    throw new Error('if08_prediction_rollback_invariant_failed');
  }
  if (r.escrow_final_state !== 'Settled' || r.escrow_source_qty !== 0 || r.escrow_dest_qty !== 4 || !r.escrow_conserved || r.escrow_orphaned || r.escrow_double_settlement || !r.idempotent_recovery_verified || r.second_recover_wal_replayed !== 0) {
    throw new Error('sigkill_escrow_recovery_invariant_failed');
  }
  if (!r.p1_stale_revision_discarded || !r.p2_stale_revision_discarded || r.p1_final_revision !== 4 || r.p2_final_revision !== 4) {
    throw new Error('if08_stale_revision_guard_failed');
  }
  if (savedTrace.trace.trace_digest_sha256 !== r.trace_digest_sha256 || savedTrace.trace.recovered_state_sha256 !== r.recovered_state_sha256) {
    throw new Error('saved_trace_diverges_from_live_execution');
  }

  // Verify 4 UI/HUD captures
  if (!uiManifest || (uiManifest.captures || []).length !== 4) {
    throw new Error('ui_capture_count_invalid');
  }
  let has150Scale = false;
  let hasRemapConflict = false;
  for (const cap of uiManifest.captures) {
    const st = pngStats[cap.path];
    if (!st || st.width !== cap.resolution[0] || st.height !== cap.resolution[1] || st.unique_rgb_sampled < 500) {
      throw new Error(`invalid_or_blank_hud_capture:${cap.id}`);
    }
    if (cap.dom_audit.overflow_count !== 0) {
      throw new Error(`hud_dom_overflow_detected:${cap.id}:count=${cap.dom_audit.overflow_count}`);
    }
    if (cap.dom_audit.wcag_aaa_palette_min_ratio < 7.0) {
      throw new Error(`wcag_aaa_contrast_violation:${cap.id}`);
    }
    if (cap.dom_audit.non_color_shape_icons < 1) {
      throw new Error(`missing_non_color_shape_icons:${cap.id}`);
    }
    if (cap.scale_pct === 150) has150Scale = true;
    if (cap.dom_audit.remap_conflict_banner_present) hasRemapConflict = true;
  }
  if (!has150Scale || !hasRemapConflict) {
    throw new Error('missing_150_scale_or_remap_conflict_capture');
  }

  // Verify 11 M5+ decisions remain unselected
  const decById = new Map((decDoc.decisions || []).map(d => [d.id, d]));
  for (const id of M5_PLUS_UNSELECTED) {
    const d = decById.get(id);
    if (!d || d.value_accepted !== false || (d.selection && d.selection.value !== null)) {
      throw new Error(`premature_decision_lock:${id}`);
    }
  }
}

function runNegativeControls(baseCtx) {
  const clone = (o) => JSON.parse(JSON.stringify(o));
  const tests = [
    {
      id: 'wp503_unaccepted_rejected',
      mutate: (c) => { c.wp503Acc.status = 'pending'; },
      expectPrefix: 'predecessor_wp502_or_wp503_not_accepted',
    },
    {
      id: 'forbidden_engine_dep_rejected',
      mutate: (c) => { c.crateCheck.forbidden_tree_matches.push('bevy'); },
      expectPrefix: 'forbidden_dependency_detected:bevy',
    },
    {
      id: 'missing_real_sigkill_rejected',
      mutate: (c) => { c.sigkillMeta.signal = 'SIGTERM'; },
      expectPrefix: 'missing_real_os_sigkill_evidence',
    },
    {
      id: 'power_restoration_missing_rejected',
      mutate: (c) => { c.liveReport.pre_crash.restored_allocated_kw = 0; },
      expectPrefix: 'power_cut_or_positive_restoration_invariant_failed',
    },
    {
      id: 'client_prediction_false_success_rejected',
      mutate: (c) => { c.liveReport.pre_crash.p2_client_local_commit_rejected_code = 'COMMITTED'; },
      expectPrefix: 'if08_prediction_rollback_invariant_failed',
    },
    {
      id: 'non_idempotent_sigkill_recovery_rejected',
      mutate: (c) => { c.liveReport.second_recover_wal_replayed = 1; },
      expectPrefix: 'sigkill_escrow_recovery_invariant_failed',
    },
    {
      id: 'hud_150_scale_overflow_rejected',
      mutate: (c) => { c.uiManifest.captures[3].dom_audit.overflow_count = 2; },
      expectPrefix: 'hud_dom_overflow_detected:hud_controls_remap_1280x720_150',
    },
    {
      id: 'premature_d32_lock_rejected',
      mutate: (c) => {
        const d32 = c.decDoc.decisions.find(d => d.id === 'D-32');
        d32.value_accepted = true;
      },
      expectPrefix: 'premature_decision_lock:D-32',
    },
  ];

  const cases = [];
  for (const t of tests) {
    const c = clone(baseCtx);
    t.mutate(c);
    let caught = null;
    try {
      assertAp50401(c);
    } catch (e) { caught = e.message; }
    if (!caught || !caught.startsWith(t.expectPrefix)) {
      throw new Error(`negative_control_failed:${t.id}:got=${caught}:wantPrefix=${t.expectPrefix}`);
    }
    cases.push({ id: t.id, detected: true, reason: caught });
  }
  return { total: cases.length, detected: cases.length, cases };
}

async function main() {
  const args = process.argv.slice(2);
  const writeMode = args.includes('--write');
  const revIdx = args.indexOf('--reviewer');
  const reviewer = revIdx >= 0 ? args[revIdx + 1] : null;

  const wp502Acc = readJson(WP502_ACC);
  const wp503Acc = readJson(WP503_ACC);
  const ap50202Summary = validateSliceReceipt(readJson(AP502_02_RECEIPT), { root: ROOT });
  const ap50302Summary = validateSliceReceipt(readJson(AP503_02_RECEIPT), { root: ROOT });
  const decDoc = readJson(DECISIONS_PATH);

  const { crateCheck, sigkillMeta, report: liveReport, externalSecondRunReplayed } = await runLiveVerticalSliceCrate();

  if (writeMode) {
    const traceDoc = {
      schema_version: '1.0',
      work_package: 'WP-504',
      slice_id: 'AP-504-01',
      milestone: 'M5',
      sigkill_process_proof: {
        signal: sigkillMeta.signal,
        marker_seen: sigkillMeta.marker_seen,
        external_second_recovery_wal_replayed: externalSecondRunReplayed,
      },
      trace: liveReport,
    };
    fs.writeFileSync(path.join(ROOT, TRACE_REL), JSON.stringify(traceDoc, null, 2) + '\n');

    const captures = renderAllHudCaptures(liveReport);
    const uiDoc = {
      schema_version: '1.0',
      work_package: 'WP-504',
      slice_id: 'AP-504-01',
      renderer: RENDERER_REL,
      renderer_sha256: sha256File(RENDERER_REL),
      wcag_level: 'AAA (>= 7:1)',
      captures,
    };
    fs.writeFileSync(path.join(ROOT, UI_MANIFEST_REL), JSON.stringify(uiDoc, null, 2) + '\n');
  }

  const savedTrace = readJson(TRACE_REL);
  const uiManifest = readJson(UI_MANIFEST_REL);
  const pngStats = inspectPngsWithPillow(uiManifest.captures.map(c => c.path));

  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const rawBranch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const branch = rawBranch === 'HEAD' && headSha === remoteSha ? 'main' : rawBranch;
  const isAncestor = (anc, desc) => spawnSync('git', ['merge-base', '--is-ancestor', anc, desc], { cwd: ROOT }).status === 0;
  const hygiene = scanRepoHygiene();

  const env = {
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    ancestry_ok: isAncestor(WP503_SHA, headSha) && isAncestor(WP503_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  const ctx = { wp502Acc, wp503Acc, ap50202Summary, ap50302Summary, crateCheck, sigkillMeta, liveReport, savedTrace, uiManifest, pngStats, decDoc, env };
  assertAp50401(ctx);
  const negControls = runNegativeControls(ctx);

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (writeMode ? null : existing?.independent_review?.reviewer_conversation_id || null);

  if (writeMode) {
    const trackedInputs = [
      WP502_ACC,
      WP503_ACC,
      AP502_02_RECEIPT,
      AP503_02_RECEIPT,
      CRATE_TOML_REL,
      CRATE_LOCK_REL,
      `${CRATE_DIR_REL}/src/lib.rs`,
      `${CRATE_DIR_REL}/src/main.rs`,
      RENDERER_REL,
      TRACE_REL,
      UI_MANIFEST_REL,
      VERIFIER_REL,
      ...uiManifest.captures.map(c => c.path),
    ];
    const inputHashes = Object.fromEntries(trackedInputs.map(p => [p, sha256File(p)]));
    const receipt = {
      schema_version: '1.0',
      work_package: 'WP-504',
      slice_id: 'AP-504-01',
      work_id: 'AP-504-01-A',
      review_id: 'AP-504-01-B',
      integration_id: 'AP-504-01-C',
      status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      logical_write_set: ['presentation/reference/'],
      review_write_set: ['evidence/architecture-planning/AP-504-01/'],
      execution_baseline: WP503_SHA,
      command_binding_protocol: {
        type: 'argv_no_shell_interpolation',
        pinned_execution_head: WP503_SHA,
        adapter_path: VERIFIER_REL,
        tool_version: process.version,
        argv: ['node', VERIFIER_REL],
        cwd: 'Wild-Fusion',
        bounded_timeout_ms: 240000,
        input_hashes: inputHashes,
        expected_positive: 'Two-player cross-seam factory vertical slice compiles offline with -D warnings & 0 FORBIDDEN_RE, passes power cut + positive power restoration + real OS SIGKILL idempotent recovery (4/4 conserved, 0 dupes), read-only IF-08 projections across p1/p2, 4 live Chromium WCAG-AAA HUD captures (100% & 150% scale, 0 overflow, remap conflict blocked), 8/8 negative controls',
        expected_negative: '8/8 injected negative controls rejected with exact semantic reason codes',
      },
      summary: {
        trace_digest_sha256: liveReport.trace_digest_sha256,
        recovered_state_sha256: liveReport.recovered_state_sha256,
        parts_produced_and_settled_across_seam: liveReport.escrow_dest_qty,
        real_os_sigkill_signal: sigkillMeta.signal,
        second_recover_wal_replayed: liveReport.second_recover_wal_replayed,
        hud_captures_verified: uiManifest.captures.length,
        forbidden_dependency_matches: 0,
        negative_controls_passed: `${negControls.detected}/${negControls.total}`,
      },
      independent_review: finalReviewer
        ? {
            reviewer_conversation_id: finalReviewer,
            review_receipt_path: 'evidence/architecture-planning/AP-504-01/review-receipt.v1.0.json',
            verdict: 'independently_reviewed',
          }
        : null,
      external_spend_usd: 0,
      public_release_authorized: false,
      cap16_status: 'blocked',
    };
    fs.writeFileSync(path.join(ROOT, OUT_REL), JSON.stringify(receipt, null, 2) + '\n');
  }

  const onDisk = readJsonIf(OUT_REL);
  if (onDisk) {
    for (const [rel, expectedSha] of Object.entries(onDisk.command_binding_protocol?.input_hashes || {})) {
      const actual = sha256File(rel);
      if (actual !== expectedSha) throw new Error(`input_hash_drift:${rel}:got=${actual}:want=${expectedSha}`);
    }
  }

  console.log(JSON.stringify({
    tool: 'verify-ap-504-01-interaction.mjs',
    wrote_files: writeMode,
    status: 'PASS',
    on_disk_status: onDisk?.status || null,
    real_os_sigkill: sigkillMeta,
    trace_digest_sha256: liveReport.trace_digest_sha256,
    recovered_state_sha256: liveReport.recovered_state_sha256,
    parts_pre_fault: liveReport.pre_crash.pre_fault_parts_produced,
    power_cut_kw: liveReport.pre_crash.power_cut_allocated_kw,
    power_restored_kw: liveReport.pre_crash.restored_allocated_kw,
    parts_post_restore: liveReport.pre_crash.post_restore_parts_produced,
    escrow_settled_qty: liveReport.escrow_dest_qty,
    second_recover_wal_replayed: liveReport.second_recover_wal_replayed,
    hud_captures: uiManifest.captures.map(c => ({ id: c.id, res: c.resolution, scale: c.scale_pct, overflow: c.dom_audit.overflow_count, unique_rgb: pngStats[c.path].unique_rgb_sampled })),
    negative_controls: negControls,
  }, null, 2));
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch(err => { console.error(err); process.exit(1); });
}
