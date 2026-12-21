#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M2 Gate (G-M2) Slice 1 Verifier (`AP-G-M2-01-A` / `AP-G-M2-01-B`)
 * Validates ACCEPT:G-M1, ACCEPT:WP-202, ACCEPT:WP-201, all 4 M2 slice receipts via validateSliceReceipt
 * (incl. POT-02 PASS), verifies m2-integration-bundle.v1.0.json (G-M2/OUT-01) with independent PID
 * recomputation across clients + server + proxy, executes live revoke_and_probe + neg_reject_check
 * under 150ms/1% loss across all 3 stacks, enforces hygiene & unselected decisions, strict read-only
 * parity, and 8/8 real negative controls.
 */
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import dgram from 'node:dgram';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const GM1_SHA = '507c52b586fc4970ff10209af9235198f9ea154c';
const WP202_SHA = '231a3198ef2502590e4e446a8339848980c28b25';
const WP201_SHA = 'f35eda5f34dc416fdde95e8045cefb9f2b6ffe5f';

const GM1_ACC = 'evidence/gates/M1/g-m1-completion-acceptance.v1.0.json';
const WP202_ACC = 'prototypes/authority/wp-202-completion-acceptance.v1.0.json';
const WP201_ACC = 'prototypes/network/wp-201-completion-acceptance.v1.0.json';
const SLICE_RECEIPTS = [
  { id: 'AP-202-01', rel: 'prototypes/authority/ap-202-01-envelope-receipt.v1.0.json', cases: [] },
  { id: 'AP-202-02', rel: 'prototypes/authority/ap-202-02-transactions-receipt.v1.0.json', cases: [] },
  { id: 'AP-201-01', rel: 'prototypes/network/ap-201-01-multiplayer-receipt.v1.0.json', cases: [] },
  { id: 'AP-201-02', rel: 'prototypes/network/ap-201-02-sweep-receipt.v1.0.json', cases: ['POT-02'] },
];
const BUNDLE_REL = 'evidence/gates/M2/m2-integration-bundle.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';
const OUT_REL = 'evidence/gates/M2/ap-g-m2-01-integration-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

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

async function runLiveCrossTest(stack) {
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
    ['--listen=127.0.0.1:0', `--target=${ready.listen_addr}`, '--rtt-ms=150', '--jitter-ms=10', '--loss-pct=1.0', '--duration-ms=15000', '--seed=7721'],
    { stdio: ['pipe', 'pipe', 'pipe'] },
  );
  const pOut = waitExit(proxy);
  const pReady = await waitForReady(proxy, 'proxy_ready');

  const spawnCli = (role, cid, extra = []) => (stack === 'LIGHTYEAR'
    ? spawn(path.join(BIN_DIR, 'wf-lightyear-client'), [`--server=${pReady.listen_addr}`, `--client-id=${cid}`, `--role=${role}`, '--timeout-ms=12000', ...extra], { stdio: ['ignore', 'pipe', 'pipe'] })
    : stack === 'INDEPENDENT'
      ? spawn(path.join(BIN_DIR, 'wf-renet-client'), [`--server=${pReady.listen_addr}`, `--client-id=${cid}`, `--role=${role}`, '--timeout-ms=12000', ...extra], { stdio: ['ignore', 'pipe', 'pipe'] })
      : spawn(GODOT_BIN, ['--path', GODOT_PROJECT, '--script', 'enet_client.gd', '--', `--server=${pReady.listen_addr}`, `--role=${role}`, '--timeout-ms=12000', ...extra], { stdio: ['ignore', 'pipe', 'pipe'] }));

  const rev = await waitExit(spawnCli('revoke_and_probe', 701, ['--target-session=sess_p2']));
  const neg = await waitExit(spawnCli('neg_reject_check', 702));
  await waitExit(spawnCli('shutdown', 703));
  await new Promise(r => setTimeout(r, 100));
  if (proxy.stdin && !proxy.stdin.destroyed) { proxy.stdin.write('STOP\n'); proxy.stdin.end(); }
  const [sRes, pRes] = await Promise.all([srvOut, pOut]);
  return {
    stack,
    revoked_confirmed: rev.json?.revoked_confirmed === true,
    post_revoke_accepted: rev.json?.post_revoke_accepted === true,
    post_revoke_denial: rev.json?.post_revoke_denial,
    rejected_auth: neg.json?.rejected_auth === true,
    rejected_forged_take: neg.json?.rejected_forged_take === true,
    unauthorized_mutations: sRes.json?.unauthorized_mutations ?? -1,
    journal_chain_verified: sRes.json?.journal_chain_verified === true,
    proxy_packets: (pRes.json?.c2s_packets ?? 0) + (pRes.json?.s2c_packets ?? 0),
  };
}

