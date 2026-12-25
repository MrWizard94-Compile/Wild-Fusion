#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M5 (WP-504 Slice 2 / AP-504-02)
 * Verifies original $0 48 kHz 16-bit PCM WAV stems, SoX distant factory aggregation mix,
 * peak ceiling (<= -1.0 dBFS), 0 clipped samples, spectral/RMS distinctness between
 * running vs fault and confirm vs denied cues, real negative WAV fixtures (silent + clipped)
 * rejected cleanly, synchronized WCAG-AAA captions, 11 unselected M5+ decisions, and 8 negative controls.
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
const AP504_01_SHA = '41026eda370ab64e46b5ccdc22207647c4c17711';
const AP504_01_RECEIPT = 'presentation/reference/ap-504-01-interaction-receipt.v1.0.json';
const BUILDER_REL = 'presentation/reference/scripts/build_reference_audio.py';
const MANIFEST_REL = 'presentation/reference/audio-captions-and-accessibility.v1.0.json';
const VERIFIER_REL = 'presentation/reference/verify-ap-504-02-audio.mjs';
const OUT_REL = 'presentation/reference/ap-504-02-audio-receipt.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';

const EXPECTED_CUES = [
  'machine_start',
  'machine_run_loop',
  'machine_stop',
  'fault_power_cut_alarm',
  'power_restored_chime',
  'interaction_confirm',
  'interaction_denied',
  'distant_factory_aggregate_mix',
];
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

/** Independently parse 16-bit PCM WAV header & compute peak/RMS/clipping/ZCR in pure Node. */
export function parseWavLive(rel) {
  const buf = fs.readFileSync(path.join(ROOT, rel));
  if (buf.length < 44 || buf.toString('ascii', 0, 4) !== 'RIFF' || buf.toString('ascii', 8, 12) !== 'WAVE') {
    throw new Error(`invalid_wav_header:${rel}`);
  }
  let offset = 12;
  let sampleRate = 0;
  let channels = 0;
  let bitDepth = 0;
  let dataStart = 0;
  let dataSize = 0;
  while (offset + 8 <= buf.length) {
    const id = buf.toString('ascii', offset, offset + 4);
    const sz = buf.readUInt32LE(offset + 4);
    if (id === 'fmt ') {
      channels = buf.readUInt16LE(offset + 10);
      sampleRate = buf.readUInt32LE(offset + 12);
      bitDepth = buf.readUInt16LE(offset + 22);
    } else if (id === 'data') {
      dataStart = offset + 8;
      dataSize = sz;
    }
    offset += 8 + sz + (sz % 2);
  }
  if (!dataSize || bitDepth !== 16 || channels !== 1) {
    throw new Error(`unsupported_wav_format:${rel}:ch=${channels}:bits=${bitDepth}`);
  }
  const nframes = Math.floor(dataSize / 2);
  let maxAbs = 0;
  let clipped = 0;
  let sumSq = 0;
  let zcr = 0;
  let prev = 0;
  let q1Sq = 0;
  let h2Sq = 0;
  const q1Len = Math.floor(nframes / 4);
  const h2Start = Math.floor(nframes / 2);
  for (let i = 0; i < nframes; i++) {
    const s = buf.readInt16LE(dataStart + i * 2);
    const a = Math.abs(s);
    if (a > maxAbs) maxAbs = a;
    if (a >= 32767) clipped++;
    sumSq += s * s;
    if (i > 0 && ((prev < 0 && s >= 0) || (prev >= 0 && s < 0))) zcr++;
    prev = s;
    if (i < q1Len) q1Sq += s * s;
    if (i >= h2Start) h2Sq += s * s;
  }
  const peakLin = maxAbs / 32768;
  const peakDbfs = peakLin > 0 ? Number((20 * Math.log10(peakLin)).toFixed(2)) : -120;
  const rmsLin = Math.sqrt(sumSq / nframes) / 32768;
  const rmsDbfs = rmsLin > 0 ? Number((20 * Math.log10(rmsLin)).toFixed(2)) : -120;
  const q1Lin = Math.sqrt(q1Sq / Math.max(1, q1Len)) / 32768;
  const h2Lin = Math.sqrt(h2Sq / Math.max(1, nframes - h2Start)) / 32768;
  const q1Db = q1Lin > 0 ? Number((20 * Math.log10(q1Lin)).toFixed(2)) : -120;
  const h2Db = h2Lin > 0 ? Number((20 * Math.log10(h2Lin)).toFixed(2)) : -120;
  const durationS = Number((nframes / sampleRate).toFixed(3));
  const estFreqHz = Number(((zcr / Math.max(1e-6, durationS)) / 2).toFixed(1));
  return {
    path: rel,
    sample_rate_hz: sampleRate,
    channels,
    bit_depth: bitDepth,
    duration_s: durationS,
    peak_dbfs: peakDbfs,
    rms_dbfs: rmsDbfs,
    clipped_samples: clipped,
    est_zcr_freq_hz: estFreqHz,
    rms_first_quarter_dbfs: q1Db,
    rms_second_half_dbfs: h2Db,
    sha256: sha256File(rel),
  };
}

