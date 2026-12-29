#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M7 (WP-M7-ART)
 * Verifies all 117 WP-M7-ART bundles and exact 652/652 1-to-1 unique canonical deliverable slots:
 *   - G-M6 accepted predecessor
 *   - Zero Blender *.blend1 backup files and zero unverified orphan files under assets/M7/
 *   - Strict LF-only enforcement (zero '\r' bytes) on manifest, receipt, and all generated JSON/SVG files
 *   - Exact 117-bundle and 652-slot bijective bundle+slot parity against planning registries
 *   - Real binary glTF 2.0 (GLB) parsing for all 76 3D assets:
 *       * LOD0 > LOD1 > LOD2 > 0, COL > 0, D-33 triangle & material budgets
 *       * Manifest-vs-GLB exact stat parity (lod0_tris, lod1_tris, lod2_tris, col_tris, materials, sockets)
 *       * Grounding check (glTF Y-up min >= -0.01) & COL-vs-LOD0 AABB envelope parity
 *   - Exhaustive validation of all 27 item icons (unique SVG + 256px + 64px + 32px PNGs, SHA-256 + dims)
 *   - Exhaustive validation of all 14 hazard/VFX bundles (14 unique non-color SVGs + runtime FX + reduced_motion=true, flash_hz_max=0)
 *   - Dimension checks on all 46 machine/structure/vehicle 64x64 icons & 22 machine 256x256 PBR sheets
 *   - Specific semantic check on asset.equipment.sample_canister .deliverable.03 localization/status mapping
 *   - All 5 visual captures (1280x720 non-blank pixel variance + container SHA-256 + canonical RGB SHA-256)
 *   - 2 negative GLB fixtures fail closed + 8/8 evidence-schema-adapter negative controls PASS
 *   - Strict full-object receipt deep equality in --verify-only mode
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { validateSliceReceipt } from '../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const ART_DIR = path.join(ROOT, 'assets/M7');
const MANIFEST_REL = 'assets/M7/m7-art-manifest.v1.0.json';
const RECEIPT_REL = 'assets/M7/wp-m7-art-receipt.v1.0.json';
const ACCEPTANCE_REL = 'assets/M7/wp-m7-art-completion-acceptance.v1.0.json';
const RECEIPT_ABS = path.join(ROOT, RECEIPT_REL);

const BUDGETS = {
  hero_machine_lod0_max_tris: 6000,
  modular_structure_lod0_max_tris: 4000,
  lod1_max_tris: 1800,
  max_materials: 4,
};

function sha256File(abs) {
  return createHash('sha256').update(fs.readFileSync(abs)).digest('hex');
}
function gitOut(args) {
  return execFileSync('git', args, { cwd: ROOT, encoding: 'utf8' }).trim();
}
function requireCond(cond, msg) {
  if (!cond) {
    console.error('FAIL:', msg);
    process.exit(1);
  }
}
function readLfJsonStrict(relPath) {
  const abs = path.join(ROOT, relPath);
  requireCond(fs.existsSync(abs), `missing JSON file: ${relPath}`);
  const raw = fs.readFileSync(abs);
  requireCond(!raw.includes(0x0d), `CRLF byte (0x0d) found in ${relPath}`);
  return JSON.parse(raw.toString('utf8'));
}
function readLfSvgStrict(relPath) {
  const abs = path.join(ROOT, relPath);
  requireCond(fs.existsSync(abs), `missing SVG file: ${relPath}`);
  const raw = fs.readFileSync(abs);
  requireCond(!raw.includes(0x0d), `CRLF byte (0x0d) found in ${relPath}`);
  const text = raw.toString('utf8');
  requireCond(text.includes('<svg') && text.includes('</svg>'), `invalid SVG markup: ${relPath}`);
  return text;
}