function assertApGM201(ctx) {
  const { env, hygiene, gm1Acc, wp202Acc, wp201Acc, sliceSummaries, bundle, decDoc, liveTests } = ctx;
  if (env.branch !== 'main') throw new Error(`wrong_branch:${env.branch}`);
  if (!env.anc_gm1 || !env.anc_wp202 || !env.anc_wp201) throw new Error('missing_predecessor_ancestry');
  if (hygiene.symlinks.length > 0 || hygiene.targetDirs.length > 0) throw new Error('repo_hygiene_violation');
  if (gm1Acc?.accept_g_m1?.status !== 'accepted') throw new Error('gm1_not_accepted');
  if (wp202Acc?.accept_wp_202?.status !== 'accepted') throw new Error('wp202_not_accepted');
  if (wp201Acc?.accept_wp_201?.status !== 'accepted') throw new Error('wp201_not_accepted');

  for (const s of sliceSummaries) {
    if (s.status !== 'independently_reviewed') throw new Error(`slice_not_reviewed:${s.slice_id}`);
  }
  const pot02 = sliceSummaries.find(s => s.slice_id === 'AP-201-02');
  if (!pot02 || !pot02.mandatory_cases_verified.includes('POT-02')) throw new Error('pot02_not_verified');

  for (const id of ['D-01', 'D-02', 'D-20', 'D-21', 'D-37', 'D-39']) {
    const d = decDoc.decisions.find(x => x.id === id);
    if (!d || d.value_accepted !== false || d.selection?.value !== null) {
      throw new Error(`premature_decision_lock:${id}`);
    }
  }
  if (bundle.output_id !== 'G-M2/OUT-01' || bundle.verdict !== 'PASS' || bundle.external_spend_usd !== 0) {
    throw new Error('bundle_not_pass');
  }
  if (bundle.profile?.rtt_ms !== 150 || bundle.profile?.loss_pct !== 1.0) throw new Error('bundle_profile_mismatch');

  for (const s of STACKS) {
    const st = bundle.stacks?.[s];
    if (!st) throw new Error(`missing_bundle_stack:${s}`);
    const pids = new Set([st.server.pid, st.proxy.pid, ...Object.values(st.result.clients).map(c => c.pid)]);
    if (pids.size < 8) throw new Error(`non_unique_os_pids:${s}:${pids.size}`);
    if (st.server.stock_remaining !== 3 || st.server.conserved_total !== 10) throw new Error(`conservation_failed:${s}`);
    if (st.server.unauthorized_mutations !== 0 || !st.server.journal_chain_verified) throw new Error(`authority_or_journal_failed:${s}`);
    if (st.server.peak_queue_depth > 64 || st.server.duplicate_replays < 1) throw new Error(`queue_or_dup_failed:${s}`);
    if (!st.result.competing_race_valid || !st.result.duplicate_replayed_ok || !st.result.revocation_enforced || !st.result.reconnect_converged || !st.result.live_neg_rejected) {
      throw new Error(`crosstest_invariant_failed:${s}`);
    }
    const lt = liveTests[s];
    if (!lt || !lt.revoked_confirmed || lt.post_revoke_accepted || lt.post_revoke_denial !== 'SessionRevoked') {
      throw new Error(`live_revocation_failed:${s}`);
    }
    if (!lt.rejected_auth || !lt.rejected_forged_take || lt.unauthorized_mutations !== 0 || !lt.journal_chain_verified || lt.proxy_packets <= 0) {
      throw new Error(`live_crosstest_neg_failed:${s}`);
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
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    anc_gm1: isAnc(GM1_SHA, 'HEAD') && isAnc(GM1_SHA, 'origin/main'),
    anc_wp202: isAnc(WP202_SHA, 'HEAD') && isAnc(WP202_SHA, 'origin/main'),
    anc_wp201: isAnc(WP201_SHA, 'HEAD') && isAnc(WP201_SHA, 'origin/main'),
  };
  const hygiene = scanRepoHygiene();
  const gm1Acc = readJson(GM1_ACC);
  const wp202Acc = readJson(WP202_ACC);
  const wp201Acc = readJson(WP201_ACC);
  const sliceSummaries = SLICE_RECEIPTS.map(sr => validateSliceReceipt(readJson(sr.rel), {
    root: ROOT,
    branch,
    expectedMandatoryCases: sr.cases,
  }));
  const bundle = readJson(BUNDLE_REL);
  const decDoc = readJson(DECISIONS_PATH);

  const liveTests = {};
  for (const s of STACKS) liveTests[s] = await runLiveCrossTest(s);

  const ctx = { env, hygiene, gm1Acc, wp202Acc, wp201Acc, sliceSummaries, bundle, decDoc, liveTests };
  assertApGM201(ctx);

  const existing = readJsonIf(OUT_REL);
  const execBaseline = existing?.execution_baseline || headSha;
  const finalReviewer = reviewer || existing?.independent_review?.reviewer_conversation_id || null;

  const inputHashes = {
    [GM1_ACC]: sha256File(GM1_ACC),
    [WP202_ACC]: sha256File(WP202_ACC),
    [WP201_ACC]: sha256File(WP201_ACC),
    [BUNDLE_REL]: sha256File(BUNDLE_REL),
  };
  for (const sr of SLICE_RECEIPTS) inputHashes[sr.rel] = sha256File(sr.rel);

  const payload = {
    schema_version: '1.0',
    work_package: 'G-M2',
    slice_id: 'AP-G-M2-01',
    work_id: 'AP-G-M2-01-A',
    review_id: 'AP-G-M2-01-B',
    integration_id: 'AP-G-M2-01-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['evidence/gates/M2/'],
    review_write_set: ['evidence/architecture-planning/AP-G-M2-01/'],
    execution_baseline: execBaseline,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: execBaseline,
      adapter_path: 'evidence/gates/M2/verify-ap-g-m2-01-integration.mjs',
      tool_version: process.version,
      argv: ['node', 'evidence/gates/M2/verify-ap-g-m2-01-integration.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 480000,
      input_hashes: inputHashes,
      expected_positive: 'G-M1, WP-202, WP-201 acceptances and all 4 M2 slice receipts (incl. POT-02 PASS) validated; G-M2/OUT-01 passes across all 3 stacks under 150ms/1% loss with 8 unique OS PIDs per stack, live session revocation enforcement, competing 7+7 race (stock 3), duplicate replay, reconnect convergence, and journal chain verification',
      expected_negative: 'Missing predecessor acceptance, unreviewed slice, non-unique PIDs, post-revocation acceptance, unauthorized mutation, broken journal chain, missing POT-02, or premature decision lock fails',
    },
    predecessor_slices_verified: sliceSummaries.map(s => ({ slice_id: s.slice_id, status: s.status, reviewer: s.verified_reviewer })),
    crosstest_summary: Object.fromEntries(STACKS.map(s => [s, {
      unique_os_pids: new Set([bundle.stacks[s].server.pid, bundle.stacks[s].proxy.pid, ...Object.values(bundle.stacks[s].result.clients).map(c => c.pid)]).size,
      stock_remaining: bundle.stacks[s].server.stock_remaining,
      conserved_total: bundle.stacks[s].server.conserved_total,
      unauthorized_mutations: bundle.stacks[s].server.unauthorized_mutations,
      live_revocation_enforced: liveTests[s].revoked_confirmed && !liveTests[s].post_revoke_accepted && liveTests[s].post_revoke_denial === 'SessionRevoked',
      live_neg_rejected: liveTests[s].rejected_auth && liveTests[s].rejected_forged_take,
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
      review_id: 'AP-G-M2-01-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  } else if (!existing || JSON.stringify(existing) !== JSON.stringify(payload)) {
    throw new Error('stale_or_missing_on_disk_ap_g_m2_01_receipt_rerun_with_write');
  }

  const clone = x => JSON.parse(JSON.stringify(x));
  const negCases = [
    ['live_session_revocation_required', c => { c.liveTests.LIGHTYEAR.post_revoke_accepted = true; }],
    ['live_forged_auth_rejection_required', c => { c.liveTests.INDEPENDENT.rejected_auth = false; }],
    ['missing_wp201_ancestry_rejected', c => { c.env.anc_wp201 = false; }],
    ['unreviewed_m2_slice_rejected', c => { c.sliceSummaries[0].status = 'self_tested_candidate'; }],
    ['non_unique_os_pids_rejected', c => { const first = Object.values(c.bundle.stacks.NATIVE.result.clients)[0]; for (const cl of Object.values(c.bundle.stacks.NATIVE.result.clients)) cl.pid = first.pid; }],
    ['broken_journal_chain_rejected', c => { c.bundle.stacks.LIGHTYEAR.server.journal_chain_verified = false; }],
    ['unauthorized_mutation_rejected', c => { c.bundle.stacks.INDEPENDENT.server.unauthorized_mutations = 1; }],
    ['premature_d01_lock_rejected', c => { c.decDoc.decisions.find(d => d.id === 'D-01').value_accepted = true; }],
  ];
  const negatives = negCases.map(([id, mut]) => {
    const copy = clone(ctx);
    mut(copy);
    let detected = false;
    let reason = null;
    try { assertApGM201(copy); } catch (e) { detected = true; reason = e.message; }
    return { id, detected, reason };
  });
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-g-m2-01-integration.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: (write ? payload : (existing || payload)).status,
    git_check: { branch, head_sha: headSha, remote_head_sha: remoteSha, ancestry_verified: env.anc_gm1 && env.anc_wp202 && env.anc_wp201 },
    live_crosstest: liveTests,
    negative_controls: { total: negatives.length, detected: negatives.filter(n => n.detected).length, cases: negatives },
  }, null, 2));
  if (!allOk) process.exitCode = 1;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch(err => { console.error(err); process.exit(1); });
}
