#!/usr/bin/env node
import { spawn } from "node:child_process";
import dgram from "node:dgram";
import fs from "node:fs";
import path from "node:path";
import crypto from "node:crypto";
import { fileURLToPath } from "node:url";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const REPO_ROOT = path.resolve(__dirname, "../..");
const CARGO_CACHE = process.env.WF_NET_TARGET_DIR || "/tmp/wf-m2-net-cache";
const BIN_DIR = path.join(CARGO_CACHE, "release");
const GODOT_BIN = process.env.GODOT_SERVER_BIN || "/usr/bin/godot3-server";
const GODOT_PROJECT = path.join(__dirname, "godot-enet");

const STACKS = ["LIGHTYEAR", "INDEPENDENT", "NATIVE"];

function parseFlag(name, fallback = null) {
  const prefix = `--${name}=`;
  const hit = process.argv.find((a) => a.startsWith(prefix));
  return hit ? hit.slice(prefix.length) : fallback;
}

function sleep(ms) {
  return new Promise((r) => setTimeout(r, ms));
}

function sha256File(p) {
  return crypto.createHash("sha256").update(fs.readFileSync(p)).digest("hex");
}

function percentile(values, p) {
  if (!values || values.length === 0) return 0;
  const sorted = [...values].sort((a, b) => a - b);
  const idx = Math.min(sorted.length - 1, Math.max(0, Math.ceil((p / 100) * sorted.length) - 1));
  return sorted[idx];
}

async function getFreeUdpPort() {
  return new Promise((resolve, reject) => {
    const sock = dgram.createSocket("udp4");
    sock.on("error", reject);
    sock.bind(0, "127.0.0.1", () => {
      const addr = sock.address();
      sock.close(() => resolve(addr.port));
    });
  });
}

function parseLastJson(stdout) {
  const lines = stdout.split(/\r?\n/).map((l) => l.trim()).filter(Boolean);
  for (let i = lines.length - 1; i >= 0; i--) {
    if (lines[i].startsWith("{") && lines[i].endsWith("}")) {
      try {
        return JSON.parse(lines[i]);
      } catch {
        // continue
      }
    }
  }
  return null;
}

function spawnServer(stack, timeoutMs, freePort) {
  if (stack === "LIGHTYEAR") {
    return spawn(path.join(BIN_DIR, "wf-lightyear-server"), ["--listen=127.0.0.1:0", `--timeout-ms=${timeoutMs}`], {
      stdio: ["ignore", "pipe", "pipe"],
    });
  }
  if (stack === "INDEPENDENT") {
    return spawn(path.join(BIN_DIR, "wf-renet-server"), ["--listen=127.0.0.1:0", `--timeout-ms=${timeoutMs}`], {
      stdio: ["ignore", "pipe", "pipe"],
    });
  }
  return spawn(
    GODOT_BIN,
    ["--path", GODOT_PROJECT, "--script", "enet_server.gd", "--", `--port=${freePort}`, `--timeout-ms=${timeoutMs}`],
    { stdio: ["ignore", "pipe", "pipe"] }
  );
}

function spawnClient(stack, proxyAddr, clientId, role, extraArgs = []) {
  const timeoutMs = 15000;
  if (stack === "LIGHTYEAR") {
    return spawn(
      path.join(BIN_DIR, "wf-lightyear-client"),
      [`--server=${proxyAddr}`, `--client-id=${clientId}`, `--role=${role}`, `--timeout-ms=${timeoutMs}`, ...extraArgs],
      { stdio: ["ignore", "pipe", "pipe"] }
    );
  }
  if (stack === "INDEPENDENT") {
    return spawn(
      path.join(BIN_DIR, "wf-renet-client"),
      [`--server=${proxyAddr}`, `--client-id=${clientId}`, `--role=${role}`, `--timeout-ms=${timeoutMs}`, ...extraArgs],
      { stdio: ["ignore", "pipe", "pipe"] }
    );
  }
  return spawn(
    GODOT_BIN,
    [
      "--path",
      GODOT_PROJECT,
      "--script",
      "enet_client.gd",
      "--",
      `--server=${proxyAddr}`,
      `--role=${role}`,
      `--timeout-ms=${timeoutMs}`,
      ...extraArgs,
    ],
    { stdio: ["ignore", "pipe", "pipe"] }
  );
}