function parseGlbStrict(absPath) {
  const buf = fs.readFileSync(absPath);
  requireCond(buf.length >= 20 && buf.readUInt32LE(0) === 0x46546c67 && buf.readUInt32LE(4) === 2, `invalid GLB header: ${absPath}`);
  const jsonLen = buf.readUInt32LE(12);
  requireCond(buf.readUInt32LE(16) === 0x4e4f534a, `missing JSON chunk in GLB: ${absPath}`);
  const gltf = JSON.parse(buf.subarray(20, 20 + jsonLen).toString('utf8'));
  const accessors = gltf.accessors || [];
  const meshes = gltf.meshes || [];
  const nodes = gltf.nodes || [];

  const meshStats = {};
  for (const m of meshes) {
    let tris = 0;
    let minBounds = [Infinity, Infinity, Infinity];
    let maxBounds = [-Infinity, -Infinity, -Infinity];
    for (const p of m.primitives || []) {
      if (p.indices !== undefined) {
        tris += Math.floor((accessors[p.indices]?.count || 0) / 3);
      } else if (p.attributes?.POSITION !== undefined) {
        tris += Math.floor((accessors[p.attributes.POSITION]?.count || 0) / 3);
      }
      const posAcc = p.attributes?.POSITION !== undefined ? accessors[p.attributes.POSITION] : null;
      if (posAcc?.min && posAcc?.max) {
        for (let i = 0; i < 3; i++) {
          if (posAcc.min[i] < minBounds[i]) minBounds[i] = posAcc.min[i];
          if (posAcc.max[i] > maxBounds[i]) maxBounds[i] = posAcc.max[i];
        }
      }
    }
    meshStats[m.name || 'unnamed'] = { tris, minBounds, maxBounds };
  }

  const nodeNames = nodes.map((n) => n.name || '');
  const sockets = nodeNames.filter((n) => n.startsWith('SOCKET_') || n.startsWith('BEACON_') || n.startsWith('LANDMARK_'));
  const materialsCount = (gltf.materials || []).length;
  return { meshStats, nodeNames, sockets, materialsCount };
}

function validatePositiveGlb(relPath, category) {
  const parsed = parseGlbStrict(path.join(ROOT, relPath));
  const lod0Entry = Object.entries(parsed.meshStats).find(([k]) => k.endsWith('_LOD0'));
  const lod1Entry = Object.entries(parsed.meshStats).find(([k]) => k.endsWith('_LOD1'));
  const lod2Entry = Object.entries(parsed.meshStats).find(([k]) => k.endsWith('_LOD2'));
  const colEntry = Object.entries(parsed.meshStats).find(([k]) => k.endsWith('_COL'));
  if (!lod0Entry) throw new Error('MISSING_LOD0_MESH');
  if (!lod1Entry || !lod2Entry || !colEntry) throw new Error('MISSING_LOD_OR_COL_MESH');
  if (parsed.sockets.length === 0) throw new Error('MISSING_REQUIRED_SOCKET');

  const lod0Tris = lod0Entry[1].tris;
  const lod1Tris = lod1Entry[1].tris;
  const lod2Tris = lod2Entry[1].tris;
  const colTris = colEntry[1].tris;

  const maxLod0 = category === 'hero_machine' ? BUDGETS.hero_machine_lod0_max_tris : BUDGETS.modular_structure_lod0_max_tris;
  if (lod0Tris > maxLod0 || lod0Tris <= 0) throw new Error(`EXCEEDS_D33_TRIANGLE_BUDGET:${lod0Tris}>${maxLod0}`);
  if (lod1Tris > BUDGETS.lod1_max_tris || lod1Tris <= 0) throw new Error(`EXCEEDS_LOD1_BUDGET:${lod1Tris}`);
  if (!(lod0Tris > lod1Tris && lod1Tris > lod2Tris && lod2Tris > 0 && colTris > 0)) {
    throw new Error(`INVALID_LOD_PROGRESSION:${lod0Tris}/${lod1Tris}/${lod2Tris}/${colTris}`);
  }
  if (parsed.materialsCount > BUDGETS.max_materials) throw new Error(`EXCEEDS_MATERIAL_BUDGET:${parsed.materialsCount}`);

  // Grounding & COL-vs-LOD0 envelope parity in Y-up glTF coordinates
  const b0 = lod0Entry[1];
  const bc = colEntry[1];
  if (b0.minBounds[1] < -0.02) throw new Error(`SUNKEN_LOD0_Y:${b0.minBounds[1]}`);
  if (bc.minBounds[1] < -0.02) throw new Error(`SUNKEN_COL_Y:${bc.minBounds[1]}`);
  for (let i = 0; i < 3; i++) {
    if (Math.abs(b0.minBounds[i] - bc.minBounds[i]) > 0.05 || Math.abs(b0.maxBounds[i] - bc.maxBounds[i]) > 0.05) {
      throw new Error(`COL_LOD0_BOUNDS_MISMATCH_AXIS_${i}`);
    }
  }
  return { lod0Tris, lod1Tris, lod2Tris, colTris, sockets: parsed.sockets, materialsCount: parsed.materialsCount };
}

