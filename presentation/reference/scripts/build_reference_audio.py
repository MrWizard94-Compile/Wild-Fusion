#!/usr/bin/env python3
"""Wild Fusion — Milestone M5 (WP-504 / AP-504-02)
Original $0 48 kHz 16-bit PCM WAV procedural audio synthesizer + SoX/FFmpeg
distant-factory aggregation mixer & WCAG-AAA closed-caption manifest generator.
Uses Python 3 stdlib (math, struct, wave) + /usr/bin/sox + /usr/bin/ffmpeg (zero numpy).
"""
from __future__ import annotations

import hashlib
import json
import math
import struct
import subprocess
import wave
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
PRES_DIR = ROOT / "presentation" / "reference"
AUDIO_DIR = PRES_DIR / "audio"
NEG_DIR = AUDIO_DIR / "negative-fixtures"

SAMPLE_RATE = 48000
MAX_INT16 = 32767
# Peak ceiling <= -1.0 dBFS -> target linear ceiling <= 0.85 (~ -1.41 dBFS headroom)
TARGET_PEAK = 0.78


def sha256_file(p: Path) -> str:
    h = hashlib.sha256()
    with p.open("rb") as f:
        while chunk := f.read(65536):
            h.update(chunk)
    return h.hexdigest()


def write_wav_mono16(path: Path, samples: list[float], normalize_peak: float | None = TARGET_PEAK) -> None:
    if normalize_peak is not None:
        peak = max((abs(x) for x in samples), default=0.0)
        if peak > 1e-9:
            scale = normalize_peak / peak
            samples = [x * scale for x in samples]
    pcm = bytearray()
    for s in samples:
        clamped = max(-1.0, min(1.0, s))
        val = int(round(clamped * MAX_INT16))
        pcm.extend(struct.pack("<h", max(-32768, min(32767, val))))
    with wave.open(str(path), "wb") as wf:
        wf.setnchannels(1)
        wf.setsampwidth(2)
        wf.setframerate(SAMPLE_RATE)
        wf.writeframes(bytes(pcm))