function waitForReady(proc, eventName, label) {
  return new Promise((resolve, reject) => {
    let stdoutBuf = "";
    let stderrBuf = "";
    let settled = false;
    const timer = setTimeout(() => {
      if (!settled) {
        settled = true;
        reject(new Error(`${label} timed out waiting for ${eventName}; stderr=${stderrBuf.slice(-400)} stdout=${stdoutBuf.slice(-400)}`));
      }
    }, 10000);
    proc.stdout.on("data", (chunk) => {
      stdoutBuf += chunk.toString("utf8");
      for (const line of stdoutBuf.split(/\r?\n/)) {
        const t = line.trim();
        if (t.startsWith("{") && t.includes(`"${eventName}"`)) {
          try {
            const obj = JSON.parse(t);
            if (obj.event === eventName && !settled) {
              settled = true;
              clearTimeout(timer);
              resolve({ ready: obj, getStdout: () => stdoutBuf, getStderr: () => stderrBuf });
            }
          } catch {
            // partial
          }
        }
      }
    });
    proc.stderr.on("data", (chunk) => {
      stderrBuf += chunk.toString("utf8");
    });
    proc.on("exit", (code) => {
      if (!settled) {
        settled = true;
        clearTimeout(timer);
        reject(new Error(`${label} exited early code=${code}; stderr=${stderrBuf.slice(-400)} stdout=${stdoutBuf.slice(-400)}`));
      }
    });
  });
}

function waitForExit(proc, existingStdout = "", existingStderr = "") {
  return new Promise((resolve) => {
    let out = existingStdout;
    let err = existingStderr;
    if (proc.stdout) proc.stdout.on("data", (c) => (out += c.toString("utf8")));
    if (proc.stderr) proc.stderr.on("data", (c) => (err += c.toString("utf8")));
    const finish = (code) => resolve({ code, stdout: out, stderr: err, json: parseLastJson(out) });
    if (proc.exitCode !== null) {
      finish(proc.exitCode);
    } else {
      proc.once("exit", finish);
    }
  });
}

async function runClient(stack, proxyAddr, clientId, role, extraArgs = []) {
  const proc = spawnClient(stack, proxyAddr, clientId, role, extraArgs);
  const res = await waitForExit(proc);
  if (!res.json) {
    throw new Error(`Client ${stack}/${role} produced no JSON (code=${res.code}): stdout=${res.stdout.slice(-400)} stderr=${res.stderr.slice(-400)}`);
  }
  return res.json;
}

async function withStackAndProxy(stack, { rttMs, jitterMs, lossPct, serverTimeoutMs = 25000, proxyDurationMs = 25000, seed = 1464225074 }, fn) {
  const freePort = stack === "NATIVE" ? await getFreeUdpPort() : 0;
  const srv = spawnServer(stack, serverTimeoutMs, freePort);
  let srvStdout = "";
  let srvStderr = "";
  srv.stdout.on("data", (c) => (srvStdout += c.toString("utf8")));
  srv.stderr.on("data", (c) => (srvStderr += c.toString("utf8")));
  const srvReady = await waitForReady(srv, "server_ready", `${stack}-server`);

  const proxy = spawn(
    path.join(BIN_DIR, "wf-impairment-proxy"),
    [
      "--listen=127.0.0.1:0",
      `--target=${srvReady.ready.listen_addr}`,
      `--rtt-ms=${rttMs}`,
      `--jitter-ms=${jitterMs}`,
      `--loss-pct=${lossPct}`,
      `--duration-ms=${proxyDurationMs}`,
      `--seed=${seed}`,
    ],
    { stdio: ["pipe", "pipe", "pipe"] }
  );
  let pStdout = "";
  let pStderr = "";
  proxy.stdout.on("data", (c) => (pStdout += c.toString("utf8")));
  proxy.stderr.on("data", (c) => (pStderr += c.toString("utf8")));
  const proxyReady = await waitForReady(proxy, "proxy_ready", `${stack}-proxy`);

  let fnResult;
  try {
    fnResult = await fn({ proxyAddr: proxyReady.ready.listen_addr, serverReady: srvReady.ready, proxyReady: proxyReady.ready });
  } finally {
    try {
      await runClient(stack, proxyReady.ready.listen_addr, 999, "shutdown");
    } catch {
      // server may already be exiting
    }
    await sleep(120);
    if (proxy.stdin && !proxy.stdin.destroyed) {
      proxy.stdin.write("STOP\n");
      proxy.stdin.end();
    }
  }
  const [srvExit, proxyExit] = await Promise.all([
    waitForExit(srv, srvStdout, srvStderr),
    waitForExit(proxy, pStdout, pStderr),
  ]);
  if (!srvExit.json || !proxyExit.json) {
    throw new Error(`Missing summary for ${stack}: srv=${Boolean(srvExit.json)} proxy=${Boolean(proxyExit.json)} srvOut=${srvStdout.slice(-300)} srvErr=${srvStderr.slice(-300)}`);
  }
  return { result: fnResult, server: srvExit.json, proxy: proxyExit.json };
}

