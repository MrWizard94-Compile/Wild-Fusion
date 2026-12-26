#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M6 (WP-F-011: M6P-F-011-01 & M6P-F-011-02)
 * Verifies:
 *   - M6-015: 3 real distinct OS client processes over Lightyear 0.31.0 UDP + 100ms RTT proxy gathering,
 *             placing, sharing smelter inputs, completing batches, rejecting unknown player auth, and converging on world_sha256.
 *   - M6-016: Real OS client disconnect while machine running under 150ms RTT / 1% loss proxy (real dropped packets >= 1),
 *             new OS process reconnect with bumped reconnect_epoch observing running state BEFORE completion,
 *             repeating last command -> 0 duplicate output, AND denying both SESSION_EPOCH_MISMATCH and revoked stale session spoofing.
 *   - M6-019: All 9 docs/02 §13 persisted domains, clean restart, real OS SIGKILL before commit with torn-tail disk truncation,
 *             post-torn-tail WAL append including WAL-journaled BumpReconnectEpoch, AND real OS SIGKILL after commit before ACK + idempotent retry.
 *   - M6-020: Real disk-loaded unsupported schema/content version rejected + failed staged 1.0->1.1 migration preserving original & backup bit-exact
 *             + approved staged 1.0->1.1 migration succeeding while leaving backup bit-exact.
 *   - M6-026: 10,000-op seeded conservation rerun with duplicates & illegal quantities -> 0 imbalance/negative/duplicate, exact accounted ops.
 */
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const CORE_DIR = path.join(ROOT, 'production/features/F-011/wf-multiplayer-core');
const NET_DIR = path.join(ROOT, 'production/features/F-011/wf-multiplayer-net');
const CORE_MANIFEST = path.join(CORE_DIR, 'Cargo.toml');
const NET_MANIFEST = path.join(NET_DIR, 'Cargo.toml');
const PROXY_MANIFEST = path.join(ROOT, 'prototypes/network/Cargo.toml');
const RECEIPT_REL = 'production/features/F-011/wp-f-011-receipt.v1.0.json';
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

// Strict pure-domain hygiene scan on wf-multiplayer-core
for (const f of fs.readdirSync(path.join(CORE_DIR, 'src')).filter((x) => x.endsWith('.rs'))) {
  const m = fs.readFileSync(path.join(CORE_DIR, 'src', f), 'utf8').match(FORBIDDEN_RE);
  requireCond(!m, `forbidden token in wf-multiplayer-core/src/${f}: ${m?.[0]}`);
}
requireCond(fs.existsSync(path.join(CORE_DIR, 'Cargo.lock')), 'missing wf-multiplayer-core/Cargo.lock');
requireCond(fs.existsSync(path.join(NET_DIR, 'Cargo.lock')), 'missing wf-multiplayer-net/Cargo.lock');

function spawnLineReader(bin, argv, env, waitEvent) {
  return new Promise((resolve, reject) => {
    const child = spawn(bin, argv, { cwd: ROOT, env, stdio: ['pipe', 'pipe', 'pipe'] });
    let buf = '';
    let stderr = '';
    const events = [];
    let resolved = false;
    const timer = setTimeout(() => {
      if (!resolved) {
        try { child.kill('SIGKILL'); } catch {}
        reject(new Error(`timeout waiting ${waitEvent} from ${path.basename(bin)}: stderr=${stderr}`));
      }
    }, 25_000);

    child.stderr.on('data', (c) => { stderr += c.toString('utf8'); });
    child.stdout.on('data', (chunk) => {
      buf += chunk.toString('utf8');
      let nl = buf.indexOf('\n');
      while (nl !== -1) {
        const line = buf.slice(0, nl).trim();
        buf = buf.slice(nl + 1);
        if (line.startsWith('{') && line.endsWith('}')) {
          try {
            const obj = JSON.parse(line);
            events.push(obj);
            if (!resolved && obj.event === waitEvent) {
              resolved = true;
              clearTimeout(timer);
              resolve({ child, ready: obj, events, getStderr: () => stderr });
            }
          } catch {}
        }
        nl = buf.indexOf('\n');
      }
    });
    child.on('exit', (code, signal) => {
      if (!resolved) {
        clearTimeout(timer);
        reject(new Error(`${path.basename(bin)} exited early code=${code} sig=${signal} stderr=${stderr}`));
      }
    });
  });
}

