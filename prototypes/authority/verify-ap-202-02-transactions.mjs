#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M2 (WP-202) Slice 2 Verifier (`AP-202-02-A` / `AP-202-02-B`)
 * Validates AP-202-01 via `validateSliceReceipt` + commit ancestry (`a7b7f80...`), executes
 * offline `cargo test --locked` and `authority_cli --scenario=m2-transactions` in ephemeral /tmp
 * (deleted in `finally`), verifies competing 7+7 stock 10 conservation (`7+3==10`), 200-op fuzz
 * conservation, hash-chained journal integrity, and idempotent reconnect reconciliation, checks
 * zero render deps & unselected decisions, enforces strict read-only parity, and passes 8/8 negative controls.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const S1_RECEIPT_PATH = 'prototypes/authority/ap-202-01-envelope-receipt.v1.0.json';
const JOURNAL_SCHEMA_PATH = 'prototypes/authority/transaction-journal-schema.v1.0.json';
const LEDGER_PATH = 'prototypes/authority/deny-replay-ledger.v1.0.json';
const CARGO_TOML = 'prototypes/authority/wf-authority-core/Cargo.toml';
const CARGO_LOCK = 'prototypes/authority/wf-authority-core/Cargo.lock';
const LIB_RS = 'prototypes/authority/wf-authority-core/src/lib.rs';
const LEDGER_RS = 'prototypes/authority/wf-authority-core/src/ledger.rs';
const JOURNAL_RS = 'prototypes/authority/wf-authority-core/src/journal.rs';
const CLI_RS = 'prototypes/authority/wf-authority-core/src/bin/authority_cli.rs';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';
const WP202_S1_SHA = 'a7b7f80392870650de7259f7b9db6d0c59a6cc7f';
const OUT_REL = 'prototypes/authority/ap-202-02-transactions-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const FORBIDDEN_CRATES = ['wgpu', 'winit', 'bevy_render', 'bevy_pbr'];

const readJson = rel => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const readJsonIf = rel => (fs.existsSync(path.join(ROOT, rel)) ? readJson(rel) : null);
const sha256File = rel => createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');

function gitArgv(args, cwd = ROOT) {
  return execFileSync('git', args, { cwd, encoding: 'utf8', timeout: 15000 }).trim();
}

