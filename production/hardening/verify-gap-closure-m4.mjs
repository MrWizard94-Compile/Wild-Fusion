#!/usr/bin/env node
/**
 * Wild Fusion — Phase 0 (`GAP-CLOSURE-M4`) Hardening Verifier
 * Forward-only closure of disclosed M4 & M2 hardening gaps in `production/hardening/wf-domain-hardened/`
 * without mutating frozen `planning/`, `production/governance/`, `build/`, `toolchain/`, or historical
 * M0-M4 crates/receipts.
 *
 * Verifies:
 *  - ACCEPT:G-M4 (`09c73e0722e50351b397860bb3b5bb2258e48861`) ancestry on `main` & `origin/main`
 *  - Zero symlinks, zero committed `target/` dirs, zero FORBIDDEN_RE deps in `cargo tree`
 *  - Offline `cargo test --locked` (6/6 unit tests) & `cargo build --release --locked --bin hardened_cli`
 *  - 3 real OS `SIGKILL` crash recoveries (`between_wal_and_state_write_prep`,
 *    `between_wal_and_state_write_transit`, `missing_state_file_wal_only`) with idempotent 2nd recovery
 *  - Continuous 7-crate coupled workflow, authority probe, dormant policy differentiation, terrain cap probe
 *  - All M5+ decisions remain unselected inside untouched `planning/adopted-decision-contracts.v1.0.json`
 *  - 8/8 assertion-throwing negative controls
 */
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const GM4_SHA = '09c73e0722e50351b397860bb3b5bb2258e48861';
const GM4_ACC = 'evidence/gates/M4/g-m4-completion-acceptance.v1.0.json';
const CATALOG_PATH = 'prototypes/content/fp-catalog.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';

const CRATE_DIR = 'production/hardening/wf-domain-hardened';
const CARGO_TOML = `${CRATE_DIR}/Cargo.toml`;
const CARGO_LOCK = `${CRATE_DIR}/Cargo.lock`;
const CRATE_SOURCES = [
  CARGO_TOML,
  CARGO_LOCK,
  `${CRATE_DIR}/src/lib.rs`,
  `${CRATE_DIR}/src/main.rs`,
  `${CRATE_DIR}/src/escrow.rs`,
  `${CRATE_DIR}/src/authority.rs`,
  `${CRATE_DIR}/src/dormant.rs`,
  `${CRATE_DIR}/src/terrain.rs`,
  `${CRATE_DIR}/src/telemetry.rs`,
  `${CRATE_DIR}/src/coupled.rs`,
];
const VERIFIER_REL = 'production/hardening/verify-gap-closure-m4.mjs';
const REPORT_REL = 'production/hardening/gap-closure-report.v1.0.json';
const OUT_REL = 'production/hardening/gap-closure-receipt.v1.0.json';

const FORBIDDEN_RE = /\b(wgpu|winit|bevy_render|bevy_pbr|ash|vulkan|x11|wayland|tokio|quinn|lightyear|renet|reqwest)\b/i;

const UNSELECTED_DECISIONS = [
  ['D-01', 'M5'],
  ['D-17', 'M5'],
  ['D-33', 'M5/M9'],
  ['D-37', 'M5'],
  ['D-41', 'M5/M10'],
  ['D-15', 'M10'],
  ['D-25', 'M7'],
  ['D-20', 'M8'],
  ['D-21', 'M8'],
  ['D-32', 'M6+'],
  ['D-39', 'M11'],
];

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