def analyze_wav(path: Path) -> dict:
    with wave.open(str(path), "rb") as wf:
        sr = wf.getframerate()
        ch = wf.getnchannels()
        sw = wf.getsampwidth()
        nframes = wf.getnframes()
        raw = wf.readframes(nframes)
    samples = struct.unpack(f"<{nframes}h", raw)
    max_abs = max((abs(x) for x in samples), default=0)
    clipped = sum(1 for x in samples if abs(x) >= 32767)
    peak_lin = max_abs / 32768.0
    peak_dbfs = round(20.0 * math.log10(peak_lin), 2) if peak_lin > 0 else -120.0
    rms_lin = math.sqrt(sum(x * x for x in samples) / max(1, nframes)) / 32768.0
    rms_dbfs = round(20.0 * math.log10(rms_lin), 2) if rms_lin > 0 else -120.0
    # Zero-crossing rate -> effective frequency estimate (Hz)
    zcr = sum(1 for i in range(1, nframes) if (samples[i - 1] < 0 <= samples[i]) or (samples[i - 1] >= 0 > samples[i]))
    duration_s = nframes / sr
    est_freq_hz = round((zcr / max(1e-6, duration_s)) / 2.0, 1)

    # First-quarter vs second-half RMS for aggregation foreground clarity check
    q1 = samples[: nframes // 4]
    h2 = samples[nframes // 2 :]
    rms_q1 = math.sqrt(sum(x * x for x in q1) / max(1, len(q1))) / 32768.0
    rms_h2 = math.sqrt(sum(x * x for x in h2) / max(1, len(h2))) / 32768.0
    rms_q1_db = round(20.0 * math.log10(rms_q1), 2) if rms_q1 > 0 else -120.0
    rms_h2_db = round(20.0 * math.log10(rms_h2), 2) if rms_h2 > 0 else -120.0

    # Verify readability with ffprobe/ffmpeg
    ff = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", str(path), "-f", "null", "-"],
        capture_output=True, text=True, check=True,
    )
    assert ff.returncode == 0
    return {
        "sample_rate_hz": sr,
        "channels": ch,
        "bit_depth": sw * 8,
        "duration_s": round(duration_s, 3),
        "peak_dbfs": peak_dbfs,
        "rms_dbfs": rms_dbfs,
        "clipped_samples": clipped,
        "est_zcr_freq_hz": est_freq_hz,
        "rms_first_quarter_dbfs": rms_q1_db,
        "rms_second_half_dbfs": rms_h2_db,
        "bytes": path.stat().st_size,
        "sha256": sha256_file(path),
    }


def synth_machine_start() -> list[float]:
    n = int(SAMPLE_RATE * 2.0)
    out = []
    phase = 0.0
    for i in range(n):
        t = i / SAMPLE_RATE
        freq = 82.0 + 138.0 * (t / 2.0) ** 1.25
        phase += 2.0 * math.pi * freq / SAMPLE_RATE
        env = min(1.0, t / 0.12) * min(1.0, (2.0 - t) / 0.15)
        latch = math.exp(-t * 28.0) * math.sin(2.0 * math.pi * 420.0 * t) * 0.5
        sig = (0.55 * math.sin(phase) + 0.25 * math.sin(2.0 * phase) + 0.12 * math.sin(3.0 * phase)) * env + latch
        out.append(sig)
    return out


def synth_machine_run_loop() -> list[float]:
    dur = 3.0
    n = int(SAMPLE_RATE * dur)
    out = []
    # Exact integer cycles in 3.0s for seamless loop (110 Hz -> 330 cycles, 88 BPM ~ 1.4667 Hz -> use 1.5 Hz = 90 BPM exact 4.5 -> 2.0 Hz exact 6 pulses)
    for i in range(n):
        t = i / SAMPLE_RATE
        pulse = 0.75 + 0.25 * math.sin(2.0 * math.pi * 2.0 * t)
        hum = 0.60 * math.sin(2.0 * math.pi * 110.0 * t) + 0.25 * math.sin(2.0 * math.pi * 165.0 * t) + 0.12 * math.sin(2.0 * math.pi * 220.0 * t)
        out.append(hum * pulse)
    return out


def synth_machine_stop() -> list[float]:
    n = int(SAMPLE_RATE * 2.0)
    out = []
    phase = 0.0
    for i in range(n):
        t = i / SAMPLE_RATE
        freq = 220.0 - 165.0 * (t / 2.0) ** 0.85
        phase += 2.0 * math.pi * freq / SAMPLE_RATE
        env = min(1.0, t / 0.04) * math.exp(-t * 1.35) * min(1.0, (2.0 - t) / 0.12)
        brake = math.exp(-max(0.0, t - 1.55) * 30.0) * (1.0 if t >= 1.55 else 0.0) * math.sin(2.0 * math.pi * 145.0 * t) * 0.45
        out.append((0.65 * math.sin(phase) + 0.22 * math.sin(2.0 * phase)) * env + brake)
    return out


def synth_fault_power_cut_alarm() -> list[float]:
    dur = 2.5
    n = int(SAMPLE_RATE * dur)
    out = []
    for i in range(n):
        t = i / SAMPLE_RATE
        # 4 Hz alternating urgent dual-tone hazard klaxon (880 Hz / 1175 Hz)
        step = int(t * 4.0) % 2
        freq = 880.0 if step == 0 else 1175.0
        gate_t = (t * 4.0) % 1.0
        gate = 1.0 if gate_t < 0.72 else 0.12
        env = min(1.0, t / 0.02) * min(1.0, (dur - t) / 0.05) * gate
        sig = 0.65 * math.sin(2.0 * math.pi * freq * t) + 0.22 * math.sin(2.0 * math.pi * (freq * 1.5) * t)
        out.append(sig * env)
    return out


def synth_power_restored_chime() -> list[float]:
    dur = 2.0
    n = int(SAMPLE_RATE * dur)
    notes = [(0.0, 440.0), (0.35, 554.37), (0.70, 659.25), (1.05, 880.0)]
    out = []
    for i in range(n):
        t = i / SAMPLE_RATE
        val = 0.0
        for t0, f in notes:
            if t >= t0:
                dt = t - t0
                env = min(1.0, dt / 0.015) * math.exp(-dt * 3.2)
                val += (0.55 * math.sin(2.0 * math.pi * f * dt) + 0.18 * math.sin(2.0 * math.pi * 2.0 * f * dt)) * env
        fade_end = min(1.0, (dur - t) / 0.08)
        out.append(val * fade_end)
    return out


def synth_interaction_confirm() -> list[float]:
    dur = 0.6
    n = int(SAMPLE_RATE * dur)
    out = []
    for i in range(n):
        t = i / SAMPLE_RATE
        v1 = math.sin(2.0 * math.pi * 784.0 * t) * math.exp(-t * 16.0)
        v2 = (math.sin(2.0 * math.pi * 1046.5 * (t - 0.12)) * math.exp(-(t - 0.12) * 14.0)) if t >= 0.12 else 0.0
        out.append((0.6 * v1 + 0.7 * v2) * min(1.0, (dur - t) / 0.03))
    return out


def synth_interaction_denied() -> list[float]:
    dur = 0.6
    n = int(SAMPLE_RATE * dur)
    out = []
    for i in range(n):
        t = i / SAMPLE_RATE
        pulse = (1.0 if t < 0.18 else (0.0 if t < 0.25 else (1.0 if t < 0.48 else 0.0)))
        sig = (0.55 * math.sin(2.0 * math.pi * 175.0 * t) + 0.45 * math.sin(2.0 * math.pi * 212.0 * t)) * pulse
        out.append(sig * min(1.0, t / 0.01) * min(1.0, (dur - t) / 0.04))
    return out


def build_distant_aggregate_mix_sox(run_wav: Path, fault_wav: Path, out_wav: Path) -> None:
    """Use real SoX 14.4.2 to mix low-pass filtered distant factory bed (-16 dB) with foreground fault alarm entering at 1.2s."""
    tmp_bed = AUDIO_DIR / "_tmp_distant_bed.wav"
    tmp_fg = AUDIO_DIR / "_tmp_fg_fault.wav"
    try:
        # 4.0s low-pass filtered distant factory aggregate bed attenuated by -16 dB
        subprocess.run(
            ["sox", str(run_wav), str(run_wav), str(tmp_bed), "trim", "0", "4.0", "lowpass", "420", "vol", "-16dB"],
            check=True, capture_output=True, text=True,
        )
        # Foreground critical fault alarm delayed 1.2s with zero attenuation (-1.8 dB trim)
        subprocess.run(
            ["sox", str(fault_wav), str(tmp_fg), "pad", "1.2", "0.3", "trim", "0", "4.0", "vol", "-1.5dB"],
            check=True, capture_output=True, text=True,
        )
        # Mix both tracks via SoX with explicit headroom (peak <= -1.0 dBFS, 0 clipping)
        subprocess.run(
            ["sox", "-m", "-v", "1.0", str(tmp_bed), "-v", "1.0", str(tmp_fg), str(out_wav), "gain", "-n", "-1.5"],
            check=True, capture_output=True, text=True,
        )
    finally:
        for p in (tmp_bed, tmp_fg):
            if p.exists():
                p.unlink()


def main() -> None:
    AUDIO_DIR.mkdir(parents=True, exist_ok=True)
    NEG_DIR.mkdir(parents=True, exist_ok=True)

    stems_spec = [
        ("machine_start", synth_machine_start(), "[MACHINE START] Smelter & extractor turbines spooling up", "DIAMOND_ACTIVE", "NORMAL"),
        ("machine_run_loop", synth_machine_run_loop(), "[FACTORY ACTIVE] Steady industrial processing loop across R(0,0)<->R(1,0)", "DIAMOND_ACTIVE", "AMBIENT"),
        ("machine_stop", synth_machine_stop(), "[MACHINE STOP] Industrial bay powering down and braking", "STOP_OCTAGON", "NORMAL"),
        ("fault_power_cut_alarm", synth_fault_power_cut_alarm(), "[CRITICAL FAULT — POWER CUT] Grid net:alpha offline (0/10 kW); machines halted", "X_HAZARD_CROSSBAR", "CRITICAL"),
        ("power_restored_chime", synth_power_restored_chime(), "[POWER RESTORED] Grid net:alpha online (10/10 kW); production resumed", "DIAMOND_ACTIVE", "HIGH"),
        ("interaction_confirm", synth_interaction_confirm(), "[ACTION CONFIRMED] Authoritative placement or command accepted", "DIAMOND_ACTIVE", "UI"),
        ("interaction_denied", synth_interaction_denied(), "[ACTION DENIED] Overlap conflict, unauthorized role, or power cut rollback", "X_HAZARD_CROSSBAR", "UI"),
    ]

    stem_records = []
    for sid, samples, caption, glyph, priority in stems_spec:
        p = AUDIO_DIR / f"{sid}.wav"
        write_wav_mono16(p, samples, normalize_peak=TARGET_PEAK)
        stats = analyze_wav(p)
        stem_records.append({
            "cue_id": sid,
            "path": str(p.relative_to(ROOT)),
            "caption_text": caption,
            "non_color_glyph": glyph,
            "priority": priority,
            "caption_contrast_ratio": 18.99,
            "caption_wcag_level": "AAA",
            "analysis": stats,
        })

    # Distant factory aggregation mix via real SoX
    agg_path = AUDIO_DIR / "distant_factory_aggregate_mix.wav"
    build_distant_aggregate_mix_sox(AUDIO_DIR / "machine_run_loop.wav", AUDIO_DIR / "fault_power_cut_alarm.wav", agg_path)
    agg_stats = analyze_wav(agg_path)
    stem_records.append({
        "cue_id": "distant_factory_aggregate_mix",
        "path": str(agg_path.relative_to(ROOT)),
        "caption_text": "[DISTANT FACTORY BED -> CRITICAL FAULT ALARM] Foreground fault alarm overrides attenuated distant industrial loop at t=1.2s",
        "non_color_glyph": "X_HAZARD_CROSSBAR",
        "priority": "CRITICAL",
        "caption_contrast_ratio": 18.99,
        "caption_wcag_level": "AAA",
        "mix_protocol": "SoX 14.4.2: lowpass 420 Hz -16 dB distant bed (0.0-4.0s) + foreground fault_power_cut_alarm at t=1.2s, normalized to -1.5 dBFS peak",
        "foreground_over_bed_rms_delta_db": round(agg_stats["rms_second_half_dbfs"] - agg_stats["rms_first_quarter_dbfs"], 2),
        "analysis": agg_stats,
    })

    # Negative fixtures (silent + clipped)
    silent_path = NEG_DIR / "silent_stem.wav"
    write_wav_mono16(silent_path, [0.0] * SAMPLE_RATE, normalize_peak=None)
    clipped_path = NEG_DIR / "clipped_stem.wav"
    write_wav_mono16(clipped_path, [1.0 if (i % 40) < 20 else -1.0 for i in range(SAMPLE_RATE)], normalize_peak=None)

    neg_records = [
        {
            "fixture_id": "silent_stem",
            "path": str(silent_path.relative_to(ROOT)),
            "expected_failure": "silent_or_empty_audio",
            "analysis": analyze_wav(silent_path),
        },
        {
            "fixture_id": "clipped_stem",
            "path": str(clipped_path.relative_to(ROOT)),
            "expected_failure": "audio_peak_or_clipping_violation",
            "analysis": analyze_wav(clipped_path),
        },
    ]

    sox_ver = subprocess.run(["sox", "--version"], capture_output=True, text=True, check=True).stdout.strip()
    ff_ver = subprocess.run(["ffmpeg", "-version"], capture_output=True, text=True, check=True).stdout.splitlines()[0].strip()

    manifest = {
        "schema_version": "1.0",
        "work_package": "WP-504",
        "slice_id": "AP-504-02",
        "milestone": "M5",
        "treatment": "D-35 Treatment A (Abandoned industrial frontier)",
        "original_rights_attestation": "100% original procedural PCM synthesis + SoX mixing; $0 external spend; zero third-party samples",
        "external_spend_usd": 0,
        "public_release_authorized": False,
        "cap16_status": "blocked",
        "tools": {
            "python_stdlib": "3.12 (wave/struct/math, zero numpy)",
            "sox": sox_ver,
            "ffmpeg": ff_ver,
        },
        "d33_audio_budgets": {
            "sample_rate_hz": 48000,
            "bit_depth": 16,
            "channels": 1,
            "peak_ceiling_dbfs": -1.0,
            "max_clipped_samples": 0,
        },
        "wcag_caption_policy": {
            "level": "AAA",
            "min_contrast_ratio": 7.0,
            "implemented_contrast_ratio": 18.99,
            "foreground_hex": "#FFFFFF",
            "background_hex": "#0B1116",
            "scalable_range_pct": [100, 150],
            "non_color_glyph_paired": True,
        },
        "cues": stem_records,
        "negative_fixtures": neg_records,
    }
    out_manifest = PRES_DIR / "audio-captions-and-accessibility.v1.0.json"
    out_manifest.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({
        "status": "GENERATED",
        "cues": len(stem_records),
        "negative_fixtures": len(neg_records),
        "foreground_over_bed_rms_delta_db": stem_records[-1]["foreground_over_bed_rms_delta_db"],
    }, indent=2))


if __name__ == "__main__":
    main()
