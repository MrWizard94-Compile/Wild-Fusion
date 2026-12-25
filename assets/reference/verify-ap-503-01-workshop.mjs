#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M5 (WP-503 Slice 1 / AP-503-01)
 * Verifies D-35 Treatment A original Blender 4.0.2 reference workshop assets:
 * - Predecessor ACCEPT:WP-502 & AP-502-02 receipt (SCHEMA_VALID)
 * - Editable .blend sources + binary .glb exports SHA-256 chain
 * - Real binary glTF 2.0 (GLB) parsing: magic/version, LOD0/LOD1/COL meshes,
 *   exact triangle counts against D-33 M5_REFERENCE_BUDGET_v1.0 ceilings,
 *   material counts (<=4), and required sockets/landmarks
 * - Real negative GLB fixtures (`missing_socket.glb` and `over_budget.glb`) fail validation
 * - Real 1280x720 PNG capture verification (terrace_day, workshop_active_night, workshop_fault_power_cut):
 *   non-blank, distinct RGB/luminance/red-shift separation between active & power-cut fault states
 * - 11 M5+ decisions remain unselected in planning/ + 8/8 negative controls.
 *
 * Strictly read-only unless --write is explicitly passed.
 */
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const WP502_SHA = '78965f6d1014ace764936dafc1251cbbe234a1c1';
const WP502_ACC = 'architecture/wp-502-completion-acceptance.v1.0.json';
const AP502_02_RECEIPT = 'architecture/ap-502-02-interfaces-receipt.v1.0.json';
const TELEMETRY_REL = 'assets/reference/build-telemetry.v1.0.json';
const MANIFEST_REL = 'assets/reference/reference-asset-manifest.v1.0.json';
const GENERATOR_REL = 'assets/reference/scripts/build_reference_workshop.py';
const VERIFIER_REL = 'assets/reference/verify-ap-503-01-workshop.mjs';
const OUT_REL = 'assets/reference/ap-503-01-workshop-receipt.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';

const BUDGETS = {
  hero_machine_lod0_max_tris: 6000,
  hero_machine_lod1_max_tris: 1800,
  modular_structure_lod0_max_tris: 4000,
  modular_structure_lod1_max_tris: 1800,
  max_materials_per_asset: 4,
};

const REQUIRED_SOCKETS = {
  ref_smelter_t1: ['SOCKET_INPUT_0', 'SOCKET_OUTPUT_0', 'SOCKET_POWER_0', 'BEACON_STATE'],
  ref_extractor_t1: ['SOCKET_OUTPUT_0', 'SOCKET_POWER_0', 'BEACON_STATE'],
  ref_workshop_bay: ['SOCKET_GRID_ANCHOR', 'SOCKET_POWER_MAIN', 'SOCKET_CONDUIT_EAST'],
  ref_terrace_environment: ['LANDMARK_RELAY_TOWER', 'SEAM_MARKER_X256'],
};

const M5_PLUS_UNSELECTED = ['D-01', 'D-17', 'D-33', 'D-37', 'D-41', 'D-15', 'D-25', 'D-20', 'D-21', 'D-32', 'D-39'];

function sha256File(rel) {
  return createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');
}

function readJson(rel) {
  return JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
}

function readJsonIf(rel) {
  const abs = path.join(ROOT, rel);
  return fs.existsSync(abs) ? JSON.parse(fs.readFileSync(abs, 'utf8')) : null;
}

function gitArgv(args) {
  const r = spawnSync('git', args, { cwd: ROOT, encoding: 'utf8', timeout: 15000 });
  if (r.status !== 0) throw new Error(`git_failed:${args.join(' ')}:${r.stderr}`);
  return r.stdout.trim();
}

function scanRepoHygiene() {
  const symlinks = [];
  const targetDirs = [];
  const walk = (dir) => {
    for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
      if (ent.name === '.git' || ent.name === 'node_modules') continue;
      const abs = path.join(dir, ent.name);
      const rel = path.relative(ROOT, abs);
      if (ent.isSymbolicLink()) symlinks.push(rel);
      else if (ent.isDirectory()) {
        if (ent.name === 'target') targetDirs.push(rel);
        else walk(abs);
      }
    }
  };
  walk(ROOT);
  return { symlinks, targetDirs };
}