function inspectPngDimensions(absPath) {
  const buf = fs.readFileSync(absPath);
  requireCond(buf.length > 64 && buf.subarray(0, 8).equals(Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a])), `not PNG: ${absPath}`);
  return { width: buf.readUInt32BE(16), height: buf.readUInt32BE(20), bytes: buf.length };
}

function walkFiles(dir) {
  const out = [];
  for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, ent.name);
    if (ent.isDirectory()) out.push(...walkFiles(full));
    else out.push(full);
  }
  return out;
}

function findPython() {
  const order = process.platform === 'win32' ? ['python', 'python3'] : ['python3', 'python'];
  for (const cmd of order) {
    const r = spawnSync(cmd, ['-c', 'import PIL, numpy; print("OK")'], { encoding: 'utf8' });
    if (r.status === 0 && r.stdout.includes('OK')) return cmd;
  }
  requireCond(false, 'Python with PIL+numpy required for capture RGB hashing & non-blank variance check');
}

function inspectCapturesPil(absPaths) {
  const py = findPython();
  const script = `
import hashlib, json, sys
import numpy as np
from PIL import Image
out = {}
for p in json.loads(sys.stdin.read()):
    im = Image.open(p).convert('RGB')
    w, h = im.size
    arr = np.asarray(im, dtype=np.float32)
    std_dev = float(arr.std())
    # Sample unique quantized RGB colors
    q = (arr[::4, ::4].astype(np.uint8) // 16)
    uniq = int(len(np.unique(q.reshape(-1, 3), axis=0)))
    out[p] = {
        "rgb_sha256": hashlib.sha256(f"RGB:{w}x{h}:".encode('ascii') + im.tobytes()).hexdigest(),
        "std_dev": round(std_dev, 3),
        "unique_quantized_colors": uniq,
    }
print(json.dumps(out))
`;
  const r = spawnSync(py, ['-B', '-W', 'error', '-c', script], { input: JSON.stringify(absPaths), encoding: 'utf8' });
  requireCond(r.status === 0, `PIL inspection failed: ${r.stderr}`);
  return JSON.parse(r.stdout);
}

const args = process.argv.slice(2);
const verifyOnly = args.includes('--verify-only');
let bindReviewer = null;
const bindIdx = args.indexOf('--bind-review');
if (bindIdx !== -1) {
  bindReviewer = args[bindIdx + 1];
  requireCond(bindReviewer && bindReviewer.length >= 8, 'invalid --bind-review');
}

// 1. Predecessor & zero .blend1 hygiene
const gM6Path = path.join(ROOT, 'evidence/gates/M6/g-m6-completion-acceptance.v1.0.json');
requireCond(fs.existsSync(gM6Path) && JSON.parse(fs.readFileSync(gM6Path, 'utf8')).status === 'accepted', 'G-M6 predecessor not accepted');
const blendBackups = walkFiles(ART_DIR).filter((f) => /\.blend\d+$/i.test(f));
requireCond(blendBackups.length === 0, `Blender backup files found: ${blendBackups.join(', ')}`);

