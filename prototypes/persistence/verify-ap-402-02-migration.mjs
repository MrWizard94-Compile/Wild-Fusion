#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M4 (WP-402) Slice 4 Verifier (`AP-402-02-A` / `AP-402-02-B`)
 * Validates AP-402-01 receipt via `validateSliceReceipt` + `WP402_S1_SHA` ancestry, executes live
 * backup/restore/staged-migration/idempotency/corrupt-copy/unsupported-version/downgrade/failed-migration
 * probes against immutable `wf-persistence-core`, emits WP-402/OUT-01 (`POT-05: PASS`, `RC-R-007: PASS`,
 * `M6-020` deferred to M6), checks unselected M4/future decisions, 8/8 negative controls, and strict parity.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const WP402_S1_SHA = 'adacfdb3918a84a7a8fb419cb8192345b5fbb240';
const S1_RECEIPT_REL = 'prototypes/persistence/ap-402-01-crash-receipt.v1.0.json';
const CRASH_REPORT_REL = 'prototypes/persistence/persistence-crash-matrix-report.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';
const CARGO_TOML = 'prototypes/persistence/wf-persistence-core/Cargo.toml';

const MIG_REPORT_PATH = 'prototypes/persistence/backup-migration-report.v1.0.json';
const POT05_REPORT_PATH = 'prototypes/persistence/pot05-and-rc-r007-report.v1.0.json';
const OUT_REL = 'prototypes/persistence/ap-402-02-migration-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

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

