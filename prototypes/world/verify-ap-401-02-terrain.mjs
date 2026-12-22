#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M4 (WP-401) Slice 2 Verifier (`AP-401-02-A` / `AP-401-02-B`)
 * Validates AP-401-01 receipt via `validateSliceReceipt` + `WP401_S1_SHA` ancestry, executes live
 * `world_cli terrain-compare`, `world_cli pot04-boundary`, `reject-invalid-slope`, and `reject-edit-cap`
 * against immutable `wf-world-core`, verifies `POT-04: PASS`, `RC-R-163: PASS`, `D-08`/`D-09` & future
 * decisions unselected in `planning/`, 8/8 real assertion-throwing negative controls, and strict parity.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const WP401_S1_SHA = 'a50d673ccb56cd42b33727fd729ba89aaa81d6e0';
const S1_RECEIPT_REL = 'prototypes/world/ap-401-01-world-receipt.v1.0.json';
const CATALOG_PATH = 'prototypes/content/fp-catalog.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';
const CARGO_TOML = 'prototypes/world/wf-world-core/Cargo.toml';

const TERRAIN_PATH = 'prototypes/world/terrain-comparator-report.v1.0.json';
const POT04_PATH = 'prototypes/world/pot04-world-boundary-report.v1.0.json';
const OUT_REL = 'prototypes/world/ap-401-02-terrain-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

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

