#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M7 (WP-M7-AUDIO)
 * Independently verifies all 36 WP-M7-AUDIO bundles (exact 84 canonical deliverable slots):
 *   - G-M6 accepted predecessor
 *   - Exact 36/36 unique canonical bundle IDs & 84/84 unique canonical slot IDs against planning registries
 *   - Strict LF-only check (0 '\r' bytes) on all 49 generated JSON files for cross-OS Git hash stability
 *   - Strict WAV header ('fmt ' chunk, audioFormat===1 PCM, 48 kHz 16-bit mono, bounds-checked 'data', peak <= -1.0 dBFS, 0 clipped) + SHA-256 parity on all 38 positive WAVs
 *   - Strict OGG Vorbis header ('OggS' + '\x01vorbis' identification header, version 0, 1ch, 48000 Hz) + SHA-256 on all 36 OGGs
 *   - Full parsing & semantic validation of all 48 .session.json / .meta.json files
 *   - Runtime mix foreground hazard alarm clarity >= +6.0 dB & exact manifest-vs-measured parity
 *   - 2 negative WAV fixtures fail closed + 8/8 evidence-schema-adapter negative controls
 *   - Strict full-object receipt deep equality in --verify-only mode
 */
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { validateSliceReceipt } from '../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const MANIFEST_REL = 'audio/M7/m7-audio-manifest.v1.0.json';
const RECEIPT_REL = 'audio/M7/wp-m7-audio-receipt.v1.0.json';
const RECEIPT_ABS = path.join(ROOT, RECEIPT_REL);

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
  requireCond(!raw.includes(0x0d), `CRLF byte found in ${relPath} (cross-OS hash drift hazard)`);
  return JSON.parse(raw.toString('utf8'));
}

function inspectWavStrict(absPath) {
  const buf = fs.readFileSync(absPath);
  requireCond(buf.length >= 44 && buf.toString('ascii', 0, 4) === 'RIFF' && buf.toString('ascii', 8, 12) === 'WAVE', `not a WAV: ${absPath}`);
  let pos = 12;
  let fmtFound = false;
  let audioFormat = 0;
  let channels = 0;
  let sampleRate = 0;
  let bitsPerSample = 0;
  let dataOffset = -1;
  let dataSize = 0;
  while (pos + 8 <= buf.length) {
    const id = buf.toString('ascii', pos, pos + 4);
    const sz = buf.readUInt32LE(pos + 4);
    requireCond(pos + 8 + sz <= buf.length, `truncated WAV chunk ${id}: ${absPath}`);
    if (id === 'fmt ') {
      requireCond(sz >= 16, `short WAV fmt chunk: ${absPath}`);
      audioFormat = buf.readUInt16LE(pos + 8);
      channels = buf.readUInt16LE(pos + 10);
      sampleRate = buf.readUInt32LE(pos + 12);
      bitsPerSample = buf.readUInt16LE(pos + 22);
      fmtFound = true;
    } else if (id === 'data') {
      dataOffset = pos + 8;
      dataSize = sz;
    }
    pos += 8 + sz + (sz % 2);
  }
  requireCond(fmtFound && audioFormat === 1, `WAV missing PCM fmt (audioFormat=${audioFormat}): ${absPath}`);
  requireCond(dataOffset >= 0 && dataSize > 0 && dataOffset + dataSize <= buf.length, `missing/invalid WAV data chunk: ${absPath}`);
  const sampleCount = Math.floor(dataSize / 2);
  let peak = 0;
  let clipped = 0;
  let sumSq = 0;
  for (let i = 0; i < sampleCount; i++) {
    const s = buf.readInt16LE(dataOffset + i * 2);
    const a = Math.abs(s);
    if (a > peak) peak = a;
    if (a >= 32767) clipped++;
    const f = s / 32768;
    sumSq += f * f;
  }
  const peakDbfs = 20 * Math.log10(Math.max(peak / 32768, 1e-9));
  const rmsDbfs = 20 * Math.log10(Math.max(Math.sqrt(sumSq / Math.max(sampleCount, 1)), 1e-9));
  return { channels, sampleRate, bitsPerSample, sampleCount, peakDbfs, rmsDbfs, clipped };
}

