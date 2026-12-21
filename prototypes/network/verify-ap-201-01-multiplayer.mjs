#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M2 (WP-201) Slice 1 Verifier (`AP-201-01-A` / `AP-201-01-B`)
 * Validates ACCEPT:G-M1 + ACCEPT:WP-202 ancestry, zero render deps in cargo tree,
 * pot02-network-benchmark.v1.0.json invariants across LIGHTYEAR/INDEPENDENT/NATIVE,
 * executes live neg_reject_check probes through wf-impairment-proxy on all 3 stacks,
 * checks unselected decisions / hygiene / $0 spend, enforces read-only receipt parity,
 * and validates 8/8 real negative controls.
 */
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import dgram from 'node:dgram';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const GM1_SHA = '507c52b586fc4970ff10209af9235198f9ea154c';
const WP202_SHA = '231a3198ef2502590e4e446a8339848980c28b25';
const GM1_ACC = 'evidence/gates/M1/g-m1-completion-acceptance.v1.0.json';
const WP202_ACC = 'prototypes/authority/wp-202-completion-acceptance.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';
const BENCH_REL = 'prototypes/network/pot02-network-benchmark.v1.0.json';
const OUT_REL = 'prototypes/network/ap-201-01-multiplayer-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const INPUT_FILES = [
  'prototypes/network/Cargo.toml',
  'prototypes/network/Cargo.lock',
  'prototypes/network/common/Cargo.toml',
  'prototypes/network/common/src/lib.rs',
  'prototypes/network/impairment-proxy/Cargo.toml',
  'prototypes/network/impairment-proxy/src/main.rs',
  'prototypes/network/lightyear-stack/Cargo.toml',
  'prototypes/network/lightyear-stack/src/lib.rs',
  'prototypes/network/lightyear-stack/src/bin/server.rs',
  'prototypes/network/lightyear-stack/src/bin/client.rs',
  'prototypes/network/renet-stack/Cargo.toml',
  'prototypes/network/renet-stack/src/bin/server.rs',
  'prototypes/network/renet-stack/src/bin/client.rs',
  'prototypes/network/godot-enet/project.godot',
  'prototypes/network/godot-enet/enet_server.gd',
  'prototypes/network/godot-enet/enet_client.gd',
  'prototypes/network/run-pot02-sweep.mjs',
  BENCH_REL,
];

const STACKS = ['LIGHTYEAR', 'INDEPENDENT', 'NATIVE'];
const FORBIDDEN_CRATES = ['wgpu', 'winit', 'bevy_render', 'bevy_pbr', 'ash', 'vulkan', 'x11', 'wayland'];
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

function cargoEnv() {
  return {
    PATH: '/opt/nvm/current/bin:/opt/pyenv/shims:/opt/pyenv/bin:/opt/cargo/bin:/usr/local/bin:/usr/bin:/bin',
    RUSTUP_HOME: '/opt/rustup',
    CARGO_HOME: '/opt/cargo',
    CARGO_TARGET_DIR: CARGO_CACHE,
    CARGO_NET_OFFLINE: 'true',
    RUSTFLAGS: '-D warnings',
    LC_ALL: 'C',
    LANG: 'C',
  };
}

function ensureBinariesBuilt() {
  const needed = ['wf-lightyear-server', 'wf-lightyear-client', 'wf-renet-server', 'wf-renet-client', 'wf-impairment-proxy'];
  const missing = needed.some(b => !fs.existsSync(path.join(BIN_DIR, b)));
  if (missing) {
    const res = spawnSync(
      '/opt/cargo/bin/cargo',
      ['build', '--release', '--offline', '--locked', '--manifest-path', 'prototypes/network/Cargo.toml'],
      { cwd: ROOT, env: cargoEnv(), encoding: 'utf8', timeout: 450000 },
    );
    if (res.status !== 0) {
      throw new Error(`cargo_build_failed:${(res.stderr || res.stdout).slice(-600)}`);
    }
  }
}

function checkCargoTreeZeroRenderDeps() {
  const treeRes = spawnSync(
    '/opt/cargo/bin/cargo',
    ['tree', '--offline', '--locked', '--manifest-path', 'prototypes/network/Cargo.toml', '-p', 'wf-lightyear-stack', '-p', 'wf-renet-stack'],
    { cwd: ROOT, env: cargoEnv(), encoding: 'utf8', timeout: 60000 },
  );
  if (treeRes.status !== 0) {
    throw new Error(`cargo_tree_failed:${(treeRes.stderr || treeRes.stdout).slice(-400)}`);
  }
  return FORBIDDEN_CRATES.filter(c => new RegExp(`\\b${c}\\b`, 'i').test(treeRes.stdout));
}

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

