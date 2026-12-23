#!/usr/bin/env node
/**
 * Wild Fusion — `POT-06` Multi-Stack Network Comparator (`prototypes/benchmarks/run-pot06-network-comparator.mjs`)
 * Executes real OS-process 2-client and 4-client runs on `LIGHTYEAR` (Bevy/UDP candidate) and
 * `NATIVE` (`godot3-server` ENet candidate) through `wf-impairment-proxy`, STRICTLY SEPARATED from
 * synthetic 16/32-client serialization/bandwidth sweeps (`evidence_class: "synthetic_sweep_not_real_os_clients"`).
 */
import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import dgram from 'node:dgram';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const ROOT = path.resolve(__dirname, '../..');
const NET_DIR = path.join(ROOT, 'prototypes/network');
const CARGO_CACHE = process.env.WF_NET_TARGET_DIR || '/tmp/wf-m2-net-cache';
const BIN_DIR = path.join(CARGO_CACHE, 'release');
const GODOT_BIN = process.env.GODOT_SERVER_BIN || '/usr/bin/godot3-server';
const GODOT_PROJECT = path.join(NET_DIR, 'godot-enet');
const OUT_PATH = path.join(ROOT, 'prototypes/benchmarks/pot06-network-comparator.v1.0.json');

const sleep = ms => new Promise(r => setTimeout(r, ms));

function percentile(values, p) {
  if (!values || values.length === 0) return 0;
  const sorted = [...values].sort((a, b) => a - b);
  const idx = Math.min(sorted.length - 1, Math.max(0, Math.ceil((p / 100) * sorted.length) - 1));
  return Math.round(sorted[idx] * 1000) / 1000;
}

function getFreeUdpPort() {
  return new Promise((resolve, reject) => {
    const sock = dgram.createSocket('udp4');
    sock.on('error', reject);
    sock.bind(0, '127.0.0.1', () => {
      const addr = sock.address();
      sock.close(() => resolve(addr.port));
    });
  });
}

function parseLastJson(stdout) {
  const lines = stdout.split(/\r?\n/).map(l => l.trim()).filter(Boolean);
  for (let i = lines.length - 1; i >= 0; i--) {
    if (lines[i].startsWith('{') && lines[i].endsWith('}')) {
      try { return JSON.parse(lines[i]); } catch { /* skip */ }
    }
  }
  return null;
}

function spawnServer(stack, timeoutMs, freePort) {
  if (stack === 'LIGHTYEAR') {
    return spawn(path.join(BIN_DIR, 'wf-lightyear-server'), ['--listen=127.0.0.1:0', `--timeout-ms=${timeoutMs}`], { stdio: ['ignore', 'pipe', 'pipe'] });
  }
  return spawn(GODOT_BIN, ['--path', GODOT_PROJECT, '--script', 'enet_server.gd', '--', `--port=${freePort}`, `--timeout-ms=${timeoutMs}`], { stdio: ['ignore', 'pipe', 'pipe'] });
}

function spawnClient(stack, proxyAddr, clientId, role, extraArgs = []) {
  const timeoutMs = 15000;
  if (stack === 'LIGHTYEAR') {
    return spawn(path.join(BIN_DIR, 'wf-lightyear-client'), [`--server=${proxyAddr}`, `--client-id=${clientId}`, `--role=${role}`, `--timeout-ms=${timeoutMs}`, ...extraArgs], { stdio: ['ignore', 'pipe', 'pipe'] });
  }
  return spawn(GODOT_BIN, ['--path', GODOT_PROJECT, '--script', 'enet_client.gd', '--', `--server=${proxyAddr}`, `--role=${role}`, `--timeout-ms=${timeoutMs}`, ...extraArgs], { stdio: ['ignore', 'pipe', 'pipe'] });
}