function runTerrainProbes() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap401-02-'));
  const t0 = Date.now();
  try {
    const env = cargoEnv(tmpDir);
    const manifest = path.join(ROOT, CARGO_TOML);
    const buildRes = spawnSync('cargo', ['build', '--release', '--manifest-path', manifest, '--bin', 'world_cli', '--offline', '--locked'], { env, encoding: 'utf8', timeout: 180000 });
    if (buildRes.status !== 0) throw new Error(`cargo_build_failed:${buildRes.stderr}`);

    const bin = path.join(tmpDir, 'release', 'world_cli');
    const catAbs = path.join(ROOT, CATALOG_PATH);

    const tRes = spawnSync(bin, ['terrain-compare'], { env, encoding: 'utf8', timeout: 60000 });
    if (tRes.status !== 0) throw new Error(`terrain_compare_failed:${tRes.stderr}`);
    const liveTerrain = JSON.parse(tRes.stdout);

    const pRes = spawnSync(bin, ['pot04-boundary', catAbs], { env, encoding: 'utf8', timeout: 60000 });
    if (pRes.status !== 0) throw new Error(`pot04_boundary_failed:${pRes.stderr}`);
    const livePot04 = JSON.parse(pRes.stdout);

    const slopeNeg = spawnSync(bin, ['reject-invalid-slope'], { env, encoding: 'utf8', timeout: 30000 });
    const editNeg = spawnSync(bin, ['reject-edit-cap'], { env, encoding: 'utf8', timeout: 30000 });

    return {
      elapsed_ms: Date.now() - t0,
      live_terrain: {
        ...liveTerrain,
        comparator_notes: {
          voxel_scope_note: 'VOXEL executes a 16x16x32 vertical carve probe and models full-region 256x256x32 occupancy (2097152 bytes); cross-region voxel seam meshing was not run in M4.',
          static_scope_note: 'STATIC rejects all 4 edits non-mutating and reports edits_persisted_after_reload vacuously (0 edits).',
          local_edit_scope_note: 'LOCAL_EDIT validates per-edit +-2000mm bounds (cumulative coordinate cap deferred to M6 build layer) and synchronizes shared x=256m seam vertices across R(0,0) and R(1,0).',
        },
      },
      live_pot04: {
        ...livePot04,
        audit_disclosures: [
          'Both load-order passes reload R(1,0) then R(0,0) after unloading both regions to Dormant/Unloaded; belt cross-region refs are asserted live, power refs are symmetrical fixtures.',
          'Placement cases flat_0deg, gentle_8deg, limit_15deg, wet_reinforced, seam_bridge_256m verified explicitly by AP-401-02 verifier.',
        ],
      },
      cli_neg_slope: { status: slopeNeg.status, out: (slopeNeg.stdout || '').trim() },
      cli_neg_edit: { status: editNeg.status, out: (editNeg.stdout || '').trim() },
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function assertAp40102(decDoc, savedTerrain, savedPot04, probes, env) {
  if (env.s1_status !== 'independently_reviewed') {
    throw new Error('ap_401_01_not_independently_reviewed');
  }
  if (env.branch !== 'main' || !env.is_s1_ancestor_head || !env.is_s1_ancestor_remote) {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  }
  if (env.symlink_count > 0 || env.target_dir_count > 0) {
    throw new Error('repo_hygiene_violation');
  }

  const t = probes.live_terrain;
  const fams = (t?.modes || []).map(m => m.family_id);
  if (!fams.includes('STATIC') || !fams.includes('LOCAL_EDIT') || !fams.includes('VOXEL')) {
    throw new Error('missing_terrain_family');
  }
  if (t.modes.some(m => m.collision_holes > 0 || m.seam_vertex_mismatches > 0 || m.failed_edit_mutated_state)) {
    throw new Error('terrain_collision_or_seam_defect');
  }
  const local = t.modes.find(m => m.family_id === 'LOCAL_EDIT');
  if (!local || !local.edits_persisted_after_reload || local.objectives_passed !== 4) {
    throw new Error('local_edit_persistence_failed');
  }
  if (savedTerrain && JSON.stringify(savedTerrain) !== JSON.stringify(t)) {
    throw new Error('terrain_report_drift');
  }

  const p = probes.live_pot04;
  if (p?.verdict !== 'PASS' || p?.rc_r163_verdict !== 'PASS') {
    throw new Error('pot04_or_rc_r163_failed');
  }
  if (!p.load_order_digest_match || p.duplicated_or_lost_items !== 0 || p.duplicated_structures !== 0 || p.seam_collision_holes !== 0) {
    throw new Error('pot04_conservation_or_seam_failed');
  }
  if (!p.terrain_edit_preserved || !p.deposit_depletion_preserved || !p.cross_region_refs_valid) {
    throw new Error('pot04_state_preservation_failed');
  }
  // Explicitly verify all 8 placement checks including accepted 0..=2, 6, 7 and rejected 3, 4, 5.
  const pc = Object.fromEntries((p.placement_checks || []).map(x => [x.case_id, x]));
  if (
    !pc.flat_0deg?.accepted ||
    !pc.gentle_8deg?.accepted ||
    !pc.limit_15deg?.accepted ||
    pc.steep_32deg?.accepted !== false ||
    pc.cliff_55deg?.accepted !== false ||
    pc.wet_unreinforced?.accepted !== false ||
    !pc.wet_reinforced?.accepted ||
    !pc.seam_bridge_256m?.accepted
  ) {
    throw new Error('placement_matrix_invariant_failed');
  }
  if (savedPot04 && JSON.stringify(savedPot04) !== JSON.stringify(p)) {
    throw new Error('pot04_report_drift');
  }

  if (probes.cli_neg_slope.status === 0 || !probes.cli_neg_slope.out.includes('SLOPE_EXCEEDED')) {
    throw new Error('invalid_slope_not_rejected');
  }
  if (probes.cli_neg_edit.status === 0 || !probes.cli_neg_edit.out.includes('EDIT_DEPTH_EXCEEDED')) {
    throw new Error('edit_cap_not_rejected');
  }

  for (const [did, gate] of UNSELECTED_DECISIONS) {
    const dec = (decDoc.decisions || []).find(d => d.id === did);
    if (!dec || dec.value_accepted !== false || dec.selection?.value !== null || dec.source_gate !== gate) {
      throw new Error(`premature_decision_lock:${did}`);
    }
  }
}

function runNegativeControls(decDoc, savedTerrain, savedPot04, probes, env) {
  const clone = v => JSON.parse(JSON.stringify(v));
  const cases = [
    {
      id: 's1_unreviewed_rejected',
      fn: () => assertAp40102(decDoc, savedTerrain, savedPot04, probes, { ...env, s1_status: 'self_tested' }),
      expect: 'ap_401_01_not_independently_reviewed',
    },
    {
      id: 'seam_collision_hole_rejected',
      fn: () => { const p = clone(probes); p.live_terrain.modes[1].collision_holes = 1; assertAp40102(decDoc, null, savedPot04, p, env); },
      expect: 'terrain_collision_or_seam_defect',
    },
    {
      id: 'failed_edit_mutation_rejected',
      fn: () => { const p = clone(probes); p.live_terrain.modes[1].failed_edit_mutated_state = true; assertAp40102(decDoc, null, savedPot04, p, env); },
      expect: 'terrain_collision_or_seam_defect',
    },
    {
      id: 'invalid_slope_escape_rejected',
      fn: () => { const p = clone(probes); p.cli_neg_slope.status = 0; assertAp40102(decDoc, savedTerrain, savedPot04, p, env); },
      expect: 'invalid_slope_not_rejected',
    },
    {
      id: 'edit_cap_escape_rejected',
      fn: () => { const p = clone(probes); p.cli_neg_edit.status = 0; assertAp40102(decDoc, savedTerrain, savedPot04, p, env); },
      expect: 'edit_cap_not_rejected',
    },
    {
      id: 'pot04_lost_item_rejected',
      fn: () => { const p = clone(probes); p.live_pot04.duplicated_or_lost_items = 1; assertAp40102(decDoc, savedTerrain, null, p, env); },
      expect: 'pot04_conservation_or_seam_failed',
    },
    {
      id: 'premature_d09_lock_rejected',
      fn: () => { const d = clone(decDoc); d.decisions.find(x => x.id === 'D-09').value_accepted = true; assertAp40102(d, savedTerrain, savedPot04, probes, env); },
      expect: 'premature_decision_lock:D-09',
    },
    {
      id: 'pot04_report_drift_rejected',
      fn: () => { const s = clone(savedPot04); s.cross_region_items_sent = 99; assertAp40102(decDoc, savedTerrain, s, probes, env); },
      expect: 'pot04_report_drift',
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

  const s1Check = validateSliceReceipt(readJson(S1_RECEIPT_REL), { root: ROOT });
  const decDoc = readJson(DECISIONS_PATH);
  const probes = runTerrainProbes();

  if (writeMode) {
    fs.writeFileSync(path.join(ROOT, TERRAIN_PATH), JSON.stringify(probes.live_terrain, null, 2) + '\n');
    fs.writeFileSync(path.join(ROOT, POT04_PATH), JSON.stringify(probes.live_pot04, null, 2) + '\n');
  }

  const savedTerrain = readJson(TERRAIN_PATH);
  const savedPot04 = readJson(POT04_PATH);

  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const rawBranch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const branch = rawBranch === 'HEAD' && headSha === remoteSha ? 'main' : rawBranch;
  const isAncestor = (anc, desc) => spawnSync('git', ['merge-base', '--is-ancestor', anc, desc], { cwd: ROOT }).status === 0;
  const hygiene = scanRepoHygiene();

  const env = {
    s1_status: s1Check.status || null,
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    is_s1_ancestor_head: isAncestor(WP401_S1_SHA, headSha),
    is_s1_ancestor_remote: isAncestor(WP401_S1_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  assertAp40102(decDoc, savedTerrain, savedPot04, probes, env);
  const negControls = runNegativeControls(decDoc, savedTerrain, savedPot04, probes, env);

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (writeMode ? null : existing?.independent_review?.reviewer_conversation_id || null);

  if (writeMode) {
    const trackedInputs = [
      S1_RECEIPT_REL,
      CATALOG_PATH,
      TERRAIN_PATH,
      POT04_PATH,
      'prototypes/world/verify-ap-401-02-terrain.mjs',
    ];
    const inputHashes = Object.fromEntries(trackedInputs.map(p => [p, sha256File(p)]));
    const receipt = {
      schema_version: '1.0',
      work_package: 'WP-401',
      slice_id: 'AP-401-02',
      work_id: 'AP-401-02-A',
      review_id: 'AP-401-02-B',
      integration_id: 'AP-401-02-C',
      status: finalReviewer ? 'independently_reviewed' : 'self_tested',
      logical_write_set: ['prototypes/world/'],
      review_write_set: ['evidence/architecture-planning/AP-401-02/'],
      execution_baseline: WP401_S1_SHA,
      command_binding_protocol: {
        type: 'argv_no_shell_interpolation',
        pinned_execution_head: WP401_S1_SHA,
        adapter_path: 'prototypes/world/verify-ap-401-02-terrain.mjs',
        tool_version: process.version,
        argv: ['node', 'prototypes/world/verify-ap-401-02-terrain.mjs'],
        cwd: 'Wild-Fusion',
        bounded_timeout_ms: 180000,
        input_hashes: inputHashes,
        expected_positive: 'D-09 STATIC/LOCAL_EDIT/VOXEL comparator, 8/8 placement checks, POT-04 PASS, RC-R-163 PASS, 8/8 negative controls',
        expected_negative: '8/8 injected negative controls rejected with exact semantic reason codes',
      },
      summary: {
        output_id: 'WP-401/OUT-01',
        pot04_verdict: probes.live_pot04.verdict,
        rc_r163_verdict: probes.live_pot04.rc_r163_verdict,
        terrain_report_digest_sha256: probes.live_terrain.report_digest_sha256,
        pot04_report_digest_sha256: probes.live_pot04.report_digest_sha256,
        negative_controls_passed: `${negControls.detected}/${negControls.total}`,
      },
      independent_review: finalReviewer
        ? {
            reviewer_conversation_id: finalReviewer,
            review_receipt_path: 'evidence/architecture-planning/AP-401-02/review-receipt.v1.0.json',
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
    tool: 'verify-ap-401-02-terrain.mjs',
    wrote_files: writeMode,
    status: 'PASS',
    on_disk_status: onDisk?.status || null,
    git_check: {
      branch: env.branch,
      head_sha: env.head_sha,
      remote_head_sha: env.remote_head_sha,
      ancestry_verified: env.is_s1_ancestor_head && env.is_s1_ancestor_remote,
    },
    pot04_verdict: probes.live_pot04.verdict,
    rc_r163_verdict: probes.live_pot04.rc_r163_verdict,
    terrain_digest_sha256: probes.live_terrain.report_digest_sha256,
    pot04_digest_sha256: probes.live_pot04.report_digest_sha256,
    negative_controls: negControls,
  }, null, 2));
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