function validatePositiveWav(relPath, expectedSha, { requireSha = true } = {}) {
  const abs = path.join(ROOT, relPath);
  requireCond(fs.existsSync(abs), `missing wav: ${relPath}`);
  if (requireSha) {
    requireCond(typeof expectedSha === 'string' && /^[0-9a-f]{64}$/.test(expectedSha), `missing/invalid expected WAV sha256: ${relPath}`);
    requireCond(sha256File(abs) === expectedSha, `WAV manifest sha256 mismatch: ${relPath}`);
  }
  const st = inspectWavStrict(abs);
  if (st.sampleRate !== 48000) throw new Error(`INVALID_SAMPLE_RATE_HZ:${st.sampleRate}`);
  if (st.channels !== 1 || st.bitsPerSample !== 16) throw new Error(`INVALID_PCM_FORMAT:${st.channels}ch/${st.bitsPerSample}bit`);
  if (st.clipped > 0 || st.peakDbfs > -1.0) throw new Error(`CLIPPED_PEAK_CEILING_VIOLATION:peak=${st.peakDbfs.toFixed(2)}dBFS,clipped=${st.clipped}`);
  return st;
}

function validateOggVorbisStrict(oggEntry) {
  const abs = path.join(ROOT, oggEntry.path);
  requireCond(fs.existsSync(abs), `missing ogg: ${oggEntry.path}`);
  const buf = fs.readFileSync(abs);
  requireCond(buf.length > 512 && buf.toString('ascii', 0, 4) === 'OggS', `invalid OggS header: ${oggEntry.path}`);
  const segCount = buf[26];
  const pktStart = 27 + segCount;
  requireCond(pktStart + 30 <= buf.length, `truncated OGG page 0: ${oggEntry.path}`);
  // Vorbis identification header: 0x01 + "vorbis" + u32 version(0) + u8 channels(1) + u32 sampleRate(48000)
  requireCond(buf[pktStart] === 0x01 && buf.toString('ascii', pktStart + 1, pktStart + 7) === 'vorbis', `not Vorbis codec in OGG: ${oggEntry.path}`);
  const vorbisVer = buf.readUInt32LE(pktStart + 7);
  const vorbisCh = buf[pktStart + 11];
  const vorbisRate = buf.readUInt32LE(pktStart + 12);
  requireCond(vorbisVer === 0 && vorbisCh === 1 && vorbisRate === 48000, `unexpected Vorbis params (v=${vorbisVer}, ch=${vorbisCh}, sr=${vorbisRate}): ${oggEntry.path}`);
  requireCond(sha256File(abs) === oggEntry.sha256, `OGG sha256 mismatch: ${oggEntry.path}`);
}

const args = process.argv.slice(2);
const verifyOnly = args.includes('--verify-only');
let bindReviewer = null;
const bindIdx = args.indexOf('--bind-review');
if (bindIdx !== -1) {
  bindReviewer = args[bindIdx + 1];
  requireCond(bindReviewer && bindReviewer.length >= 8, 'invalid --bind-review');
}

// 1. Predecessor & canonical planning parity
const gM6Path = path.join(ROOT, 'evidence/gates/M6/g-m6-completion-acceptance.v1.0.json');
requireCond(fs.existsSync(gM6Path) && JSON.parse(fs.readFileSync(gM6Path, 'utf8')).status === 'accepted', 'G-M6 predecessor not accepted');

const ac = JSON.parse(fs.readFileSync(path.join(ROOT, 'planning/m7-acceptance-coverage.v0.1.json'), 'utf8'));
const ao = JSON.parse(fs.readFileSync(path.join(ROOT, 'planning/asset-ownership.v0.1.json'), 'utf8'));
const pc = JSON.parse(fs.readFileSync(path.join(ROOT, 'planning/presentation-catalog.v0.1.json'), 'utf8'));
const expectedSlots = ac.asset_slots.filter((s) => s.owner_wp === 'WP-M7-AUDIO');
const expectedSlotById = new Map(expectedSlots.map((s) => [s.id, s]));
const expectedSlotIds = new Set(expectedSlots.map((s) => s.id));
requireCond(expectedSlotIds.size === 84, `expected 84 canonical WP-M7-AUDIO slots, got ${expectedSlotIds.size}`);

