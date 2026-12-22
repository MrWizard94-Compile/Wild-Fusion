#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M4 (WP-401) Slice 1 Verifier (`AP-401-01-A` / `AP-401-01-B`)
 * Verifies ACCEPT:G-M3 (`08f8d918...`) ancestry, builds & tests pure-Rust offline `wf-world-core`
 * (zero render/window/network deps), validates WP-401/OUT-02 100-seed manifest (explicit rejected
 * seeds, zero silent reroll, load-order seam parity), RC-R-163 lifecycle & D-08 5-config sweep,
 * real CLI negative probes (`reject-version-mismatch`, `reject-dual-load`), unselected M4/future
 * decisions in frozen `planning/`, 8/8 negative controls, and strict read-only receipt parity.
 */
import { execFileSync, spawnSync } from 'node:child_process';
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

const CARGO_TOML = 'prototypes/world/wf-world-core/Cargo.toml';
const CARGO_LOCK = 'prototypes/world/wf-world-core/Cargo.lock';
const SRC_FILES = [
  'prototypes/world/wf-world-core/src/lib.rs',
  'prototypes/world/wf-world-core/src/main.rs',
  'prototypes/world/wf-world-core/src/seed.rs',
  'prototypes/world/wf-world-core/src/region.rs',
  'prototypes/world/wf-world-core/src/sweep.rs',
  'prototypes/world/wf-world-core/src/terrain.rs',
  'prototypes/world/wf-world-core/src/placement.rs',
];
const MANIFEST_PATH = 'prototypes/world/world-seed-manifest.v1.0.json';
const SWEEP_PATH = 'prototypes/world/region-lifecycle-and-sweep-report.v1.0.json';
const OUT_REL = 'prototypes/world/ap-401-01-world-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const FORBIDDEN_RE = /\b(wgpu|winit|bevy_render|bevy_pbr|ash|vulkan|x11|wayland|tokio|quinn|lightyear|renet|reqwest)\b/i;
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

function stripTimings(sweep) {
  if (!sweep) return null;
  const copy = JSON.parse(JSON.stringify(sweep));
  for (const c of copy.sweep_configs || []) {
    delete c.measured_gen_and_hash_us;
    delete c.measured_save_load_us;
  }
  return copy;
}

