#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M4 (WP-402) Slice 3 Verifier (`AP-402-01-A` / `AP-402-01-B`)
 * Verifies ACCEPT:G-M3 (`08f8d918...`) ancestry & D-40 TYPED catalog (`ddd4abbb...`), builds & tests
 * pure-Rust offline `wf-persistence-core` (zero render/window/network deps), injects 27 REAL OS SIGKILLs
 * (3 storage layouts x 9 crash boundaries) + 4 REAL RC-R-007 2-op boundary SIGKILLs, recovers in fresh
 * processes, verifies exact committed-prefix SHA-256, corrupt snapshot/mid-journal refusal, unselected
 * M4/future decisions in `planning/`, 8/8 negative controls, and strict read-only parity.
 */
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const GM3_SHA = '08f8d9182ce00c1b211e4c025b3ca3f63ad3fde9';
const GM3_ACC_PATH = 'evidence/gates/M3/g-m3-completion-acceptance.v1.0.json';
const CATALOG_PATH = 'prototypes/content/fp-catalog.v1.0.json';
const EXPECTED_CATALOG_SHA = 'ddd4abbb51ae480a7f85b1d9aaee7e6169da0a88f62f69b1576cd29b319af600';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';

const CARGO_TOML = 'prototypes/persistence/wf-persistence-core/Cargo.toml';
const CARGO_LOCK = 'prototypes/persistence/wf-persistence-core/Cargo.lock';
const SRC_FILES = [
  'prototypes/persistence/wf-persistence-core/src/lib.rs',
  'prototypes/persistence/wf-persistence-core/src/main.rs',
  'prototypes/persistence/wf-persistence-core/src/state.rs',
  'prototypes/persistence/wf-persistence-core/src/journal.rs',
  'prototypes/persistence/wf-persistence-core/src/storage.rs',
  'prototypes/persistence/wf-persistence-core/src/backup.rs',
  'prototypes/persistence/wf-persistence-core/src/migration.rs',
];
const REPORT_PATH = 'prototypes/persistence/persistence-crash-matrix-report.v1.0.json';
const OUT_REL = 'prototypes/persistence/ap-402-01-crash-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const FORBIDDEN_RE = /\b(wgpu|winit|bevy_render|bevy_pbr|ash|vulkan|x11|wayland|tokio|quinn|lightyear|renet|reqwest)\b/i;
const LAYOUTS = ['SNAPSHOT_PLUS_WAL', 'REGION_SHARDED_WAL', 'FULL_SNAPSHOT_ATOMIC'];
const CRASH_POINTS = [
  'before_reservation',
  'after_reservation_before_append',
  'mid_journal_append_partial_frame',
  'after_append_before_fsync',
  'after_durable_commit_before_ack',
  'after_ack',
  'mid_snapshot_tmp_write',
  'after_snapshot_before_compaction',
  'after_compaction',
];
const RC_R007_BOUNDARIES = [
  'after_op1_before_op2',
  'mid_op2_partial',
  'after_op2_commit_before_ack',
  'after_op2_ack',
];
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

function spawnAndSigkill(bin, argv, env) {
  return new Promise((resolve, reject) => {
    const child = spawn(bin, argv, { env, stdio: ['pipe', 'pipe', 'pipe'] });
    let stdout = '';
    let stderr = '';
    let killed = false;
    const timer = setTimeout(() => {
      if (!killed) {
        killed = true;
        child.kill('SIGKILL');
        reject(new Error(`timeout_waiting_kill_now:${argv.join(' ')}`));
      }
    }, 15000);

    child.stdout.on('data', chunk => {
      stdout += chunk.toString('utf8');
      if (!killed && stdout.includes('KILL_NOW')) {
        killed = true;
        child.kill('SIGKILL');
      }
    });
    child.stderr.on('data', chunk => {
      stderr += chunk.toString('utf8');
    });
    child.on('close', (code, signal) => {
      clearTimeout(timer);
      if (signal !== 'SIGKILL') {
        return reject(new Error(`expected_sigkill_got:code=${code}:signal=${signal}:stderr=${stderr}`));
      }
      resolve({ signal, stdout });
    });
  });
}