async function runLiveNegProbe(stack) {
  const freePort = stack === 'NATIVE' ? await getFreeUdpPort() : 0;
  const srv = stack === 'LIGHTYEAR'
    ? spawn(path.join(BIN_DIR, 'wf-lightyear-server'), ['--listen=127.0.0.1:0', '--timeout-ms=10000'], { stdio: ['ignore', 'pipe', 'pipe'] })
    : stack === 'INDEPENDENT'
      ? spawn(path.join(BIN_DIR, 'wf-renet-server'), ['--listen=127.0.0.1:0', '--timeout-ms=10000'], { stdio: ['ignore', 'pipe', 'pipe'] })
      : spawn(GODOT_BIN, ['--path', GODOT_PROJECT, '--script', 'enet_server.gd', '--', `--port=${freePort}`, '--timeout-ms=10000'], { stdio: ['ignore', 'pipe', 'pipe'] });
  const srvOut = waitExit(srv);
  const ready = await waitForReady(srv, 'server_ready');

  const proxy = spawn(
    path.join(BIN_DIR, 'wf-impairment-proxy'),
    ['--listen=127.0.0.1:0', `--target=${ready.listen_addr}`, '--rtt-ms=100', '--jitter-ms=5', '--loss-pct=0', '--duration-ms=10000', '--seed=9911'],
    { stdio: ['pipe', 'pipe', 'pipe'] },
  );
  const pOut = waitExit(proxy);
  const pReady = await waitForReady(proxy, 'proxy_ready');

  const spawnCli = role => (stack === 'LIGHTYEAR'
    ? spawn(path.join(BIN_DIR, 'wf-lightyear-client'), [`--server=${pReady.listen_addr}`, '--client-id=801', `--role=${role}`, '--timeout-ms=10000'], { stdio: ['ignore', 'pipe', 'pipe'] })
    : stack === 'INDEPENDENT'
      ? spawn(path.join(BIN_DIR, 'wf-renet-client'), [`--server=${pReady.listen_addr}`, '--client-id=801', `--role=${role}`, '--timeout-ms=10000'], { stdio: ['ignore', 'pipe', 'pipe'] })
      : spawn(GODOT_BIN, ['--path', GODOT_PROJECT, '--script', 'enet_client.gd', '--', `--server=${pReady.listen_addr}`, `--role=${role}`, '--timeout-ms=10000'], { stdio: ['ignore', 'pipe', 'pipe'] }));

  const neg = await waitExit(spawnCli('neg_reject_check'));
  await waitExit(spawnCli('shutdown'));
  await new Promise(r => setTimeout(r, 100));
  if (proxy.stdin && !proxy.stdin.destroyed) { proxy.stdin.write('STOP\n'); proxy.stdin.end(); }
  const [sRes, pRes] = await Promise.all([srvOut, pOut]);
  return {
    stack,
    rejected_auth: Boolean(neg.json?.rejected_auth),
    rejected_forged_take: Boolean(neg.json?.rejected_forged_take),
    unauthorized_mutations: sRes.json?.unauthorized_mutations ?? -1,
    proxy_packets: (pRes.json?.c2s_packets ?? 0) + (pRes.json?.s2c_packets ?? 0),
  };
}

