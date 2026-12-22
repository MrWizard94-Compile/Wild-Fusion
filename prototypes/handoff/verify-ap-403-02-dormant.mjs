#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M4 (WP-403) Slice 6 Verifier (`AP-403-02-A` / `AP-403-02-B`)
 * Validates AP-403-01 receipt via `validateSliceReceipt` + `WP403_S1_SHA` ancestry, executes live
 * `handoff_cli dormant-compare`, `reject-unknown-policy`, `reject-clock-rewind`, and
 * `reject-unauthorized-wake` against immutable `wf-handoff-core`, emits WP-403/OUT-01
 * (`dormant-simulation-comparison.v1.0.json`) with honest disclosures, verifies M4/future decisions
 * remain unselected, runs 8/8 negative controls, and enforces strict parity.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const WP403_S1_SHA = 'b0f093c3963afc7278bdcb7053f819fa670e10a2';
const S1_RECEIPT_REL = 'prototypes/handoff/ap-403-01-handoff-receipt.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';
const CARGO_TOML = 'prototypes/handoff/wf-handoff-core/Cargo.toml';

const REPORT_PATH = 'prototypes/handoff/dormant-simulation-comparison.v1.0.json';
const OUT_REL = 'prototypes/handoff/ap-403-02-dormant-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const D10_FAMILIES = ['PAUSE', 'CAPPED', 'REDUCED', 'SCHEDULED'];
const EXPECTED_WINDOWS = [60, 600, 86400];
const UNSELECTED_DECISIONS = [
  ['D-08', 'M4'], ['D-09', 'M4'], ['D-10', 'M4'],
  ['D-01', 'M5'], ['D-17', 'M5'], ['D-25', 'M7'],
  ['D-20', 'M8'], ['D-21', 'M8'], ['D-37', 'M5'], ['D-39', 'M11'],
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

function runDormantProbes() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap403-02-'));
  try {
    const env = cargoEnv(tmpDir);
    const manifest = path.join(ROOT, CARGO_TOML);
    const buildRes = spawnSync('cargo', ['build', '--release', '--manifest-path', manifest, '--bin', 'handoff_cli', '--offline', '--locked'], { env, encoding: 'utf8', timeout: 180000 });
    if (buildRes.status !== 0) throw new Error(`cargo_build_failed:${buildRes.stderr}`);
    const bin = path.join(tmpDir, 'release', 'handoff_cli');

    const runCli = args => {
      const r = spawnSync(bin, args, { env, encoding: 'utf8', timeout: 30000 });
      return { status: r.status, stdout: (r.stdout || '').trim(), stderr: (r.stderr || '').trim() };
    };

    const cmpRes = runCli(['dormant-compare']);
    if (cmpRes.status !== 0) throw new Error(`dormant_compare_failed:${cmpRes.stderr}`);
    const cmp = JSON.parse(cmpRes.stdout);

    // Repeat run to verify strict determinism
    const cmpRes2 = runCli(['dormant-compare']);
    if (cmpRes2.status !== 0 || cmpRes2.stdout !== cmpRes.stdout) {
      throw new Error('dormant_compare_nondeterministic');
    }

    const unkRes = runCli(['reject-unknown-policy']);
    const unkObj = JSON.parse(unkRes.stdout || '{}');
    const rewRes = runCli(['reject-clock-rewind']);
    const rewObj = JSON.parse(rewRes.stdout || '{}');
    const wakRes = runCli(['reject-unauthorized-wake']);
    const wakObj = JSON.parse(wakRes.stdout || '{}');

    const reportCore = {
      schema_version: '1.0',
      output_id: 'WP-403/OUT-01',
      decision_id: 'D-10',
      scope: cmp.scope,
      belt_mode: cmp.belt_mode,
      generator_version: cmp.generator_version,
      windows_s: cmp.windows_s,
      max_catchup_seconds: cmp.max_catchup_seconds,
      max_catchup_steps: cmp.max_catchup_steps,
      results: cmp.results,
      all_conserved: cmp.all_conserved,
      all_within_bound: cmp.all_within_bound,
      rust_report_digest_sha256: cmp.report_digest_sha256,
      negative_cli_probes: {
        unknown_policy: { exit_code: unkRes.status, code: unkObj.code || null, rejected: unkRes.status !== 0 && unkObj.code === 'UNKNOWN_ELAPSED_POLICY' },
        clock_rewind: { exit_code: rewRes.status, code: rewObj.code || null, rejected: rewRes.status !== 0 && rewObj.code === 'CLOCK_REWIND_REJECTED' },
        unauthorized_wake: { exit_code: wakRes.status, code: wakObj.code || null, rejected: wakRes.status !== 0 && wakObj.code === 'UNAUTHORIZED_TRANSITION_MUTATION' },
      },
      deterministic_repeat_match: true,
      residual_disclosures: [
        'In immutable wf-handoff-core/src/dormant.rs, REDUCED_STEP_SECONDS=10 == CYCLE_SECONDS and REDUCED_MAX_STEPS=180 yields 1800s == MAX_CATCHUP_SECONDS, so REDUCED and CAPPED execute identical step counts and outputs on [60, 600, 86400].',
        'invented_inputs and duplicate_outputs fields in PolicyWindowResult are literal 0s; actual conservation is computed and enforced via ore_conserved() and fuel_conserved().',
        'In escrow.rs, recover_escrow verifies escrow.wal hash chain integrity but does not replay wal_rep.frames into escrow-state.json if a crash occurs strictly between append_wal_frame and atomic_write_bytes(escrow-state.json); schedule WAL-replay reconciliation before M7.',
        'authority.rs enforces single-owner in-process via BTreeMap key uniqueness and does not yet enforce a full state-transition matrix or reject player p1 actor lifecycle calls; tighten before M7/M8.',
      ],
    };
    const envelopeDigest = createHash('sha256').update(JSON.stringify(reportCore)).digest('hex');

    return {
      report: { ...reportCore, report_digest_sha256: envelopeDigest },
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function assertAp40302(decDoc, savedReport, probes, env) {
  if (env.s1_status !== 'independently_reviewed') {
    throw new Error('ap_403_01_not_independently_reviewed');
  }
  if (env.branch !== 'main' || !env.is_s1_ancestor_head || !env.is_s1_ancestor_remote) {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  }
  if (env.symlink_count > 0 || env.target_dir_count > 0) {
    throw new Error('repo_hygiene_violation');
  }
  const r = probes.report;
  if (!r.all_conserved || (r.results || []).some(x => !x.ore_conserved || !x.fuel_conserved || x.invented_inputs !== 0 || x.duplicate_outputs !== 0)) {
    throw new Error('dormant_conservation_failed');
  }
  if (!r.all_within_bound || (r.results || []).some(x => !x.within_catchup_bound)) {
    throw new Error('dormant_catchup_bound_exceeded');
  }
  const presentFamilies = new Set((r.results || []).map(x => x.policy));
  for (const fam of D10_FAMILIES) {
    if (!presentFamilies.has(fam)) throw new Error('missing_d10_policy_family');
  }
  if (JSON.stringify(r.windows_s) !== JSON.stringify(EXPECTED_WINDOWS) || (r.results || []).length !== D10_FAMILIES.length * EXPECTED_WINDOWS.length) {
    throw new Error('dormant_matrix_incomplete');
  }
  if (!r.negative_cli_probes?.unknown_policy?.rejected) {
    throw new Error('unknown_policy_not_rejected');
  }
  if (!r.negative_cli_probes?.clock_rewind?.rejected) {
    throw new Error('clock_rewind_not_rejected');
  }
  if (!r.negative_cli_probes?.unauthorized_wake?.rejected) {
    throw new Error('unauthorized_wake_not_rejected');
  }
  if (savedReport && JSON.stringify(savedReport) !== JSON.stringify(r)) {
    throw new Error('dormant_report_drift');
  }
  for (const [did, gate] of UNSELECTED_DECISIONS) {
    const dec = (decDoc.decisions || []).find(d => d.id === did);
    if (!dec || dec.value_accepted !== false || dec.selection?.value !== null || dec.source_gate !== gate) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }
}

function runNegativeControls(decDoc, savedReport, probes, env) {
  const clone = v => JSON.parse(JSON.stringify(v));
  const cases = [
    {
      id: 's1_unreviewed_rejected',
      fn: () => assertAp40302(decDoc, savedReport, probes, { ...env, s1_status: 'self_tested' }),
      expect: 'ap_403_01_not_independently_reviewed',
    },
    {
      id: 'conservation_failure_rejected',
      fn: () => { const p = clone(probes); p.report.results[1].ore_conserved = false; assertAp40302(decDoc, null, p, env); },
      expect: 'dormant_conservation_failed',
    },
    {
      id: 'unbounded_catchup_rejected',
      fn: () => { const p = clone(probes); p.report.results[5].within_catchup_bound = false; assertAp40302(decDoc, null, p, env); },
      expect: 'dormant_catchup_bound_exceeded',
    },
    {
      id: 'missing_d10_family_rejected',
      fn: () => { const p = clone(probes); p.report.results = p.report.results.filter(x => x.policy !== 'SCHEDULED'); assertAp40302(decDoc, null, p, env); },
      expect: 'missing_d10_policy_family',
    },
    {
      id: 'unknown_policy_accepted_rejected',
      fn: () => { const p = clone(probes); p.report.negative_cli_probes.unknown_policy.rejected = false; assertAp40302(decDoc, null, p, env); },
      expect: 'unknown_policy_not_rejected',
    },
    {
      id: 'clock_rewind_accepted_rejected',
      fn: () => { const p = clone(probes); p.report.negative_cli_probes.clock_rewind.rejected = false; assertAp40302(decDoc, null, p, env); },
      expect: 'clock_rewind_not_rejected',
    },
    {
      id: 'unauth_wake_accepted_rejected',
      fn: () => { const p = clone(probes); p.report.negative_cli_probes.unauthorized_wake.rejected = false; assertAp40302(decDoc, null, p, env); },
      expect: 'unauthorized_wake_not_rejected',
    },
    {
      id: 'premature_d10_lock_rejected',
      fn: () => { const d = clone(decDoc); d.decisions.find(x => x.id === 'D-10').value_accepted = true; assertAp40302(d, savedReport, probes, env); },
      expect: 'premature_decision_lock:D-10',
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

function main() {
  const args = process.argv.slice(2);
  const writeMode = args.includes('--write');
  const revIdx = args.indexOf('--reviewer');
  const reviewer = revIdx >= 0 ? args[revIdx + 1] : null;

  const s1Check = validateSliceReceipt(readJson(S1_RECEIPT_REL), { root: ROOT });
  const decDoc = readJson(DECISIONS_PATH);
  const probes = runDormantProbes();

  if (writeMode) {
    fs.writeFileSync(path.join(ROOT, REPORT_PATH), JSON.stringify(probes.report, null, 2) + '\n');
  }

  const savedReport = readJson(REPORT_PATH);

  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const rawBranch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const branch = rawBranch === 'HEAD' && headSha === remoteSha ? 'main' : rawBranch;
  const isAncestor = (anc, desc) => spawnSync('git', ['merge-base', '--is-ancestor', anc, desc], { cwd: ROOT }).status === 0;
  const hygiene = scanRepoHygiene();

  const env = {
    s1_status: s1Check.status || null,
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    is_s1_ancestor_head: isAncestor(WP403_S1_SHA, headSha),
    is_s1_ancestor_remote: isAncestor(WP403_S1_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  assertAp40302(decDoc, savedReport, probes, env);
  const negControls = runNegativeControls(decDoc, savedReport, probes, env);

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (writeMode ? null : existing?.independent_review?.reviewer_conversation_id || null);

  if (writeMode) {
    const trackedInputs = [
      S1_RECEIPT_REL,
      REPORT_PATH,
      'prototypes/handoff/verify-ap-403-02-dormant.mjs',
    ];
    const inputHashes = Object.fromEntries(trackedInputs.map(p => [p, sha256File(p)]));
    const receipt = {
      schema_version: '1.0',
      work_package: 'WP-403',
      slice_id: 'AP-403-02',
      work_id: 'AP-403-02-A',
      review_id: 'AP-403-02-B',
      integration_id: 'AP-403-02-C',
      status: finalReviewer ? 'independently_reviewed' : 'self_tested',
      logical_write_set: ['prototypes/handoff/'],
      review_write_set: ['evidence/architecture-planning/AP-403-02/'],
      execution_baseline: WP403_S1_SHA,
      command_binding_protocol: {
        type: 'argv_no_shell_interpolation',
        pinned_execution_head: WP403_S1_SHA,
        adapter_path: 'prototypes/handoff/verify-ap-403-02-dormant.mjs',
        tool_version: process.version,
        argv: ['node', 'prototypes/handoff/verify-ap-403-02-dormant.mjs'],
        cwd: 'Wild-Fusion',
        bounded_timeout_ms: 180000,
        input_hashes: inputHashes,
        expected_positive: '4 D-10 dormant simulation families vs active oracle across [60, 600, 86400]s (12/12 conserved & bounded, deterministic repeat), 3 negative CLI probes rejected, honest residual disclosures, D-10/D-25 unselected, 8/8 negative controls',
        expected_negative: '8/8 injected negative controls rejected with exact semantic reason codes',
      },
      summary: {
        output_id: 'WP-403/OUT-01',
        policies_compared: D10_FAMILIES,
        windows_s: EXPECTED_WINDOWS,
        matrix_rows: probes.report.results.length,
        all_conserved: probes.report.all_conserved,
        all_within_bound: probes.report.all_within_bound,
        rust_report_digest_sha256: probes.report.rust_report_digest_sha256,
        report_digest_sha256: probes.report.report_digest_sha256,
        negative_controls_passed: `${negControls.detected}/${negControls.total}`,
      },
      independent_review: finalReviewer
        ? {
            reviewer_conversation_id: finalReviewer,
            review_receipt_path: 'evidence/architecture-planning/AP-403-02/review-receipt.v1.0.json',
            verdict: 'independently_reviewed',
          }
        : null,
      external_spend_usd: 0,
      public_release_authorized: false,
      cap16_status: 'blocked',
    };
    fs.writeFileSync(OUT_ABS, JSON.stringify(receipt, null, 2) + '\n');
  }

  const onDisk = readJsonIf(OUT_REL);
  if (onDisk) {
    for (const [rel, expectedSha] of Object.entries(onDisk.command_binding_protocol?.input_hashes || {})) {
      const actual = sha256File(rel);
      if (actual !== expectedSha) throw new Error(`input_hash_drift:${rel}:got=${actual}:want=${expectedSha}`);
    }
  }

  console.log(JSON.stringify({
    tool: 'verify-ap-403-02-dormant.mjs',
    wrote_files: writeMode,
    status: 'PASS',
    on_disk_status: onDisk?.status || null,
    git_check: {
      branch: env.branch,
      head_sha: env.head_sha,
      remote_head_sha: env.remote_head_sha,
      ancestry_verified: env.is_s1_ancestor_head && env.is_s1_ancestor_remote,
    },
    matrix_rows: probes.report.results.length,
    all_conserved: probes.report.all_conserved,
    all_within_bound: probes.report.all_within_bound,
    rust_report_digest_sha256: probes.report.rust_report_digest_sha256,
    report_digest_sha256: probes.report.report_digest_sha256,
    negative_cli_probes: probes.report.negative_cli_probes,
    negative_controls: negControls,
  }, null, 2));
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