const pcAudioByAsset = new Map(pc.audio.filter((a) => a.scope === 'M7').map((a) => [a.asset_id, a]));
requireCond(pcAudioByAsset.size === 12, 'expected 12 M7 audio entries in presentation-catalog');

const expectedCoreIds = new Set(ao.bundles.filter((b) => b.scope === 'M7' && b.kind === 'audio_bundle').map((b) => b.id));
const expectedMachineIds = new Set(ao.bundles.filter((b) => b.scope === 'M7' && b.kind === 'machine_bundle').map((b) => b.id));
const expectedVehicleIds = new Set(ao.bundles.filter((b) => b.scope === 'M7' && b.kind === 'vehicle_bundle').map((b) => b.id));
requireCond(expectedCoreIds.size === 12 && expectedMachineIds.size === 22 && expectedVehicleIds.size === 2, 'planning audio bundle count mismatch');

const manifest = readLfJsonStrict(MANIFEST_REL);
requireCond(manifest.external_spend_usd === 0, 'nonzero spend');
requireCond(manifest.public_release_authorized === false, 'public_release_authorized must be false');
requireCond(manifest.total_bundles === 36 && manifest.total_deliverable_slots === 84, 'bundle/slot count mismatch');

const actualSlotIds = manifest.deliverable_slot_bindings.map((sb) => sb.slot_id);
const actualSlotSet = new Set(actualSlotIds);
requireCond(actualSlotIds.length === 84 && actualSlotSet.size === 84, `slot uniqueness fail: ${actualSlotIds.length}/${actualSlotSet.size}`);
for (const sid of expectedSlotIds) requireCond(actualSlotSet.has(sid), `missing canonical slot_id: ${sid}`);

const verifiedPaths = new Set(['audio/M7/scripts/build_m7_audio_bank.py', 'audio/M7/verify-wp-m7-audio.mjs', MANIFEST_REL]);
for (const sb of manifest.deliverable_slot_bindings) {
  const expSlot = expectedSlotById.get(sb.slot_id);
  requireCond(Boolean(expSlot) && sb.bundle_id === expSlot.bundle, `slot bundle_id mismatch: ${sb.slot_id}`);
  const abs = path.join(ROOT, sb.path);
  requireCond(fs.existsSync(abs), `missing bound slot path: ${sb.slot_id} -> ${sb.path}`);
  requireCond(sha256File(abs) === sb.sha256, `slot sha mismatch: ${sb.slot_id}`);
  verifiedPaths.add(sb.path);
}

let wavsValidated = 0;
let oggsValidated = 0;
let metadataValidated = 0;

// Validate 12 unique core bundles + sessions + metadata against canonical presentation-catalog
const seenCore = new Set();
requireCond(manifest.core_bundles.length === 12, 'expected 12 core bundles');
for (const b of manifest.core_bundles) {
  requireCond(expectedCoreIds.has(b.bundle_id) && !seenCore.has(b.bundle_id), `bad/duplicate core bundle: ${b.bundle_id}`);
  seenCore.add(b.bundle_id);
  const cat = pcAudioByAsset.get(b.bundle_id);
  requireCond(Boolean(cat) && b.bus === cat.bus, `manifest bus mismatch for ${b.bundle_id}: ${b.bus} vs ${cat?.bus}`);
  validatePositiveWav(b.master_wav, b.master_stats?.sha256);
  wavsValidated++;
  validateOggVorbisStrict(b.runtime_ogg);
  oggsValidated++;
  const sess = readLfJsonStrict(b.session);
  requireCond(sess.bundle_id === b.bundle_id && sess.sample_rate_hz === 48000 && sess.bit_depth === 16 && sess.channels === 1, `bad session JSON: ${b.session}`);
  const meta = readLfJsonStrict(b.metadata);
  requireCond(
    meta.bundle_id === b.bundle_id &&
      typeof meta.caption_en === 'string' &&
      meta.caption_en.length >= 6 &&
      meta.bus === cat.bus &&
      Number.isInteger(meta.voice_limit_candidate) &&
      meta.voice_limit_candidate === cat.voice_limit_candidate &&
      meta.caption_key === cat.caption_key,
    `bad/non-canonical meta JSON: ${b.metadata}`
  );
  metadataValidated += 2;
  for (const rel of [b.session, b.master_wav, b.runtime_ogg.path, b.metadata, b.mix_capture]) verifiedPaths.add(rel);
}
requireCond(seenCore.size === 12, 'incomplete core bundles');