function assertAp20101(ctx) {
  const { gm1Acc, wp202Acc, decDoc, bench, env, foundForbiddenDeps, hygiene, liveNeg } = ctx;
  if (env.branch !== 'main') throw new Error(`wrong_branch:${env.branch}`);
  if (!env.is_gm1_ancestor_head || !env.is_gm1_ancestor_remote) throw new Error('missing_gm1_ancestry');
  if (!env.is_wp202_ancestor_head || !env.is_wp202_ancestor_remote) throw new Error('missing_wp202_ancestry');
  if (gm1Acc?.accept_g_m1?.status !== 'accepted') throw new Error('gm1_not_accepted');
  if (wp202Acc?.accept_wp_202?.status !== 'accepted') throw new Error('wp202_not_accepted');
  if (foundForbiddenDeps.length > 0) throw new Error(`forbidden_render_deps:${foundForbiddenDeps.join(',')}`);
  if (hygiene.symlinks.length > 0) throw new Error(`symlinks_present:${hygiene.symlinks.join(',')}`);
  if (hygiene.targetDirs.length > 0) throw new Error(`repo_target_dirs:${hygiene.targetDirs.join(',')}`);

  for (const id of ['D-01', 'D-02', 'D-20', 'D-21', 'D-37', 'D-39']) {
    const d = decDoc.decisions.find(x => x.id === id);
    if (!d || d.value_accepted !== false || d.selection?.value !== null) {
      throw new Error(`premature_decision_lock:${id}`);
    }
  }
  if (bench.external_spend_usd !== 0) throw new Error('nonzero_external_spend');
  if (bench.baseline_p95_ceiling_ms !== 350) throw new Error('tampered_baseline_ceiling');
  if (bench.all_stacks_pass !== true) throw new Error('benchmark_not_passing');

  for (const s of STACKS) {
    const st = bench.stacks?.[s];
    if (!st || st.pass !== true) throw new Error(`stack_not_pass:${s}`);
    const base = st.baseline_100ms;
    const stress = st.stress_150ms_1pct;
    const four = st.four_real_clients_100ms;
    if (!base || !stress || !four) throw new Error(`missing_profile:${s}`);
    if (base.result.latency_ms.p95 > 350) throw new Error(`baseline_p95_exceeded:${s}:${base.result.latency_ms.p95}`);
    if (base.result.distinct_client_pids < 4 || stress.result.distinct_client_pids < 4 || four.result.distinct_client_pids < 5) {
      throw new Error(`non_independent_client_pids:${s}`);
    }
    for (const run of [base, stress, four]) {
      if (run.server.stock_remaining !== 3) throw new Error(`stock_mismatch:${s}`);
      if (run.server.conserved_total !== 10) throw new Error(`conservation_broken:${s}`);
      if (run.server.unauthorized_mutations !== 0) throw new Error(`unauthorized_mutation:${s}`);
      if (run.server.duplicate_replays < 1) throw new Error(`duplicate_replay_missing:${s}`);
      if (run.server.peak_queue_depth > 64) throw new Error(`queue_overflow:${s}`);
      if (run.server.renderer_initialized !== false || run.server.gpu_initialized !== false) throw new Error(`renderer_leaked:${s}`);
      if (run.server.journal_chain_verified !== true) throw new Error(`journal_broken:${s}`);
      if (run.result.reconnect_converged !== true) throw new Error(`reconnect_not_converged:${s}`);
      if (run.result.competing_race_valid !== true) throw new Error(`competing_race_invalid:${s}`);
      if (run.result.owner_privacy_ok !== true) throw new Error(`owner_privacy_failed:${s}`);
    }
    const ln = liveNeg[s];
    if (!ln || !ln.rejected_auth || !ln.rejected_forged_take || ln.unauthorized_mutations !== 0 || ln.proxy_packets <= 0) {
      throw new Error(`live_neg_probe_failed:${s}`);
    }
  }
}