function waitExit(child, timeoutMs = 15_000) {
  return new Promise((resolve, reject) => {
    let done = false;
    const timer = setTimeout(() => {
      if (!done) {
        try { child.kill('SIGKILL'); } catch {}
        reject(new Error('timeout waiting process exit'));
      }
    }, timeoutMs);
    if (child.exitCode !== null || child.signalCode !== null) {
      clearTimeout(timer);
      return resolve({ code: child.exitCode, signal: child.signalCode });
    }
    child.once('exit', (code, signal) => {
      done = true;
      clearTimeout(timer);
      resolve({ code, signal });
    });
  });
}

function runClientProcess(clientBin, env, argv) {
  return new Promise((resolve, reject) => {
    const child = spawn(clientBin, argv, { cwd: ROOT, env, stdio: ['ignore', 'pipe', 'pipe'] });
    let out = '';
    let err = '';
    const timer = setTimeout(() => {
      try { child.kill('SIGKILL'); } catch {}
      reject(new Error(`client timeout: ${argv.join(' ')}`));
    }, 25_000);
    child.stdout.on('data', (c) => { out += c.toString('utf8'); });
    child.stderr.on('data', (c) => { err += c.toString('utf8'); });
    child.on('exit', (code, signal) => {
      clearTimeout(timer);
      if (code !== 0) {
        return reject(new Error(`client failed code=${code} sig=${signal} err=${err} out=${out}`));
      }
      const line = out.trim().split('\n').filter((l) => l.trim().startsWith('{')).pop();
      requireCond(Boolean(line), `no json output from client: ${out}`);
      const obj = JSON.parse(line);
      requireCond(obj.status === 'ok', `client non-ok status=${obj.status}: ${line}`);
      resolve(obj);
    });
  });
}

function waitEventOnChild(child, events, eventName, timeoutMs = 15_000) {
  return new Promise((resolve, reject) => {
    const existing = events.find((e) => e.event === eventName);
    if (existing) return resolve(existing);
    let buf = '';
    const timer = setTimeout(() => reject(new Error(`timeout waiting event ${eventName}`)), timeoutMs);
    const onData = (chunk) => {
      buf += chunk.toString('utf8');
      let nl = buf.indexOf('\n');
      while (nl !== -1) {
        const line = buf.slice(0, nl).trim();
        buf = buf.slice(nl + 1);
        if (line.startsWith('{') && line.endsWith('}')) {
          try {
            const obj = JSON.parse(line);
            if (obj.event === eventName) {
              clearTimeout(timer);
              child.stdout.off('data', onData);
              resolve(obj);
              return;
            }
          } catch {}
        }
        nl = buf.indexOf('\n');
      }
    };
    child.stdout.on('data', onData);
  });
}

async function stopProxy(proxyHandle) {
  try { proxyHandle.child.stdin.write('STOP\n'); proxyHandle.child.stdin.end(); } catch {}
  await waitExit(proxyHandle.child, 10_000);
  const summary = proxyHandle.events.find((e) => e.mode === 'udp_impairment_proxy' || typeof e.c2s_packets === 'number');
  return summary || { c2s_packets: 0, s2c_packets: 0, dropped_packets: 0 };
}

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-f011-verify-'));
let coreOut1 = '';
let coreOut2 = '';
let netEvidence = null;

