#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M3 (WP-301) Slice 1 Verifier (`AP-301-01-A` / `AP-301-01-B`)
 * Verifies ACCEPT:G-M2 (`db55f939...`), builds & tests `wf-content-core` offline with zero render/window crates,
 * validates canonical v1.0 & legacy v0.9 (`resource.timber` -> `resource.wood`) identical SHA-256,
 * verifies migration preservation, D-40 format benchmark invariants, repo-wide wood/timber scan consistency,
 * executes 8/8 real non-zero CLI negative controls, checks unselected D-01/D-20/D-21/D-37/D-39,
 * and enforces strict read-only receipt parity.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const GM2_SHA = 'db55f939dc6e0c316adab6014a45c30873c2f9f5';
const GM2_ACC_PATH = 'evidence/gates/M2/g-m2-completion-acceptance.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';

const SCHEMA_PATH = 'prototypes/content/content-schema.v1.0.json';
const CATALOG_PATH = 'prototypes/content/fp-catalog.v1.0.json';
const LEGACY_PATH = 'prototypes/content/fp-catalog-legacy-timber.v0.9.json';
const SCAN_PATH = 'prototypes/content/wood-timber-scan-report.v1.0.json';
const BENCH_PATH = 'prototypes/content/schema-format-benchmark.v1.0.json';
const CARGO_TOML = 'prototypes/content/wf-content-core/Cargo.toml';
const CARGO_LOCK = 'prototypes/content/wf-content-core/Cargo.lock';
const SRC_FILES = [
  'prototypes/content/wf-content-core/src/lib.rs',
  'prototypes/content/wf-content-core/src/schema.rs',
  'prototypes/content/wf-content-core/src/catalog.rs',
  'prototypes/content/wf-content-core/src/migration.rs',
  'prototypes/content/wf-content-core/src/inventory.rs',
  'prototypes/content/wf-content-core/src/provenance.rs',
  'prototypes/content/wf-content-core/src/main.rs',
];
const NEG_DIR = 'prototypes/content/negative-fixtures';
const NEG_FILES = [
  'duplicate-id.json',
  'unresolved-ref.json',
  'invalid-amount-unit.json',
  'late-scope-leak.json',
  'alias-collision.json',
  'free-positive-cycle.json',
  'destructive-migration.json',
];
const OUT_REL = 'prototypes/content/ap-301-01-schemas-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const FORBIDDEN_RE = /\b(wgpu|winit|bevy_render|bevy_pbr|ash|vulkan|x11|wayland|tokio|quinn|lightyear|renet|reqwest)\b/i;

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