async function main() {
  const write = process.argv.includes('--write');
  const revArg = process.argv.find(a => a.startsWith('--reviewer='));
  const reviewer = revArg ? revArg.slice('--reviewer='.length) : null;

  ensureBinariesBuilt();
  const foundForbiddenDeps = checkCargoTreeZeroRenderDeps();
  const hygiene = scanRepoHygiene();
  const gm1Acc = readJson(GM1_ACC);
  const wp202Acc = readJson(WP202_ACC);
  const decDoc = readJson(DECISIONS_PATH);
  const bench = readJson(BENCH_REL);

  const branch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const isAnc = (a, b) => spawnSync('git', ['merge-base', '--is-ancestor', a, b], { cwd: ROOT }).status === 0;
  const env = {
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    is_gm1_ancestor_head: isAnc(GM1_SHA, 'HEAD'),
    is_gm1_ancestor_remote: isAnc(GM1_SHA, 'origin/main'),
    is_wp202_ancestor_head: isAnc(WP202_SHA, 'HEAD'),
    is_wp202_ancestor_remote: isAnc(WP202_SHA, 'origin/main'),
  };

  const liveNeg = {};
  for (const s of STACKS) {
    liveNeg[s] = await runLiveNegProbe(s);
  }

  const ctx = { gm1Acc, wp202Acc, decDoc, bench, env, foundForbiddenDeps, hygiene, liveNeg };
  assertAp20101(ctx);

  const existing = readJsonIf(OUT_REL);
  const execBaseline = write ? (existing?.execution_baseline || headSha) : (existing?.execution_baseline || headSha);
  const finalReviewer = reviewer || existing?.independent_review?.reviewer_conversation_id || null;

  const inputHashes = {};
  for (const rel of INPUT_FILES) inputHashes[rel] = sha256File(rel);

  const payload = {
    schema_version: '1.0',
    work_package: 'WP-201',
    slice_id: 'AP-201-01',
    work_id: 'AP-201-01-A',
    review_id: 'AP-201-01-B',
    integration_id: 'AP-201-01-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['prototypes/network/'],
    review_write_set: ['evidence/architecture-planning/AP-201-01/'],
    execution_baseline: execBaseline,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: execBaseline,
      adapter_path: 'prototypes/network/verify-ap-201-01-multiplayer.mjs',
      tool_version: process.version,
      argv: ['node', 'prototypes/network/verify-ap-201-01-multiplayer.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 480000,
      input_hashes: inputHashes,
      expected_positive: 'LIGHTYEAR (0.31.0), INDEPENDENT (renet 2.0.1), and NATIVE (Godot 3.5.2 ENet) pass multi-process POT-02 baseline 100ms (p95<=350ms), stress 150ms/1% loss, 4-real-client concurrency, competing 7+7 race (stock 3), duplicate replay, reconnect convergence, and zero render deps',
      expected_negative: 'Baseline p95>350ms, non-independent PIDs, unauthorized mutation, missing WP-202 acceptance, render deps, forged token acceptance, or premature decision locks fail',
    },
    stack_summary: Object.fromEntries(STACKS.map(s => [s, {
      engine: bench.stacks[s].engine,
      pass: bench.stacks[s].pass,
      baseline_p95_ms_ceiling_met: bench.stacks[s].baseline_100ms.result.latency_ms.p95 <= 350,
      stock_remaining: bench.stacks[s].baseline_100ms.server.stock_remaining,
      conserved_total: bench.stacks[s].baseline_100ms.server.conserved_total,
      unauthorized_mutations: bench.stacks[s].baseline_100ms.server.unauthorized_mutations,
      live_neg_rejected_auth: liveNeg[s].rejected_auth,
      live_neg_rejected_forged_take: liveNeg[s].rejected_forged_take,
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
      review_id: 'AP-201-01-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  } else if (existing && JSON.stringify(existing) !== JSON.stringify(payload)) {
    throw new Error('stale_on_disk_ap_201_01_multiplayer_receipt_rerun_with_write');
  }

  const clone = x => JSON.parse(JSON.stringify(x));
  const negCases = [
    ['live_forged_auth_rejection_required', c => { c.liveNeg.LIGHTYEAR.rejected_auth = false; }],
    ['live_forged_token_take_rejection_required', c => { c.liveNeg.INDEPENDENT.rejected_forged_take = false; }],
    ['baseline_p95_over_350ms_rejected', c => { c.bench.stacks.LIGHTYEAR.baseline_100ms.result.latency_ms.p95 = 351; }],
    ['non_independent_single_pid_rejected', c => { c.bench.stacks.NATIVE.baseline_100ms.result.distinct_client_pids = 1; }],
    ['unauthorized_mutation_rejected', c => { c.bench.stacks.LIGHTYEAR.stress_150ms_1pct.server.unauthorized_mutations = 1; }],
    ['missing_wp202_ancestry_rejected', c => { c.env.is_wp202_ancestor_head = false; }],
    ['forbidden_render_dep_rejected', c => { c.foundForbiddenDeps.push('wgpu'); }],
    ['premature_d02_lock_rejected', c => { c.decDoc.decisions.find(d => d.id === 'D-02').value_accepted = true; }],
  ];
  const negatives = negCases.map(([id, mut]) => {
    const copy = clone(ctx);
    mut(copy);
    let detected = false;
    let reason = null;
    try { assertAp20101(copy); } catch (e) { detected = true; reason = e.message; }
    return { id, detected, reason };
  });
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-201-01-multiplayer.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: (write ? payload : (existing || payload)).status,
    git_check: { branch, head_sha: headSha, remote_head_sha: remoteSha, ancestry_verified: env.is_gm1_ancestor_head && env.is_wp202_ancestor_head },
    zero_render_deps: foundForbiddenDeps.length === 0,
    live_neg_probes: liveNeg,
    negative_controls: { total: negatives.length, detected: negatives.filter(n => n.detected).length, cases: negatives },
  }, null, 2));
  if (!allOk) process.exitCode = 1;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch(err => { console.error(err); process.exit(1); });
}