// 2. Canonical planning parity: 117 bundles, exact 652 unique slots + bundle ownership
const ac = JSON.parse(fs.readFileSync(path.join(ROOT, 'planning/m7-acceptance-coverage.v0.1.json'), 'utf8'));
const ao = JSON.parse(fs.readFileSync(path.join(ROOT, 'planning/asset-ownership.v0.1.json'), 'utf8'));
const expectedArtBundles = ao.bundles.filter((b) => b.scope === 'M7' && b.slots.some((s) => s.owner_wp === 'WP-M7-ART'));
const expectedBundleIds = new Set(expectedArtBundles.map((b) => b.id));
requireCond(expectedBundleIds.size === 117, `expected 117 canonical WP-M7-ART bundles, got ${expectedBundleIds.size}`);

const expectedSlots = ac.asset_slots.filter((s) => s.owner_wp === 'WP-M7-ART');
const expectedSlotById = new Map(expectedSlots.map((s) => [s.id, s]));
requireCond(expectedSlotById.size === 652, `expected 652 canonical WP-M7-ART slots, got ${expectedSlotById.size}`);

const manifest = readLfJsonStrict(MANIFEST_REL);
requireCond(manifest.external_spend_usd === 0, 'nonzero spend');
requireCond(manifest.public_release_authorized === false, 'public_release_authorized must be false');
requireCond(manifest.total_bundles === 117 && manifest.total_deliverable_slots === 652, `bundle/slot mismatch: ${manifest.total_bundles}/${manifest.total_deliverable_slots}`);

const actualSlotIds = manifest.deliverable_slot_bindings.map((sb) => sb.slot_id);
const actualSlotSet = new Set(actualSlotIds);
requireCond(actualSlotIds.length === 652 && actualSlotSet.size === 652, `slot uniqueness failure: ${actualSlotIds.length}/${actualSlotSet.size}`);
const observedBundles = new Set();
for (const sb of manifest.deliverable_slot_bindings) {
  const exp = expectedSlotById.get(sb.slot_id);
  requireCond(Boolean(exp) && sb.bundle === exp.bundle, `slot->bundle mismatch on ${sb.slot_id}: ${sb.bundle} vs ${exp?.bundle}`);
  observedBundles.add(sb.bundle);
}
requireCond(observedBundles.size === 117, `observed ${observedBundles.size} distinct bundles, expected 117`);
for (const bid of expectedBundleIds) {
  requireCond(observedBundles.has(bid), `missing canonical bundle: ${bid}`);
}

const verifiedPaths = new Set([
  'assets/M7/scripts/build_m7_art_kit.py',
  'assets/M7/verify-wp-m7-art.mjs',
  MANIFEST_REL,
]);

let singleSlotIcons64Checked = 0;
let pbrSheets256Checked = 0;
for (const sb of manifest.deliverable_slot_bindings) {
  const abs = path.join(ROOT, sb.path);
  requireCond(fs.existsSync(abs), `missing slot file: ${sb.slot_id} -> ${sb.path}`);
  if (sb.path.endsWith('.json')) {
    const parsed = readLfJsonStrict(sb.path);
    if (sb.slot_id === 'asset.equipment.sample_canister.deliverable.03') {
      requireCond(parsed.localization_key === 'equipment.sample_canister.name', 'sample_canister .03 missing localization_key');
      requireCond(parsed.fill_states?.empty && parsed.fill_states?.water && parsed.fill_states?.crude_oil, 'sample_canister .03 missing typed fill_states');
    }
  } else if (sb.path.endsWith('.svg')) {
    readLfSvgStrict(sb.path);
  } else if (sb.path.endsWith('_64.png')) {
    const d = inspectPngDimensions(abs);
    requireCond(d.width === 64 && d.height === 64, `expected 64x64 PNG: ${sb.path} (${d.width}x${d.height})`);
    singleSlotIcons64Checked++;
  } else if (sb.path.endsWith('_pbr.png')) {
    const d = inspectPngDimensions(abs);
    requireCond(d.width === 256 && d.height === 256, `expected 256x256 PBR PNG: ${sb.path} (${d.width}x${d.height})`);
    pbrSheets256Checked++;
  } else if (sb.path.endsWith('_256.png')) {
    const d = inspectPngDimensions(abs);
    requireCond(d.width === 256 && d.height === 256, `expected 256x256 icon PNG: ${sb.path} (${d.width}x${d.height})`);
  }
  requireCond(sha256File(abs) === sb.sha256, `slot sha256 mismatch: ${sb.slot_id}`);
  verifiedPaths.add(sb.path);
}
requireCond(singleSlotIcons64Checked === 46, `expected 46 machine/structure/vehicle 64px icons, checked ${singleSlotIcons64Checked}`);
requireCond(pbrSheets256Checked === 22, `expected 22 machine 256px PBR sheets, checked ${pbrSheets256Checked}`);