function waitForReady(proc, eventName, label) {
  return new Promise((resolve, reject) => {
    let stdoutBuf = '';
    let stderrBuf = '';
    let settled = false;
    const timer = setTimeout(() => {
      if (!settled) {
        settled = true;
        reject(new Error(`${label}_timeout:${eventName}:err=${stderrBuf.slice(-300)}`));
      }
    }, 10000);
    proc.stdout.on('data', chunk => {
      stdoutBuf += chunk.toString('utf8');
      for (const line of stdoutBuf.split(/\r?\n/)) {
        const t = line.trim();
        if (t.startsWith('{') && t.includes(`"${eventName}"`)) {
          try {
            const obj = JSON.parse(t);
            if (obj.event === eventName && !settled) {
              settled = true;
              clearTimeout(timer);
              resolve(obj);
            }
          } catch { /* partial */ }
        }
      }
    });
    proc.stderr.on('data', chunk => { stderrBuf += chunk.toString('utf8'); });
    proc.on('exit', code => {
      if (!settled) {
        settled = true;
        clearTimeout(timer);
        reject(new Error(`${label}_exit:${code}:err=${stderrBuf.slice(-300)}`));
      }
    });
  });
}

function waitForExit(proc, initOut = '', initErr = '') {
  return new Promise(resolve => {
    let out = initOut;
    let err = initErr;
    if (proc.stdout) proc.stdout.on('data', c => { out += c.toString('utf8'); });
    if (proc.stderr) proc.stderr.on('data', c => { err += c.toString('utf8'); });
    const done = code => resolve({ code, stdout: out, stderr: err, json: parseLastJson(out) });
    if (proc.exitCode !== null) done(proc.exitCode);
    else proc.once('exit', done);
  });
}

async function runClient(stack, proxyAddr, clientId, role, extraArgs = []) {
  const proc = spawnClient(stack, proxyAddr, clientId, role, extraArgs);
  const res = await waitForExit(proc);
  if (!res.json) throw new Error(`client_no_json:${stack}/${role}:code=${res.code}:err=${res.stderr.slice(-300)}`);
  return res.json;
}

async function withStack(stack, fn) {
  const freePort = stack === 'NATIVE' ? await getFreeUdpPort() : 0;
  const srv = spawnServer(stack, 25000, freePort);
  let sOut = ''; let sErr = '';
  srv.stdout.on('data', c => { sOut += c.toString('utf8'); });
  srv.stderr.on('data', c => { sErr += c.toString('utf8'); });
  const sReady = await waitForReady(srv, 'server_ready', `${stack}-srv`);

  const proxy = spawn(path.join(BIN_DIR, 'wf-impairment-proxy'), [
    '--listen=127.0.0.1:0',
    `--target=${sReady.listen_addr}`,
    '--rtt-ms=100',
    '--jitter-ms=5',
    '--loss-pct=0',
    '--duration-ms=25000',
    '--seed=1464225074',
  ], { stdio: ['pipe', 'pipe', 'pipe'] });
  let pOut = ''; let pErr = '';
  proxy.stdout.on('data', c => { pOut += c.toString('utf8'); });
  proxy.stderr.on('data', c => { pErr += c.toString('utf8'); });
  const pReady = await waitForReady(proxy, 'proxy_ready', `${stack}-proxy`);

  let result;
  try {
    result = await fn(pReady.listen_addr);
  } finally {
    try { await runClient(stack, pReady.listen_addr, 999, 'shutdown'); } catch { /* ignore */ }
    await sleep(120);
    if (proxy.stdin && !proxy.stdin.destroyed) {
      proxy.stdin.write('STOP\n');
      proxy.stdin.end();
    }
  }
  const [srvExit, proxyExit] = await Promise.all([waitForExit(srv, sOut, sErr), waitForExit(proxy, pOut, pErr)]);
  return { result, server: srvExit.json, proxy: proxyExit.json };
}

