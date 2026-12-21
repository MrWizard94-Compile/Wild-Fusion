#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M2 (WP-201) Slice 2 Verifier (`AP-201-02-A` / `AP-201-02-B`)
 * Validates AP-201-01 via validateSliceReceipt, verifies R-085 message-catalogue.v1.0.json,
 * verifies pot02-impairment-and-abuse-report.v1.0.json (WP-201/OUT-01, POT-02: PASS),
 * executes live abuse/privacy/stale-discard probes through wf-impairment-proxy across all 3 stacks,
 * validates separate real vs synthetic scale reporting, enforces read-only receipt parity,
 * and validates 8/8 real negative controls.
 */
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import dgram from 'node:dgram';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const WP201_S1_SHA = '1511c51b371a3d7ffd49af11c8561ad7ef4514bc';
const AP201_01_REL = 'prototypes/network/ap-201-01-multiplayer-receipt.v1.0.json';
const CAT_REL = 'prototypes/network/message-catalogue.v1.0.json';
const SWEEP_REL = 'prototypes/network/pot02-impairment-and-abuse-report.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';
const OUT_REL = 'prototypes/network/ap-201-02-sweep-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

function scanRepoHygiene() {
  const symlinks = [];
  const targetDirs = [];
  const walk = rel => {
    const abs = path.join(ROOT, rel);
    for (const ent of fs.readdirSync(abs, { withFileTypes: true })) {
      if (ent.name === '.git') continue;
      const childRel = rel ? path.join(rel, ent.name) : ent.name;
      if (ent.isSymbolicLink()) symlinks.push(childRel);
      else if (ent.isDirectory()) {
        if (ent.name === 'target') targetDirs.push(childRel);
        walk(childRel);
      }
    }
  };
  walk('');
  return { symlinks, targetDirs };
}

const REQUIRED_R085_FIELDS = [
  'message_id', 'direction', 'reliability', 'ordering', 'relevance_scope',
  'privacy_class', 'priority', 'max_wire_bytes', 'rate_limit_policy',
  'queue_bound', 'failure_disposition', 'trigger',
];
const EXPECTED_MESSAGES = [
  'ClientWireMsg::Ping', 'ClientWireMsg::AuthHello', 'ClientWireMsg::Envelope',
  'ClientWireMsg::GetSnapshot', 'ClientWireMsg::RevokeSession', 'ClientWireMsg::SetBroadcastMode',
  'ClientWireMsg::RunSyntheticScale', 'ClientWireMsg::ShutdownServer',
  'ServerWireMsg::Pong', 'ServerWireMsg::AuthAck', 'ServerWireMsg::EnvelopeAck',
  'ServerWireMsg::Snapshot', 'ServerWireMsg::WireRejected', 'ServerWireMsg::SessionRevokedAck',
  'ServerWireMsg::TelemetryTick', 'ServerWireMsg::SyntheticScaleAck',
];
const STACKS = ['LIGHTYEAR', 'INDEPENDENT', 'NATIVE'];
const CARGO_CACHE = process.env.WF_NET_TARGET_DIR || '/tmp/wf-m2-net-cache';
const BIN_DIR = path.join(CARGO_CACHE, 'release');
const GODOT_BIN = process.env.GODOT_SERVER_BIN || '/usr/bin/godot3-server';
const GODOT_PROJECT = path.join(ROOT, 'prototypes/network/godot-enet');

const readJson = rel => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const readJsonIf = rel => (fs.existsSync(path.join(ROOT, rel)) ? readJson(rel) : null);
const sha256File = rel => createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');

function gitArgv(args) {
  return execFileSync('git', args, { cwd: ROOT, encoding: 'utf8', timeout: 15000 }).trim();
}

function getFreeUdpPort() {
  return new Promise((resolve, reject) => {
    const s = dgram.createSocket('udp4');
    s.on('error', reject);
    s.bind(0, '127.0.0.1', () => {
      const addr = s.address();
      s.close(() => resolve(addr.port));
    });
  });
}

function parseLastJson(stdout) {
  const lines = stdout.split(/\r?\n/).map(l => l.trim()).filter(Boolean);
  for (let i = lines.length - 1; i >= 0; i--) {
    if (lines[i].startsWith('{') && lines[i].endsWith('}')) {
      try { return JSON.parse(lines[i]); } catch { /* ignore */ }
    }
  }
  return null;
}