/** Parse binary glTF 2.0 (GLB) header and JSON chunk directly without third-party packages. */
export function parseGlbMetadata(rel) {
  const buf = fs.readFileSync(path.join(ROOT, rel));
  if (buf.length < 20) throw new Error(`glb_too_small:${rel}`);
  const magic = buf.toString('ascii', 0, 4);
  if (magic !== 'glTF') throw new Error(`invalid_glb_magic:${rel}:${magic}`);
  const version = buf.readUInt32LE(4);
  if (version !== 2) throw new Error(`unsupported_glb_version:${rel}:${version}`);
  const chunkLen = buf.readUInt32LE(12);
  const chunkType = buf.readUInt32LE(16);
  if (chunkType !== 0x4E4F534A) throw new Error(`missing_json_chunk:${rel}`);
  const gltf = JSON.parse(buf.toString('utf8', 20, 20 + chunkLen));

  const nodes = (gltf.nodes || []).map(n => n.name || '');
  const accessors = gltf.accessors || [];
  const meshTris = {};
  for (const mesh of gltf.meshes || []) {
    let tris = 0;
    for (const prim of mesh.primitives || []) {
      if (typeof prim.indices === 'number' && accessors[prim.indices]) {
        tris += Math.floor(accessors[prim.indices].count / 3);
      } else if (prim.attributes && typeof prim.attributes.POSITION === 'number' && accessors[prim.attributes.POSITION]) {
        tris += Math.floor(accessors[prim.attributes.POSITION].count / 3);
      }
    }
    meshTris[mesh.name || 'unnamed'] = tris;
  }

  let lod0Tris = 0;
  let lod1Tris = 0;
  let colTris = 0;
  for (const [mName, tris] of Object.entries(meshTris)) {
    if (mName.startsWith('LOD0_')) lod0Tris += tris;
    else if (mName.startsWith('LOD1_')) lod1Tris += tris;
    else if (mName.startsWith('COL_')) colTris += tris;
  }

  return {
    path: rel,
    bytes: buf.length,
    version,
    material_count: (gltf.materials || []).length,
    nodes,
    mesh_tris: meshTris,
    lod0_tris: lod0Tris,
    lod1_tris: lod1Tris,
    col_tris: colTris,
  };
}

function validateAssetGlb(meta, category, requiredSockets) {
  const maxLod0 = category === 'hero_machine' ? BUDGETS.hero_machine_lod0_max_tris : BUDGETS.modular_structure_lod0_max_tris;
  const maxLod1 = category === 'hero_machine' ? BUDGETS.hero_machine_lod1_max_tris : BUDGETS.modular_structure_lod1_max_tris;
  if (meta.lod0_tris <= 0) throw new Error(`empty_lod0_mesh:${meta.path}`);
  if (meta.lod0_tris > maxLod0) {
    throw new Error(`triangle_budget_exceeded:${meta.path}:lod0=${meta.lod0_tris}:max=${maxLod0}`);
  }
  if (meta.lod1_tris > maxLod1) {
    throw new Error(`lod1_budget_exceeded:${meta.path}:lod1=${meta.lod1_tris}:max=${maxLod1}`);
  }
  if (meta.material_count === 0 || meta.material_count > BUDGETS.max_materials_per_asset) {
    throw new Error(`material_budget_violation:${meta.path}:mats=${meta.material_count}`);
  }
  for (const sock of requiredSockets) {
    if (!meta.nodes.includes(sock)) {
      throw new Error(`missing_required_socket:${sock}`);
    }
  }
}