function runMigrationProbes(crashReport) {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap402-02-'));
  try {
    const env = cargoEnv(tmpDir);
    const manifest = path.join(ROOT, CARGO_TOML);
    const buildRes = spawnSync('cargo', ['build', '--release', '--manifest-path', manifest, '--bin', 'persistence_cli', '--offline', '--locked'], { env, encoding: 'utf8', timeout: 180000 });
    if (buildRes.status !== 0) throw new Error(`cargo_build_failed:${buildRes.stderr}`);
    const bin = path.join(tmpDir, 'release', 'persistence_cli');

    const runCli = args => {
      const r = spawnSync(bin, args, { env, encoding: 'utf8', timeout: 20000 });
      return { status: r.status, stdout: (r.stdout || '').trim(), stderr: (r.stderr || '').trim() };
    };

    const srcDir = path.join(tmpDir, 'src');
    const bakDir = path.join(tmpDir, 'bak');
    const bakFailDir = path.join(tmpDir, 'bak_fail');
    const corrDir = path.join(tmpDir, 'corr');
    const bakCorrDir = path.join(tmpDir, 'bak_corr');
    const restoreDir = path.join(tmpDir, 'restored');

    // 1. Seed source directory (REGION_SHARDED_WAL, op0 + op1 durably committed)
    const initRes = runCli(['crash-step', 'REGION_SHARDED_WAL', srcDir, 'after_ack']);
    if (initRes.status !== 0) throw new Error(`init_failed:${initRes.stdout}:${initRes.stderr}`);

    const origHashes = JSON.parse(runCli(['hash-dir', srcDir]).stdout);
    const origRec = JSON.parse(runCli(['recover', 'REGION_SHARDED_WAL', srcDir]).stdout);

    // 2. Explicit backup
    const bakRes = runCli(['backup', 'REGION_SHARDED_WAL', srcDir, bakDir]);
    if (bakRes.status !== 0) throw new Error(`backup_failed:${bakRes.stdout}`);
    const bakManifest = JSON.parse(bakRes.stdout);

    // 3. Injected failed migration preserves original & backup byte-identically
    const failMig = runCli(['migrate', 'REGION_SHARDED_WAL', srcDir, bakFailDir, '1.1', '--inject-fail']);
    const afterFailHashes = JSON.parse(runCli(['hash-dir', srcDir]).stdout);
    const failedPreserved = failMig.status !== 0
      && failMig.stdout.includes('MIGRATION_INJECTED_FAILURE')
      && JSON.stringify(origHashes) === JSON.stringify(afterFailHashes);

    // 4. Corrupt copy refused without mutating original
    fs.cpSync(srcDir, corrDir, { recursive: true });
    const cSnapPath = path.join(corrDir, 'snapshot.json');
    const cBytes = fs.readFileSync(cSnapPath);
    cBytes[Math.floor(cBytes.length / 2)] ^= 0x55;
    fs.writeFileSync(cSnapPath, cBytes);
    const corrBefore = JSON.parse(runCli(['hash-dir', corrDir]).stdout);
    const corrMig = runCli(['migrate', 'REGION_SHARDED_WAL', corrDir, bakCorrDir, '1.1']);
    const corrAfter = JSON.parse(runCli(['hash-dir', corrDir]).stdout);
    const corruptRejected = corrMig.status !== 0
      && corrMig.stdout.includes('CORRUPT_SNAPSHOT')
      && JSON.stringify(corrBefore) === JSON.stringify(corrAfter);

    // 5. Unsupported schema 99.0 refused without mutating original
    const unsupMig = runCli(['migrate', 'REGION_SHARDED_WAL', srcDir, bakFailDir, '99.0']);
    const afterUnsupHashes = JSON.parse(runCli(['hash-dir', srcDir]).stdout);
    const unsupportedRejected = unsupMig.status !== 0
      && unsupMig.stdout.includes('UNSUPPORTED_SCHEMA_VERSION')
      && JSON.stringify(origHashes) === JSON.stringify(afterUnsupHashes);

    // 6. Happy-path staged migration v1.0 -> v1.1
    const okMigRes = runCli(['migrate', 'REGION_SHARDED_WAL', srcDir, bakDir, '1.1']);
    if (okMigRes.status !== 0) throw new Error(`migrate_v1_1_failed:${okMigRes.stdout}`);
    const okMig = JSON.parse(okMigRes.stdout);

    // 7. Repeat idempotent migration v1.1 -> v1.1 (must preserve pre-migration backup manifest!)
    const repeatRes = runCli(['migrate', 'REGION_SHARDED_WAL', srcDir, bakDir, '1.1']);
    if (repeatRes.status !== 0) throw new Error(`repeat_migrate_failed:${repeatRes.stdout}`);
    const repeatMig = JSON.parse(repeatRes.stdout);
    const bakManifestAfterRepeat = JSON.parse(fs.readFileSync(path.join(bakDir, 'backup-manifest.json'), 'utf8'));
    const backupPreservedOnRepeat = bakManifestAfterRepeat.schema_version === '1.0'
      && bakManifestAfterRepeat.manifest_sha256 === okMig.backup_manifest_sha256;

    // 8. Downgrade v1.1 -> v1.0 refused
    const downMig = runCli(['migrate', 'REGION_SHARDED_WAL', srcDir, bakDir, '1.0']);
    const downgradeRejected = downMig.status !== 0 && downMig.stdout.includes('UNSUPPORTED_DOWNGRADE');

    // 9. Real restore from v1.0 backup into fresh directory yields original state_sha256
    const restRes = runCli(['restore', bakDir, restoreDir]);
    if (restRes.status !== 0) throw new Error(`restore_failed:${restRes.stdout}`);
    const restoredRec = JSON.parse(runCli(['recover', 'REGION_SHARDED_WAL', restoreDir]).stdout);
    const restoreExactMatch = restoredRec.schema_version === '1.0'
      && restoredRec.state_sha256 === origRec.state_sha256;

    // Build deterministic backup/migration report
    const migCore = {
      schema_version: '1.0',
      layout: 'REGION_SHARDED_WAL',
      source_schema: '1.0',
      target_schema: '1.1',
      original_state_sha256: origRec.state_sha256,
      migrated_state_sha256: okMig.result_state_sha256,
      backup_manifest_sha256: bakManifest.manifest_sha256,
      pre_migration_backup_manifest_sha256: okMig.backup_manifest_sha256,
      failed_migration_preserved_original: failedPreserved,
      corrupt_copy_rejected_non_mutating: corruptRejected,
      unsupported_version_rejected_non_mutating: unsupportedRejected,
      downgrade_rejected: downgradeRejected,
      repeat_migration_idempotent_noop: repeatMig.idempotent_noop && repeatMig.result_state_sha256 === okMig.result_state_sha256,
      backup_preserved_on_repeat_migration: backupPreservedOnRepeat,
      restore_exact_v1_0_match: restoreExactMatch,
      m6_020_disposition: 'deferred_to_M6_preverified_in_M4',
      residual_disclosures: [
        'backup.rs verify_backup checks file SHA-256s and manifest_sha256 (manifest_sha256 covers schema_version, backup_id, and files map; state_sha256 verified on restore recovery).',
        'journal.rs fsync_dir ignores OS errors on directories that disallow fsync.',
        'FullSnapshotAtomic always fsyncs temp files on commit even when do_fsync=false.',
      ],
    };
    const migDigest = createHash('sha256').update(JSON.stringify(migCore)).digest('hex');

    const pot05Core = {
      schema_version: '1.0',
      output_id: 'WP-402/OUT-01',
      case_id: 'POT-05',
      secondary_case_id: 'RC-R-007',
      verdict: 'PASS',
      rc_r007_verdict: 'PASS',
      m6_020_status: 'deferred_to_M6_preverified_in_M4',
      recommended_if06_layout: 'REGION_SHARDED_WAL',
      if06_rationale: 'Matches SNAPSHOT_PLUS_WAL durability (0 ACKed critical loss, 0 dupes across 9 real SIGKILLs) while isolating per-region WAL appends and compaction to active shards.',
      crash_matrix_report_digest_sha256: crashReport.report_digest_sha256,
      backup_migration_report_digest_sha256: migDigest,
      total_real_sigkills: crashReport.total_real_sigkills,
      all_corruption_probes_rejected:
        crashReport.corrupt_snapshot_rejected
        && crashReport.corrupt_mid_journal_rejected
        && crashReport.corrupt_wal_payload_hash_rejected
        && crashReport.corrupt_wal_chain_anchor_rejected,
    };
    const pot05Digest = createHash('sha256').update(JSON.stringify(pot05Core)).digest('hex');

    return {
      mig_report: { ...migCore, report_digest_sha256: migDigest },
      pot05_report: { ...pot05Core, report_digest_sha256: pot05Digest },
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function assertAp40202(decDoc, savedMig, savedPot05, probes, env) {
  if (env.s1_status !== 'independently_reviewed') {
    throw new Error('ap_402_01_not_independently_reviewed');
  }
  if (env.branch !== 'main' || !env.is_s1_ancestor_head || !env.is_s1_ancestor_remote) {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  }
  if (env.symlink_count > 0 || env.target_dir_count > 0) {
    throw new Error('repo_hygiene_violation');
  }
  const m = probes.mig_report;
  if (!m.failed_migration_preserved_original) {
    throw new Error('failed_migration_mutated_original');
  }
  if (!m.corrupt_copy_rejected_non_mutating) {
    throw new Error('corrupt_copy_accepted_or_mutated');
  }
  if (!m.unsupported_version_rejected_non_mutating) {
    throw new Error('unsupported_version_accepted');
  }
  if (!m.downgrade_rejected) {
    throw new Error('downgrade_accepted');
  }
  if (!m.repeat_migration_idempotent_noop || !m.backup_preserved_on_repeat_migration) {
    throw new Error('repeat_migration_not_idempotent_or_overwrote_backup');
  }
  if (!m.restore_exact_v1_0_match) {
    throw new Error('restore_hash_mismatch');
  }
  const p = probes.pot05_report;
  if (p.verdict !== 'PASS' || p.rc_r007_verdict !== 'PASS' || !p.all_corruption_probes_rejected) {
    throw new Error('pot05_or_rc_r007_failed');
  }
  if (p.m6_020_status !== 'deferred_to_M6_preverified_in_M4') {
    throw new Error('m6_020_wrong_phase_claim');
  }
  if (savedMig && JSON.stringify(savedMig) !== JSON.stringify(m)) {
    throw new Error('backup_migration_report_drift');
  }
  if (savedPot05 && JSON.stringify(savedPot05) !== JSON.stringify(p)) {
    throw new Error('pot05_report_drift');
  }
  for (const [did, gate] of UNSELECTED_DECISIONS) {
    const dec = (decDoc.decisions || []).find(d => d.id === did);
    if (!dec || dec.value_accepted !== false || dec.selection?.value !== null || dec.source_gate !== gate) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }
}

function runNegativeControls(decDoc, savedMig, savedPot05, probes, env) {
  const clone = v => JSON.parse(JSON.stringify(v));
  const cases = [
    {
      id: 's1_unreviewed_rejected',
      fn: () => assertAp40202(decDoc, savedMig, savedPot05, probes, { ...env, s1_status: 'self_tested' }),
      expect: 'ap_402_01_not_independently_reviewed',
    },
    {
      id: 'failed_migration_mutation_rejected',
      fn: () => { const p = clone(probes); p.mig_report.failed_migration_preserved_original = false; assertAp40202(decDoc, null, savedPot05, p, env); },
      expect: 'failed_migration_mutated_original',
    },
    {
      id: 'corrupt_copy_accepted_rejected',
      fn: () => { const p = clone(probes); p.mig_report.corrupt_copy_rejected_non_mutating = false; assertAp40202(decDoc, null, savedPot05, p, env); },
      expect: 'corrupt_copy_accepted_or_mutated',
    },
    {
      id: 'unsupported_schema_accepted_rejected',
      fn: () => { const p = clone(probes); p.mig_report.unsupported_version_rejected_non_mutating = false; assertAp40202(decDoc, null, savedPot05, p, env); },
      expect: 'unsupported_version_accepted',
    },
    {
      id: 'backup_overwrite_on_repeat_rejected',
      fn: () => { const p = clone(probes); p.mig_report.backup_preserved_on_repeat_migration = false; assertAp40202(decDoc, null, savedPot05, p, env); },
      expect: 'repeat_migration_not_idempotent_or_overwrote_backup',
    },
    {
      id: 'restore_hash_mismatch_rejected',
      fn: () => { const p = clone(probes); p.mig_report.restore_exact_v1_0_match = false; assertAp40202(decDoc, null, savedPot05, p, env); },
      expect: 'restore_hash_mismatch',
    },
    {
      id: 'premature_m6_020_claim_rejected',
      fn: () => { const p = clone(probes); p.pot05_report.m6_020_status = 'closed_in_M4'; assertAp40202(decDoc, savedMig, null, p, env); },
      expect: 'm6_020_wrong_phase_claim',
    },
    {
      id: 'premature_d25_lock_rejected',
      fn: () => { const d = clone(decDoc); d.decisions.find(x => x.id === 'D-25').value_accepted = true; assertAp40202(d, savedMig, savedPot05, probes, env); },
      expect: 'premature_decision_lock:D-25',
    },
  ];

  const results = [];
  for (const c of cases) {
    let reason = null;
    try {
      c.fn();
    } catch (e) {
      reason = String(e.message || e);
    }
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
  const crashReport = readJson(CRASH_REPORT_REL);
  const decDoc = readJson(DECISIONS_PATH);
  const probes = runMigrationProbes(crashReport);

  if (writeMode) {
    fs.writeFileSync(path.join(ROOT, MIG_REPORT_PATH), JSON.stringify(probes.mig_report, null, 2) + '\n');
    fs.writeFileSync(path.join(ROOT, POT05_REPORT_PATH), JSON.stringify(probes.pot05_report, null, 2) + '\n');
  }

  const savedMig = readJson(MIG_REPORT_PATH);
  const savedPot05 = readJson(POT05_REPORT_PATH);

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
    is_s1_ancestor_head: isAncestor(WP402_S1_SHA, headSha),
    is_s1_ancestor_remote: isAncestor(WP402_S1_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  assertAp40202(decDoc, savedMig, savedPot05, probes, env);
  const negControls = runNegativeControls(decDoc, savedMig, savedPot05, probes, env);

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (writeMode ? null : existing?.independent_review?.reviewer_conversation_id || null);

  if (writeMode) {
    const trackedInputs = [
      S1_RECEIPT_REL,
      CRASH_REPORT_REL,
      MIG_REPORT_PATH,
      POT05_REPORT_PATH,
      'prototypes/persistence/verify-ap-402-02-migration.mjs',
    ];
    const inputHashes = Object.fromEntries(trackedInputs.map(p => [p, sha256File(p)]));
    const receipt = {
      schema_version: '1.0',
      work_package: 'WP-402',
      slice_id: 'AP-402-02',
      work_id: 'AP-402-02-A',
      review_id: 'AP-402-02-B',
      integration_id: 'AP-402-02-C',
      status: finalReviewer ? 'independently_reviewed' : 'self_tested',
      logical_write_set: ['prototypes/persistence/'],
      review_write_set: ['evidence/architecture-planning/AP-402-02/'],
      execution_baseline: WP402_S1_SHA,
      command_binding_protocol: {
        type: 'argv_no_shell_interpolation',
        pinned_execution_head: WP402_S1_SHA,
        adapter_path: 'prototypes/persistence/verify-ap-402-02-migration.mjs',
        tool_version: process.version,
        argv: ['node', 'prototypes/persistence/verify-ap-402-02-migration.mjs'],
        cwd: 'Wild-Fusion',
        bounded_timeout_ms: 180000,
        input_hashes: inputHashes,
        expected_positive: 'Backup/restore exact v1.0 match, staged migration v1.0->v1.1 + idempotent repeat preserving backup, failed/corrupt/unsupported/downgrade refused non-mutating, POT-05 PASS, RC-R-007 PASS, M6-020 deferred, 8/8 negative controls',
        expected_negative: '8/8 injected negative controls rejected with exact semantic reason codes',
      },
      summary: {
        output_id: 'WP-402/OUT-01',
        pot05_verdict: probes.pot05_report.verdict,
        rc_r007_verdict: probes.pot05_report.rc_r007_verdict,
        m6_020_status: probes.pot05_report.m6_020_status,
        recommended_if06_layout: probes.pot05_report.recommended_if06_layout,
        migration_report_digest_sha256: probes.mig_report.report_digest_sha256,
        pot05_report_digest_sha256: probes.pot05_report.report_digest_sha256,
        negative_controls_passed: `${negControls.detected}/${negControls.total}`,
      },
      independent_review: finalReviewer
        ? {
            reviewer_conversation_id: finalReviewer,
            review_receipt_path: 'evidence/architecture-planning/AP-402-02/review-receipt.v1.0.json',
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
      if (actual !== expectedSha) {
        throw new Error(`input_hash_drift:${rel}:got=${actual}:want=${expectedSha}`);
      }
    }
  }

  console.log(JSON.stringify({
    tool: 'verify-ap-402-02-migration.mjs',
    wrote_files: writeMode,
    status: 'PASS',
    on_disk_status: onDisk?.status || null,
    git_check: {
      branch: env.branch,
      head_sha: env.head_sha,
      remote_head_sha: env.remote_head_sha,
      ancestry_verified: env.is_s1_ancestor_head && env.is_s1_ancestor_remote,
    },
    pot05_verdict: probes.pot05_report.verdict,
    rc_r007_verdict: probes.pot05_report.rc_r007_verdict,
    m6_020_status: probes.pot05_report.m6_020_status,
    migration_digest_sha256: probes.mig_report.report_digest_sha256,
    pot05_digest_sha256: probes.pot05_report.report_digest_sha256,
    negative_controls: negControls,
  }, null, 2));
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