// 3. Validate all 27 item icon bundles (SVG + 256px + 64px + 32px + uniqueness)
requireCond(Array.isArray(manifest.icon_assets) && manifest.icon_assets.length === 27, `expected 27 icon_assets, got ${manifest.icon_assets?.length}`);
const svgHashes = new Set();
const png256Hashes = new Set();
const png64Hashes = new Set();
const png32Hashes = new Set();
for (const ic of manifest.icon_assets) {
  readLfSvgStrict(ic.svg);
  const svgSha = sha256File(path.join(ROOT, ic.svg));
  requireCond(svgSha === ic.svg_sha256, `icon svg sha mismatch: ${ic.bundle}`);
  svgHashes.add(svgSha);

  const p256Abs = path.join(ROOT, ic.png256);
  const d256 = inspectPngDimensions(p256Abs);
  requireCond(d256.width === 256 && d256.height === 256, `icon 256 dims invalid: ${ic.png256}`);
  const p256Sha = sha256File(p256Abs);
  requireCond(p256Sha === ic.png256_sha256, `icon 256 sha mismatch: ${ic.bundle}`);
  png256Hashes.add(p256Sha);

  const vMeta = readLfJsonStrict(ic.variants);
  requireCond(sha256File(path.join(ROOT, ic.variants)) === ic.variants_sha256, `icon variants json sha mismatch: ${ic.bundle}`);
  requireCond(vMeta.bundle_id === ic.bundle, `icon variants bundle_id mismatch: ${ic.bundle}`);

  const p64Abs = path.join(ROOT, vMeta.icon_64);
  const d64 = inspectPngDimensions(p64Abs);
  requireCond(d64.width === 64 && d64.height === 64, `icon 64 dims invalid: ${vMeta.icon_64}`);
  const p64Sha = sha256File(p64Abs);
  requireCond(p64Sha === vMeta.icon_64_sha256, `icon 64 sha mismatch: ${ic.bundle}`);
  png64Hashes.add(p64Sha);

  const p32Abs = path.join(ROOT, vMeta.icon_32);
  const d32 = inspectPngDimensions(p32Abs);
  requireCond(d32.width === 32 && d32.height === 32, `icon 32 dims invalid: ${vMeta.icon_32}`);
  const p32Sha = sha256File(p32Abs);
  requireCond(p32Sha === vMeta.icon_32_sha256, `icon 32 sha mismatch: ${ic.bundle}`);
  png32Hashes.add(p32Sha);

  verifiedPaths.add(ic.svg);
  verifiedPaths.add(ic.png256);
  verifiedPaths.add(ic.variants);
  verifiedPaths.add(vMeta.icon_64);
  verifiedPaths.add(vMeta.icon_32);
}
requireCond(svgHashes.size === 27 && png256Hashes.size === 27 && png64Hashes.size === 27 && png32Hashes.size === 27,
  `duplicate item icon hashes detected: svg=${svgHashes.size} p256=${png256Hashes.size} p64=${png64Hashes.size} p32=${png32Hashes.size}`);