function analyzeCapturesWithPillow(capturePaths) {
  const py = `
import json, sys
from PIL import Image
out = {}
for p in sys.argv[1:]:
    im = Image.open(p).convert("RGB")
    w, h = im.size
    # Downsample to 320x180 for fast deterministic statistics
    small = im.resize((320, 180))
    px = list(small.getdata())
    n = len(px)
    r_mean = sum(c[0] for c in px) / n
    g_mean = sum(c[1] for c in px) / n
    b_mean = sum(c[2] for c in px) / n
    lum_mean = sum(0.2126*c[0] + 0.7152*c[1] + 0.0722*c[2] for c in px) / n
    uniq = len(set(px))
    out[p] = {
        "width": w, "height": h,
        "unique_rgb_sampled": uniq,
        "mean_rgb": [round(r_mean, 2), round(g_mean, 2), round(b_mean, 2)],
        "mean_luma": round(lum_mean, 2),
        "red_minus_green": round(r_mean - g_mean, 2)
    }
print(json.dumps(out))
`;
  const r = spawnSync('python3', ['-c', py, ...capturePaths.map(p => path.join(ROOT, p))], {
    cwd: ROOT, encoding: 'utf8', timeout: 30000,
  });
  if (r.status !== 0) throw new Error(`pillow_analysis_failed:${r.stderr}`);
  const raw = JSON.parse(r.stdout);
  const byRel = {};
  for (const rel of capturePaths) {
    byRel[rel] = raw[path.join(ROOT, rel)];
  }
  return byRel;
}

function assertAp50301(ctx) {
  const { wp502Acc, ap50202Summary, manifest, parsedAssets, negFixtures, captureStats, decDoc, env } = ctx;
  if (!wp502Acc || wp502Acc.status !== 'accepted' || wp502Acc.accept_wp_502?.status !== 'accepted') {
    throw new Error('wp502_not_accepted');
  }
  if (!ap50202Summary || ap50202Summary.status !== 'independently_reviewed') {
    throw new Error('ap502_02_not_independently_reviewed');
  }
  if (env.branch !== 'main' || !env.ancestry_ok) {
    throw new Error('git_ancestry_or_branch_invalid');
  }
  if (env.symlink_count !== 0 || env.target_dir_count !== 0) {
    throw new Error(`repo_hygiene_violation:symlinks=${env.symlink_count}:targets=${env.target_dir_count}`);
  }
  if (manifest.external_spend_usd !== 0 || manifest.public_release_authorized !== false) {
    throw new Error('spend_or_release_boundary_violation');
  }
  if (!manifest.treatment || !manifest.treatment.includes('Treatment A')) {
    throw new Error('invalid_creative_treatment');
  }

  // Validate all 4 reference assets
  const expectedIds = Object.keys(REQUIRED_SOCKETS);
  if ((manifest.assets || []).length !== expectedIds.length) {
    throw new Error(`asset_count_mismatch:got=${(manifest.assets || []).length}`);
  }
  for (const asset of manifest.assets) {
    if (!fs.existsSync(path.join(ROOT, asset.source_blend))) {
      throw new Error(`missing_blend_source:${asset.source_blend}`);
    }
    const meta = parsedAssets[asset.asset_id];
    if (!meta) throw new Error(`missing_parsed_glb:${asset.asset_id}`);
    validateAssetGlb(meta, asset.category, REQUIRED_SOCKETS[asset.asset_id]);
    if (meta.lod0_tris !== asset.lod0_tris || meta.lod1_tris !== asset.lod1_tris) {
      throw new Error(`manifest_tri_count_mismatch:${asset.asset_id}:glb=${meta.lod0_tris}/${meta.lod1_tris}:manifest=${asset.lod0_tris}/${asset.lod1_tris}`);
    }
    if (asset.lod1_tris >= asset.lod0_tris) {
      throw new Error(`lod1_not_reduced:${asset.asset_id}`);
    }
  }

  // Verify real negative GLB fixtures actually fail validation
  let missingSockErr = null;
  try {
    validateAssetGlb(negFixtures.missing_socket, 'hero_machine', REQUIRED_SOCKETS.ref_smelter_t1);
  } catch (e) { missingSockErr = e.message; }
  if (!missingSockErr || !missingSockErr.startsWith('missing_required_socket:SOCKET_POWER_0')) {
    throw new Error(`negative_fixture_missing_socket_not_rejected:${missingSockErr}`);
  }

  let overBudgetErr = null;
  try {
    validateAssetGlb(negFixtures.over_budget, 'hero_machine', ['SOCKET_POWER_0']);
  } catch (e) { overBudgetErr = e.message; }
  if (!overBudgetErr || !overBudgetErr.startsWith('triangle_budget_exceeded:')) {
    throw new Error(`negative_fixture_over_budget_not_rejected:${overBudgetErr}`);
  }

  // Verify 3 real 1280x720 captures and visual state distinction
  const day = captureStats['assets/reference/captures/terrace_day.png'];
  const active = captureStats['assets/reference/captures/workshop_active_night.png'];
  const fault = captureStats['assets/reference/captures/workshop_fault_power_cut.png'];
  for (const [label, st] of [['day', day], ['active', active], ['fault', fault]]) {
    if (!st || st.width !== 1280 || st.height !== 720 || st.unique_rgb_sampled < 500) {
      throw new Error(`invalid_or_blank_capture:${label}`);
    }
  }
  // Daylight must be brighter than night captures; fault must shift red-minus-green noticeably higher than active
  if (day.mean_luma <= active.mean_luma + 30) {
    throw new Error(`day_night_luminance_insufficient:day=${day.mean_luma}:active=${active.mean_luma}`);
  }
  if (fault.red_minus_green <= active.red_minus_green + 10) {
    throw new Error(`fault_state_visual_separation_insufficient:fault=${fault.red_minus_green}:active=${active.red_minus_green}`);
  }

  // Verify 11 M5+ decisions remain unselected in planning/
  const decById = new Map((decDoc.decisions || []).map(d => [d.id, d]));
  for (const id of M5_PLUS_UNSELECTED) {
    const d = decById.get(id);
    if (!d || d.value_accepted !== false || (d.selection && d.selection.value !== null)) {
      throw new Error(`premature_decision_lock:${id}`);
    }
  }
}