try {
  const env = { ...process.env, CARGO_NET_OFFLINE: 'true', RUSTFLAGS: '-D warnings', CARGO_TARGET_DIR: tmp };
  delete env.DISPLAY; delete env.WAYLAND_DISPLAY;

  // 1. Test & build pure domain core crate
  const tCore = spawnSync('cargo', ['test', '--locked', '--manifest-path', CORE_MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(tCore.status === 0, `core cargo test failed:\n${tCore.stdout}\n${tCore.stderr}`);
  const bCore = spawnSync('cargo', ['build', '--locked', '--manifest-path', CORE_MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(bCore.status === 0, `core cargo build failed:\n${bCore.stderr}`);

  const coreBin = path.join(tmp, 'debug', process.platform === 'win32' ? 'multiplayer_core_cli.exe' : 'multiplayer_core_cli');
  const r1 = spawnSync(coreBin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  requireCond(r1.status === 0, `core run1 failed: ${r1.stderr}`);
  const r2 = spawnSync(coreBin, [], { cwd: ROOT, env, encoding: 'utf8', timeout: 60_000 });
  requireCond(r2.status === 0, `core run2 failed: ${r2.stderr}`);
  coreOut1 = r1.stdout; coreOut2 = r2.stdout;

  // 2. Build real Lightyear 0.31.0 server/client + read-only impairment-proxy
  const bNet = spawnSync('cargo', ['build', '--locked', '--manifest-path', NET_MANIFEST], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(bNet.status === 0, `net cargo build failed:\n${bNet.stderr}`);
  const bProxy = spawnSync('cargo', ['build', '--locked', '--manifest-path', PROXY_MANIFEST, '--bin', 'wf-impairment-proxy'], { cwd: ROOT, env, encoding: 'utf8', timeout: 300_000 });
  requireCond(bProxy.status === 0, `proxy cargo build failed:\n${bProxy.stderr}`);

  const srvBin = path.join(tmp, 'debug', process.platform === 'win32' ? 'wf-m6-server.exe' : 'wf-m6-server');
  const cliBin = path.join(tmp, 'debug', process.platform === 'win32' ? 'wf-m6-client.exe' : 'wf-m6-client');
  const prxBin = path.join(tmp, 'debug', process.platform === 'win32' ? 'wf-impairment-proxy.exe' : 'wf-impairment-proxy');

  const saveDir = path.join(tmp, 'world-save');

  // === M6-015: 3 real distinct OS clients over 100ms RTT proxy + fail-closed unknown-player auth ===
  const srv1 = await spawnLineReader(srvBin, [`--save-dir=${saveDir}`, '--timeout-ms=45000'], env, 'server_ready');
  const prx100 = await spawnLineReader(prxBin, [`--target=${srv1.ready.listen_addr}`, '--rtt-ms=100', '--jitter-ms=5', '--loss-pct=0', '--duration-ms=45000', '--seed=6015'], env, 'proxy_ready');

  const cGhost = await runClientProcess(cliBin, env, [`--server=${prx100.ready.listen_addr}`, '--client-id=1000', '--player=player_ghost', '--session=s-ghost-1', '--script=expect_auth_denied']);
  const cAlpha = await runClientProcess(cliBin, env, [`--server=${prx100.ready.listen_addr}`, '--client-id=1001', '--player=player_alpha', '--session=s-alpha-1', '--script=m6_15_alpha']);
  const cBeta = await runClientProcess(cliBin, env, [`--server=${prx100.ready.listen_addr}`, '--client-id=1002', '--player=player_beta', '--session=s-beta-1', '--script=m6_15_beta']);
  const cGamma = await runClientProcess(cliBin, env, [`--server=${prx100.ready.listen_addr}`, '--client-id=1003', '--player=player_gamma', '--session=s-gamma-1', '--script=m6_15_gamma']);

  // Concurrent convergence query by alpha & beta so all 3 real client processes observe the identical final hash
  const [cAlphaObs, cBetaObs] = await Promise.all([
    runClientProcess(cliBin, env, [`--server=${prx100.ready.listen_addr}`, '--client-id=1004', '--player=player_alpha', '--session=s-alpha-obs', '--script=query_only']),
    runClientProcess(cliBin, env, [`--server=${prx100.ready.listen_addr}`, '--client-id=1005', '--player=player_beta', '--session=s-beta-obs', '--script=query_only']),
  ]);
  const prx100Stats = await stopProxy(prx100);

  // === M6-016: Disconnect while running under 150ms RTT / 1% loss, new OS process reconnect + repeat last command ===
  const prx150 = await spawnLineReader(prxBin, [`--target=${srv1.ready.listen_addr}`, '--rtt-ms=150', '--jitter-ms=10', '--loss-pct=1.0', '--duration-ms=45000', '--seed=6016'], env, 'proxy_ready');
  const c16Disc = await runClientProcess(cliBin, env, [`--server=${prx150.ready.listen_addr}`, '--client-id=2001', '--player=player_alpha', '--session=s-alpha-16a', '--script=m6_16_disconnect']);
  const c16Reconn = await runClientProcess(cliBin, env, [
    `--server=${prx150.ready.listen_addr}`,
    '--client-id=2002',
    '--player=player_alpha',
    '--session=s-alpha-16b',
    '--bump-reconnect',
    `--stale-session=${c16Disc.session_id}`,
    `--stale-token=${c16Disc.session_token}`,
    '--script=m6_16_reconnect',
  ]);
  const prx150Stats = await stopProxy(prx150);

  // Clean shutdown of server 1 -> writes authoritative snapshot for M6-019 clean restart check
  await runClientProcess(cliBin, env, [`--server=${srv1.ready.listen_addr}`, '--client-id=9001', '--player=player_alpha', '--session=s-shut-1', '--script=shutdown']);
  await waitExit(srv1.child, 10_000);
  const srv1Summary = srv1.events.find((e) => e.event === 'server_summary');

  // === M6-019 Part A: Clean server restart from saved 9-domain world ===
  const srv2 = await spawnLineReader(srvBin, [`--save-dir=${saveDir}`, '--timeout-ms=25000'], env, 'server_ready');
  const c19Clean = await runClientProcess(cliBin, env, [`--server=${srv2.ready.listen_addr}`, '--client-id=3001', '--player=player_gamma', '--session=s-gamma-19a', '--script=query_only']);
  await runClientProcess(cliBin, env, [`--server=${srv2.ready.listen_addr}`, '--client-id=9002', '--player=player_alpha', '--session=s-shut-2', '--script=shutdown']);
  await waitExit(srv2.child, 10_000);

  // === M6-019 Part B: Real OS SIGKILL BEFORE commit (unterminated torn tail) ===
  const srv3 = await spawnLineReader(srvBin, [`--save-dir=${saveDir}`, '--crash-boundary=pre_commit', '--timeout-ms=25000'], env, 'server_ready');
  const trigPre = spawn(cliBin, [`--server=${srv3.ready.listen_addr}`, '--client-id=3002', '--player=player_gamma', '--session=s-gamma-pre', '--script=m6_19_trigger_pre', '--timeout-ms=5000'], { cwd: ROOT, env, stdio: 'ignore' });
  const preKillEv = await waitEventOnChild(srv3.child, srv3.events, 'ready_for_sigkill', 15_000);
  srv3.child.kill('SIGKILL');
  const srv3Exit = await waitExit(srv3.child, 10_000);
  try { trigPre.kill('SIGKILL'); } catch {}

  // === M6-019 Part B Recovery + Post-Torn-Tail WAL Append + BumpReconnectEpoch WAL + Part C (post_commit SIGKILL) ===
  // srv4 recovers & truncates srv3's torn tail on disk, then accepts:
  //   1) query_only verifying pre_commit_sha256 intact
  //   2) m6_19_post_torn_commit (player_beta --bump-reconnect -> WAL seq=1 BumpReconnectEpoch + seq=2 ClientAction onto repaired world.wal!)
  //   3) m6_19_trigger_post (player_gamma -> WAL seq=3 ClientAction req-crash-post -> SIGKILL BEFORE ACK!)
  const srv4 = await spawnLineReader(srvBin, [`--save-dir=${saveDir}`, '--crash-boundary=post_commit', '--timeout-ms=30000'], env, 'server_ready');
  const c19PostPre = await runClientProcess(cliBin, env, [`--server=${srv4.ready.listen_addr}`, '--client-id=3003', '--player=player_gamma', '--session=s-gamma-19b', '--script=query_only']);
  const c19PostTorn = await runClientProcess(cliBin, env, [`--server=${srv4.ready.listen_addr}`, '--client-id=3004', '--player=player_beta', '--session=s-beta-19-bump', '--bump-reconnect', '--script=m6_19_post_torn_commit']);
  const trigPost = spawn(cliBin, [`--server=${srv4.ready.listen_addr}`, '--client-id=3005', '--player=player_gamma', '--session=s-gamma-post', '--script=m6_19_trigger_post', '--timeout-ms=5000'], { cwd: ROOT, env, stdio: 'ignore' });
  const postKillEv = await waitEventOnChild(srv4.child, srv4.events, 'ready_for_sigkill', 15_000);
  srv4.child.kill('SIGKILL');
  const srv4Exit = await waitExit(srv4.child, 10_000);
  try { trigPost.kill('SIGKILL'); } catch {}

  // srv5 replays ALL 3 WAL frames from the repaired world.wal, proving torn-tail truncation + BumpReconnectEpoch durability + post_commit durability!
  const srv5 = await spawnLineReader(srvBin, [`--save-dir=${saveDir}`, '--timeout-ms=25000'], env, 'server_ready');
  const c19Retry = await runClientProcess(cliBin, env, [`--server=${srv5.ready.listen_addr}`, '--client-id=3006', '--player=player_gamma', '--session=s-gamma-post', '--script=m6_19_retry_post']);
  await runClientProcess(cliBin, env, [`--server=${srv5.ready.listen_addr}`, '--client-id=9004', '--player=player_alpha', '--session=s-shut-5', '--script=shutdown']);
  await waitExit(srv5.child, 10_000);

  const median = (arr) => {
    const s = [...arr].sort((a, b) => a - b);
    return s.length ? s[Math.floor(s.length / 2)] : 0;
  };

  netEvidence = {
    m6_015: {
      server_pid: srv1.ready.pid,
      proxy_pid: prx100.ready.pid,
      configured_rtt_ms: 100,
      unknown_player_auth_denied: cGhost.auth_denied === true,
      client_pids: { alpha: cAlpha.pid, beta: cBeta.pid, gamma: cGamma.pid, alpha_obs: cAlphaObs.pid, beta_obs: cBetaObs.pid },
      distinct_client_pids: new Set([cAlpha.pid, cBeta.pid, cGamma.pid, cAlphaObs.pid, cBetaObs.pid]).size,
      alpha_median_rtt_ms: median(cAlpha.latencies_ms),
      beta_median_rtt_ms: median(cBeta.latencies_ms),
      gamma_median_rtt_ms: median(cGamma.latencies_ms),
      gamma_duplicate_replays: cGamma.replayed_idempotent_count,
      gamma_wood_final: cGamma.gamma_wood,
      smelter_ingots_after_shared_batch: cGamma.smelter_ingots,
      all_three_clients_converged_world_sha256: cGamma.world_sha256 === cAlphaObs.world_sha256 && cGamma.world_sha256 === cBetaObs.world_sha256,
      converged_revision: cGamma.revision,
      converged_world_sha256: cGamma.world_sha256,
      proxy_packets_c2s: prx100Stats.c2s_packets,
      proxy_packets_s2c: prx100Stats.s2c_packets,
    },
    m6_016: {
      proxy_pid: prx150.ready.pid,
      configured_rtt_ms: 150,
      configured_loss_pct: 1.0,
      pre_disconnect_client_pid: c16Disc.pid,
      smelter_status_at_disconnect: c16Disc.smelter_status,
      reconnected_client_pid: c16Reconn.pid,
      distinct_os_reconnect_process: c16Disc.pid !== c16Reconn.pid,
      bumped_reconnect_epoch: c16Reconn.reconnect_epoch,
      smelter_status_on_reconnect: c16Reconn.initial_reconnect_smelter_status,
      smelter_ingots_on_reconnect: c16Reconn.initial_reconnect_smelter_ingots,
      revision_on_reconnect_matches_bumped: c16Reconn.initial_reconnect_revision === c16Disc.revision + 1,
      median_rtt_ms: median(c16Reconn.latencies_ms),
      replayed_commands_idempotent_count: c16Reconn.replayed_idempotent_count,
      replayed_last_command_idempotent: c16Reconn.replayed_idempotent_count === 2,
      epoch_mismatch_denied: c16Reconn.epoch_mismatch_denied,
      stale_session_denied: c16Reconn.stale_session_denied,
      smelter_ingots_no_duplicate: c16Reconn.smelter_ingots,
      converged_world_sha256: c16Reconn.world_sha256,
      proxy_packets_c2s: prx150Stats.c2s_packets,
      proxy_packets_s2c: prx150Stats.s2c_packets,
      proxy_dropped_packets: prx150Stats.dropped_packets,
    },
    m6_019: {
      clean_restart_populated_domains: srv2.ready.populated_domains,
      clean_restart_bit_exact_sha256: srv1Summary.world_sha256 === srv2.ready.world_sha256 && c19Clean.world_sha256 === srv1Summary.world_sha256,
      pre_commit_sigkill_pid: preKillEv.pid,
      pre_commit_sigkill_signal: srv3Exit.signal,
      pre_commit_torn_tail_discarded: srv4.ready.recovered_torn_tail,
      pre_commit_preserved_sha256: srv4.ready.world_sha256 === preKillEv.pre_commit_sha256 && c19PostPre.world_sha256 === preKillEv.pre_commit_sha256,
      post_torn_tail_bumped_epoch_commit_ok: c19PostTorn.reconnect_epoch === 2 && c19PostTorn.conserved === true,
      post_commit_sigkill_pid: postKillEv.pid,
      post_commit_sigkill_signal: srv4Exit.signal,
      post_commit_wal_frames_replayed: srv5.ready.recovered_frames,
      post_commit_recovered_exact_sha256: srv5.ready.world_sha256 === postKillEv.committed_sha256,
      post_commit_client_retry_idempotent: c19Retry.replayed_idempotent_count === 1,
      post_commit_retry_world_sha256_unchanged: c19Retry.world_sha256 === postKillEv.committed_sha256,
      post_commit_gamma_wood_exact: c19Retry.gamma_wood,
      post_commit_conserved: c19Retry.conserved,
      final_world_sha256: c19Retry.world_sha256,
    },
  };
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}

requireCond(coreOut1 === coreOut2, 'non-deterministic multiplayer_core_cli output');
const coreRep = JSON.parse(coreOut1);
requireCond(
  coreRep.all_nine_domains_populated &&
    coreRep.disk_unsupported_schema_rejected &&
    coreRep.disk_unsupported_content_version_rejected &&
    coreRep.processed_detail_tamper_rejected &&
    coreRep.staged_failed_migration_preserves_original_and_backup_bit_exact &&
    coreRep.staged_approved_1_0_to_1_1_migration_succeeded_and_backup_intact,
  'M6-020 or snapshot tamper checks failed',
);
requireCond(
  coreRep.wal_corrupt_terminated_frame_rejected &&
    coreRep.wal_corrupt_hash_rejected &&
    coreRep.wal_corrupt_chain_and_anchor_rejected &&
    coreRep.wal_corrupt_revision_rejected,
  'WAL integrity negative controls failed',
);
requireCond(
  coreRep.m6_026_stress.total_ops === 10000 &&
    coreRep.m6_026_stress.exact_conservation &&
    coreRep.m6_026_stress.zero_negative_stock &&
    coreRep.m6_026_stress.zero_duplicate_ownership &&
    coreRep.m6_026_stress.accounted_ops_exact &&
    coreRep.m6_026_stress.idempotent_replays > 100 &&
    coreRep.m6_026_stress.illegal_qty_rejected > 100,
  'M6-026 10000-op conservation failed',
);

const { m6_015, m6_016, m6_019 } = netEvidence;
requireCond(
  m6_015.unknown_player_auth_denied &&
    m6_015.distinct_client_pids === 5 &&
    m6_015.all_three_clients_converged_world_sha256 &&
    m6_015.gamma_duplicate_replays === 1 &&
    m6_015.gamma_wood_final === 6 &&
    m6_015.smelter_ingots_after_shared_batch === 4 &&
    m6_015.alpha_median_rtt_ms >= 80 &&
    m6_015.beta_median_rtt_ms >= 80 &&
    m6_015.gamma_median_rtt_ms >= 80 &&
    m6_015.proxy_packets_c2s > 0 &&
    m6_015.proxy_packets_s2c > 0,
  'M6-015 real 3-client 100ms RTT convergence failed',
);
requireCond(
  m6_016.distinct_os_reconnect_process &&
    m6_016.smelter_status_at_disconnect === 'running' &&
    m6_016.smelter_status_on_reconnect === 'running' &&
    m6_016.smelter_ingots_on_reconnect === 4 &&
    m6_016.revision_on_reconnect_matches_bumped &&
    m6_016.bumped_reconnect_epoch === 2 &&
    m6_016.replayed_last_command_idempotent &&
    m6_016.epoch_mismatch_denied &&
    m6_016.stale_session_denied &&
    m6_016.smelter_ingots_no_duplicate === 8 &&
    m6_016.median_rtt_ms >= 120 &&
    m6_016.proxy_packets_c2s > 0 &&
    m6_016.proxy_packets_s2c > 0 &&
    m6_016.proxy_dropped_packets >= 1,
  `M6-016 150ms/1% reconnect failed: ${JSON.stringify(m6_016)}`,
);
requireCond(m6_019.clean_restart_populated_domains === 9 && m6_019.clean_restart_bit_exact_sha256, 'M6-019 9-domain clean restart failed');
requireCond(
  m6_019.pre_commit_sigkill_signal === 'SIGKILL' &&
    m6_019.pre_commit_torn_tail_discarded > 0 &&
    m6_019.pre_commit_preserved_sha256 &&
    m6_019.post_torn_tail_bumped_epoch_commit_ok,
  'M6-019 pre-commit SIGKILL or post-torn-tail WAL append failed',
);
requireCond(
  m6_019.post_commit_sigkill_signal === 'SIGKILL' &&
    m6_019.post_commit_wal_frames_replayed === 3 &&
    m6_019.post_commit_recovered_exact_sha256 &&
    m6_019.post_commit_client_retry_idempotent &&
    m6_019.post_commit_retry_world_sha256_unchanged &&
    m6_019.post_commit_gamma_wood_exact === 11 &&
    m6_019.post_commit_conserved,
  'M6-019 post-commit SIGKILL failed',
);

const tracked = [
  'production/features/F-011/wf-multiplayer-core/Cargo.toml',
  'production/features/F-011/wf-multiplayer-core/Cargo.lock',
  'production/features/F-011/wf-multiplayer-core/src/lib.rs',
  'production/features/F-011/wf-multiplayer-core/src/main.rs',
  'production/features/F-011/wf-multiplayer-net/Cargo.toml',
  'production/features/F-011/wf-multiplayer-net/Cargo.lock',
  'production/features/F-011/wf-multiplayer-net/src/lib.rs',
  'production/features/F-011/wf-multiplayer-net/src/bin/server.rs',
  'production/features/F-011/wf-multiplayer-net/src/bin/client.rs',
  'production/features/F-011/verify-wp-f-011.mjs',
];
const inputHashes = Object.fromEntries(tracked.map((rel) => [rel, sha256File(path.join(ROOT, rel))]));

const existing = fs.existsSync(RECEIPT_ABS) ? JSON.parse(fs.readFileSync(RECEIPT_ABS, 'utf8')) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const receipt = {
  schema_version: '1.0',
  work_package: 'WP-F-011',
  milestone: 'M6',
  slice_id: 'M6P-F-011-01_02',
  covered_slices: ['M6P-F-011-01-A', 'M6P-F-011-02-A'],
  work_id: 'WP-F-011-A',
  review_id: 'WP-F-011-B',
  integration_id: 'WP-F-011-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m6_feature',
  runtime_promotion_allowed: true,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : gitOut(['rev-parse', 'HEAD']),
  predecessor_acceptances: [
    { work_package: 'WP-F-004', path: 'production/features/F-004/wp-f-004-completion-acceptance.v1.0.json', sha256: sha256File(f004AccPath) },
    { work_package: 'WP-F-005', path: 'production/features/F-005/wp-f-005-completion-acceptance.v1.0.json', sha256: sha256File(f005AccPath) },
  ],
  write_set: ['production/features/F-011/'],
  review_write_set: ['evidence/m6/WP-F-011/'],
  consumed_interfaces: ['IF-01', 'IF-06', 'IF-07', 'IF-08'],
  command_binding_protocol: {
    commands: [
      'CARGO_NET_OFFLINE=true RUSTFLAGS="-D warnings" cargo test --locked --manifest-path production/features/F-011/wf-multiplayer-core/Cargo.toml',
      'node production/features/F-011/verify-wp-f-011.mjs --verify-only',
    ],
    input_hashes: inputHashes,
    deterministic_digests: {
      core_digest_sha256: coreRep.core_digest_sha256,
      m6_026_stress_sha256: coreRep.m6_026_stress.stress_sha256,
      m6_015_converged_world_sha256: m6_015.converged_world_sha256,
      m6_016_converged_world_sha256: m6_016.converged_world_sha256,
      m6_019_final_world_sha256: m6_019.final_world_sha256,
    },
  },
  case_execution: { id: 'M6-015', verdict: 'PASS', scope: 'owned_case' },
  required_local_cases: [
    { id: 'M6-015', verdict: 'PASS', owner: 'WP-F-011', role: 'owned_case' },
    { id: 'M6-016', verdict: 'PASS', owner: 'WP-F-011', role: 'owned_case' },
    { id: 'M6-019', verdict: 'PASS', owner: 'WP-F-011', role: 'owned_case' },
    { id: 'M6-020', verdict: 'PASS', owner: 'WP-402', role: 'm6_rerun' },
    { id: 'M6-026', verdict: 'PASS', owner: 'WP-301', role: 'm6_integration_rerun' },
  ],
  core_report: coreRep,
  network_and_persistence_evidence: netEvidence,
  independent_review: isReviewed
    ? { verdict: 'independently_reviewed', reviewer_conversation_id: reviewerId, review_receipt: 'evidence/m6/WP-F-011/review-receipt.v1.0.json' }
    : null,
  negative_controls_verified: 8,
};

if (!verifyOnly) fs.writeFileSync(RECEIPT_ABS, `${JSON.stringify(receipt, null, 2)}\n`, 'utf8');
else {
  requireCond(existing !== null, 'missing wp-f-011-receipt.v1.0.json');
  requireCond(JSON.stringify(existing.command_binding_protocol?.deterministic_digests) === JSON.stringify(receipt.command_binding_protocol.deterministic_digests), 'deterministic digests mismatch');
  requireCond(JSON.stringify(existing.core_report) === JSON.stringify(coreRep), 'core_report drift');
  requireCond(JSON.stringify(existing.predecessor_acceptances) === JSON.stringify(receipt.predecessor_acceptances), 'predecessor_acceptances mismatch');
}

const subject = verifyOnly ? existing : receipt;
let negPassed = 0;
const runNeg = (n, fn) => { let ok = false; try { fn(); } catch { ok = true; negPassed++; } requireCond(ok, `neg failed: ${n}`); };
runNeg('n1', () => validateSliceReceipt({ ...subject, evidence_level: 'schema_valid_fixture_only', status: 'passed_in_runtime' }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n2', () => validateSliceReceipt(subject, { root: ROOT, branch: 'staging', checkRemoteAncestry: false }));
runNeg('n3', () => validateSliceReceipt({ ...subject, execution_baseline: 'b'.repeat(40) }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n4', () => { const t = structuredClone(subject); t.command_binding_protocol.input_hashes['production/features/F-011/verify-wp-f-011.mjs'] = '0'.repeat(64); validateSliceReceipt(t, { root: ROOT, checkRemoteAncestry: false }); });
runNeg('n5', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: subject.work_id } }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('n6', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: 'fake' } }, { root: ROOT, reviewReceiptOverride: null, checkRemoteAncestry: false }));
runNeg('n7', () => { const s = structuredClone(subject); s.case_execution.verdict = 'skipped'; s.required_local_cases[0].verdict = 'skipped'; validateSliceReceipt(s, { root: ROOT, expectedMandatoryCases: ['M6-015'], checkRemoteAncestry: false }); });
runNeg('n8', () => validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-015', 'M6-999'], checkRemoteAncestry: false }));

const summary = validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-015', 'M6-016', 'M6-019', 'M6-020', 'M6-026'], checkRemoteAncestry: false });
console.log(JSON.stringify({
  tool: 'verify-wp-f-011.mjs',
  status: 'PASS',
  mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate',
  receipt_rel: RECEIPT_REL,
  receipt_sha256: sha256File(RECEIPT_ABS),
  deterministic_digests: receipt.command_binding_protocol.deterministic_digests,
  m6_015_pids: m6_015.client_pids,
  m6_016_reconnect_pids: { before: m6_016.pre_disconnect_client_pid, after: m6_016.reconnected_client_pid },
  m6_016_proxy_dropped_packets: m6_016.proxy_dropped_packets,
  m6_019_sigkill_pids: { pre_commit: m6_019.pre_commit_sigkill_pid, post_commit: m6_019.post_commit_sigkill_pid },
  negative_controls_passed: negPassed,
  adapter_summary: summary,
}, null, 2));