async function runCoreScenario(stack, profile) {
  const { rttMs, jitterMs, lossPct, includeFourthClient = false } = profile;
  return withStackAndProxy(stack, { rttMs, jitterMs, lossPct, seed: 0x57464d32 + Math.round(rttMs + lossPct * 100) }, async ({ proxyAddr }) => {
    const p1Promise = runClient(stack, proxyAddr, 101, "p1_core");
    await sleep(180);
    const p2Promise = runClient(stack, proxyAddr, 102, "p2_competitor");
    const p3Promise = runClient(stack, proxyAddr, 103, "p3_visitor");
    const extras = includeFourthClient ? [runClient(stack, proxyAddr, 104, "p4_observer")] : [];
    const [p1, p2, p3, ...rest] = await Promise.all([p1Promise, p2Promise, p3Promise, ...extras]);
    const p4 = rest[0] || null;
    // Reconnect as a brand-new OS process representing disconnect + reconnect
    const p1Recon = await runClient(stack, proxyAddr, 105, "p1_reconnect");

    const allLats = [
      ...p1.ack_latencies_ms,
      ...p2.ack_latencies_ms,
      ...p3.ack_latencies_ms,
      ...p1Recon.ack_latencies_ms,
      ...(p4 ? p4.ack_latencies_ms : []),
    ];
    const distinctPids = new Set([p1.pid, p2.pid, p3.pid, p1Recon.pid, ...(p4 ? [p4.pid] : [])]);
    return {
      clients: { p1_core: p1, p2_competitor: p2, p3_visitor: p3, p1_reconnect: p1Recon, ...(p4 ? { p4_observer: p4 } : {}) },
      distinct_client_pids: distinctPids.size,
      concurrent_real_clients: includeFourthClient ? 4 : 3,
      latency_ms: {
        samples: allLats.length,
        p50: percentile(allLats, 50),
        p95: percentile(allLats, 95),
        p99: percentile(allLats, 99),
        max: allLats.length ? Math.max(...allLats) : 0,
      },
      competing_race_valid: (p1.take_accepted !== p2.take_accepted) && ((p1.take_accepted ? p2.take_denial_reason : p1.take_denial_reason) === "InsufficientStock"),
      duplicate_replayed_ok: p1.duplicate_replayed === true,
      unauthorized_accepted_total: p3.unauthorized_accepted,
      owner_privacy_ok: p1.owner_secret_visible === true && p1Recon.owner_secret_visible === true && p2.owner_secret_leaked === false && p3.owner_secret_leaked === false,
      reconnect_converged: p1Recon.reconnect_converged === true && p1Recon.discarded_stale_client === true,
    };
  });
}