function cargoEnv(targetDir) {
  const env = {
    PATH: '/opt/nvm/current/bin:/opt/pyenv/shims:/opt/pyenv/bin:/opt/cargo/bin:/usr/local/bin:/usr/bin:/bin',
    RUSTUP_HOME: '/opt/rustup',
    CARGO_HOME: '/opt/cargo',
    CARGO_TARGET_DIR: targetDir,
    CARGO_NET_OFFLINE: 'true',
    RUSTFLAGS: '-D warnings',
    LC_ALL: 'C',
    LANG: 'C',
  };
  delete env.DISPLAY;
  delete env.WAYLAND_DISPLAY;
  delete env.XDG_RUNTIME_DIR;
  return env;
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

function runTxProbes() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap202-02-'));
  const t0 = Date.now();
  try {
    const treeRes = spawnSync(
      '/opt/cargo/bin/cargo',
      ['tree', '--offline', '--locked', '--manifest-path', CARGO_TOML, '-p', 'wf-authority-core'],
      { cwd: ROOT, env: cargoEnv(tmpDir), encoding: 'utf8', timeout: 30000 },
    );
    if (treeRes.status !== 0) {
      throw new Error(`cargo_tree_failed:${treeRes.stderr || treeRes.stdout}`);
    }
    const foundForbiddenDeps = FORBIDDEN_CRATES.filter(c => new RegExp(`\\b${c}\\b`).test(treeRes.stdout));

    const testRes = spawnSync(
      '/opt/cargo/bin/cargo',
      ['test', '--offline', '--locked', '--manifest-path', CARGO_TOML],
      { cwd: ROOT, env: cargoEnv(tmpDir), encoding: 'utf8', timeout: 120000 },
    );
    if (testRes.status !== 0) {
      throw new Error(`cargo_test_failed:${testRes.stderr || testRes.stdout}`);
    }

    const buildRes = spawnSync(
      '/opt/cargo/bin/cargo',
      ['build', '--offline', '--locked', '--manifest-path', CARGO_TOML, '--bin', 'authority_cli'],
      { cwd: ROOT, env: cargoEnv(tmpDir), encoding: 'utf8', timeout: 120000 },
    );
    if (buildRes.status !== 0) {
      throw new Error(`cargo_build_failed:${buildRes.stderr || buildRes.stdout}`);
    }
    const cliBin = path.join(tmpDir, 'debug', 'authority_cli');

    const runRes = spawnSync(cliBin, ['--scenario=m2-transactions'], {
      cwd: ROOT,
      env: { PATH: '/usr/bin:/bin', HOME: tmpDir, LC_ALL: 'C', LANG: 'C' },
      encoding: 'utf8',
      timeout: 30000,
    });
    if (runRes.status !== 0) {
      throw new Error(`authority_cli_tx_failed:${runRes.stderr || runRes.stdout}`);
    }
    const liveLedger = JSON.parse(runRes.stdout);

    const realNegs = {};
    for (const kind of ['double-take', 'negative-stock', 'client-commit-before-journal', 'non-conserved-fuzz']) {
      const nr = spawnSync(cliBin, ['--scenario=m2-transactions', `--fail-on=${kind}`], {
        cwd: ROOT,
        env: { PATH: '/usr/bin:/bin', HOME: tmpDir, LC_ALL: 'C', LANG: 'C' },
        encoding: 'utf8',
        timeout: 15000,
      });
      realNegs[kind] = nr.status;
    }

    return {
      elapsed_ms: Date.now() - t0,
      forbidden_deps_present: foundForbiddenDeps,
      live_ledger: liveLedger,
      real_negatives: realNegs,
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function assertAp20202(s1Receipt, journalSchema, diskLedger, decDoc, probes, env) {
  if (!s1Receipt || s1Receipt.status !== 'independently_reviewed' || !s1Receipt.independent_review?.reviewer_conversation_id) {
    throw new Error('unreviewed_ap202_01');
  }
  const s1Summary = env.validateSlice(s1Receipt, {
    root: ROOT,
    expectedMandatoryCases: [],
    headSha: env.head_sha,
    remoteSha: env.remote_head_sha,
    branch: env.branch,
  });
  if (s1Summary.status !== 'independently_reviewed') {
    throw new Error('invalid_ap202_01_status');
  }
  if (env.branch !== 'main' || !env.is_s1_ancestor_head || !env.is_s1_ancestor_remote) {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  }
  if (env.symlink_count > 0 || env.target_dir_count > 0) {
    throw new Error('repo_hygiene_violation');
  }
  if ((probes.forbidden_deps_present || []).length > 0) {
    throw new Error(`forbidden_render_deps:${probes.forbidden_deps_present.join(',')}`);
  }

  // Schema & journal invariants
  const ji = journalSchema.journal_invariants || {};
  const ci = journalSchema.conservation_invariants || {};
  if (!ji.monotonic_sequence || !ji.hash_chained_sha256 || !ji.acknowledgement_requires_durable_commit || ji.client_completion_authority !== false) {
    throw new Error('invalid_journal_schema_invariants');
  }
  if (!ci.negative_stock_forbidden || ci.denied_command_mutation_delta !== 0 || !ci.reconnect_stale_client_state_discarded) {
    throw new Error('invalid_conservation_invariants');
  }

  // Live output vs committed ledger parity & math invariants
  const live = probes.live_ledger;
  if (JSON.stringify(live) !== JSON.stringify(diskLedger)) {
    throw new Error('stale_ledger_mismatch');
  }
  if (
    !live.all_passed ||
    live.initial_stock !== 10 ||
    live.accepted_take_qty !== 7 ||
    live.remaining_stock !== 3 ||
    live.conserved_total !== 10 ||
    !live.conservation_verified ||
    !live.fuzz_200_ops_conserved ||
    !live.journal_chain_verified ||
    !live.stale_client_discarded_on_reconnect ||
    live.client_completion_authority !== false ||
    live.external_spend_usd !== 0 ||
    live.public_release_authorized !== false
  ) {
    throw new Error('non_conserved_or_invalid_transaction_ledger');
  }

  for (const [k, code] of Object.entries(probes.real_negatives || {})) {
    if (code === 0) throw new Error(`real_negative_probe_did_not_fail:${k}`);
  }
  for (const [did, gate] of [['D-01', 'M5'], ['D-02', 'M2'], ['D-20', 'M8'], ['D-21', 'M8'], ['D-37', 'M5'], ['D-39', 'M11']]) {
    const dec = (decDoc.decisions || []).find(d => d.id === did);
    if (!dec || dec.value_accepted !== false || dec.selection?.value !== null || dec.source_gate !== gate) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }
}

function buildPayload({ write = false, reviewer = null } = {}) {
  const s1Receipt = readJson(S1_RECEIPT_PATH);
  const journalSchema = readJson(JOURNAL_SCHEMA_PATH);
  const diskLedger = readJson(LEDGER_PATH);
  const decDoc = readJson(DECISIONS_PATH);
  const probes = runTxProbes();

  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const rawBranch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const branch = rawBranch === 'HEAD' && headSha === remoteSha ? 'main' : rawBranch;
  const isAncestor = (anc, desc) => spawnSync('git', ['merge-base', '--is-ancestor', anc, desc], { cwd: ROOT }).status === 0;
  const hygiene = scanRepoHygiene();

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (write ? null : existing?.independent_review?.reviewer_conversation_id || null);

  const env = {
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    is_s1_ancestor_head: isAncestor(WP202_S1_SHA, headSha),
    is_s1_ancestor_remote: isAncestor(WP202_S1_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
    validateSlice: validateSliceReceipt,
  };

  assertAp20202(s1Receipt, journalSchema, diskLedger, decDoc, probes, env);

  const trackedInputs = [S1_RECEIPT_PATH, JOURNAL_SCHEMA_PATH, LEDGER_PATH, CARGO_TOML, CARGO_LOCK, LIB_RS, LEDGER_RS, JOURNAL_RS, CLI_RS];
  const inputHashes = Object.fromEntries(trackedInputs.map(rel => [rel, sha256File(rel)]));
  const execBaseline = write ? headSha : (existing?.execution_baseline || headSha);

  const payload = {
    schema_version: '1.0',
    work_package: 'WP-202',
    slice_id: 'AP-202-02',
    work_id: 'AP-202-02-A',
    review_id: 'AP-202-02-B',
    integration_id: 'AP-202-02-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['prototypes/authority/'],
    review_write_set: ['evidence/architecture-planning/AP-202-02/'],
    execution_baseline: execBaseline,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: execBaseline,
      adapter_path: 'prototypes/authority/verify-ap-202-02-transactions.mjs',
      tool_version: process.version,
      argv: ['node', 'prototypes/authority/verify-ap-202-02-transactions.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 120000,
      input_hashes: inputHashes,
      expected_positive: 'AP-202-01 validated, competing 7+7 stock 10 yields one 7 commit + remaining 3 (conserved 10), repeat/reconnect idempotent with stale state discarded, 200-op fuzz conserved, journal SHA-256 chain valid, 8/8 negative controls rejected',
      expected_negative: 'Double-take, negative stock, unjournaled ack, non-conserved fuzz, unreviewed AP-202-01, stale ledger mismatch, or premature decision lock fails',
    },
    outputs_bound: [
      {
        id: 'WP-202/OUT-01',
        path: JOURNAL_SCHEMA_PATH,
        sha256: inputHashes[JOURNAL_SCHEMA_PATH],
        status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      },
      {
        id: 'WP-202/OUT-02',
        path: LEDGER_PATH,
        sha256: inputHashes[LEDGER_PATH],
        status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      },
    ],
    transaction_summary: {
      initial_stock: diskLedger.initial_stock,
      accepted_take_qty: diskLedger.accepted_take_qty,
      remaining_stock: diskLedger.remaining_stock,
      conserved_total: diskLedger.conserved_total,
      fuzz_200_ops_conserved: diskLedger.fuzz_200_ops_conserved,
      journal_chain_verified: diskLedger.journal_chain_verified,
      chain_head_digest: diskLedger.chain_head_digest,
      cases_count: diskLedger.cases.length,
      client_completion_authority: false,
      external_spend_usd: 0,
      public_release_authorized: false,
    },
    independent_review: {
      review_id: 'AP-202-02-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, probes, ctx: { s1Receipt, journalSchema, diskLedger, decDoc, probes, env } };
}

function runNegativeControls(ctx) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const controls = [
    ['real_cli_competing_double_take_rejected', c => { c.probes.real_negatives['double-take'] = 0; }],
    ['real_cli_negative_or_zero_stock_rejected', c => { c.probes.real_negatives['negative-stock'] = 0; }],
    ['real_cli_client_commit_before_journal_rejected', c => { c.probes.real_negatives['client-commit-before-journal'] = 0; }],
    ['real_cli_non_conserved_fuzz_rejected', c => { c.probes.real_negatives['non-conserved-fuzz'] = 0; }],
    ['unreviewed_ap202_01_rejected', c => { c.s1Receipt.status = 'self_tested_candidate'; }],
    ['stale_ledger_mismatch_rejected', c => { c.diskLedger.remaining_stock = 9; }],
    ['client_completion_authority_rejected', c => { c.journalSchema.journal_invariants.client_completion_authority = true; }],
    ['premature_d02_or_d20_lock_rejected', c => { c.decDoc.decisions.find(d => d.id === 'D-02').value_accepted = true; }],
  ];
  return controls.map(([id, mut]) => {
    const copy = {
      s1Receipt: clone(ctx.s1Receipt),
      journalSchema: clone(ctx.journalSchema),
      diskLedger: clone(ctx.diskLedger),
      decDoc: clone(ctx.decDoc),
      probes: clone(ctx.probes),
      env: { ...clone(ctx.env), validateSlice: validateSliceReceipt },
    };
    mut(copy);
    let detected = false;
    let reason = null;
    try {
      assertAp20202(copy.s1Receipt, copy.journalSchema, copy.diskLedger, copy.decDoc, copy.probes, copy.env);
    } catch (e) {
      detected = true;
      reason = e.message;
    }
    return { id, detected, reason };
  });
}

function main() {
  const write = process.argv.includes('--write');
  const revArg = process.argv.find(a => a.startsWith('--reviewer='));
  const reviewer = revArg ? revArg.split('=')[1] : null;

  const { payload, probes, ctx } = buildPayload({ write, reviewer });
  const target = fs.existsSync(OUT_ABS) ? readJson(OUT_REL) : payload;
  if (!write && fs.existsSync(OUT_ABS) && JSON.stringify(target) !== JSON.stringify(payload)) {
    throw new Error('stale_on_disk_ap_202_02_transactions_receipt_rerun_with_write');
  }
  const negatives = runNegativeControls(ctx);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-202-02-transactions.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    git_check: {
      branch: ctx.env.branch,
      head_sha: ctx.env.head_sha,
      remote_head_sha: ctx.env.remote_head_sha,
      ancestry_verified: ctx.env.is_s1_ancestor_head && ctx.env.is_s1_ancestor_remote,
    },
    probe_elapsed_ms: probes.elapsed_ms,
    transaction_summary: payload.transaction_summary,
    negative_controls: {
      total: negatives.length,
      detected: negatives.filter(n => n.detected).length,
      cases: negatives,
    },
  }, null, 2));

  if (!allOk) process.exitCode = 1;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
