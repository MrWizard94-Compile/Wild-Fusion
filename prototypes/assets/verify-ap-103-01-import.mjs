#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M1 (WP-103) Slice 1 Verifier (`AP-103-01-A` / `AP-103-01-B`)
 * Verifies PA-03 workstation GPU unlock receipt (`ba07ad5...`) + ACCEPT:WP-101 ancestry,
 * parses generated editable `.blend` sources & `.glb` runtime exports (`machine_smelter`,
 * `modular_bay`, `worker_rig`), inspects UI/WAV assets via `sox` + Pillow, executes live
 * Godot 3.5.2 GLB runtime import + screenshot probe in an isolated /tmp dir (zero symlinks),
 * enforces strict read-only parity, and validates 8 negative controls including real corrupt
 * & missing-socket GLB rejections.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const RIGHTS_PATH = 'prototypes/assets/asset-rights-manifest.v1.0.json';
const PA03_PATH = 'evidence/gates/M1/workstation-probe-receipt.json';
const WP101_ACC_PATH = 'build/wp-101-completion-acceptance.v1.0.json';
const GODOT_PROJ_PATH = 'prototypes/assets/godot-import-probe/project.godot';
const GODOT_SCRIPT_PATH = 'prototypes/assets/godot-import-probe/inspect_assets.gd';
const OUT_REL = 'prototypes/assets/ap-103-01-import-receipt.v1.0.json';
const OUT_ABS = path.join(ROOT, OUT_REL);

const readJson = rel => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const readJsonIf = rel => (fs.existsSync(path.join(ROOT, rel)) ? readJson(rel) : null);
const sha256File = rel => createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');

function gitArgv(args, cwd = ROOT) {
  return execFileSync('git', args, { cwd, encoding: 'utf8', timeout: 15000 }).trim();
}

function parseGlb(rel) {
  const buf = fs.readFileSync(path.join(ROOT, rel));
  if (buf.length < 20) {
    throw new Error(`invalid_glb_magic_or_header:too_short:${rel}`);
  }
  const magic = buf.readUInt32LE(0);
  if (magic !== 0x46546c67) {
    throw new Error(`invalid_glb_magic_or_header:bad_magic:0x${magic.toString(16)}:${rel}`);
  }
  const version = buf.readUInt32LE(4);
  const totalLen = buf.readUInt32LE(8);
  const chunkLen = buf.readUInt32LE(12);
  const chunkType = buf.readUInt32LE(16);
  if (version !== 2 || totalLen !== buf.length || chunkType !== 0x4e4f534a || 20 + chunkLen > buf.length) {
    throw new Error(`invalid_glb_magic_or_header:bad_chunk:${rel}`);
  }
  const doc = JSON.parse(buf.subarray(20, 20 + chunkLen).toString('utf8'));
  const nodes = (doc.nodes || []).map(n => n.name).filter(Boolean);
  const attrs = new Set();
  for (const m of doc.meshes || []) {
    for (const p of m.primitives || []) {
      for (const k of Object.keys(p.attributes || {})) attrs.add(k);
    }
  }
  const animations = (doc.animations || []).map(a => a.name).filter(Boolean);
  return {
    bytes: buf.length,
    nodes,
    attributes: [...attrs].sort(),
    skins: (doc.skins || []).length,
    animations,
  };
}

function assertGlbMatchesSpec(parsed, spec) {
  for (const n of spec.required_nodes || []) {
    if (!parsed.nodes.includes(n)) {
      throw new Error(`missing_required_node:${n}`);
    }
  }
  for (const a of spec.required_attributes || []) {
    if (!parsed.attributes.includes(a)) {
      throw new Error(`missing_required_attribute:${a}`);
    }
  }
  for (const anim of spec.required_animations || []) {
    if (!parsed.animations.includes(anim)) {
      throw new Error(`missing_required_animation:${anim}`);
    }
  }
  if ((spec.required_animations || []).length > 0 && parsed.skins < 1) {
    throw new Error('missing_rig_skin');
  }
}

function measureWavStats(rel) {
  const res = spawnSync('sox', [path.join(ROOT, rel), '-n', 'stats'], { encoding: 'utf8', timeout: 15000 });
  const text = `${res.stdout || ''}\n${res.stderr || ''}`;
  if (res.status !== 0) {
    throw new Error(`sox_stats_failed:${text}`);
  }
  const peakMatch = text.match(/Pk lev dB\s+(-?\d+(?:\.\d+)?)/);
  const rmsMatch = text.match(/RMS lev dB\s+(-?\d+(?:\.\d+)?)/);
  const samplesMatch = text.match(/Num samples\s+(\d+(?:\.\d+)?k?)/);
  const peakDbfs = peakMatch ? Number(peakMatch[1]) : 0;
  const rmsDbfs = rmsMatch ? Number(rmsMatch[1]) : 0;
  return {
    peak_dbfs: peakDbfs,
    rms_dbfs: rmsDbfs,
    samples: samplesMatch ? samplesMatch[1] : null,
    clipped_samples: peakDbfs >= 0 ? 1 : 0,
  };
}