async function runStackMatrix(stack) {
  const real2 = await withStack(stack, async addr => {
    const p1 = runClient(stack, addr, 101, 'p1_core');
    await sleep(120);
    const p2 = runClient(stack, addr, 102, 'p2_competitor');
    const [r1, r2] = await Promise.all([p1, p2]);
    const lats = [...(r1.ack_latencies_ms || []), ...(r2.ack_latencies_ms || [])];
    const pids = new Set([r1.pid, r2.pid]);
    return {
      evidence_class: 'real_os_client_processes',
      client_count: 2,
      distinct_os_pids: pids.size,
      pids: [...pids],
      ack_samples: lats.length,
      p50_ms: percentile(lats, 50),
      p95_ms: percentile(lats, 95),
      p99_ms: percentile(lats, 99),
      competing_race_valid: r1.take_accepted !== r2.take_accepted,
      owner_privacy_ok: r1.owner_secret_visible === true && r2.owner_secret_leaked === false,
    };
  });

  const real4 = await withStack(stack, async addr => {
    const p1 = runClient(stack, addr, 201, 'p1_core');
    await sleep(120);
    const p2 = runClient(stack, addr, 202, 'p2_competitor');
    const p3 = runClient(stack, addr, 203, 'p3_visitor');
    const p4 = runClient(stack, addr, 204, 'p4_observer');
    const [r1, r2, r3, r4] = await Promise.all([p1, p2, p3, p4]);
    const lats = [...(r1.ack_latencies_ms || []), ...(r2.ack_latencies_ms || []), ...(r3.ack_latencies_ms || []), ...(r4.ack_latencies_ms || [])];
    const pids = new Set([r1.pid, r2.pid, r3.pid, r4.pid]);
    return {
      evidence_class: 'real_os_client_processes',
      client_count: 4,
      distinct_os_pids: pids.size,
      pids: [...pids],
      ack_samples: lats.length,
      p50_ms: percentile(lats, 50),
      p95_ms: percentile(lats, 95),
      p99_ms: percentile(lats, 99),
      competing_race_valid: r1.take_accepted !== r2.take_accepted,
      unauthorized_accepted_total: r3.unauthorized_accepted || 0,
      owner_privacy_ok: r1.owner_secret_visible === true && r2.owner_secret_leaked === false && r3.owner_secret_leaked === false,
    };
  });

  const syn = await withStack(stack, async addr => {
    const syn16 = await runClient(stack, addr, 301, 'synthetic_scale', ['--scale-count=16']);
    const syn32 = await runClient(stack, addr, 302, 'synthetic_scale', ['--scale-count=32']);
    return {
      evidence_class: 'synthetic_sweep_not_real_os_clients',
      synthetic_16: syn16,
      synthetic_32: syn32,
    };
  });

  return {
    stack,
    real_os_client_runs: [
      { ...real2.result, server_pid: real2.server?.pid || null, proxy_total_bps: real2.proxy?.total_bps || 0 },
      { ...real4.result, server_pid: real4.server?.pid || null, proxy_total_bps: real4.proxy?.total_bps || 0 },
    ],
    synthetic_client_sweep: {
      ...syn.result,
      server_pid: syn.server?.pid || null,
      proxy_total_bps: syn.proxy?.total_bps || 0,
    },
  };
}

async function main() {
  const stacks = [];
  for (const s of ['LIGHTYEAR', 'NATIVE']) {
    stacks.push(await runStackMatrix(s));
  }
  const core = {
    schema_version: '1.0',
    case_id: 'POT-06',
    work_package: 'WP-501',
    slice_id: 'AP-501-01',
    timestamp_utc: new Date().toISOString(),
    real_and_synthetic_strictly_separated: true,
    impairment_profile: { rtt_ms: 100, jitter_ms: 5, loss_pct: 0 },
    stacks,
    external_spend_usd: 0,
  };
  const digest = createHash('sha256').update(JSON.stringify(core)).digest('hex');
  fs.writeFileSync(OUT_PATH, JSON.stringify({ ...core, report_digest_sha256: digest }, null, 2) + '\n');
  console.log(JSON.stringify({ status: 'PASS', out: OUT_PATH, stacks: stacks.map(s => s.stack), report_digest_sha256: digest }, null, 2));
}

main().catch(err => { console.error(err); process.exit(1); });