function waitForReady(proc, eventName) {
  return new Promise((resolve, reject) => {
    let out = '';
    let err = '';
    let done = false;
    const t = setTimeout(() => { if (!done) { done = true; reject(new Error(`timeout:${eventName}:${err.slice(-200)}`)); } }, 10000);
    proc.stdout.on('data', c => {
      out += c.toString('utf8');
      for (const l of out.split(/\r?\n/)) {
        const s = l.trim();
        if (s.startsWith('{') && s.includes(`"${eventName}"`)) {
          try {
            const j = JSON.parse(s);
            if (j.event === eventName && !done) { done = true; clearTimeout(t); resolve(j); }
          } catch { /* partial */ }
        }
      }
    });
    proc.stderr.on('data', c => { err += c.toString('utf8'); });
    proc.on('exit', code => { if (!done) { done = true; clearTimeout(t); reject(new Error(`early_exit:${eventName}:${code}:${err.slice(-200)}`)); } });
  });
}

function waitExit(proc) {
  return new Promise(resolve => {
    let out = '';
    let err = '';
    if (proc.stdout) proc.stdout.on('data', c => (out += c.toString('utf8')));
    if (proc.stderr) proc.stderr.on('data', c => (err += c.toString('utf8')));
    const fin = code => resolve({ code, stdout: out, stderr: err, json: parseLastJson(out) });
    if (proc.exitCode !== null) fin(proc.exitCode);
    else proc.once('exit', fin);
  });
}

function ensureBinariesBuilt() {
  const needed = ['wf-lightyear-server', 'wf-lightyear-client', 'wf-renet-server', 'wf-renet-client', 'wf-impairment-proxy'];
  if (needed.some(b => !fs.existsSync(path.join(BIN_DIR, b)))) {
    const res = spawnSync(
      '/opt/cargo/bin/cargo',
      ['build', '--release', '--offline', '--locked', '--manifest-path', 'prototypes/network/Cargo.toml'],
      {
        cwd: ROOT,
        env: {
          PATH: '/opt/nvm/current/bin:/opt/pyenv/shims:/opt/pyenv/bin:/opt/cargo/bin:/usr/local/bin:/usr/bin:/bin',
          RUSTUP_HOME: '/opt/rustup',
          CARGO_HOME: '/opt/cargo',
          CARGO_TARGET_DIR: CARGO_CACHE,
          CARGO_NET_OFFLINE: 'true',
          RUSTFLAGS: '-D warnings',
          LC_ALL: 'C',
          LANG: 'C',
        },
        encoding: 'utf8',
        timeout: 450000,
      },
    );
    if (res.status !== 0) throw new Error(`cargo_build_failed:${(res.stderr || res.stdout).slice(-500)}`);
  }
}

async function runLiveAbuseProbe(stack) {
  const freePort = stack === 'NATIVE' ? await getFreeUdpPort() : 0;
  const srv = stack === 'LIGHTYEAR'
    ? spawn(path.join(BIN_DIR, 'wf-lightyear-server'), ['--listen=127.0.0.1:0', '--timeout-ms=15000'], { stdio: ['ignore', 'pipe', 'pipe'] })
    : stack === 'INDEPENDENT'
      ? spawn(path.join(BIN_DIR, 'wf-renet-server'), ['--listen=127.0.0.1:0', '--timeout-ms=15000'], { stdio: ['ignore', 'pipe', 'pipe'] })
      : spawn(GODOT_BIN, ['--path', GODOT_PROJECT, '--script', 'enet_server.gd', '--', `--port=${freePort}`, '--timeout-ms=15000'], { stdio: ['ignore', 'pipe', 'pipe'] });
  const srvOut = waitExit(srv);
  const ready = await waitForReady(srv, 'server_ready');

  const proxy = spawn(
    path.join(BIN_DIR, 'wf-impairment-proxy'),
    ['--listen=127.0.0.1:0', `--target=${ready.listen_addr}`, '--rtt-ms=100', '--jitter-ms=5', '--loss-pct=0', '--duration-ms=15000', '--seed=4421'],
    { stdio: ['pipe', 'pipe', 'pipe'] },
  );
  const pOut = waitExit(proxy);
  const pReady = await waitForReady(proxy, 'proxy_ready');

  const spawnCli = (role, clientId) => (stack === 'LIGHTYEAR'
    ? spawn(path.join(BIN_DIR, 'wf-lightyear-client'), [`--server=${pReady.listen_addr}`, `--client-id=${clientId}`, `--role=${role}`, '--timeout-ms=12000'], { stdio: ['ignore', 'pipe', 'pipe'] })
    : stack === 'INDEPENDENT'
      ? spawn(path.join(BIN_DIR, 'wf-renet-client'), [`--server=${pReady.listen_addr}`, `--client-id=${clientId}`, `--role=${role}`, '--timeout-ms=12000'], { stdio: ['ignore', 'pipe', 'pipe'] })
      : spawn(GODOT_BIN, ['--path', GODOT_PROJECT, '--script', 'enet_client.gd', '--', `--server=${pReady.listen_addr}`, `--role=${role}`, '--timeout-ms=12000'], { stdio: ['ignore', 'pipe', 'pipe'] }));

  const vis = await waitExit(spawnCli('p3_visitor', 911));
  const recon = await waitExit(spawnCli('p1_reconnect', 912));
  const abuse = await waitExit(spawnCli('abuse_probe', 913));
  await waitExit(spawnCli('shutdown', 914));
  await new Promise(r => setTimeout(r, 100));
  if (proxy.stdin && !proxy.stdin.destroyed) { proxy.stdin.write('STOP\n'); proxy.stdin.end(); }
  const [sRes] = await Promise.all([srvOut, pOut]);
  return {
    stack,
    malformed_rejected: sRes.json?.malformed_rejected ?? 0,
    oversized_rejected: sRes.json?.oversized_rejected ?? 0,
    rate_limited: sRes.json?.rate_limited ?? 0,
    queue_overflow_rejected: sRes.json?.queue_overflow_rejected ?? 0,
    peak_queue_depth: sRes.json?.peak_queue_depth ?? 999,
    unauthorized_mutations: sRes.json?.unauthorized_mutations ?? -1,
    non_owner_secret_leaked: vis.json?.owner_secret_leaked !== false,
    discarded_stale_client: recon.json?.discarded_stale_client === true,
    accepted_during_abuse: abuse.json?.accepted_count ?? -1,
  };
}