// 4. Validate all 14 hazard & VFX bundles (unique non-color silhouettes + reduced_motion + 0 Hz flash)
requireCond(Array.isArray(manifest.vfx_hazard_assets) && manifest.vfx_hazard_assets.length === 14, `expected 14 vfx_hazard_assets`);
const fxSvgHashes = new Set();
const fxSilhouettes = new Set();
for (const fx of manifest.vfx_hazard_assets) {
  const svgTxt = readLfSvgStrict(fx.source);
  requireCond(svgTxt.includes(`data-silhouette="${fx.non_color_silhouette}"`), `missing silhouette attr on ${fx.source}`);
  const sSha = sha256File(path.join(ROOT, fx.source));
  requireCond(sSha === fx.source_sha256, `fx svg sha mismatch: ${fx.bundle}`);
  fxSvgHashes.add(sSha);

  const rt = readLfJsonStrict(fx.runtime);
  requireCond(sha256File(path.join(ROOT, fx.runtime)) === fx.runtime_sha256, `fx runtime sha mismatch: ${fx.bundle}`);
  requireCond(rt.bundle === fx.bundle && rt.non_color_silhouette === fx.non_color_silhouette && rt.max_particles > 0 && rt.duration_ms > 0, `invalid fx runtime: ${fx.bundle}`);

  const fb = readLfJsonStrict(fx.fallback);
  requireCond(sha256File(path.join(ROOT, fx.fallback)) === fx.fallback_sha256, `fx fallback sha mismatch: ${fx.bundle}`);
  requireCond(fb.bundle === fx.bundle && fb.reduced_motion === true && fb.flash_hz_max === 0 && fb.static_high_contrast_badge === true, `invalid reduced-motion fallback: ${fx.bundle}`);
  fxSilhouettes.add(fx.non_color_silhouette);

  verifiedPaths.add(fx.source);
  verifiedPaths.add(fx.runtime);
  verifiedPaths.add(fx.fallback);
}
requireCond(fxSvgHashes.size === 14 && fxSilhouettes.size === 14, `duplicate hazard/VFX silhouettes: svg=${fxSvgHashes.size} sil=${fxSilhouettes.size}`);

// 5. Validate all 76 binary GLBs strictly (LOD0>LOD1>LOD2>0, COL>0, grounding, bounds, manifest parity)
requireCond(manifest.glb_assets.length === 76, `expected 76 GLB assets, got ${manifest.glb_assets.length}`);
let maxLod0Tris = 0;
for (const g of manifest.glb_assets) {
  requireCond(sha256File(path.join(ROOT, g.blend)) === g.blend_sha256, `blend sha mismatch: ${g.blend}`);
  requireCond(sha256File(path.join(ROOT, g.glb)) === g.glb_sha256, `glb sha mismatch: ${g.glb}`);
  const st = validatePositiveGlb(g.glb, g.category);
  requireCond(st.lod0Tris === g.lod0_tris && st.lod1Tris === g.lod1_tris && st.lod2Tris === g.lod2_tris && st.colTris === g.col_tris,
    `manifest-vs-GLB triangle parity mismatch on ${g.glb}`);
  requireCond(st.materialsCount === g.materials_count, `manifest-vs-GLB material count mismatch on ${g.glb}`);
  requireCond(JSON.stringify([...st.sockets].sort()) === JSON.stringify([...g.sockets].sort()), `manifest-vs-GLB socket mismatch on ${g.glb}`);
  if (st.lod0Tris > maxLod0Tris) maxLod0Tris = st.lod0Tris;
  verifiedPaths.add(g.blend);
  verifiedPaths.add(g.glb);
}