function runSigkillEscrowProbe(bin, env, dir, point) {
  return new Promise((resolve, reject) => {
    fs.mkdirSync(dir, { recursive: true });
    const child = spawn(bin, ['crash-escrow', dir, point, '--block'], { env, stdio: ['pipe', 'pipe', 'pipe'] });
    let stdout = '';
    let stderr = '';
    let killed = false;
    const timer = setTimeout(() => {
      if (!killed) {
        child.kill('SIGKILL');
        reject(new Error(`sigkill_timeout:${point}:${stderr}`));
      }
    }, 20000);

    child.stdout.on('data', chunk => {
      stdout += chunk.toString('utf8');
      if (!killed && stdout.includes('KILL_NOW')) {
        killed = true;
        child.kill('SIGKILL');
      }
    });
    child.stderr.on('data', chunk => { stderr += chunk.toString('utf8'); });
    child.on('error', err => { clearTimeout(timer); reject(err); });
    child.on('close', (code, signal) => {
      clearTimeout(timer);
      if (signal !== 'SIGKILL') {
        reject(new Error(`expected_SIGKILL:point=${point}:code=${code}:sig=${signal}:err=${stderr}`));
        return;
      }
      const r1 = spawnSync(bin, ['recover-escrow', dir, '20'], { env, encoding: 'utf8', timeout: 20000 });
      const r2 = spawnSync(bin, ['recover-escrow', dir, '20'], { env, encoding: 'utf8', timeout: 20000 });
      if (r1.status !== 0 || r2.status !== 0) {
        reject(new Error(`recover_failed:${point}:${r1.stderr}:${r2.stderr}`));
        return;
      }
      const rec1 = JSON.parse(r1.stdout);
      const rec2 = JSON.parse(r2.stdout);
      resolve({
        crash_point: point,
        kill_signal: signal,
        final_state: rec1.final_state,
        source_qty: rec1.source_qty,
        dest_qty: rec1.dest_qty,
        escrow_qty: rec1.escrow_qty,
        total_items: rec1.total_items,
        conserved: rec1.conserved,
        orphaned_escrow: rec1.orphaned_escrow,
        double_settlement: rec1.double_settlement,
        wal_frames_verified: rec1.wal_frames_verified,
        first_recover_replayed: rec1.wal_frames_replayed,
        second_recover_replayed: rec2.wal_frames_replayed,
        idempotent_second_recover: rec1.state_sha256 === rec2.state_sha256 && rec2.wal_frames_replayed === 0,
        state_sha256: rec1.state_sha256,
      });
    });
  });
}

function runCliJson(bin, args, env) {
  const res = spawnSync(bin, args, { env, encoding: 'utf8', timeout: 60000 });
  if (res.status !== 0) {
    throw new Error(`cli_failed:${args[0]}:status=${res.status}:stderr=${res.stderr}`);
  }
  const idx = res.stdout.indexOf('{');
  if (idx < 0) throw new Error(`cli_no_json:${args[0]}:${res.stdout}`);
  return JSON.parse(res.stdout.slice(idx));
}