function assertAp20102(ctx) {
  const { ap20101Summary, cat, sweep, decDoc, liveProbes, branch, env, hygiene } = ctx;
  if (branch !== 'main') throw new Error(`wrong_branch:${branch}`);
  if (!env.is_wp201_s1_ancestor_head || !env.is_wp201_s1_ancestor_remote) throw new Error('missing_wp201_s1_ancestry');
  if (hygiene.symlinks.length > 0) throw new Error(`symlinks_present:${hygiene.symlinks.join(',')}`);
  if (hygiene.targetDirs.length > 0) throw new Error(`repo_target_dirs:${hygiene.targetDirs.join(',')}`);
  if (ap20101Summary.status !== 'independently_reviewed') throw new Error('ap201_01_not_independently_reviewed');
  if (cat.requirement_id !== 'R-085') throw new Error('catalogue_wrong_req');
  if (cat.max_wire_bytes !== 4096 || cat.max_queue_depth !== 64) throw new Error('catalogue_bounds_tampered');

  const msgMap = new Map((cat.messages || []).map(m => [m.message_id, m]));
  for (const id of EXPECTED_MESSAGES) {
    const m = msgMap.get(id);
    if (!m) throw new Error(`missing_r085_message:${id}`);
    for (const f of REQUIRED_R085_FIELDS) {
      if (m[f] === undefined || m[f] === null || m[f] === '') throw new Error(`incomplete_r085_field:${id}.${f}`);
    }
    if (m.max_wire_bytes > 4096 || m.queue_bound > 64) throw new Error(`r085_bound_exceeded:${id}`);
  }

  if (sweep.output_id !== 'WP-201/OUT-01' || sweep.case_id !== 'POT-02' || sweep.verdict !== 'PASS') {
    throw new Error('sweep_report_not_pass');
  }
  if (sweep.message_catalogue_sha256 !== ctx.catSha) throw new Error('catalogue_sha_mismatch');
  if (sweep.scale_reporting_policy !== 'real_os_clients_and_synthetic_clients_reported_strictly_separately') {
    throw new Error('scale_reporting_conflated');
  }
  if (sweep.external_spend_usd !== 0) throw new Error('nonzero_external_spend');

  for (const id of ['D-01', 'D-02', 'D-20', 'D-21', 'D-37', 'D-39']) {
    const d = decDoc.decisions.find(x => x.id === id);
    if (!d || d.value_accepted !== false || d.selection?.value !== null) {
      throw new Error(`premature_decision_lock:${id}`);
    }
  }

  for (const s of STACKS) {
    const st = sweep.stacks?.[s];
    if (!st) throw new Error(`missing_stack_sweep:${s}`);
    if (st.static_idle.telemetry_ticks_received !== 0) throw new Error(`static_factory_unbounded_growth:${s}`);
    if (st.active_sweep.telemetry_ticks_received <= 5) throw new Error(`active_sweep_insufficient:${s}`);
    if (st.active_sweep.proxy_total_bps <= st.static_idle.proxy_total_bps) throw new Error(`active_not_above_static_bps:${s}`);
    if (st.privacy_filter.non_owner_secret_leaked !== false) throw new Error(`privacy_leak_report:${s}`);
    if (st.privacy_filter.owner_secret_visible_on_reconnect !== true) throw new Error(`owner_secret_missing:${s}`);
    if (st.stale_snapshot_discard.discarded_stale_client !== true) throw new Error(`stale_snapshot_not_discarded:${s}`);
    if (st.abuse_matrix.malformed_rejected < 1 || st.abuse_matrix.oversized_rejected < 1) throw new Error(`abuse_wire_reject_missing:${s}`);
    if (st.abuse_matrix.rate_limited < 1 || st.abuse_matrix.queue_overflow_rejected < 1) throw new Error(`abuse_rate_or_queue_missing:${s}`);
    if (st.abuse_matrix.peak_queue_depth > 64) throw new Error(`queue_depth_exceeded:${s}`);
    if (st.abuse_matrix.client_accepted_during_abuse !== 0 || st.abuse_matrix.unauthorized_mutations !== 0) throw new Error(`abuse_accepted:${s}`);
    if (st.abuse_matrix.journal_chain_verified !== true) throw new Error(`journal_broken:${s}`);
    if (!Array.isArray(st.real_os_clients_verified) || !st.real_os_clients_verified.includes(2) || !st.real_os_clients_verified.includes(4)) {
      throw new Error(`real_clients_scale_missing:${s}`);
    }
    if (!Array.isArray(st.synthetic_clients_verified) || st.synthetic_clients_verified.length < 2 || !st.synthetic_clients_verified.every(x => x.conserved === true && x.peak_queue_depth <= 64)) {
      throw new Error(`synthetic_scale_invalid:${s}`);
    }

    const lp = liveProbes[s];
    if (!lp || lp.malformed_rejected < 1 || lp.oversized_rejected < 1 || lp.rate_limited < 1 || lp.queue_overflow_rejected < 1) {
      throw new Error(`live_abuse_probe_failed:${s}`);
    }
    if (lp.peak_queue_depth > 64 || lp.unauthorized_mutations !== 0 || lp.accepted_during_abuse !== 0) {
      throw new Error(`live_abuse_invariants_failed:${s}`);
    }
    if (lp.non_owner_secret_leaked !== false || lp.discarded_stale_client !== true) {
      throw new Error(`live_privacy_or_stale_failed:${s}`);
    }
  }
}