function runWorldProbes() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap401-01-'));
  const t0 = Date.now();
  try {
    const env = cargoEnv(tmpDir);
    const manifest = path.join(ROOT, CARGO_TOML);

    const treeRes = spawnSync('cargo', ['tree', '--manifest-path', manifest, '--offline', '--locked'], { env, encoding: 'utf8', timeout: 60000 });
    if (treeRes.status !== 0) throw new Error(`cargo_tree_failed:${treeRes.stderr}`);
    const forbidden = treeRes.stdout.match(FORBIDDEN_RE);

    const testRes = spawnSync('cargo', ['test', '--manifest-path', manifest, '--offline', '--locked'], { env, encoding: 'utf8', timeout: 120000 });
    if (testRes.status !== 0) throw new Error(`cargo_test_failed:${testRes.stdout}\n${testRes.stderr}`);

    const buildRes = spawnSync('cargo', ['build', '--release', '--manifest-path', manifest, '--bin', 'world_cli', '--offline', '--locked'], { env, encoding: 'utf8', timeout: 180000 });
    if (buildRes.status !== 0) throw new Error(`cargo_build_failed:${buildRes.stderr}`);

    const bin = path.join(tmpDir, 'release', 'world_cli');
    const catAbs = path.join(ROOT, CATALOG_PATH);

    const seedRes = spawnSync(bin, ['seed-manifest', catAbs], { env, encoding: 'utf8', timeout: 120000 });
    if (seedRes.status !== 0) throw new Error(`seed_manifest_cli_failed:${seedRes.stderr}`);
    const liveSeedManifest = JSON.parse(seedRes.stdout);

    const sweepRes = spawnSync(bin, ['sweep-lifecycle', catAbs], { env, encoding: 'utf8', timeout: 120000 });
    if (sweepRes.status !== 0) throw new Error(`sweep_lifecycle_cli_failed:${sweepRes.stderr}`);
    const liveSweep = JSON.parse(sweepRes.stdout);

    const verNeg = spawnSync(bin, ['reject-version-mismatch'], { env, encoding: 'utf8', timeout: 30000 });
    const dualNeg = spawnSync(bin, ['reject-dual-load'], { env, encoding: 'utf8', timeout: 30000 });

    return {
      elapsed_ms: Date.now() - t0,
      forbidden_deps_present: forbidden ? [forbidden[0]] : [],
      live_seed_manifest: liveSeedManifest,
      live_sweep: liveSweep,
      cli_neg_version: { status: verNeg.status, out: (verNeg.stdout || '').trim() },
      cli_neg_dual: { status: dualNeg.status, out: (dualNeg.stdout || '').trim() },
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function assertAp40101(gm3Acc, decDoc, savedManifest, savedSweep, probes, env) {
  if (!gm3Acc || gm3Acc.status !== 'accepted' || gm3Acc.accept_g_m3?.status !== 'accepted') {
    throw new Error('g_m3_not_accepted');
  }
  if (env.branch !== 'main' || !env.is_gm3_ancestor_head || !env.is_gm3_ancestor_remote) {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  }
  if (env.symlink_count > 0 || env.target_dir_count > 0) {
    throw new Error('repo_target_or_symlink_pollution');
  }
  if ((probes.forbidden_deps_present || []).length > 0) {
    throw new Error(`forbidden_render_deps:${probes.forbidden_deps_present.join(',')}`);
  }

  const m = probes.live_seed_manifest;
  if (!m || m.total_seeds !== 100 || m.passed_seeds + m.rejected_seeds !== 100) {
    throw new Error('invalid_seed_count');
  }
  if (m.silent_reroll !== false) {
    throw new Error('silent_reroll_detected');
  }
  if (m.biome_id !== 'biome.temperate_forest' || m.scope !== 'M6') {
    throw new Error('m7_biome_or_scope_leak');
  }
  if (m.content_catalog_sha256 !== EXPECTED_CATALOG_SHA) {
    throw new Error('catalog_sha_mismatch');
  }
  if (!m.load_order_parity_all_passed) {
    throw new Error('load_order_seam_drift');
  }
  if (m.rejected_seeds !== (m.rejected_seed_ids || []).length) {
    throw new Error('rejected_seed_list_mismatch');
  }
  if (savedManifest && JSON.stringify(savedManifest) !== JSON.stringify(m)) {
    throw new Error('seed_manifest_drift');
  }

  const sw = probes.live_sweep;
  if (!sw?.ownership_invariants_passed || sw.launch_player_scale_proven !== false) {
    throw new Error('sweep_ownership_or_scope_violation');
  }
  if ((sw.sweep_configs || []).length !== 5) {
    throw new Error('sweep_config_count_mismatch');
  }
  if (sw.sweep_configs.some(c => c.ownership_gaps_or_dupes !== 0 || !c.traversal_load_order_match || c.render_tile_coupled || c.launch_player_scale_proven)) {
    throw new Error('sweep_config_invariant_failed');
  }
  if (savedSweep && JSON.stringify(stripTimings(savedSweep)) !== JSON.stringify(stripTimings(sw))) {
    throw new Error('sweep_report_drift');
  }

  if (probes.cli_neg_version.status === 0 || !probes.cli_neg_version.out.includes('GENERATOR_VERSION_MISMATCH_NO_SILENT_REROLL')) {
    throw new Error('version_mismatch_not_rejected');
  }
  if (probes.cli_neg_dual.status === 0 || !probes.cli_neg_dual.out.includes('DUPLICATE_LOAD_REJECTED')) {
    throw new Error('dual_load_not_rejected');
  }

  for (const [did, gate] of UNSELECTED_DECISIONS) {
    const dec = (decDoc.decisions || []).find(d => d.id === did);
    if (!dec || dec.value_accepted !== false || dec.selection?.value !== null || dec.source_gate !== gate) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }
}

function runNegativeControls(gm3Acc, decDoc, savedManifest, savedSweep, probes, env) {
  const clone = v => JSON.parse(JSON.stringify(v));
  const cases = [
    {
      id: 'silent_reroll_rejected',
      fn: () => { const p = clone(probes); p.live_seed_manifest.silent_reroll = true; assertAp40101(gm3Acc, decDoc, null, savedSweep, p, env); },
      expect: 'silent_reroll_detected',
    },
    {
      id: 'load_order_seam_drift_rejected',
      fn: () => { const p = clone(probes); p.live_seed_manifest.load_order_parity_all_passed = false; assertAp40101(gm3Acc, decDoc, null, savedSweep, p, env); },
      expect: 'load_order_seam_drift',
    },
    {
      id: 'dual_load_accepted_rejected',
      fn: () => { const p = clone(probes); p.cli_neg_dual.status = 0; assertAp40101(gm3Acc, decDoc, savedManifest, savedSweep, p, env); },
      expect: 'dual_load_not_rejected',
    },
    {
      id: 'silent_generator_reroll_rejected',
      fn: () => { const p = clone(probes); p.cli_neg_version.status = 0; assertAp40101(gm3Acc, decDoc, savedManifest, savedSweep, p, env); },
      expect: 'version_mismatch_not_rejected',
    },
    {
      id: 'm7_biome_leak_rejected',
      fn: () => { const p = clone(probes); p.live_seed_manifest.biome_id = 'biome.rocky_uplands'; assertAp40101(gm3Acc, decDoc, null, savedSweep, p, env); },
      expect: 'm7_biome_or_scope_leak',
    },
    {
      id: 'forbidden_render_dep_rejected',
      fn: () => { const p = clone(probes); p.forbidden_deps_present = ['wgpu']; assertAp40101(gm3Acc, decDoc, savedManifest, savedSweep, p, env); },
      expect: 'forbidden_render_deps:wgpu',
    },
    {
      id: 'premature_d08_lock_rejected',
      fn: () => { const d = clone(decDoc); d.decisions.find(x => x.id === 'D-08').value_accepted = true; assertAp40101(gm3Acc, d, savedManifest, savedSweep, probes, env); },
      expect: 'premature_decision_lock:D-08',
    },
    {
      id: 'repo_target_dir_pollution_rejected',
      fn: () => { assertAp40101(gm3Acc, decDoc, savedManifest, savedSweep, probes, { ...env, target_dir_count: 1 }); },
      expect: 'repo_target_or_symlink_pollution',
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

  const gm3Acc = readJson(GM3_ACC_PATH);
  const decDoc = readJson(DECISIONS_PATH);
  const probes = runWorldProbes();

  if (writeMode) {
    fs.mkdirSync(path.dirname(path.join(ROOT, MANIFEST_PATH)), { recursive: true });
    fs.writeFileSync(path.join(ROOT, MANIFEST_PATH), JSON.stringify(probes.live_seed_manifest, null, 2) + '\n');
    fs.writeFileSync(path.join(ROOT, SWEEP_PATH), JSON.stringify(probes.live_sweep, null, 2) + '\n');
  }

  const savedManifest = readJson(MANIFEST_PATH);
  const savedSweep = readJson(SWEEP_PATH);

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

  assertAp40101(gm3Acc, decDoc, savedManifest, savedSweep, probes, env);
  const negControls = runNegativeControls(gm3Acc, decDoc, savedManifest, savedSweep, probes, env);

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (writeMode ? null : existing?.independent_review?.reviewer_conversation_id || null);

  if (writeMode) {
    const trackedInputs = [
      CATALOG_PATH,
      CARGO_TOML,
      CARGO_LOCK,
      ...SRC_FILES,
      MANIFEST_PATH,
      SWEEP_PATH,
      'prototypes/world/verify-ap-401-01-world.mjs',
    ];
    const inputHashes = Object.fromEntries(trackedInputs.map(p => [p, sha256File(p)]));
    const receipt = {
      schema_version: '1.0',
      work_package: 'WP-401',
      slice_id: 'AP-401-01',
      work_id: 'AP-401-01-A',
      review_id: 'AP-401-01-B',
      integration_id: 'AP-401-01-C',
      status: finalReviewer ? 'independently_reviewed' : 'self_tested',
      logical_write_set: ['prototypes/world/'],
      review_write_set: ['evidence/architecture-planning/AP-401-01/'],
      execution_baseline: GM3_SHA,
      command_binding_protocol: {
        type: 'argv_no_shell_interpolation',
        pinned_execution_head: GM3_SHA,
        adapter_path: 'prototypes/world/verify-ap-401-01-world.mjs',
        tool_version: process.version,
        argv: ['node', 'prototypes/world/verify-ap-401-01-world.mjs'],
        cwd: 'Wild-Fusion',
        bounded_timeout_ms: 180000,
        input_hashes: inputHashes,
        expected_positive: '100 preregistered seeds (zero silent reroll, load-order seam parity), RC-R-163 lifecycle & D-08 5-config sweep PASS, zero render/network deps, 8/8 negative controls',
        expected_negative: '8/8 injected negative controls rejected with exact semantic reason codes',
      },
      summary: {
        output_id: 'WP-401/OUT-02',
        total_seeds: probes.live_seed_manifest.total_seeds,
        passed_seeds: probes.live_seed_manifest.passed_seeds,
        rejected_seeds: probes.live_seed_manifest.rejected_seeds,
        rejected_seed_ids: probes.live_seed_manifest.rejected_seed_ids,
        seed_manifest_sha256: probes.live_seed_manifest.seed_manifest_sha256,
        sweep_report_digest_sha256: probes.live_sweep.report_digest_sha256,
        sweep_configs_count: probes.live_sweep.sweep_configs.length,
        launch_player_scale_proven: false,
        negative_controls_passed: `${negControls.detected}/${negControls.total}`,
        timing_note: 'measured_gen_and_hash_us and measured_save_load_us are excluded from strict read-only parity',
      },
      independent_review: finalReviewer
        ? {
            reviewer_conversation_id: finalReviewer,
            review_receipt_path: 'evidence/architecture-planning/AP-401-01/review-receipt.v1.0.json',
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
    tool: 'verify-ap-401-01-world.mjs',
    wrote_files: writeMode,
    status: 'PASS',
    on_disk_status: onDisk?.status || null,
    git_check: {
      branch: env.branch,
      head_sha: env.head_sha,
      remote_head_sha: env.remote_head_sha,
      ancestry_verified: env.is_gm3_ancestor_head && env.is_gm3_ancestor_remote,
    },
    seed_summary: {
      total: probes.live_seed_manifest.total_seeds,
      passed: probes.live_seed_manifest.passed_seeds,
      rejected: probes.live_seed_manifest.rejected_seeds,
      rejected_seed_ids: probes.live_seed_manifest.rejected_seed_ids,
      seed_manifest_sha256: probes.live_seed_manifest.seed_manifest_sha256,
    },
    sweep_digest_sha256: probes.live_sweep.report_digest_sha256,
    zero_render_deps: true,
    negative_controls: negControls,
  }, null, 2));
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