// Validate 22 unique machine sets + metadata + WAV SHA + OGG Vorbis
const seenMach = new Set();
requireCond(manifest.machine_audio_sets.length === 22, 'expected 22 machine audio sets');
for (const m of manifest.machine_audio_sets) {
  requireCond(expectedMachineIds.has(m.bundle_id) && !seenMach.has(m.bundle_id), `bad/duplicate machine audio bundle: ${m.bundle_id}`);
  seenMach.add(m.bundle_id);
  validatePositiveWav(m.wav, m.wav_stats?.sha256);
  wavsValidated++;
  validateOggVorbisStrict(m.ogg);
  oggsValidated++;
  const meta = readLfJsonStrict(m.metadata);
  requireCond(
    meta.bundle_id === m.bundle_id &&
      meta.slot_id === m.slot_id &&
      meta.wav === m.wav &&
      meta.ogg === m.ogg.path &&
      Number.isInteger(meta.voice_limit_candidate) &&
      meta.voice_limit_candidate >= 1 &&
      Array.isArray(meta.states) &&
      meta.states.length >= 5 &&
      typeof meta.caption_en === 'string' &&
      meta.caption_en.length >= 6,
    `bad machine meta JSON: ${m.metadata}`
  );
  metadataValidated++;
  for (const rel of [m.wav, m.ogg.path, m.metadata]) verifiedPaths.add(rel);
}
requireCond(seenMach.size === 22, 'incomplete machine audio sets');

// Validate 2 unique vehicle sets + metadata + WAV SHA + OGG Vorbis
const seenVeh = new Set();
requireCond(manifest.vehicle_audio_sets.length === 2, 'expected 2 vehicle audio sets');
for (const v of manifest.vehicle_audio_sets) {
  requireCond(expectedVehicleIds.has(v.bundle_id) && !seenVeh.has(v.bundle_id), `bad/duplicate vehicle audio bundle: ${v.bundle_id}`);
  seenVeh.add(v.bundle_id);
  validatePositiveWav(v.wav, v.wav_stats?.sha256);
  wavsValidated++;
  validateOggVorbisStrict(v.ogg);
  oggsValidated++;
  const meta = readLfJsonStrict(v.metadata);
  requireCond(
    meta.bundle_id === v.bundle_id &&
      meta.slot_id === v.slot_id &&
      meta.wav === v.wav &&
      meta.ogg === v.ogg.path &&
      Number.isInteger(meta.voice_limit_candidate) &&
      meta.voice_limit_candidate >= 1 &&
      Array.isArray(meta.states) &&
      meta.states.length >= 5 &&
      typeof meta.caption_en === 'string' &&
      meta.caption_en.length >= 6,
    `bad vehicle meta JSON: ${v.metadata}`
  );
  metadataValidated++;
  for (const rel of [v.wav, v.ogg.path, v.metadata]) verifiedPaths.add(rel);
}
requireCond(seenVeh.size === 2, 'incomplete vehicle audio sets');

// Re-verify runtime mixes independently + manifest parity
const spSt = validatePositiveWav(manifest.mix_analysis.spatial_mix.path, manifest.mix_analysis.spatial_mix.stats?.sha256);
const hzSt = validatePositiveWav(manifest.mix_analysis.hazard_priority_mix.path, manifest.mix_analysis.hazard_priority_mix.stats?.sha256);
wavsValidated += 2;
const measuredClarity = Number((hzSt.rmsDbfs - spSt.rmsDbfs).toFixed(3));
requireCond(measuredClarity >= 6.0, `foreground alarm clarity below +6.0 dB: ${measuredClarity}`);
requireCond(
  Math.abs(measuredClarity - manifest.mix_analysis.foreground_alarm_clarity_db) <= 0.002,
  `clarity mismatch manifest=${manifest.mix_analysis.foreground_alarm_clarity_db} vs measured=${measuredClarity}`
);
verifiedPaths.add(manifest.mix_analysis.spatial_mix.path);
verifiedPaths.add(manifest.mix_analysis.hazard_priority_mix.path);