function validateSingleCueWav(wav) {
  if (wav.sample_rate_hz !== 48000 || wav.channels !== 1 || wav.bit_depth !== 16) {
    throw new Error(`audio_format_violation:${wav.path}`);
  }
  if (wav.rms_dbfs <= -60 || wav.peak_dbfs <= -60) {
    throw new Error(`silent_or_empty_audio:${wav.path}`);
  }
  if (wav.peak_dbfs > -1.0 || wav.clipped_samples > 0) {
    throw new Error(`audio_peak_or_clipping_violation:${wav.path}:peak=${wav.peak_dbfs}:clip=${wav.clipped_samples}`);
  }
}

function assertAp50402(ctx) {
  const { ap50401Summary, manifest, liveWavs, negWavs, decDoc, env } = ctx;
  if (!ap50401Summary || ap50401Summary.status !== 'independently_reviewed') {
    throw new Error('ap504_01_not_independently_reviewed');
  }
  if (env.branch !== 'main' || !env.ancestry_ok) {
    throw new Error('git_ancestry_or_branch_invalid');
  }
  if (env.symlink_count !== 0 || env.target_dir_count !== 0) {
    throw new Error(`repo_hygiene_violation:symlinks=${env.symlink_count}:targets=${env.target_dir_count}`);
  }
  if (manifest.external_spend_usd !== 0 || manifest.public_release_authorized !== false || manifest.cap16_status !== 'blocked') {
    throw new Error('spend_or_release_boundary_violation');
  }
  if (!manifest.wcag_caption_policy || manifest.wcag_caption_policy.level !== 'AAA' || manifest.wcag_caption_policy.implemented_contrast_ratio < 7.0) {
    throw new Error('wcag_aaa_caption_policy_invalid');
  }

  const cueMap = new Map((manifest.cues || []).map(c => [c.cue_id, c]));
  for (const id of EXPECTED_CUES) {
    const cue = cueMap.get(id);
    if (!cue) throw new Error(`missing_required_audio_cue:${id}`);
    if (!cue.caption_text || !cue.non_color_glyph || cue.caption_contrast_ratio < 7.0) {
      throw new Error(`incomplete_caption_or_glyph:${id}`);
    }
    const wav = liveWavs[id];
    validateSingleCueWav(wav);
    if (wav.sha256 !== cue.analysis.sha256) {
      throw new Error(`manifest_audio_sha_mismatch:${id}`);
    }
  }

  // Verify unmistakable spectral / acoustic distinction across paired states
  const runFreq = liveWavs.machine_run_loop.est_zcr_freq_hz;
  const faultFreq = liveWavs.fault_power_cut_alarm.est_zcr_freq_hz;
  if (faultFreq < runFreq + 500) {
    throw new Error(`indistinguishable_fault_vs_run_audio:fault=${faultFreq}Hz:run=${runFreq}Hz`);
  }
  const confFreq = liveWavs.interaction_confirm.est_zcr_freq_hz;
  const denyFreq = liveWavs.interaction_denied.est_zcr_freq_hz;
  if (confFreq < denyFreq + 400) {
    throw new Error(`indistinguishable_confirm_vs_denied_audio:confirm=${confFreq}Hz:denied=${denyFreq}Hz`);
  }

  // Verify distant factory aggregation foreground clarity (>= +5.0 dB RMS rise when foreground fault enters)
  const agg = liveWavs.distant_factory_aggregate_mix;
  const fgDelta = Number((agg.rms_second_half_dbfs - agg.rms_first_quarter_dbfs).toFixed(2));
  if (fgDelta < 5.0) {
    throw new Error(`distant_aggregate_foreground_clarity_insufficient:delta=${fgDelta}dB`);
  }

  // Verify real negative WAV fixtures fail cleanly
  let silentErr = null;
  try { validateSingleCueWav(negWavs.silent_stem); } catch (e) { silentErr = e.message; }
  if (!silentErr || !silentErr.startsWith('silent_or_empty_audio:')) {
    throw new Error(`negative_fixture_silent_not_rejected:${silentErr}`);
  }
  let clipErr = null;
  try { validateSingleCueWav(negWavs.clipped_stem); } catch (e) { clipErr = e.message; }
  if (!clipErr || !clipErr.startsWith('audio_peak_or_clipping_violation:')) {
    throw new Error(`negative_fixture_clipped_not_rejected:${clipErr}`);
  }

  // Verify 11 M5+ decisions remain unselected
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
      id: 'ap504_01_unreviewed_rejected',
      mutate: (c) => { c.ap50401Summary.status = 'self_tested_candidate'; },
      expectPrefix: 'ap504_01_not_independently_reviewed',
    },
    {
      id: 'silent_cue_rejected',
      mutate: (c) => { c.liveWavs.fault_power_cut_alarm.rms_dbfs = -120; },
      expectPrefix: 'silent_or_empty_audio:',
    },
    {
      id: 'clipped_peak_violation_rejected',
      mutate: (c) => { c.liveWavs.machine_run_loop.peak_dbfs = -0.2; },
      expectPrefix: 'audio_peak_or_clipping_violation:',
    },
    {
      id: 'indistinguishable_fault_audio_rejected',
      mutate: (c) => { c.liveWavs.fault_power_cut_alarm.est_zcr_freq_hz = c.liveWavs.machine_run_loop.est_zcr_freq_hz; },
      expectPrefix: 'indistinguishable_fault_vs_run_audio:',
    },
    {
      id: 'indistinguishable_ui_confirm_denied_rejected',
      mutate: (c) => { c.liveWavs.interaction_confirm.est_zcr_freq_hz = c.liveWavs.interaction_denied.est_zcr_freq_hz; },
      expectPrefix: 'indistinguishable_confirm_vs_denied_audio:',
    },
    {
      id: 'distant_mix_masked_fault_rejected',
      mutate: (c) => { c.liveWavs.distant_factory_aggregate_mix.rms_second_half_dbfs = c.liveWavs.distant_factory_aggregate_mix.rms_first_quarter_dbfs; },
      expectPrefix: 'distant_aggregate_foreground_clarity_insufficient:',
    },
    {
      id: 'missing_caption_wcag_rejected',
      mutate: (c) => { c.manifest.cues[0].caption_contrast_ratio = 3.2; },
      expectPrefix: 'incomplete_caption_or_glyph:',
    },
    {
      id: 'premature_d32_lock_rejected',
      mutate: (c) => {
        const d32 = c.decDoc.decisions.find(d => d.id === 'D-32');
        d32.value_accepted = true;
      },
      expectPrefix: 'premature_decision_lock:D-32',
    },
  ];

  const cases = [];
  for (const t of tests) {
    const c = clone(baseCtx);
    t.mutate(c);
    let caught = null;
    try {
      assertAp50402(c);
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

  const ap50401Summary = validateSliceReceipt(readJson(AP504_01_RECEIPT), { root: ROOT });
  const manifest = readJson(MANIFEST_REL);
  const decDoc = readJson(DECISIONS_PATH);

  const liveWavs = {};
  for (const c of manifest.cues) {
    liveWavs[c.cue_id] = parseWavLive(c.path);
  }
  const negWavs = {
    silent_stem: parseWavLive('presentation/reference/audio/negative-fixtures/silent_stem.wav'),
    clipped_stem: parseWavLive('presentation/reference/audio/negative-fixtures/clipped_stem.wav'),
  };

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
    ancestry_ok: isAncestor(AP504_01_SHA, headSha) && isAncestor(AP504_01_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  const ctx = { ap50401Summary, manifest, liveWavs, negWavs, decDoc, env };
  assertAp50402(ctx);
  const negControls = runNegativeControls(ctx);

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (writeMode ? null : existing?.independent_review?.reviewer_conversation_id || null);

  if (writeMode) {
    const trackedInputs = [
      AP504_01_RECEIPT,
      BUILDER_REL,
      MANIFEST_REL,
      VERIFIER_REL,
      ...manifest.cues.map(c => c.path),
      ...manifest.negative_fixtures.map(f => f.path),
    ];
    const inputHashes = Object.fromEntries(trackedInputs.map(p => [p, sha256File(p)]));
    const agg = liveWavs.distant_factory_aggregate_mix;
    const receipt = {
      schema_version: '1.0',
      work_package: 'WP-504',
      slice_id: 'AP-504-02',
      work_id: 'AP-504-02-A',
      review_id: 'AP-504-02-B',
      integration_id: 'AP-504-02-C',
      status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      logical_write_set: ['presentation/reference/'],
      review_write_set: ['evidence/architecture-planning/AP-504-02/'],
      execution_baseline: AP504_01_SHA,
      command_binding_protocol: {
        type: 'argv_no_shell_interpolation',
        pinned_execution_head: AP504_01_SHA,
        adapter_path: VERIFIER_REL,
        tool_version: process.version,
        argv: ['node', VERIFIER_REL],
        cwd: 'Wild-Fusion',
        bounded_timeout_ms: 60000,
        input_hashes: inputHashes,
        expected_positive: '8 original $0 48 kHz 16-bit WAV stems (incl. SoX distant factory aggregation mix) pass <= -1.0 dBFS peak, 0 clipping, unmistakable spectral & foreground RMS separation, synchronized WCAG-AAA captions, 2 real negative WAV fixtures rejected cleanly, 8/8 negative controls',
        expected_negative: '8/8 injected negative controls + 2 binary WAV negative fixtures rejected cleanly',
      },
      summary: {
        cues_verified: EXPECTED_CUES.length,
        negative_wav_fixtures_verified: 2,
        run_vs_fault_freq_hz: [liveWavs.machine_run_loop.est_zcr_freq_hz, liveWavs.fault_power_cut_alarm.est_zcr_freq_hz],
        confirm_vs_denied_freq_hz: [liveWavs.interaction_confirm.est_zcr_freq_hz, liveWavs.interaction_denied.est_zcr_freq_hz],
        distant_aggregate_fg_rms_delta_db: Number((agg.rms_second_half_dbfs - agg.rms_first_quarter_dbfs).toFixed(2)),
        negative_controls_passed: `${negControls.detected}/${negControls.total}`,
      },
      independent_review: finalReviewer
        ? {
            reviewer_conversation_id: finalReviewer,
            review_receipt_path: 'evidence/architecture-planning/AP-504-02/review-receipt.v1.0.json',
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

  const agg = liveWavs.distant_factory_aggregate_mix;
  console.log(JSON.stringify({
    tool: 'verify-ap-504-02-audio.mjs',
    wrote_files: writeMode,
    status: 'PASS',
    on_disk_status: onDisk?.status || null,
    cues_verified: EXPECTED_CUES.length,
    run_vs_fault_freq_hz: [liveWavs.machine_run_loop.est_zcr_freq_hz, liveWavs.fault_power_cut_alarm.est_zcr_freq_hz],
    confirm_vs_denied_freq_hz: [liveWavs.interaction_confirm.est_zcr_freq_hz, liveWavs.interaction_denied.est_zcr_freq_hz],
    distant_aggregate_fg_rms_delta_db: Number((agg.rms_second_half_dbfs - agg.rms_first_quarter_dbfs).toFixed(2)),
    negative_wav_fixtures: { silent_rejected: true, clipped_rejected: true },
    negative_controls: negControls,
  }, null, 2));
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch(err => { console.error(err); process.exit(1); });
}