async function runHardeningProbes() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-gap-closure-m4-'));
  try {
    const env = cargoEnv(tmpDir);
    const manifest = path.join(ROOT, CARGO_TOML);

    const treeRes = spawnSync('cargo', ['tree', '--manifest-path', manifest, '--offline', '--locked'], {
      env,
      encoding: 'utf8',
      timeout: 60000,
    });
    if (treeRes.status !== 0) throw new Error(`cargo_tree_failed:${treeRes.stderr}`);
    const forbidden = treeRes.stdout.match(FORBIDDEN_RE);

    const testRes = spawnSync('cargo', ['test', '--manifest-path', manifest, '--offline', '--locked'], {
      env,
      encoding: 'utf8',
      timeout: 180000,
    });
    if (testRes.status !== 0) throw new Error(`cargo_test_failed:${testRes.stdout}\n${testRes.stderr}`);
    const testMatch = testRes.stdout.match(/test result: ok\. (\d+) passed; 0 failed/);
    const unitTestsPassed = testMatch ? Number(testMatch[1]) : 0;

    const buildRes = spawnSync(
      'cargo',
      ['build', '--release', '--manifest-path', manifest, '--bin', 'hardened_cli', '--offline', '--locked'],
      { env, encoding: 'utf8', timeout: 180000 },
    );
    if (buildRes.status !== 0) throw new Error(`cargo_build_failed:${buildRes.stderr}`);

    const bin = path.join(tmpDir, 'release', 'hardened_cli');
    const sigkillMatrix = [];
    for (const pt of [
      'between_wal_and_state_write_prep',
      'between_wal_and_state_write_transit',
      'missing_state_file_wal_only',
    ]) {
      sigkillMatrix.push(await runSigkillEscrowProbe(bin, env, path.join(tmpDir, `escrow_${pt}`), pt));
    }

    const coupled = runCliJson(bin, ['coupled', path.join(ROOT, CATALOG_PATH), path.join(tmpDir, 'coupled')], env);
    const authority = runCliJson(bin, ['authority-probe', path.join(tmpDir, 'auth_locks')], env);
    const dormant = runCliJson(bin, ['dormant-compare'], env);
    const terrain = runCliJson(bin, ['terrain-cap-probe'], env);

    const core = {
      schema_version: '1.0',
      phase: 'GAP-CLOSURE-M4',
      baseline_gate: 'G-M4',
      baseline_sha: GM4_SHA,
      unit_tests_passed: unitTestsPassed,
      zero_render_net_deps: !forbidden,
      sigkill_escrow_probes: sigkillMatrix,
      coupled_seven_crate_chain: coupled,
      authority_probe: authority,
      dormant_comparison: dormant,
      terrain_cap_probe: terrain,
      m4_wording_errata_recorded: [
        'REL_8192_R256 scales total regions 4.00x (1024/256) and interior boundary edges 4.13x (1984/480).',
        'PAUSE oracle fauna reaches 12 at 86400s (9 at 60s, 10 at 600s).',
      ],
      external_spend_usd: 0,
      public_release_authorized: false,
      cap16_status: 'blocked',
    };
    const digest = createHash('sha256').update(JSON.stringify(core)).digest('hex');

    return {
      forbidden_deps_present: forbidden ? [forbidden[0]] : [],
      report: { ...core, report_digest_sha256: digest },
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function assertGapClosure(gm4Acc, decDoc, savedReport, probes, env) {
  if (gm4Acc?.status !== 'accepted' || gm4Acc?.accept_g_m4?.status !== 'accepted') {
    throw new Error('gm4_not_accepted');
  }
  if (env.branch !== 'main' || !env.ancestry_ok) {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  }
  if (env.symlink_count > 0 || env.target_dir_count > 0) {
    throw new Error('repo_hygiene_violation');
  }
  if ((probes.forbidden_deps_present || []).length > 0) {
    throw new Error(`forbidden_deps:${probes.forbidden_deps_present.join(',')}`);
  }

  const rep = probes.report;
  if (rep.unit_tests_passed < 6) {
    throw new Error(`insufficient_unit_tests:${rep.unit_tests_passed}`);
  }

  const expectedEscrow = [
    ['between_wal_and_state_write_prep', 'aborted', 20, 0],
    ['between_wal_and_state_write_transit', 'settled', 14, 6],
    ['missing_state_file_wal_only', 'settled', 14, 6],
  ];
  if ((rep.sigkill_escrow_probes || []).length !== 3) {
    throw new Error('sigkill_probe_count_mismatch');
  }
  for (const [pt, expState, expSrc, expDst] of expectedEscrow) {
    const p = rep.sigkill_escrow_probes.find(x => x.crash_point === pt);
    if (!p || p.kill_signal !== 'SIGKILL') throw new Error(`missing_or_wrong_signal:${pt}`);
    if (p.final_state !== expState || p.source_qty !== expSrc || p.dest_qty !== expDst || p.escrow_qty !== 0) {
      throw new Error(`sigkill_wrong_final_state:${pt}`);
    }
    if (!p.conserved || p.orphaned_escrow || p.double_settlement) {
      throw new Error(`escrow_invariant_failed:${pt}`);
    }
    if (!p.idempotent_second_recover || p.second_recover_replayed !== 0) {
      throw new Error(`dual_recover_replayed_nonzero:${pt}`);
    }
  }

  const c = rep.coupled_seven_crate_chain;
  if (
    !c.all_invariants_passed ||
    c.mechanical_parts_produced !== 2 ||
    c.persisted_parts_recovered !== 2 ||
    c.escrow_item_id !== 'component.mechanical_parts' ||
    c.escrow_qty_transferred !== 2 ||
    !c.escrow_conserved ||
    c.escrow_orphaned ||
    !c.telemetry_owner_allowed ||
    !c.telemetry_spoof_denied ||
    !c.authority_p1_denied ||
    !c.authority_handoff_dupload_denied ||
    !c.cross_process_lock_denied ||
    !c.cumulative_edit_cap_rejected ||
    c.terrain_seam_mismatches !== 0 ||
    !c.dormant_distinct_steps_at_86400 ||
    !(c.authority_e3_after_restart > c.authority_e2 && c.authority_e2 > c.authority_e1)
  ) {
    throw new Error('coupled_chain_invariant_failed');
  }

  const a = rep.authority_probe;
  if (
    a.cross_process_lock_code !== 'CROSS_PROCESS_LOCK_HELD' ||
    a.p1_actor_denied_code !== 'UNAUTHORIZED_TRANSITION_MUTATION' ||
    a.illegal_transition_code !== 'ILLEGAL_STATE_TRANSITION' ||
    a.handoff_in_progress_dupload_code !== 'DUPLICATE_LOAD_REJECTED' ||
    !(a.e2 > a.e1)
  ) {
    throw new Error('authority_probe_invariant_failed');
  }

  const d = rep.dormant_comparison;
  if (!d.all_conserved || !d.all_within_bound || !d.distinct_step_counts_at_86400) {
    throw new Error('dormant_comparison_invariant_failed');
  }
  const byPol = pol => d.results.find(r => r.policy === pol && r.elapsed_window_s === 86400);
  if (
    d.reduced_step_seconds !== 30 ||
    d.reduced_max_steps !== 60 ||
    byPol('PAUSE')?.sim_steps_executed !== 0 ||
    byPol('CAPPED')?.sim_steps_executed !== 180 ||
    byPol('REDUCED')?.sim_steps_executed !== 60 ||
    byPol('SCHEDULED')?.sim_steps_executed !== 16
  ) {
    throw new Error('dormant_cadence_mismatch');
  }

  const t = rep.terrain_cap_probe;
  if (
    t.first_applied_mm !== -1200 ||
    t.second_rejected_error !== 'CUMULATIVE_EDIT_DEPTH_EXCEEDED:2200mm' ||
    t.post_reject_delta_mm !== -1200 ||
    t.seam_mismatch_count !== 0
  ) {
    throw new Error('terrain_cap_invariant_failed');
  }

  if (savedReport && JSON.stringify(savedReport) !== JSON.stringify(rep)) {
    throw new Error('gap_closure_report_drift');
  }

  for (const [did, gate] of UNSELECTED_DECISIONS) {
    const dec = (decDoc.decisions || []).find(x => x.id === did);
    if (!dec || dec.value_accepted !== false || dec.selection?.value !== null || dec.source_gate !== gate) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }
}

function runNegativeControls(gm4Acc, decDoc, savedReport, probes, env) {
  const clone = v => JSON.parse(JSON.stringify(v));
  const cases = [
    {
      id: 'gm4_not_accepted_rejected',
      fn: () => { const a = clone(gm4Acc); a.status = 'candidate'; assertGapClosure(a, decDoc, savedReport, probes, env); },
      expect: 'gm4_not_accepted',
    },
    {
      id: 'forbidden_dep_rejected',
      fn: () => { const p = clone(probes); p.forbidden_deps_present = ['tokio']; assertGapClosure(gm4Acc, decDoc, null, p, env); },
      expect: 'forbidden_deps:tokio',
    },
    {
      id: 'sigkill_wrong_final_state_rejected',
      fn: () => {
        const p = clone(probes);
        p.report.sigkill_escrow_probes[1].final_state = 'aborted';
        assertGapClosure(gm4Acc, decDoc, null, p, env);
      },
      expect: 'sigkill_wrong_final_state:between_wal_and_state_write_transit',
    },
    {
      id: 'dual_recover_replayed_nonzero_rejected',
      fn: () => {
        const p = clone(probes);
        p.report.sigkill_escrow_probes[2].second_recover_replayed = 1;
        assertGapClosure(gm4Acc, decDoc, null, p, env);
      },
      expect: 'dual_recover_replayed_nonzero:missing_state_file_wal_only',
    },
    {
      id: 'escrow_orphan_rejected',
      fn: () => {
        const p = clone(probes);
        p.report.sigkill_escrow_probes[0].orphaned_escrow = true;
        assertGapClosure(gm4Acc, decDoc, null, p, env);
      },
      expect: 'escrow_invariant_failed:between_wal_and_state_write_prep',
    },
    {
      id: 'coupled_wrong_qty_rejected',
      fn: () => {
        const p = clone(probes);
        p.report.coupled_seven_crate_chain.escrow_qty_transferred = 1;
        assertGapClosure(gm4Acc, decDoc, null, p, env);
      },
      expect: 'coupled_chain_invariant_failed',
    },
    {
      id: 'terrain_cap_bypass_rejected',
      fn: () => {
        const p = clone(probes);
        p.report.terrain_cap_probe.post_reject_delta_mm = -2200;
        assertGapClosure(gm4Acc, decDoc, null, p, env);
      },
      expect: 'terrain_cap_invariant_failed',
    },
    {
      id: 'premature_d01_lock_rejected',
      fn: () => {
        const d = clone(decDoc);
        d.decisions.find(x => x.id === 'D-01').value_accepted = true;
        assertGapClosure(gm4Acc, d, savedReport, probes, env);
      },
      expect: 'premature_decision_lock:D-01',
    },
  ];
  const results = [];
  for (const c of cases) {
    let reason = null;
    try { c.fn(); } catch (e) { reason = String(e.message || e); }
    if (reason !== c.expect) {
      throw new Error(`negative_control_mismatch:${c.id}:got=${reason}:want=${c.expect}`);
    }
    results.push({ id: c.id, detected: true, reason });
  }
  return { total: cases.length, detected: results.length, cases: results };
}

async function main() {
  const args = process.argv.slice(2);
  const writeMode = args.includes('--write');
  const revIdx = args.indexOf('--reviewer');
  const reviewer = revIdx >= 0 ? args[revIdx + 1] : null;

  const gm4Acc = readJson(GM4_ACC);
  const decDoc = readJson(DECISIONS_PATH);
  const probes = await runHardeningProbes();

  if (writeMode) {
    fs.writeFileSync(path.join(ROOT, REPORT_REL), JSON.stringify(probes.report, null, 2) + '\n');
  }
  const savedReport = readJson(REPORT_REL);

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
    ancestry_ok: isAncestor(GM4_SHA, headSha) && isAncestor(GM4_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  assertGapClosure(gm4Acc, decDoc, savedReport, probes, env);
  const negControls = runNegativeControls(gm4Acc, decDoc, savedReport, probes, env);

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (writeMode ? null : existing?.independent_review?.reviewer_conversation_id || null);

  if (writeMode) {
    const trackedInputs = [...CRATE_SOURCES, VERIFIER_REL, REPORT_REL];
    const inputHashes = Object.fromEntries(trackedInputs.map(p => [p, sha256File(p)]));
    const receipt = {
      schema_version: '1.0',
      work_package: 'GAP-CLOSURE-M4',
      slice_id: 'GAP-CLOSURE-M4',
      work_id: 'GAP-CLOSURE-M4-A',
      review_id: 'GAP-CLOSURE-M4-B',
      integration_id: 'GAP-CLOSURE-M4-C',
      status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      logical_write_set: ['production/hardening/'],
      review_write_set: ['evidence/architecture-planning/GAP-CLOSURE-M4/'],
      execution_baseline: GM4_SHA,
      command_binding_protocol: {
        type: 'argv_no_shell_interpolation',
        pinned_execution_head: GM4_SHA,
        adapter_path: VERIFIER_REL,
        tool_version: process.version,
        argv: ['node', VERIFIER_REL],
        cwd: 'Wild-Fusion',
        bounded_timeout_ms: 240000,
        input_hashes: inputHashes,
        expected_positive: '6/6 unit tests PASS, zero FORBIDDEN_RE deps, 3 real OS SIGKILL escrow recoveries idempotent (wal_frames_replayed=0 on 2nd), continuous 7-crate coupled chain PASS (2 mechanical parts), authority/lock/dormant/terrain checks PASS, 11 M5+ decisions unselected, 8/8 negative controls',
        expected_negative: '8/8 injected negative controls rejected with exact semantic reason codes',
      },
      summary: {
        unit_tests_passed: probes.report.unit_tests_passed,
        sigkill_probes_passed: probes.report.sigkill_escrow_probes.length,
        report_digest_sha256: probes.report.report_digest_sha256,
        zero_render_net_deps: true,
        negative_controls_passed: `${negControls.detected}/${negControls.total}`,
      },
      independent_review: finalReviewer
        ? {
            reviewer_conversation_id: finalReviewer,
            review_receipt_path: 'evidence/architecture-planning/GAP-CLOSURE-M4/review-receipt.v1.0.json',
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
    tool: 'verify-gap-closure-m4.mjs',
    wrote_files: writeMode,
    status: 'PASS',
    on_disk_status: onDisk?.status || null,
    git_check: { branch: env.branch, head_sha: env.head_sha, remote_head_sha: env.remote_head_sha, ancestry_verified: env.ancestry_ok },
    unit_tests_passed: probes.report.unit_tests_passed,
    sigkill_probes: probes.report.sigkill_escrow_probes.length,
    report_digest_sha256: probes.report.report_digest_sha256,
    zero_render_net_deps: true,
    negative_controls: negControls,
  }, null, 2));
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch(err => { console.error(err); process.exit(1); });
}