// Negative WAV controls must fail closed
requireCond(manifest.negative_fixtures.length === 2, 'expected 2 negative WAV fixtures');
let audioNegPassed = 0;
for (const nf of manifest.negative_fixtures) {
  let caught = null;
  try { validatePositiveWav(nf.path, null, { requireSha: false }); } catch (e) { caught = String(e.message || e); }
  requireCond(caught && caught.includes(nf.expected_error), `negative WAV fixture ${nf.id} did not fail with ${nf.expected_error}: got ${caught}`);
  audioNegPassed++;
  verifiedPaths.add(nf.path);
}

const hashCalc = createHash('sha256');
const inputHashes = {};
for (const rel of [...verifiedPaths].sort()) {
  const digest = sha256File(path.join(ROOT, rel));
  inputHashes[rel] = digest;
  hashCalc.update(`${rel.length}:${rel}:${digest}\n`);
}
const audioBankDigestSha256 = hashCalc.digest('hex');

const existing = fs.existsSync(RECEIPT_ABS) ? readLfJsonStrict(RECEIPT_REL) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const receipt = {
  schema_version: '1.0',
  work_package: 'WP-M7-AUDIO',
  milestone: 'M7',
  slice_id: 'M7A-AUDIO-ALL-36',
  work_id: 'WP-M7-AUDIO-A',
  review_id: 'WP-M7-AUDIO-B',
  integration_id: 'WP-M7-AUDIO-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m7_audio_bank',
  runtime_promotion_allowed: true,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : gitOut(['rev-parse', 'HEAD']),
  predecessor_acceptance: {
    work_package: 'G-M6',
    path: 'evidence/gates/M6/g-m6-completion-acceptance.v1.0.json',
    sha256: sha256File(gM6Path),
  },
  write_set: ['audio/M7/'],
  review_write_set: ['evidence/M7/WP-M7-AUDIO/'],
  consumed_interfaces: ['IF-08', 'IF-10'],
  command_binding_protocol: {
    commands: [
      'python -B -W error audio/M7/scripts/build_m7_audio_bank.py',
      'node audio/M7/verify-wp-m7-audio.mjs --verify-only',
    ],
    input_hashes: inputHashes,
    audio_bank_digest_sha256: audioBankDigestSha256,
    total_verified_files: verifiedPaths.size,
  },
  case_execution: { id: 'M7A-AUDIO-BANK', verdict: 'PASS' },
  required_local_cases: [
    { id: 'M7A-AUDIO-BANK', verdict: 'PASS', bundles: 36, deliverable_slots: 84 },
  ],
  metrics: {
    bundles_verified: 36,
    deliverable_slots_verified: 84,
    wavs_verified_48khz_mono16: wavsValidated,
    oggs_verified_vorbis_48khz_mono: oggsValidated,
    session_and_meta_jsons_verified: metadataValidated,
    foreground_alarm_clarity_db: measuredClarity,
    negative_wav_fixtures_rejected: audioNegPassed,
    external_spend_usd: 0,
    public_release_authorized: false,
  },
  independent_review: isReviewed
    ? {
        verdict: 'independently_reviewed',
        reviewer_conversation_id: reviewerId,
        review_receipt: 'evidence/M7/WP-M7-AUDIO/review-receipt.v1.0.json',
      }
    : null,
  negative_controls_verified: 8,
};

if (!verifyOnly) {
  fs.writeFileSync(RECEIPT_ABS, `${JSON.stringify(receipt, null, 2)}\n`, 'utf8');
} else {
  requireCond(existing !== null, 'missing wp-m7-audio-receipt.v1.0.json');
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
  validateSliceReceipt(s, { root: ROOT, expectedMandatoryCases: ['M7A-AUDIO-BANK'], checkRemoteAncestry: false });
});
runNeg('neg8_missing_case', () => validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M7A-AUDIO-BANK', 'M7-999'], checkRemoteAncestry: false }));

const summary = validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M7A-AUDIO-BANK'], checkRemoteAncestry: false });
console.log(JSON.stringify({
  tool: 'verify-wp-m7-audio.mjs',
  status: 'PASS',
  mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate',
  receipt_rel: RECEIPT_REL,
  receipt_sha256: sha256File(RECEIPT_ABS),
  audio_bank_digest_sha256: audioBankDigestSha256,
  metrics: subject.metrics,
  negative_controls_passed: negPassed,
  adapter_summary: summary,
}, null, 2));