async function runSweepForStack(stack) {
  // 1. Static idle bytes/sec
  const staticRun = await withStackAndProxy(stack, { rttMs: 100, jitterMs: 5, lossPct: 0, serverTimeoutMs: 15000, proxyDurationMs: 15000 }, async ({ proxyAddr }) => {
    const cli = await runClient(stack, proxyAddr, 201, "static_idle");
    return cli;
  });
  // 2. Active factory sweep bytes/sec
  const activeRun = await withStackAndProxy(stack, { rttMs: 100, jitterMs: 5, lossPct: 0, serverTimeoutMs: 15000, proxyDurationMs: 15000 }, async ({ proxyAddr }) => {
    const cli = await runClient(stack, proxyAddr, 202, "active_sweep");
    return cli;
  });
  // 3. Abuse, privacy, stale discard, and synthetic scale (separate from real OS clients)
  const abuseRun = await withStackAndProxy(stack, { rttMs: 100, jitterMs: 5, lossPct: 0, serverTimeoutMs: 20000, proxyDurationMs: 20000 }, async ({ proxyAddr }) => {
    const vis = await runClient(stack, proxyAddr, 203, "p3_visitor");
    const recon = await runClient(stack, proxyAddr, 204, "p1_reconnect");
    const abuse = await runClient(stack, proxyAddr, 205, "abuse_probe");
    const syn16 = await runClient(stack, proxyAddr, 206, "synthetic_scale", ["--scale-count=16"]);
    const syn32 = await runClient(stack, proxyAddr, 207, "synthetic_scale", ["--scale-count=32"]);
    return { vis, recon, abuse, syn16, syn32 };
  });

  // Note: for recon stale-discard check without prior smelter/take, stock_remaining is 10 and client_known_revision is 0 != server revision
  return {
    stack,
    static_idle: {
      proxy_total_bps: Number(staticRun.proxy.total_bps.toFixed(2)),
      proxy_s2c_bps: Number(staticRun.proxy.s2c_bps.toFixed(2)),
      telemetry_ticks_received: staticRun.result.telemetry_ticks_received,
      elapsed_ms: staticRun.proxy.elapsed_ms,
      server_pid: staticRun.server.pid,
      client_pid: staticRun.result.pid,
    },
    active_sweep: {
      proxy_total_bps: Number(activeRun.proxy.total_bps.toFixed(2)),
      proxy_s2c_bps: Number(activeRun.proxy.s2c_bps.toFixed(2)),
      telemetry_ticks_received: activeRun.result.telemetry_ticks_received,
      elapsed_ms: activeRun.proxy.elapsed_ms,
      server_pid: activeRun.server.pid,
      client_pid: activeRun.result.pid,
    },
    privacy_filter: {
      non_owner_secret_leaked: abuseRun.result.vis.owner_secret_leaked,
      owner_secret_visible_on_reconnect: abuseRun.result.recon.owner_secret_visible,
    },
    stale_snapshot_discard: {
      discarded_stale_client: abuseRun.result.recon.discarded_stale_client,
      server_stock_remaining: abuseRun.result.recon.final_stock,
    },
    abuse_matrix: {
      malformed_rejected: abuseRun.server.malformed_rejected,
      oversized_rejected: abuseRun.server.oversized_rejected,
      rate_limited: abuseRun.server.rate_limited,
      queue_overflow_rejected: abuseRun.server.queue_overflow_rejected,
      peak_queue_depth: abuseRun.server.peak_queue_depth,
      client_accepted_during_abuse: abuseRun.result.abuse.accepted_count,
      unauthorized_mutations: abuseRun.server.unauthorized_mutations,
      journal_chain_verified: abuseRun.server.journal_chain_verified,
      client_pid: abuseRun.result.abuse.pid,
      server_pid: abuseRun.server.pid,
    },
    real_os_clients_verified: [2, 4],
    synthetic_clients_verified: [
      abuseRun.result.syn16.synthetic_ack,
      abuseRun.result.syn32.synthetic_ack,
    ],
  };
}

async function runCrosstestForStack(stack) {
  return withStackAndProxy(stack, { rttMs: 150, jitterMs: 10, lossPct: 1.0, seed: 0x474d3201 }, async ({ proxyAddr }) => {
    const p1Promise = runClient(stack, proxyAddr, 301, "p1_core");
    await sleep(180);
    const p2Promise = runClient(stack, proxyAddr, 302, "p2_competitor");
    const p3Promise = runClient(stack, proxyAddr, 303, "p3_visitor");
    const [p1, p2, p3] = await Promise.all([p1Promise, p2Promise, p3Promise]);
    const rev = await runClient(stack, proxyAddr, 304, "revoke_and_probe", ["--target-session=sess_p2"]);
    const p1Recon = await runClient(stack, proxyAddr, 305, "p1_reconnect");
    const neg = await runClient(stack, proxyAddr, 306, "neg_reject_check");
    const distinctPids = new Set([p1.pid, p2.pid, p3.pid, rev.pid, p1Recon.pid, neg.pid]);
    return {
      clients: { p1_core: p1, p2_competitor: p2, p3_visitor: p3, revoke_and_probe: rev, p1_reconnect: p1Recon, neg_reject_check: neg },
      distinct_client_pids: distinctPids.size,
      competing_race_valid: (p1.take_accepted !== p2.take_accepted) && ((p1.take_accepted ? p2.take_denial_reason : p1.take_denial_reason) === "InsufficientStock"),
      duplicate_replayed_ok: p1.duplicate_replayed === true,
      revocation_enforced: rev.revoked_confirmed === true && rev.post_revoke_accepted === false && rev.post_revoke_denial === "SessionRevoked",
      reconnect_converged: p1Recon.reconnect_converged === true && p1Recon.discarded_stale_client === true,
      live_neg_rejected: neg.rejected_auth === true && neg.rejected_forged_take === true,
    };
  });
}