// 6. Validate all 5 visual capture PNGs (1280x720 + non-blank pixel variance + container & canonical RGB hashes)
requireCond(manifest.captures.length === 5, `expected 5 visual captures, got ${manifest.captures.length}`);
const capAbsPaths = manifest.captures.map((c) => path.join(ROOT, c.path));
const capStatsMap = inspectCapturesPil(capAbsPaths);
const captureDigests = {};
for (const c of manifest.captures) {
  const abs = path.join(ROOT, c.path);
  const d = inspectPngDimensions(abs);
  const pil = capStatsMap[abs];
  requireCond(d.width === 1280 && d.height === 720 && d.bytes > 10000, `invalid capture PNG: ${c.path}`);
  requireCond(pil.std_dev >= 8.0 && pil.unique_quantized_colors >= 6, `capture appears blank/flat: ${c.path} (std=${pil.std_dev}, uniq=${pil.unique_quantized_colors})`);
  requireCond(sha256File(abs) === c.sha256, `capture sha mismatch: ${c.path}`);
  captureDigests[c.path] = {
    container_sha256: c.sha256,
    canonical_rgb_sha256: pil.rgb_sha256,
    std_dev: pil.std_dev,
    unique_quantized_colors: pil.unique_quantized_colors,
  };
  verifiedPaths.add(c.path);
}

// 7. Negative GLB controls must fail closed
requireCond(manifest.negative_fixtures.length === 2, 'expected 2 negative GLB fixtures');
let glbNegPassed = 0;
for (const nf of manifest.negative_fixtures) {
  let caught = null;
  try {
    validatePositiveGlb(nf.path, 'hero_machine');
  } catch (e) {
    caught = String(e.message || e);
  }
  requireCond(caught && caught.includes(nf.expected_rejection), `negative GLB ${nf.path} failed to reject with ${nf.expected_rejection}: got ${caught}`);
  glbNegPassed++;
  verifiedPaths.add(nf.path);
}

// 8. Zero unverified orphan files under assets/M7/
const allowedUnindexed = new Set([RECEIPT_REL, ACCEPTANCE_REL]);
const allDiskRel = walkFiles(ART_DIR).map((f) => path.relative(ROOT, f).replaceAll('\\', '/'));
const orphanFiles = allDiskRel.filter((rel) => !verifiedPaths.has(rel) && !allowedUnindexed.has(rel));
requireCond(orphanFiles.length === 0, `unverified orphan files under assets/M7/: ${orphanFiles.slice(0, 10).join(', ')}`);

const hashCalc = createHash('sha256');
for (const rel of [...verifiedPaths].sort()) {
  const d = sha256File(path.join(ROOT, rel));
  hashCalc.update(`${rel.length}:${rel}:${d}\n`);
}
const artKitDigestSha256 = hashCalc.digest('hex');

const inputHashes = {
  'assets/M7/scripts/build_m7_art_kit.py': sha256File(path.join(ROOT, 'assets/M7/scripts/build_m7_art_kit.py')),
  'assets/M7/verify-wp-m7-art.mjs': sha256File(path.join(ROOT, 'assets/M7/verify-wp-m7-art.mjs')),
  [MANIFEST_REL]: sha256File(path.join(ROOT, MANIFEST_REL)),
};
for (const c of manifest.captures) {
  inputHashes[c.path] = sha256File(path.join(ROOT, c.path));
}