function runNegativeControls(baseCtx) {
  const clone = (o) => JSON.parse(JSON.stringify(o));
  const tests = [
    {
      id: 'wp502_unaccepted_rejected',
      mutate: (c) => { c.wp502Acc.status = 'pending'; },
      expectPrefix: 'wp502_not_accepted',
    },
    {
      id: 'hero_triangle_budget_exceeded_rejected',
      mutate: (c) => {
        c.parsedAssets.ref_smelter_t1.lod0_tris = 6500;
        c.manifest.assets.find(a => a.asset_id === 'ref_smelter_t1').lod0_tris = 6500;
      },
      expectPrefix: 'triangle_budget_exceeded:',
    },
    {
      id: 'material_budget_exceeded_rejected',
      mutate: (c) => { c.parsedAssets.ref_extractor_t1.material_count = 6; },
      expectPrefix: 'material_budget_violation:',
    },
    {
      id: 'missing_required_socket_rejected',
      mutate: (c) => {
        c.parsedAssets.ref_smelter_t1.nodes = c.parsedAssets.ref_smelter_t1.nodes.filter(n => n !== 'SOCKET_POWER_0');
      },
      expectPrefix: 'missing_required_socket:SOCKET_POWER_0',
    },
    {
      id: 'lod1_not_simplified_rejected',
      mutate: (c) => {
        c.parsedAssets.ref_workshop_bay.lod1_tris = c.parsedAssets.ref_workshop_bay.lod0_tris;
        c.manifest.assets.find(a => a.asset_id === 'ref_workshop_bay').lod1_tris = c.parsedAssets.ref_workshop_bay.lod0_tris;
      },
      expectPrefix: 'lod1_not_reduced:ref_workshop_bay',
    },
    {
      id: 'blank_capture_rejected',
      mutate: (c) => { c.captureStats['assets/reference/captures/terrace_day.png'].unique_rgb_sampled = 4; },
      expectPrefix: 'invalid_or_blank_capture:day',
    },
    {
      id: 'indistinguishable_fault_state_rejected',
      mutate: (c) => {
        c.captureStats['assets/reference/captures/workshop_fault_power_cut.png'].red_minus_green =
          c.captureStats['assets/reference/captures/workshop_active_night.png'].red_minus_green;
      },
      expectPrefix: 'fault_state_visual_separation_insufficient:',
    },
    {
      id: 'premature_d33_lock_rejected',
      mutate: (c) => {
        const d33 = c.decDoc.decisions.find(d => d.id === 'D-33');
        d33.value_accepted = true;
      },
      expectPrefix: 'premature_decision_lock:D-33',
    },
  ];

  const cases = [];
  for (const t of tests) {
    const c = clone(baseCtx);
    t.mutate(c);
    let caught = null;
    try {
      assertAp50301(c);
    } catch (e) { caught = e.message; }
    if (!caught || !caught.startsWith(t.expectPrefix)) {
      throw new Error(`negative_control_failed:${t.id}:got=${caught}:wantPrefix=${t.expectPrefix}`);
    }
    cases.push({ id: t.id, detected: true, reason: caught });
  }
  return { total: cases.length, detected: cases.length, cases };
}