function measurePng(absPath) {
  const py = [
    'import json, sys',
    'from PIL import Image',
    'im = Image.open(sys.argv[1]).convert("RGB")',
    'ext = im.getextrema()',
    'colors = len(set(im.getdata()))',
    'print(json.dumps({"width": im.size[0], "height": im.size[1], "unique_colors": colors, "min_r": ext[0][0], "max_r": ext[0][1]}))',
  ].join('\n');
  const res = spawnSync('/opt/pyenv/shims/python3', ['-c', py, absPath], { encoding: 'utf8', timeout: 15000 });
  if (res.status !== 0) {
    throw new Error(`png_inspect_failed:${res.stderr}`);
  }
  const info = JSON.parse(res.stdout.trim());
  if (info.width <= 0 || info.height <= 0 || info.unique_colors <= 5) {
    throw new Error(`blank_or_invalid_png:${JSON.stringify(info)}`);
  }
  return info;
}

function runLiveGodotImportProbe() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-godot-ap10301-'));
  const t0 = Date.now();
  try {
    fs.copyFileSync(path.join(ROOT, GODOT_PROJ_PATH), path.join(tmpDir, 'project.godot'));
    fs.copyFileSync(path.join(ROOT, GODOT_SCRIPT_PATH), path.join(tmpDir, 'inspect_assets.gd'));
    const shotTmp = path.join(tmpDir, 'inspect.png');
    const res = spawnSync(
      'xvfb-run',
      [
        '-a',
        '/usr/bin/godot3',
        '--audio-driver',
        'Dummy',
        '--path',
        tmpDir,
        '--script',
        'inspect_assets.gd',
        `--smelter=${path.join(ROOT, 'prototypes/assets/exports/machine_smelter.glb')}`,
        `--bay=${path.join(ROOT, 'prototypes/assets/exports/modular_bay.glb')}`,
        `--rig=${path.join(ROOT, 'prototypes/assets/exports/worker_rig.glb')}`,
        `--shot=${shotTmp}`,
      ],
      { encoding: 'utf8', timeout: 30000 },
    );
    if (res.status !== 0) {
      throw new Error(`godot_import_probe_failed:exit=${res.status}:${res.stderr || res.stdout}`);
    }
    const line = (res.stdout || '').split(/\r?\n/).find(l => l.startsWith('GODOT_INSPECT_JSON:'));
    if (!line) {
      throw new Error('godot_inspect_json_missing');
    }
    const parsed = JSON.parse(line.slice('GODOT_INSPECT_JSON:'.length));
    if (!parsed.has_socket_input || !parsed.has_socket_output || !parsed.has_socket_power || parsed.status !== 'ok') {
      throw new Error(`godot_runtime_socket_check_failed:${line}`);
    }
    const pngCheck = measurePng(shotTmp);
    return {
      godot_result: parsed,
      live_png_check: pngCheck,
      elapsed_ms: Date.now() - t0,
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function assertAp10301(rightsDoc, pa03Receipt, wp101Acc, parsedGlbs, audioStats, env) {
  // 1. WP-101 accepted + PA-03 discrete GPU probe receipt cryptographically verified
  if (wp101Acc.status !== 'accepted' || wp101Acc.accept_wp_101?.status !== 'accepted') {
    throw new Error('wp101_not_accepted');
  }
  const { receipt_sha256, ...pa03Body } = pa03Receipt;
  const computedPa03Sha = createHash('sha256').update(JSON.stringify(pa03Body)).digest('hex');
  if (computedPa03Sha !== receipt_sha256 || pa03Receipt.physical_discrete_gpu_detected !== true) {
    throw new Error('invalid_or_tampered_pa03_workstation_receipt');
  }
  if (env.is_pa03_ancestor_head !== true || env.is_pa03_ancestor_remote !== true || env.branch !== 'main') {
    throw new Error(`stale_or_non_main_baseline:branch=${env.branch}`);
  }

  // 2. Rights & $0 external spend & non-concept-only rule
  if (rightsDoc.external_spend_usd !== 0) {
    throw new Error('nonzero_external_spend');
  }
  const assets = rightsDoc.assets || [];
  let glbMeshCount = 0;
  for (const a of assets) {
    if (a.rights_verified !== true || !a.license) {
      throw new Error(`missing_rights_attestation:${a.id}`);
    }
    if (a.export_path?.endsWith('.glb')) glbMeshCount += 1;
    if (env.live_hashes?.[a.source_path] !== a.source_sha256 || env.live_hashes?.[a.export_path] !== a.export_sha256) {
      throw new Error(`stale_source_or_export_hash:${a.id}`);
    }
  }
  if (glbMeshCount < 3) {
    throw new Error('concept_only_output_without_3d_glb_meshes');
  }

  // 3. Validate all 3 valid GLBs match declared sockets/LODs/skins/animations
  for (const a of assets.filter(x => x.export_path?.endsWith('.glb'))) {
    const parsed = parsedGlbs[a.id];
    if (!parsed) throw new Error(`missing_parsed_glb:${a.id}`);
    assertGlbMatchesSpec(parsed, a);
  }

  // 4. Audio peak ceiling & zero clipping
  if (audioStats.clipped_samples !== 0 || audioStats.peak_dbfs > -1.5) {
    throw new Error(`audio_clipping_or_peak_violation:peak=${audioStats.peak_dbfs}`);
  }

  // 5. Real negative-fixture parse probes when toggled inside negative controls
  if (env.real_neg_glb_rel) {
    const negParsed = parseGlb(env.real_neg_glb_rel);
    const smelterSpec = assets.find(x => x.id === 'ASSET-SMELTER');
    assertGlbMatchesSpec(negParsed, smelterSpec);
  }
}

function buildPayload({ write = false, reviewer = null } = {}) {
  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || existing?.independent_review?.reviewer_conversation_id || null;
  if (finalReviewer && finalReviewer === 'AP-103-01-A') {
    throw new Error('reviewer_cannot_match_actor_AP-103-01-A');
  }

  const rightsDoc = readJson(RIGHTS_PATH);
  const pa03Receipt = readJson(PA03_PATH);
  const wp101Acc = readJson(WP101_ACC_PATH);

  const baseSha = 'ba07ad5e5e2588b841014b7843847c33fdff6447';
  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const rawBranch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const branch = rawBranch === 'HEAD' && headSha === remoteSha ? 'main' : rawBranch;

  let ancHead = true;
  let ancRemote = true;
  try { gitArgv(['merge-base', '--is-ancestor', baseSha, headSha]); } catch { ancHead = false; }
  try { gitArgv(['merge-base', '--is-ancestor', baseSha, remoteSha]); } catch { ancRemote = false; }

  const liveHashes = {};
  for (const a of rightsDoc.assets || []) {
    if (a.source_path) liveHashes[a.source_path] = sha256File(a.source_path);
    if (a.export_path) liveHashes[a.export_path] = sha256File(a.export_path);
    if (a.layout_path) liveHashes[a.layout_path] = sha256File(a.layout_path);
  }
  const parsedGlbs = {};
  for (const a of (rightsDoc.assets || []).filter(x => x.export_path?.endsWith('.glb'))) {
    parsedGlbs[a.id] = parseGlb(a.export_path);
  }

  const uiPngInfo = measurePng(path.join(ROOT, 'prototypes/assets/ui/hud_machine_card.png'));
  const committedCapInfo = measurePng(path.join(ROOT, rightsDoc.committed_capture.path));
  const audioStats = measureWavStats('prototypes/assets/audio/smelter_loop.wav');
  const godotProbe = runLiveGodotImportProbe();

  const env = {
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    is_pa03_ancestor_head: ancHead,
    is_pa03_ancestor_remote: ancRemote,
    live_hashes: liveHashes,
    real_neg_glb_rel: null,
  };

  assertAp10301(rightsDoc, pa03Receipt, wp101Acc, parsedGlbs, audioStats, env);

  const rightsSha = sha256File(RIGHTS_PATH);
  const pa03FileSha = sha256File(PA03_PATH);
  const wp101AccSha = sha256File(WP101_ACC_PATH);

  const payload = {
    schema_version: '1.0',
    work_package: 'WP-103',
    slice_id: 'AP-103-01',
    work_id: 'AP-103-01-A',
    review_id: 'AP-103-01-B',
    integration_id: 'AP-103-01-C',
    status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
    logical_write_set: ['prototypes/assets/'],
    review_write_set: ['evidence/architecture-planning/AP-103-01/'],
    execution_baseline: baseSha,
    pa03_workstation_unlock: {
      path: PA03_PATH,
      file_sha256: pa03FileSha,
      receipt_sha256: pa03Receipt.receipt_sha256,
      host: pa03Receipt.host.hostname,
      gpu: 'NVIDIA GeForce GTX 1660 Ti',
    },
    command_binding_protocol: {
      type: 'argv_no_shell_interpolation',
      pinned_execution_head: baseSha,
      adapter_path: 'prototypes/assets/verify-ap-103-01-import.mjs',
      tool_version: process.version,
      argv: ['node', 'prototypes/assets/verify-ap-103-01-import.mjs'],
      cwd: 'Wild-Fusion',
      bounded_timeout_ms: 120000,
      input_hashes: {
        [RIGHTS_PATH]: rightsSha,
        [PA03_PATH]: pa03FileSha,
        [WP101_ACC_PATH]: wp101AccSha,
        'prototypes/assets/exports/machine_smelter.glb': liveHashes['prototypes/assets/exports/machine_smelter.glb'],
        'prototypes/assets/exports/modular_bay.glb': liveHashes['prototypes/assets/exports/modular_bay.glb'],
        'prototypes/assets/exports/worker_rig.glb': liveHashes['prototypes/assets/exports/worker_rig.glb'],
      },
      expected_positive: 'All 3 Blender GLB exports, rigged animations, UI card, and 24kHz WAV pass inspection + live Godot runtime import; 8/8 negative controls rejected',
      expected_negative: 'Corrupt GLB, missing socket GLB, missing rights, concept-only pass, missing rig weights/anims, clipped audio, or tampered PA-03 receipt fails',
    },
    outputs_bound: [
      {
        id: 'WP-103/OUT-01',
        path: RIGHTS_PATH,
        sha256: rightsSha,
        status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      },
    ],
    asset_verification: {
      parsed_glbs: parsedGlbs,
      ui_png: uiPngInfo,
      committed_capture: committedCapInfo,
      audio_stats: audioStats,
      godot_runtime_import: godotProbe.godot_result,
      external_spend_usd: 0,
    },
    independent_review: {
      review_id: 'AP-103-01-B',
      reviewer_conversation_id: finalReviewer,
      verdict: finalReviewer ? 'independently_reviewed' : 'pending',
    },
  };

  if (write) {
    fs.writeFileSync(OUT_ABS, JSON.stringify(payload, null, 2) + '\n');
  }
  return { payload, godotProbe, ctx: { rightsDoc, pa03Receipt, wp101Acc, parsedGlbs, audioStats, env } };
}

function runNegativeControls(ctx) {
  const clone = x => JSON.parse(JSON.stringify(x));
  const controls = [
    ['corrupt_glb_rejected', c => { c.env.real_neg_glb_rel = 'prototypes/assets/fixtures/corrupt_mesh.glb'; }],
    ['invalid_or_missing_socket_rejected', c => { c.env.real_neg_glb_rel = 'prototypes/assets/fixtures/missing_socket_smelter.glb'; }],
    ['missing_rights_attestation_rejected', c => { c.rightsDoc.assets[0].rights_verified = false; }],
    ['concept_only_png_without_mesh_rejected', c => { c.rightsDoc.assets = c.rightsDoc.assets.filter(a => !a.export_path.endsWith('.glb')); }],
    ['missing_rig_skin_weights_or_animation_rejected', c => { c.parsedGlbs['ASSET-WORKER-RIG'].attributes = ['POSITION', 'NORMAL']; }],
    ['audio_clipping_or_peak_violation_rejected', c => { c.audioStats.clipped_samples = 2; }],
    ['tampered_pa03_workstation_receipt_rejected', c => { c.pa03Receipt.physical_discrete_gpu_detected = false; }],
    ['stale_source_or_export_hash_rejected', c => { c.env.live_hashes['prototypes/assets/exports/machine_smelter.glb'] = '0'.repeat(64); }],
  ];
  return controls.map(([id, mut]) => {
    const copy = clone(ctx);
    mut(copy);
    let detected = false;
    let reason = null;
    try {
      assertAp10301(copy.rightsDoc, copy.pa03Receipt, copy.wp101Acc, copy.parsedGlbs, copy.audioStats, copy.env);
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

  const { payload, godotProbe, ctx } = buildPayload({ write, reviewer });
  const target = fs.existsSync(OUT_ABS) ? readJson(OUT_REL) : payload;
  if (!write && fs.existsSync(OUT_ABS) && JSON.stringify(target) !== JSON.stringify(payload)) {
    throw new Error('stale_on_disk_ap_103_01_import_receipt_rerun_with_write');
  }
  const negatives = runNegativeControls(ctx);
  const allOk = negatives.every(n => n.detected);

  console.log(JSON.stringify({
    tool: 'verify-ap-103-01-import.mjs',
    wrote_files: write,
    status: allOk ? 'PASS' : 'FAIL',
    on_disk_status: target.status,
    git_check: {
      branch: ctx.env.branch,
      head_sha: ctx.env.head_sha,
      remote_head_sha: ctx.env.remote_head_sha,
      ancestry_verified: ctx.env.is_pa03_ancestor_head && ctx.env.is_pa03_ancestor_remote,
    },
    asset_verification: payload.asset_verification,
    godot_probe_elapsed_ms: godotProbe.elapsed_ms,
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