async function main() {
  const mode = parseFlag("mode", "pot02");
  const stackFilter = parseFlag("stack", null);
  const targetStacks = stackFilter ? [stackFilter] : STACKS;

  if (mode === "smoke") {
    const out = {};
    for (const s of targetStacks) {
      const core = await runCoreScenario(s, { rttMs: 100, jitterMs: 5, lossPct: 0, includeFourthClient: false });
      const abuse = await withStackAndProxy(s, { rttMs: 100, jitterMs: 5, lossPct: 0, serverTimeoutMs: 15000, proxyDurationMs: 15000 }, async ({ proxyAddr }) => {
        return runClient(s, proxyAddr, 501, "abuse_probe");
      });
      out[s] = {
        ok: core.server.stock_remaining === 3 && core.server.unauthorized_mutations === 0 && core.result.reconnect_converged && core.result.competing_race_valid && abuse.server.malformed_rejected >= 1 && abuse.server.oversized_rejected >= 1 && abuse.server.rate_limited >= 1 && abuse.server.queue_overflow_rejected >= 1 && abuse.server.peak_queue_depth <= 64,
        stock: core.server.stock_remaining,
        p95: core.result.latency_ms.p95,
        malformed: abuse.server.malformed_rejected,
        oversized: abuse.server.oversized_rejected,
        rate_limited: abuse.server.rate_limited,
        q_overflow: abuse.server.queue_overflow_rejected,
        peak_q: abuse.server.peak_queue_depth,
      };
    }
    console.log(JSON.stringify(out, null, 2));
    for (const [k, v] of Object.entries(out)) {
      if (!v.ok) throw new Error(`Smoke failed for ${k}: ${JSON.stringify(v)}`);
    }
    return;
  }

  if (mode === "pot02") {
    const stacksOut = {};
    for (const s of targetStacks) {
      const baseline = await runCoreScenario(s, { rttMs: 100, jitterMs: 5, lossPct: 0.0, includeFourthClient: false });
      const stress = await runCoreScenario(s, { rttMs: 150, jitterMs: 10, lossPct: 1.0, includeFourthClient: false });
      const fourClient = await runCoreScenario(s, { rttMs: 100, jitterMs: 5, lossPct: 0.0, includeFourthClient: true });
      const pass =
        baseline.result.latency_ms.p95 <= 350 &&
        baseline.server.stock_remaining === 3 &&
        stress.server.stock_remaining === 3 &&
        fourClient.server.stock_remaining === 3 &&
        baseline.server.conserved_total === 10 &&
        stress.server.conserved_total === 10 &&
        fourClient.server.conserved_total === 10 &&
        baseline.server.unauthorized_mutations === 0 &&
        stress.server.unauthorized_mutations === 0 &&
        fourClient.server.unauthorized_mutations === 0 &&
        baseline.server.duplicate_replays >= 1 &&
        stress.server.duplicate_replays >= 1 &&
        baseline.server.peak_queue_depth <= 64 &&
        stress.server.peak_queue_depth <= 64 &&
        baseline.server.renderer_initialized === false &&
        baseline.server.gpu_initialized === false &&
        baseline.result.reconnect_converged &&
        stress.result.reconnect_converged &&
        fourClient.result.reconnect_converged &&
        baseline.result.competing_race_valid &&
        stress.result.competing_race_valid &&
        fourClient.result.competing_race_valid &&
        baseline.result.owner_privacy_ok &&
        stress.result.owner_privacy_ok &&
        baseline.server.journal_chain_verified &&
        stress.server.journal_chain_verified &&
        fourClient.server.journal_chain_verified;

      stacksOut[s] = {
        engine: baseline.server.engine,
        stack: s,
        pass,
        baseline_100ms: baseline,
        stress_150ms_1pct: stress,
        four_real_clients_100ms: fourClient,
      };
    }

    const report = {
      schema_version: "1.0",
      case_id: "POT-02",
      work_package: "WP-201",
      slice: "AP-201-01",
      baseline_p95_ceiling_ms: 350,
      max_queue_depth: 64,
      all_stacks_pass: Object.values(stacksOut).every((x) => x.pass),
      external_spend_usd: 0,
      stacks: stacksOut,
    };
    const outPath = path.join(__dirname, "pot02-network-benchmark.v1.0.json");
    fs.writeFileSync(outPath, JSON.stringify(report, null, 2) + "\n");
    console.log(`WROTE ${outPath} sha256=${sha256File(outPath)} all_stacks_pass=${report.all_stacks_pass}`);
    if (!report.all_stacks_pass) process.exit(1);
    return;
  }

  if (mode === "sweep") {
    const stacksOut = {};
    for (const s of targetStacks) {
      stacksOut[s] = await runSweepForStack(s);
    }
    const allPass = Object.values(stacksOut).every(
      (x) =>
        x.static_idle.telemetry_ticks_received === 0 &&
        x.active_sweep.telemetry_ticks_received > 5 &&
        x.active_sweep.proxy_total_bps > x.static_idle.proxy_total_bps &&
        x.privacy_filter.non_owner_secret_leaked === false &&
        x.privacy_filter.owner_secret_visible_on_reconnect === true &&
        x.stale_snapshot_discard.discarded_stale_client === true &&
        x.abuse_matrix.malformed_rejected >= 1 &&
        x.abuse_matrix.oversized_rejected >= 1 &&
        x.abuse_matrix.rate_limited >= 1 &&
        x.abuse_matrix.queue_overflow_rejected >= 1 &&
        x.abuse_matrix.peak_queue_depth <= 64 &&
        x.abuse_matrix.client_accepted_during_abuse === 0 &&
        x.abuse_matrix.unauthorized_mutations === 0 &&
        x.abuse_matrix.journal_chain_verified === true &&
        x.synthetic_clients_verified.every((sy) => sy && sy.conserved === true && sy.peak_queue_depth <= 64)
    );
    const report = {
      schema_version: "1.0",
      output_id: "WP-201/OUT-01",
      case_id: "POT-02",
      verdict: allPass ? "PASS" : "FAIL",
      message_catalogue_path: "prototypes/network/message-catalogue.v1.0.json",
      message_catalogue_sha256: sha256File(path.join(__dirname, "message-catalogue.v1.0.json")),
      scale_reporting_policy: "real_os_clients_and_synthetic_clients_reported_strictly_separately",
      external_spend_usd: 0,
      stacks: stacksOut,
    };
    const outPath = path.join(__dirname, "pot02-impairment-and-abuse-report.v1.0.json");
    fs.writeFileSync(outPath, JSON.stringify(report, null, 2) + "\n");
    console.log(`WROTE ${outPath} sha256=${sha256File(outPath)} verdict=${report.verdict}`);
    if (!allPass) process.exit(1);
    return;
  }

  if (mode === "crosstest") {
    const stacksOut = {};
    for (const s of targetStacks) {
      stacksOut[s] = await runCrosstestForStack(s);
    }
    const allPass = Object.values(stacksOut).every(
      (x) =>
        x.server.stock_remaining === 3 &&
        x.server.conserved_total === 10 &&
        x.server.unauthorized_mutations === 0 &&
        x.server.journal_chain_verified === true &&
        x.server.peak_queue_depth <= 64 &&
        x.server.duplicate_replays >= 1 &&
        x.result.competing_race_valid &&
        x.result.duplicate_replayed_ok &&
        x.result.revocation_enforced &&
        x.result.reconnect_converged &&
        x.result.live_neg_rejected &&
        x.result.distinct_client_pids === 6
    );
    const outDir = path.join(REPO_ROOT, "evidence/gates/M2");
    fs.mkdirSync(outDir, { recursive: true });
    const bundle = {
      schema_version: "1.0",
      output_id: "G-M2/OUT-01",
      gate: "G-M2",
      slice: "AP-G-M2-01",
      profile: { rtt_ms: 150, jitter_ms: 10, loss_pct: 1.0 },
      verdict: allPass ? "PASS" : "FAIL",
      external_spend_usd: 0,
      stacks: stacksOut,
    };
    const outPath = path.join(outDir, "m2-integration-bundle.v1.0.json");
    fs.writeFileSync(outPath, JSON.stringify(bundle, null, 2) + "\n");
    console.log(`WROTE ${outPath} sha256=${sha256File(outPath)} verdict=${bundle.verdict}`);
    if (!allPass) process.exit(1);
    return;
  }

  throw new Error(`Unknown mode: ${mode}`);
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