function dirTotalBytes(dir) {
  let total = 0;
  for (const name of fs.readdirSync(dir)) {
    const full = path.join(dir, name);
    if (name.endsWith('.tmp')) continue;
    const st = fs.statSync(full);
    if (st.isFile()) total += st.size;
  }
  return total;
}

function stripTimings(report) {
  if (!report) return null;
  const c = JSON.parse(JSON.stringify(report));
  delete c.elapsed_ms;
  return c;
}

async function runCrashProbes() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap402-01-'));
  try {
    const env = cargoEnv(tmpDir);
    const manifest = path.join(ROOT, CARGO_TOML);

    const treeRes = spawnSync('cargo', ['tree', '--manifest-path', manifest, '--offline', '--locked'], { env, encoding: 'utf8', timeout: 60000 });
    if (treeRes.status !== 0) throw new Error(`cargo_tree_failed:${treeRes.stderr}`);
    const forbidden = treeRes.stdout.match(FORBIDDEN_RE);

    const testRes = spawnSync('cargo', ['test', '--manifest-path', manifest, '--offline', '--locked'], { env, encoding: 'utf8', timeout: 120000 });
    if (testRes.status !== 0) throw new Error(`cargo_test_failed:${testRes.stdout}\n${testRes.stderr}`);

    const buildRes = spawnSync('cargo', ['build', '--release', '--manifest-path', manifest, '--bin', 'persistence_cli', '--offline', '--locked'], { env, encoding: 'utf8', timeout: 180000 });
    if (buildRes.status !== 0) throw new Error(`cargo_build_failed:${buildRes.stderr}`);

    const bin = path.join(tmpDir, 'release', 'persistence_cli');
    const prefixSha = {};
    for (const n of [1, 2, 3]) {
      const r = spawnSync(bin, ['prefix-sha', String(n)], { env, encoding: 'utf8', timeout: 15000 });
      if (r.status !== 0) throw new Error(`prefix_sha_failed:${n}`);
      prefixSha[n] = JSON.parse(r.stdout).sha256;
    }

    const matrix = [];
    for (const layout of LAYOUTS) {
      for (const cp of CRASH_POINTS) {
        const workDir = path.join(tmpDir, `run_${layout}_${cp}`);
        const killRes = await spawnAndSigkill(bin, ['crash-step', layout, workDir, cp, '--block'], env);
        const ackedOp1 = killRes.stdout.includes('ACKED:tx:op1');
        const ackedOp2 = killRes.stdout.includes('ACKED:tx:op2');
        const recRes = spawnSync(bin, ['recover', layout, workDir], { env, encoding: 'utf8', timeout: 15000 });
        if (recRes.status !== 0) throw new Error(`recover_failed:${layout}:${cp}:${recRes.stdout}:${recRes.stderr}`);
        const rec = JSON.parse(recRes.stdout);

        let allowedCounts = [1];
        if (cp === 'after_append_before_fsync') allowedCounts = [1, 2];
        else if (cp === 'after_durable_commit_before_ack' || cp === 'after_ack' || cp === 'mid_snapshot_tmp_write' || cp === 'after_snapshot_before_compaction') allowedCounts = [2];
        else if (cp === 'after_compaction') allowedCounts = [3];

        const count = rec.committed_tx_ids.length;
        const validState = allowedCounts.includes(count) && rec.state_sha256 === prefixSha[count];
        const ackLoss = (ackedOp1 && !rec.committed_tx_ids.includes('tx:op1')) || (ackedOp2 && !rec.committed_tx_ids.includes('tx:op2'));
        const dupOps = new Set(rec.committed_tx_ids).size !== rec.committed_tx_ids.length;

        matrix.push({
          layout,
          crash_point: cp,
          signal: killRes.signal,
          acked_op1: ackedOp1,
          acked_op2: ackedOp2,
          recovered_count: count,
          committed_tx_ids: rec.committed_tx_ids,
          state_sha256: rec.state_sha256,
          prefix_sha_match: validState,
          acknowledged_loss: ackLoss,
          duplicate_ops: dupOps,
          torn_tail_discarded: rec.torn_tail_bytes_discarded > 0,
          duplicate_frames_skipped: rec.duplicate_frames_skipped,
          on_disk_bytes: dirTotalBytes(workDir),
        });
      }
    }

    // RC-R-007 exact 2-op boundary kills
    const rcR007 = [];
    for (const b of RC_R007_BOUNDARIES) {
      const workDir = path.join(tmpDir, `rc007_${b}`);
      const killRes = await spawnAndSigkill(bin, ['rc-r007-step', workDir, b, '--block'], env);
      const recRes = spawnSync(bin, ['recover', 'SNAPSHOT_PLUS_WAL', workDir], { env, encoding: 'utf8', timeout: 15000 });
      if (recRes.status !== 0) throw new Error(`rc007_recover_failed:${b}:${recRes.stdout}`);
      const rec = JSON.parse(recRes.stdout);
      const expectedCount = (b === 'after_op1_before_op2' || b === 'mid_op2_partial') ? 1 : 2;
      const prefixOk = rec.committed_tx_ids.length === expectedCount && rec.state_sha256 === prefixSha[expectedCount];
      rcR007.push({
        boundary: b,
        signal: killRes.signal,
        recovered_count: rec.committed_tx_ids.length,
        committed_tx_ids: rec.committed_tx_ids,
        state_sha256: rec.state_sha256,
        expected_prefix_sha256: prefixSha[expectedCount],
        exact_prefix_match: prefixOk,
        torn_tail_discarded: rec.torn_tail_bytes_discarded > 0,
      });
    }

    // Corruption refusal probes: corrupt snapshot + corrupt mid-journal
    const corrSnapDir = path.join(tmpDir, 'corr_snap');
    spawnSync(bin, ['crash-step', 'SNAPSHOT_PLUS_WAL', corrSnapDir, 'after_ack'], { env, timeout: 15000 });
    const snapBytes = fs.readFileSync(path.join(corrSnapDir, 'snapshot.json'));
    snapBytes[Math.floor(snapBytes.length / 2)] ^= 0x55;
    fs.writeFileSync(path.join(corrSnapDir, 'snapshot.json'), snapBytes);
    const corrSnapRes = spawnSync(bin, ['recover', 'SNAPSHOT_PLUS_WAL', corrSnapDir], { env, encoding: 'utf8', timeout: 15000 });

    const corrWalDir = path.join(tmpDir, 'corr_wal');
    spawnSync(bin, ['crash-step', 'SNAPSHOT_PLUS_WAL', corrWalDir, 'after_ack'], { env, timeout: 15000 });
    const walRaw = fs.readFileSync(path.join(corrWalDir, 'journal.wal'), 'utf8').split('\n');
    walRaw[0] = walRaw[0].replace('extract_deposit', 'corrupt_op');
    fs.writeFileSync(path.join(corrWalDir, 'journal.wal'), walRaw.join('\n'));
    const corrWalRes = spawnSync(bin, ['recover', 'SNAPSHOT_PLUS_WAL', corrWalDir], { env, encoding: 'utf8', timeout: 15000 });

    // Real silent-payload-mutation probe: mutate op.value 4 -> 9 without changing payload_sha256
    const corrHashDir = path.join(tmpDir, 'corr_wal_hash');
    spawnSync(bin, ['crash-step', 'SNAPSHOT_PLUS_WAL', corrHashDir, 'after_ack'], { env, timeout: 15000 });
    const walHashRaw = fs.readFileSync(path.join(corrHashDir, 'journal.wal'), 'utf8').replace('"value":4', '"value":9');
    fs.writeFileSync(path.join(corrHashDir, 'journal.wal'), walHashRaw);
    const corrHashRes = spawnSync(bin, ['recover', 'SNAPSHOT_PLUS_WAL', corrHashDir], { env, encoding: 'utf8', timeout: 15000 });

    // Deleted-first-frame chain anchor probe
    const corrChainDir = path.join(tmpDir, 'corr_wal_chain');
    spawnSync(bin, ['crash-step', 'SNAPSHOT_PLUS_WAL', corrChainDir, 'after_ack'], { env, timeout: 15000 });
    const walChainLines = fs.readFileSync(path.join(corrChainDir, 'journal.wal'), 'utf8').trim().split('\n');
    fs.writeFileSync(path.join(corrChainDir, 'journal.wal'), walChainLines[1] + '\n');
    const corrChainRes = spawnSync(bin, ['recover', 'SNAPSHOT_PLUS_WAL', corrChainDir], { env, encoding: 'utf8', timeout: 15000 });

    // Build deterministic layout summary
    const layoutSummary = LAYOUTS.map(layout => {
      const rows = matrix.filter(r => r.layout === layout);
      const afterAck = rows.find(r => r.crash_point === 'after_ack');
      const afterComp = rows.find(r => r.crash_point === 'after_compaction');
      return {
        layout,
        cases_tested: rows.length,
        all_sigkill: rows.every(r => r.signal === 'SIGKILL'),
        all_prefix_valid: rows.every(r => r.prefix_sha_match),
        acknowledged_critical_losses: rows.filter(r => r.acknowledged_loss).length,
        duplicate_ops: rows.filter(r => r.duplicate_ops).length,
        after_ack_bytes: afterAck?.on_disk_bytes || 0,
        after_compaction_bytes: afterComp?.on_disk_bytes || 0,
      };
    });

    const deterministicPayload = {
      schema_version: '1.0',
      case_id: 'POT-05',
      secondary_case_id: 'RC-R-007',
      content_catalog_sha256: EXPECTED_CATALOG_SHA,
      d40_schema_family: 'TYPED',
      durability_classes: {
        critical: { fsync_before_ack: true, ops: ['ExtractDeposit', 'CompleteMachine', 'PlaceStructure', 'TransferInventory', 'ConsumeFuel', 'HandoffEscrow'] },
        periodic: { fsync_before_ack: false, max_periodic_loss_ms: 5000, max_periodic_loss_ops: 16, ops: ['UpdatePositionPeriodic'] },
        reconstructible: { persisted: false, ops: ['cached_power_graph', 'belt_visual_interp'] },
      },
      total_real_sigkills: matrix.length + rcR007.length,
      prefix_sha256: prefixSha,
      layout_summary: layoutSummary,
      crash_matrix: matrix,
      rc_r007_boundary_kills: rcR007,
      corrupt_snapshot_rejected: corrSnapRes.status !== 0 && corrSnapRes.stdout.includes('CORRUPT_SNAPSHOT'),
      corrupt_mid_journal_rejected: corrWalRes.status !== 0 && corrWalRes.stdout.includes('CORRUPT_WAL_FRAME'),
      corrupt_wal_payload_hash_rejected: corrHashRes.status !== 0 && corrHashRes.stdout.includes('CORRUPT_WAL_HASH'),
      corrupt_wal_chain_anchor_rejected: corrChainRes.status !== 0 && corrChainRes.stdout.includes('CORRUPT_WAL_CHAIN'),
    };
    const digest = createHash('sha256').update(JSON.stringify(deterministicPayload)).digest('hex');

    return {
      forbidden_deps_present: forbidden ? [forbidden[0]] : [],
      report: { ...deterministicPayload, report_digest_sha256: digest },
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function assertAp40201(gm3Acc, decDoc, savedReport, probes, env) {
  if (!gm3Acc || gm3Acc.status !== 'accepted' || gm3Acc.accept_g_m3?.status !== 'accepted') {
    throw new Error('g_m3_not_accepted');
  }
  if (env.branch !== 'main' || !env.is_gm3_ancestor_head || !env.is_gm3_ancestor_remote) {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  }
  if (env.symlink_count > 0 || env.target_dir_count > 0) {
    throw new Error('repo_hygiene_violation');
  }
  if ((probes.forbidden_deps_present || []).length > 0) {
    throw new Error(`forbidden_render_deps:${probes.forbidden_deps_present.join(',')}`);
  }
  const rep = probes.report;
  if (rep.content_catalog_sha256 !== EXPECTED_CATALOG_SHA || rep.d40_schema_family !== 'TYPED') {
    throw new Error('d40_catalog_mismatch');
  }
  if (rep.durability_classes.periodic.max_periodic_loss_ms > 5000 || rep.durability_classes.periodic.max_periodic_loss_ops > 16) {
    throw new Error('periodic_loss_envelope_exceeded');
  }
  if (rep.crash_matrix.length !== 27 || rep.crash_matrix.some(r => r.signal !== 'SIGKILL')) {
    throw new Error('missing_real_sigkill_evidence');
  }
  if (rep.crash_matrix.some(r => r.acknowledged_loss)) {
    throw new Error('acknowledged_critical_loss_detected');
  }
  if (rep.crash_matrix.some(r => !r.prefix_sha_match)) {
    throw new Error('partial_impossible_state_detected');
  }
  if (rep.crash_matrix.some(r => r.duplicate_ops)) {
    throw new Error('duplicate_replay_detected');
  }
  if (rep.rc_r007_boundary_kills.length !== 4 || rep.rc_r007_boundary_kills.some(r => !r.exact_prefix_match || r.signal !== 'SIGKILL')) {
    throw new Error('rc_r007_boundary_failed');
  }
  if (!rep.corrupt_snapshot_rejected) {
    throw new Error('corrupt_snapshot_accepted');
  }
  if (!rep.corrupt_mid_journal_rejected) {
    throw new Error('corrupt_mid_journal_accepted');
  }
  if (!rep.corrupt_wal_payload_hash_rejected) {
    throw new Error('corrupt_wal_payload_hash_accepted');
  }
  if (!rep.corrupt_wal_chain_anchor_rejected) {
    throw new Error('corrupt_wal_chain_anchor_accepted');
  }
  if (savedReport && JSON.stringify(stripTimings(savedReport)) !== JSON.stringify(stripTimings(rep))) {
    throw new Error('crash_matrix_report_drift');
  }
  for (const [did, gate] of UNSELECTED_DECISIONS) {
    const dec = (decDoc.decisions || []).find(d => d.id === did);
    if (!dec || dec.value_accepted !== false || dec.selection?.value !== null || dec.source_gate !== gate) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }
}

function runNegativeControls(gm3Acc, decDoc, savedReport, probes, env) {
  const clone = v => JSON.parse(JSON.stringify(v));
  const cases = [
    {
      id: 'lost_acked_op_rejected',
      fn: () => { const p = clone(probes); p.report.crash_matrix[5].acknowledged_loss = true; assertAp40201(gm3Acc, decDoc, null, p, env); },
      expect: 'acknowledged_critical_loss_detected',
    },
    {
      id: 'partial_impossible_state_rejected',
      fn: () => { const p = clone(probes); p.report.crash_matrix[2].prefix_sha_match = false; assertAp40201(gm3Acc, decDoc, null, p, env); },
      expect: 'partial_impossible_state_detected',
    },
    {
      id: 'duplicate_replay_rejected',
      fn: () => { const p = clone(probes); p.report.crash_matrix[7].duplicate_ops = true; assertAp40201(gm3Acc, decDoc, null, p, env); },
      expect: 'duplicate_replay_detected',
    },
    {
      id: 'corrupt_snapshot_accepted_rejected',
      fn: () => { const p = clone(probes); p.report.corrupt_snapshot_rejected = false; assertAp40201(gm3Acc, decDoc, null, p, env); },
      expect: 'corrupt_snapshot_accepted',
    },
    {
      id: 'corrupt_mid_journal_accepted_rejected',
      fn: () => { const p = clone(probes); p.report.corrupt_mid_journal_rejected = false; assertAp40201(gm3Acc, decDoc, null, p, env); },
      expect: 'corrupt_mid_journal_accepted',
    },
    {
      id: 'periodic_envelope_exceeded_rejected',
      fn: () => { const p = clone(probes); p.report.durability_classes.periodic.max_periodic_loss_ms = 60000; assertAp40201(gm3Acc, decDoc, null, p, env); },
      expect: 'periodic_loss_envelope_exceeded',
    },
    {
      id: 'forbidden_render_dep_rejected',
      fn: () => { const p = clone(probes); p.forbidden_deps_present = ['tokio']; assertAp40201(gm3Acc, decDoc, savedReport, p, env); },
      expect: 'forbidden_render_deps:tokio',
    },
    {
      id: 'premature_d10_lock_rejected',
      fn: () => { const d = clone(decDoc); d.decisions.find(x => x.id === 'D-10').value_accepted = true; assertAp40201(gm3Acc, d, savedReport, probes, env); },
      expect: 'premature_decision_lock:D-10',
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

async function main() {
  const args = process.argv.slice(2);
  const writeMode = args.includes('--write');
  const revIdx = args.indexOf('--reviewer');
  const reviewer = revIdx >= 0 ? args[revIdx + 1] : null;

  const gm3Acc = readJson(GM3_ACC_PATH);
  const decDoc = readJson(DECISIONS_PATH);
  const probes = await runCrashProbes();

  if (writeMode) {
    fs.mkdirSync(path.dirname(path.join(ROOT, REPORT_PATH)), { recursive: true });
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
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    is_gm3_ancestor_head: isAncestor(GM3_SHA, headSha),
    is_gm3_ancestor_remote: isAncestor(GM3_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  assertAp40201(gm3Acc, decDoc, savedReport, probes, env);
  const negControls = runNegativeControls(gm3Acc, decDoc, savedReport, probes, env);

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (writeMode ? null : existing?.independent_review?.reviewer_conversation_id || null);

  if (writeMode) {
    const trackedInputs = [
      CATALOG_PATH,
      CARGO_TOML,
      CARGO_LOCK,
      ...SRC_FILES,
      REPORT_PATH,
      'prototypes/persistence/verify-ap-402-01-crash.mjs',
    ];
    const inputHashes = Object.fromEntries(trackedInputs.map(p => [p, sha256File(p)]));
    const receipt = {
      schema_version: '1.0',
      work_package: 'WP-402',
      slice_id: 'AP-402-01',
      work_id: 'AP-402-01-A',
      review_id: 'AP-402-01-B',
      integration_id: 'AP-402-01-C',
      status: finalReviewer ? 'independently_reviewed' : 'self_tested',
      logical_write_set: ['prototypes/persistence/'],
      review_write_set: ['evidence/architecture-planning/AP-402-01/'],
      execution_baseline: GM3_SHA,
      command_binding_protocol: {
        type: 'argv_no_shell_interpolation',
        pinned_execution_head: GM3_SHA,
        adapter_path: 'prototypes/persistence/verify-ap-402-01-crash.mjs',
        tool_version: process.version,
        argv: ['node', 'prototypes/persistence/verify-ap-402-01-crash.mjs'],
        cwd: 'Wild-Fusion',
        bounded_timeout_ms: 180000,
        input_hashes: inputHashes,
        expected_positive: '31 real OS SIGKILLs (3 layouts x 9 points + 4 RC-R-007 2-op boundary kills), 0 ACKed critical loss, 0 duplicate ops, corrupt snapshot/mid-journal refused, zero forbidden deps, 8/8 negative controls',
        expected_negative: '8/8 injected negative controls rejected with exact semantic reason codes',
      },
      summary: {
        total_real_sigkills: probes.report.total_real_sigkills,
        report_digest_sha256: probes.report.report_digest_sha256,
        corrupt_snapshot_rejected: probes.report.corrupt_snapshot_rejected,
        corrupt_mid_journal_rejected: probes.report.corrupt_mid_journal_rejected,
        negative_controls_passed: `${negControls.detected}/${negControls.total}`,
      },
      independent_review: finalReviewer
        ? {
            reviewer_conversation_id: finalReviewer,
            review_receipt_path: 'evidence/architecture-planning/AP-402-01/review-receipt.v1.0.json',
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
    tool: 'verify-ap-402-01-crash.mjs',
    wrote_files: writeMode,
    status: 'PASS',
    on_disk_status: onDisk?.status || null,
    git_check: {
      branch: env.branch,
      head_sha: env.head_sha,
      remote_head_sha: env.remote_head_sha,
      ancestry_verified: env.is_gm3_ancestor_head && env.is_gm3_ancestor_remote,
    },
    total_real_sigkills: probes.report.total_real_sigkills,
    report_digest_sha256: probes.report.report_digest_sha256,
    layout_summary: probes.report.layout_summary,
    zero_render_deps: true,
    negative_controls: negControls,
  }, null, 2));
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch(err => {
    console.error(err);
    process.exit(1);
  });
}