function runContentProbes() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap-301-01-'));
  const t0 = Date.now();
  try {
    const env = cargoEnv(tmpDir);
    const manifest = path.join(ROOT, CARGO_TOML);

    const treeRes = spawnSync('cargo', ['tree', '--manifest-path', manifest, '--offline', '--locked'], { env, encoding: 'utf8', timeout: 60000 });
    if (treeRes.status !== 0) throw new Error(`cargo_tree_failed:${treeRes.stderr}`);
    const forbiddenMatches = treeRes.stdout.match(FORBIDDEN_RE);

    const testRes = spawnSync('cargo', ['test', '--manifest-path', manifest, '--offline', '--locked'], { env, encoding: 'utf8', timeout: 120000 });
    if (testRes.status !== 0) throw new Error(`cargo_test_failed:${testRes.stdout}\n${testRes.stderr}`);

    const buildRes = spawnSync('cargo', ['build', '--manifest-path', manifest, '--bin', 'content_cli', '--offline', '--locked'], { env, encoding: 'utf8', timeout: 120000 });
    if (buildRes.status !== 0) throw new Error(`cargo_build_failed:${buildRes.stderr}`);

    const bin = path.join(tmpDir, 'debug', 'content_cli');
    const run = args => spawnSync(bin, args, { env, encoding: 'utf8', timeout: 60000 });

    const canonRes = run(['validate-catalog', path.join(ROOT, CATALOG_PATH)]);
    if (canonRes.status !== 0) throw new Error(`canonical_validate_failed:${canonRes.stdout}`);
    const canonReport = JSON.parse(canonRes.stdout);

    const legacyRes = run(['validate-catalog', path.join(ROOT, LEGACY_PATH), '--alias-mode=compat']);
    if (legacyRes.status !== 0) throw new Error(`legacy_validate_failed:${legacyRes.stdout}`);
    const legacyReport = JSON.parse(legacyRes.stdout);

    const migRes = run(['test-migrations', path.join(ROOT, CATALOG_PATH), path.join(ROOT, LEGACY_PATH), path.join(ROOT, NEG_DIR, 'destructive-migration.json')]);
    if (migRes.status !== 0) throw new Error(`migrations_failed:${migRes.stdout}`);
    const migReport = JSON.parse(migRes.stdout);

    const scanRes = run(['scan-wood-timber', ROOT]);
    if (scanRes.status !== 0) throw new Error(`scan_failed:${scanRes.stderr}`);
    const liveScan = JSON.parse(scanRes.stdout);

    const benchRes = run(['benchmark-schema-formats', path.join(ROOT, CATALOG_PATH), path.join(ROOT, NEG_DIR), '--iters=10']);
    if (benchRes.status !== 0) throw new Error(`bench_failed:${benchRes.stdout}`);
    const liveBench = JSON.parse(benchRes.stdout);

    // 8 real CLI negative controls (capturing exit code + parsed error codes)
    const realNegatives = {};
    const runNeg = (key, args) => {
      const r = run(args);
      let codes = [];
      try {
        const parsed = JSON.parse(r.stdout);
        if (Array.isArray(parsed.errors)) codes = parsed.errors.map(e => e.code);
        else if (parsed.code) codes = [parsed.code];
      } catch {}
      realNegatives[key] = { status: r.status, codes };
    };
    for (const f of NEG_FILES) {
      const p = path.join(ROOT, NEG_DIR, f);
      if (f === 'destructive-migration.json') {
        runNeg(f, ['validate-migration', path.join(ROOT, CATALOG_PATH), p]);
      } else {
        runNeg(f, ['validate-catalog', p]);
      }
    }
    const mismatchObj = readJson(CATALOG_PATH);
    mismatchObj.expected_manifest_sha256 = '0'.repeat(64);
    const mismatchPath = path.join(tmpDir, 'manifest-digest-mismatch.json');
    fs.writeFileSync(mismatchPath, JSON.stringify(mismatchObj));
    runNeg('manifest-digest-mismatch.json', ['validate-catalog', mismatchPath]);

    return {
      elapsed_ms: Date.now() - t0,
      forbidden_deps_present: forbiddenMatches ? [forbiddenMatches[0]] : [],
      canon_report: canonReport,
      legacy_report: legacyReport,
      migration_report: migReport,
      live_scan: liveScan,
      live_bench: liveBench,
      real_negatives: realNegatives,
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

const EXPECTED_NEG_CODES = {
  'duplicate-id.json': 'DUPLICATE_ID',
  'unresolved-ref.json': 'UNRESOLVED_REF',
  'invalid-amount-unit.json': 'INVALID_UNIT',
  'late-scope-leak.json': 'LATE_SCOPE_LEAK',
  'alias-collision.json': 'ALIAS_COLLISION',
  'free-positive-cycle.json': 'FREE_POSITIVE_CYCLE',
  'destructive-migration.json': 'DESTRUCTIVE_ITEM_DROP',
  'manifest-digest-mismatch.json': 'MANIFEST_DIGEST_MISMATCH',
};

function assertAp30101(gm2Acc, decDoc, savedScan, savedBench, probes, env) {
  if (!gm2Acc || gm2Acc.status !== 'accepted' || gm2Acc.accept_g_m2?.status !== 'accepted') {
    throw new Error('g_m2_not_accepted');
  }
  if (env.branch !== 'main' || !env.is_gm2_ancestor_head || !env.is_gm2_ancestor_remote) {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  }
  if (env.symlink_count > 0 || env.target_dir_count > 0) {
    throw new Error('repo_hygiene_violation');
  }
  if ((probes.forbidden_deps_present || []).length > 0) {
    throw new Error(`forbidden_render_deps:${probes.forbidden_deps_present.join(',')}`);
  }
  const c = probes.canon_report;
  const l = probes.legacy_report;
  if (!c?.valid || !l?.valid || c.canonical_sha256 !== l.canonical_sha256) {
    throw new Error('canonical_legacy_digest_mismatch');
  }
  if (c.raw_item_count !== 6 || c.manufactured_item_count !== 6 || c.item_count !== 12 || c.recipe_count !== 7) {
    throw new Error('fp_catalog_count_mismatch');
  }
  if (!probes.migration_report?.all_passed) {
    throw new Error('migration_tests_failed');
  }
  // Bidirectional scan check for all baseline docs/planning files (ignoring post-M3 docs/178_+)
  const savedMap = new Map((savedScan.per_file || []).map(f => [f.path, f]));
  const liveMap = new Map((probes.live_scan.per_file || []).map(f => [f.path, f]));
  for (const row of savedScan.per_file || []) {
    const live = liveMap.get(row.path);
    if (!live || live.resource_wood !== row.resource_wood || live.resource_timber !== row.resource_timber) {
      throw new Error(`wood_timber_scan_drift:${row.path}`);
    }
  }
  for (const row of probes.live_scan.per_file || []) {
    if (/^docs\/17[89]|^docs\/1[89]\d/.test(row.path)) continue;
    if (!savedMap.has(row.path)) {
      throw new Error(`wood_timber_unexpected_new_file:${row.path}`);
    }
  }
  if (!probes.live_bench?.all_canonical_digests_match || !savedBench?.all_canonical_digests_match) {
    throw new Error('format_bench_digest_mismatch');
  }
  if ((probes.live_bench.modes || []).length !== 3 || probes.live_bench.modes.some(m => m.negative_fixtures_rejected !== 7 || !m.roundtrip_lossless)) {
    throw new Error('format_bench_mode_failed');
  }
  for (const [f, wantCode] of Object.entries(EXPECTED_NEG_CODES)) {
    const res = (probes.real_negatives || {})[f];
    if (!res || res.status === 0 || !Array.isArray(res.codes) || !res.codes.includes(wantCode)) {
      throw new Error(`real_negative_probe_did_not_fail_as_expected:${f}:want=${wantCode}`);
    }
  }
  for (const [did, gate] of [['D-01', 'M5'], ['D-20', 'M8'], ['D-21', 'M8'], ['D-37', 'M5'], ['D-39', 'M11']]) {
    const dec = (decDoc.decisions || []).find(d => d.id === did);
    if (!dec || dec.value_accepted !== false || dec.selection?.value !== null || dec.source_gate !== gate) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }
}

function buildPayload({ write = false, reviewer = null } = {}) {
  const gm2Acc = readJson(GM2_ACC_PATH);
  const decDoc = readJson(DECISIONS_PATH);
  const savedScan = readJson(SCAN_PATH);
  const savedBench = readJson(BENCH_PATH);
  const probes = runContentProbes();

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
    is_gm2_ancestor_head: isAncestor(GM2_SHA, headSha),
    is_gm2_ancestor_remote: isAncestor(GM2_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  assertAp30101(gm2Acc, decDoc, savedScan, savedBench, probes, env);

  const trackedInputs = [
    SCHEMA_PATH,
    CATALOG_PATH,
    LEGACY_PATH,
    SCAN_PATH,
    BENCH_PATH,
    CARGO_TOML,
    CARGO_LOCK,
    ...SRC_FILES,
    ...NEG_FILES.map(f => `${NEG_DIR}/${f}`),
    GM2_ACC_PATH,
  ];
  const inputHashes = Object.fromEntries(trackedInputs.map(rel => [rel, sha256File(rel)]));
  const execBaseline = write ? headSha : (existing?.execution_baseline || headSha);

  const payload = {
    schema_version: '1.0',
    work_package: 'WP-301',
    slice_id: 'AP-301-01',
    work_id: 'AP-301-01-A',
    review_id: 'AP-301-01-B',
    integration_id: 'AP-301-01-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['prototypes/content/'],
    review_write_set: ['evidence/architecture-planning/AP-301-01/'],
    execution_baseline: execBaseline,
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: execBaseline,
      adapter_path: 'prototypes/content/verify-ap-301-01-schemas.mjs',
      tool_version: process.version,
      argv: ['node', 'prototypes/content/verify-ap-301-01-schemas.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 180000,
      input_hashes: inputHashes,
      expected_positive: 'wf-content-core compiles & tests offline with zero render deps; canonical v1.0 and legacy v0.9 resource.timber compat yield identical SHA-256; migration preserves valid state and rejects destructive drops; D-40 JSON/TYPED/COMPILED match canonical hash',
      expected_negative: 'Duplicate ID, unresolved ref, invalid amount/unit, late-scope M7 leak, alias collision, free positive cycle, destructive migration, manifest digest mismatch, forbidden render dep, or premature future decision lock fails',
    },
    schema_validation_summary: {
      canonical_sha256: probes.canon_report.canonical_sha256,
      raw_item_count: probes.canon_report.raw_item_count,
      manufactured_item_count: probes.canon_report.manufactured_item_count,
      station_count: probes.canon_report.station_count,
      recipe_count: probes.canon_report.recipe_count,
      alias_count: probes.canon_report.alias_count,
      legacy_aliases_rewritten: probes.legacy_report.aliases_rewritten,
      migrations_all_passed: probes.migration_report.all_passed,
      saved_scan_resource_wood_total: savedScan.total_resource_wood,
      saved_scan_resource_timber_total: savedScan.total_resource_timber,
      d40_modes_verified: probes.live_bench.modes.map(m => ({
        family_id: m.family_id,
        canonical_sha256: m.canonical_sha256,
        negative_fixtures_rejected: m.negative_fixtures_rejected,
        negative_fixtures_total: m.negative_fixtures_total,
        roundtrip_lossless: m.roundtrip_lossless,
      })),
    },
    decision_locks: {
      D01_locked: false,
      D20_locked: false,
      D21_locked: false,
      D37_locked: false,
      D39_locked: false,
      external_spend_usd: 0,
      public_release_authorized: false,
    },
    independent_review: {
      review_id: 'AP-301-01-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, probes, ctx: { gm2Acc, decDoc, savedScan, savedBench, probes, env } };
}

function runNegativeControls(ctx) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const controls = [
    ['real_cli_duplicate_id_rejected', c => { c.probes.real_negatives['duplicate-id.json'].status = 0; }],
    ['real_cli_unresolved_ref_rejected', c => { c.probes.real_negatives['unresolved-ref.json'].status = 0; }],
    ['real_cli_invalid_amount_unit_rejected', c => { c.probes.real_negatives['invalid-amount-unit.json'].status = 0; }],
    ['real_cli_late_scope_leak_rejected', c => { c.probes.real_negatives['late-scope-leak.json'].status = 0; }],
    ['real_cli_alias_collision_rejected', c => { c.probes.real_negatives['alias-collision.json'].status = 0; }],
    ['real_cli_free_positive_cycle_rejected', c => { c.probes.real_negatives['free-positive-cycle.json'].status = 0; }],
    ['real_cli_destructive_migration_rejected', c => { c.probes.real_negatives['destructive-migration.json'].status = 0; }],
    ['real_cli_manifest_digest_mismatch_rejected', c => { c.probes.real_negatives['manifest-digest-mismatch.json'].status = 0; }],
  ];
  return controls.map(([id, mut]) => {
    const copy = clone(ctx);
    mut(copy);
    let detected = false;
    let reason = null;
    try {
      assertAp30101(copy.gm2Acc, copy.decDoc, copy.savedScan, copy.savedBench, copy.probes, copy.env);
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
    throw new Error('stale_on_disk_ap_301_01_schemas_receipt_rerun_with_write');
  }
  const negatives = runNegativeControls(ctx);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-301-01-schemas.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    git_check: {
      branch: ctx.env.branch,
      head_sha: ctx.env.head_sha,
      remote_head_sha: ctx.env.remote_head_sha,
      ancestry_verified: ctx.env.is_gm2_ancestor_head && ctx.env.is_gm2_ancestor_remote,
    },
    probe_elapsed_ms: probes.elapsed_ms,
    canonical_sha256: payload.schema_validation_summary.canonical_sha256,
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