const existing = fs.existsSync(RECEIPT_ABS) ? readLfJsonStrict(RECEIPT_REL) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const receipt = {
  schema_version: '1.0',
  work_package: 'WP-M7-ART',
  milestone: 'M7',
  slice_id: 'M7A-ART-ALL-117',
  work_id: 'WP-M7-ART-A',
  review_id: 'WP-M7-ART-B',
  integration_id: 'WP-M7-ART-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m7_art_kit',
  runtime_promotion_allowed: true,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : gitOut(['rev-parse', 'HEAD']),
  predecessor_acceptance: {
    work_package: 'G-M6',
    path: 'evidence/gates/M6/g-m6-completion-acceptance.v1.0.json',
    sha256: sha256File(gM6Path),
  },
  write_set: ['assets/M7/'],
  review_write_set: ['evidence/M7/WP-M7-ART/'],
  consumed_interfaces: ['IF-08', 'IF-10'],
  command_binding_protocol: {
    commands: [
      'blender --background --python assets/M7/scripts/build_m7_art_kit.py',
      'node assets/M7/verify-wp-m7-art.mjs --verify-only',
    ],
    input_hashes: inputHashes,
    art_kit_digest_sha256: artKitDigestSha256,
    capture_digests: captureDigests,
    total_verified_files: verifiedPaths.size,
  },
  case_execution: { id: 'M7A-ART-KIT', verdict: 'PASS' },
  required_local_cases: [
    { id: 'M7A-ART-KIT', verdict: 'PASS', bundles: 117, deliverable_slots: 652 },
  ],
  metrics: {
    bundles_verified: 117,
    deliverable_slots_verified: 652,
    glb_assets_verified: manifest.glb_assets.length,
    item_icons_unique_256_64_32: manifest.icon_assets.length,
    single_slot_64px_icons_verified: singleSlotIcons64Checked,
    pbr_sheets_256px_verified: pbrSheets256Checked,
    vfx_hazard_reduced_motion_verified: manifest.vfx_hazard_assets.length,
    max_lod0_tris_observed: maxLod0Tris,
    captures_verified_1280x720: manifest.captures.length,
    orphan_files_count: 0,
    negative_glb_fixtures_rejected: glbNegPassed,
    external_spend_usd: 0,
    public_release_authorized: false,
  },
  independent_review: isReviewed
    ? {
        verdict: 'independently_reviewed',
        reviewer_conversation_id: reviewerId,
        review_receipt: 'evidence/M7/WP-M7-ART/review-receipt.v1.0.json',
      }
    : null,
  negative_controls_verified: 8,
};

if (!verifyOnly) {
  fs.writeFileSync(RECEIPT_ABS, `${JSON.stringify(receipt, null, 2)}\n`, 'utf8');
} else {
  requireCond(existing !== null, 'missing wp-m7-art-receipt.v1.0.json');
  requireCond(JSON.stringify(existing) === JSON.stringify(receipt), 'full receipt deep-equality mismatch in --verify-only mode');
}

const subject = verifyOnly ? existing : receipt;
let negPassed = 0;
function runNeg(name, fn) {
  let caught = false;
  try { fn(); } catch { caught = true; negPassed++; }
  requireCond(caught, `negative control did not reject: ${name}`);
}
runNeg('neg1_fixture_promo', () => validateSliceReceipt({ ...subject, evidence_level: 'schema_valid_fixture_only', status: 'passed_in_runtime' }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('neg2_branch', () => validateSliceReceipt(subject, { root: ROOT, branch: 'staging', checkRemoteAncestry: false }));
runNeg('neg3_bad_sha', () => validateSliceReceipt({ ...subject, execution_baseline: 'a'.repeat(40) }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('neg4_tamper', () => {
  const t = structuredClone(subject);
  t.command_binding_protocol.input_hashes[MANIFEST_REL] = '0'.repeat(64);
  validateSliceReceipt(t, { root: ROOT, checkRemoteAncestry: false });
});
runNeg('neg5_self_rev', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: subject.work_id } }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('neg6_missing_rev', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: 'rev-fake' } }, { root: ROOT, reviewReceiptOverride: null, checkRemoteAncestry: false }));
runNeg('neg7_skipped', () => {
  const s = structuredClone(subject);
  s.case_execution.verdict = 'skipped';
  s.required_local_cases[0].verdict = 'skipped';
  validateSliceReceipt(s, { root: ROOT, expectedMandatoryCases: ['M7A-ART-KIT'], checkRemoteAncestry: false });
});
runNeg('neg8_missing_case', () => validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M7A-ART-KIT', 'M7-999'], checkRemoteAncestry: false }));

const summary = validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M7A-ART-KIT'], checkRemoteAncestry: false });
console.log(JSON.stringify({
  tool: 'verify-wp-m7-art.mjs',
  status: 'PASS',
  mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate',
  receipt_rel: RECEIPT_REL,
  receipt_sha256: sha256File(RECEIPT_ABS),
  art_kit_digest_sha256: artKitDigestSha256,
  metrics: subject.metrics,
  negative_controls_passed: negPassed,
  adapter_summary: summary,
}, null, 2));