async function main() {
  const write = process.argv.includes('--write');
  const revArg = process.argv.find(a => a.startsWith('--reviewer='));
  const reviewer = revArg ? revArg.slice('--reviewer='.length) : null;

  ensureBinariesBuilt();
  const branch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const isAnc = (a, b) => spawnSync('git', ['merge-base', '--is-ancestor', a, b], { cwd: ROOT }).status === 0;
  const env = {
    is_wp201_s1_ancestor_head: isAnc(WP201_S1_SHA, 'HEAD'),
    is_wp201_s1_ancestor_remote: isAnc(WP201_S1_SHA, 'origin/main'),
  };
  const hygiene = scanRepoHygiene();

  const ap20101 = readJson(AP201_01_REL);
  const ap20101Summary = validateSliceReceipt(ap20101, { root: ROOT, branch });
  const cat = readJson(CAT_REL);
  const catSha = sha256File(CAT_REL);
  const sweep = readJson(SWEEP_REL);
  const decDoc = readJson(DECISIONS_PATH);

  const liveProbes = {};
  for (const s of STACKS) liveProbes[s] = await runLiveAbuseProbe(s);

  const ctx = { ap20101Summary, cat, catSha, sweep, decDoc, liveProbes, branch, env, hygiene };
  assertAp20102(ctx);

  const existing = readJsonIf(OUT_REL);
  const execBaseline = existing?.execution_baseline || headSha;
  const finalReviewer = reviewer || existing?.independent_review?.reviewer_conversation_id || null;

  const payload = {
    schema_version: '1.0',
    work_package: 'WP-201',
    slice_id: 'AP-201-02',
    work_id: 'AP-201-02-A',
    review_id: 'AP-201-02-B',
    integration_id: 'AP-201-02-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    case_execution: { id: 'POT-02', verdict: 'PASS' },
    logical_write_set: ['prototypes/network/'],
    review_write_set: ['evidence/architecture-planning/AP-201-02/'],
    execution_baseline: execBaseline,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: execBaseline,
      adapter_path: 'prototypes/network/verify-ap-201-02-sweep.mjs',
      tool_version: process.version,
      argv: ['node', 'prototypes/network/verify-ap-201-02-sweep.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 480000,
      input_hashes: {
        [AP201_01_REL]: sha256File(AP201_01_REL),
        [CAT_REL]: catSha,
        [SWEEP_REL]: sha256File(SWEEP_REL),
        'prototypes/network/run-pot02-sweep.mjs': sha256File('prototypes/network/run-pot02-sweep.mjs'),
      },
      expected_positive: 'R-085 catalogue complete, static idle emits zero periodic growth, active sweep exceeds static bytes/sec, non-owner private secret null, stale client snapshot discarded, malformed/oversized/110-burst rejected with queue<=64, real [2,4] vs synthetic [16,32] scale reported separately, POT-02 PASS',
      expected_negative: 'Malformed/oversized/flood acceptance, privacy leak, stale snapshot acceptance, conflated real/synthetic scale, static growth, incomplete R-085 catalogue, or unreviewed AP-201-01 fails',
    },
    sweep_summary: Object.fromEntries(STACKS.map(s => [s, {
      static_idle_ticks: sweep.stacks[s].static_idle.telemetry_ticks_received,
      active_sweep_ticks_gt_5: sweep.stacks[s].active_sweep.telemetry_ticks_received > 5,
      active_bps_gt_static_bps: sweep.stacks[s].active_sweep.proxy_total_bps > sweep.stacks[s].static_idle.proxy_total_bps,
      privacy_clean: sweep.stacks[s].privacy_filter.non_owner_secret_leaked === false,
      stale_discarded: sweep.stacks[s].stale_snapshot_discard.discarded_stale_client === true,
      live_malformed_ge_1: liveProbes[s].malformed_rejected >= 1,
      live_oversized_ge_1: liveProbes[s].oversized_rejected >= 1,
      live_rate_limited_ge_1: liveProbes[s].rate_limited >= 1,
      live_queue_overflow_ge_1: liveProbes[s].queue_overflow_rejected >= 1,
      live_peak_queue_le_64: liveProbes[s].peak_queue_depth <= 64,
    }])),
    decision_locks: {
      D01_locked: false,
      D02_locked: false,
      D20_locked: false,
      D21_locked: false,
      D37_locked: false,
      D39_locked: false,
      external_spend_usd: 0,
      public_release_authorized: false,
      cap16_status: 'blocked',
    },
    independent_review: {
      review_id: 'AP-201-02-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  } else if (!existing || JSON.stringify(existing) !== JSON.stringify(payload)) {
    throw new Error('stale_or_missing_on_disk_ap_201_02_sweep_receipt_rerun_with_write');
  }

  const clone = x => JSON.parse(JSON.stringify(x));
  const negCases = [
    ['live_malformed_rejection_required', c => { c.liveProbes.LIGHTYEAR.malformed_rejected = 0; }],
    ['live_oversized_5120b_rejection_required', c => { c.liveProbes.INDEPENDENT.oversized_rejected = 0; }],
    ['live_flood_rate_and_queue_required', c => { c.liveProbes.NATIVE.queue_overflow_rejected = 0; }],
    ['live_privacy_secret_filter_required', c => { c.liveProbes.LIGHTYEAR.non_owner_secret_leaked = true; }],
    ['stale_snapshot_discard_required', c => { c.liveProbes.INDEPENDENT.discarded_stale_client = false; }],
    ['conflated_real_synthetic_scale_rejected', c => { c.sweep.scale_reporting_policy = 'combined'; }],
    ['unbounded_static_traffic_growth_rejected', c => { c.sweep.stacks.NATIVE.static_idle.telemetry_ticks_received = 4; }],
    ['incomplete_r085_catalogue_rejected', c => { delete c.cat.messages[0].failure_disposition; }],
  ];
  const negatives = negCases.map(([id, mut]) => {
    const copy = clone(ctx);
    mut(copy);
    let detected = false;
    let reason = null;
    try { assertAp20102(copy); } catch (e) { detected = true; reason = e.message; }
    return { id, detected, reason };
  });
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-201-02-sweep.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: (write ? payload : (existing || payload)).status,
    git_check: { branch, head_sha: headSha, remote_head_sha: remoteSha },
    live_probes: liveProbes,
    negative_controls: { total: negatives.length, detected: negatives.filter(n => n.detected).length, cases: negatives },
  }, null, 2));
  if (!allOk) process.exitCode = 1;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch(err => { console.error(err); process.exit(1); });
}