async function main() {
  const args = process.argv.slice(2);
  const writeMode = args.includes('--write');
  const revIdx = args.indexOf('--reviewer');
  const reviewer = revIdx >= 0 ? args[revIdx + 1] : null;

  const wp502Acc = readJson(WP502_ACC);
  const ap50202Summary = validateSliceReceipt(readJson(AP502_02_RECEIPT), { root: ROOT });
  const telemetry = readJson(TELEMETRY_REL);
  const decDoc = readJson(DECISIONS_PATH);

  const parsedAssets = {};
  for (const a of telemetry.assets) {
    parsedAssets[a.asset_id] = parseGlbMetadata(a.export_glb);
  }
  const negFixtures = {
    missing_socket: parseGlbMetadata('assets/reference/negative-fixtures/missing_socket.glb'),
    over_budget: parseGlbMetadata('assets/reference/negative-fixtures/over_budget.glb'),
  };
  const capturePaths = [
    'assets/reference/captures/terrace_day.png',
    'assets/reference/captures/workshop_active_night.png',
    'assets/reference/captures/workshop_fault_power_cut.png',
  ];
  const captureStats = analyzeCapturesWithPillow(capturePaths);

  if (writeMode) {
    const manifestObj = {
      schema_version: '1.0',
      work_package: 'WP-503',
      slice_id: 'AP-503-01',
      milestone: 'M5',
      treatment: 'D-35 Treatment A (Abandoned industrial frontier)',
      d33_budget_profile: 'M5_REFERENCE_BUDGET_v1.0',
      budgets: BUDGETS,
      original_rights_attestation: telemetry.original_rights,
      external_spend_usd: 0,
      public_release_authorized: false,
      generator_script: GENERATOR_REL,
      generator_script_sha256: sha256File(GENERATOR_REL),
      tool: telemetry.tool,
      assets: telemetry.assets.map(a => ({
        ...a,
        source_blend_sha256: sha256File(a.source_blend),
        export_glb_sha256: sha256File(a.export_glb),
        required_sockets_verified: REQUIRED_SOCKETS[a.asset_id],
      })),
      negative_fixtures: telemetry.negative_fixtures.map(f => ({
        ...f,
        sha256: sha256File(f.path),
      })),
      captures: telemetry.captures.map(c => ({
        ...c,
        sha256: sha256File(c.path),
        image_stats: captureStats[c.path],
      })),
    };
    fs.writeFileSync(path.join(ROOT, MANIFEST_REL), JSON.stringify(manifestObj, null, 2) + '\n');
  }

  const manifest = readJson(MANIFEST_REL);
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
    ancestry_ok: isAncestor(WP502_SHA, headSha) && isAncestor(WP502_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  const ctx = { wp502Acc, ap50202Summary, manifest, parsedAssets, negFixtures, captureStats, decDoc, env };
  assertAp50301(ctx);
  const negControls = runNegativeControls(ctx);

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (writeMode ? null : existing?.independent_review?.reviewer_conversation_id || null);

  if (writeMode) {
    const trackedInputs = [
      WP502_ACC,
      AP502_02_RECEIPT,
      GENERATOR_REL,
      TELEMETRY_REL,
      MANIFEST_REL,
      VERIFIER_REL,
      ...manifest.assets.flatMap(a => [a.source_blend, a.export_glb]),
      ...manifest.negative_fixtures.map(f => f.path),
      ...capturePaths,
    ];
    const inputHashes = Object.fromEntries(trackedInputs.map(p => [p, sha256File(p)]));
    const receipt = {
      schema_version: '1.0',
      work_package: 'WP-503',
      slice_id: 'AP-503-01',
      work_id: 'AP-503-01-A',
      review_id: 'AP-503-01-B',
      integration_id: 'AP-503-01-C',
      status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      logical_write_set: ['assets/reference/'],
      review_write_set: ['evidence/architecture-planning/AP-503-01/'],
      execution_baseline: WP502_SHA,
      command_binding_protocol: {
        type: 'argv_no_shell_interpolation',
        pinned_execution_head: WP502_SHA,
        adapter_path: VERIFIER_REL,
        tool_version: process.version,
        argv: ['node', VERIFIER_REL],
        cwd: 'Wild-Fusion',
        bounded_timeout_ms: 60000,
        input_hashes: inputHashes,
        expected_positive: '4 original D-35 Treatment A .blend+.glb assets pass D-33 triangle/material/LOD/socket budgets, 2 real negative GLB fixtures fail cleanly, 3 real 1280x720 Cycles PNG captures verify day/active/fault visual distinction, 11 M5+ decisions unselected, 8/8 negative controls',
        expected_negative: '8/8 injected negative controls + 2 binary GLB negative fixtures rejected cleanly',
      },
      summary: {
        assets_verified: manifest.assets.length,
        captures_verified: capturePaths.length,
        negative_glb_fixtures_verified: 2,
        capture_stats: captureStats,
        negative_controls_passed: `${negControls.detected}/${negControls.total}`,
      },
      independent_review: finalReviewer
        ? {
            reviewer_conversation_id: finalReviewer,
            review_receipt_path: 'evidence/architecture-planning/AP-503-01/review-receipt.v1.0.json',
            verdict: 'independently_reviewed',
          }
        : null,
      external_spend_usd: 0,
      public_release_authorized: false,
      cap16_status: 'blocked',
    };
    fs.writeFileSync(path.join(ROOT, OUT_REL), JSON.stringify(receipt, null, 2) + '\n');
  }

  const onDisk = readJsonIf(OUT_REL);
  if (onDisk) {
    for (const [rel, expectedSha] of Object.entries(onDisk.command_binding_protocol?.input_hashes || {})) {
      const actual = sha256File(rel);
      if (actual !== expectedSha) throw new Error(`input_hash_drift:${rel}:got=${actual}:want=${expectedSha}`);
    }
  }

  console.log(JSON.stringify({
    tool: 'verify-ap-503-01-workshop.mjs',
    wrote_files: writeMode,
    status: 'PASS',
    on_disk_status: onDisk?.status || null,
    git_check: { branch: env.branch, head_sha: env.head_sha, remote_head_sha: env.remote_head_sha, ancestry_verified: env.ancestry_ok },
    parsed_assets: Object.fromEntries(Object.entries(parsedAssets).map(([k, v]) => [k, { lod0_tris: v.lod0_tris, lod1_tris: v.lod1_tris, col_tris: v.col_tris, materials: v.material_count, sockets: REQUIRED_SOCKETS[k] }])),
    negative_glb_fixtures: {
      missing_socket_rejected: true,
      over_budget_rejected: true,
      over_budget_lod0_tris: negFixtures.over_budget.lod0_tris,
    },
    capture_stats: captureStats,
    negative_controls: negControls,
  }, null, 2));
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch(err => { console.error(err); process.exit(1); });
}
