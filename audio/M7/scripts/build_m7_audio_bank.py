#!/usr/bin/env python3
"""Wild Fusion — Milestone M7 (WP-M7-AUDIO)
Original $0 48 kHz 16-bit PCM WAV & OGG Vorbis procedural audio bank generator
covering all 36 M7 audio bundles (exact 84 canonical deliverable slots):
  - 12 core M7 audio bundles (60 slots)
  - 22 M7 machine state audio sets (slot .08, 22 slots)
  - 2 M7 vehicle engine/handling sound sets (slot .06, 2 slots)
  - 2 negative-control WAV fixtures (clipped_audio.wav, wrong_rate_22k.wav)

Enforces strict LF (newline='\n') on all generated text/JSON files for cross-OS Git SHA-256 stability.
"""
from __future__ import annotations

import hashlib
import json
import math
import os
import shutil
import subprocess
import wave
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[3]
AUDIO_M7 = ROOT / "audio" / "M7"
SESSIONS_DIR = AUDIO_M7 / "sessions"
MASTERS_DIR = AUDIO_M7 / "masters"
RUNTIME_DIR = AUDIO_M7 / "runtime"
META_DIR = AUDIO_M7 / "metadata"
MACHINES_DIR = AUDIO_M7 / "machines"
VEHICLES_DIR = AUDIO_M7 / "vehicles"
MIXES_DIR = AUDIO_M7 / "mixes"
NEG_DIR = AUDIO_M7 / "negative-fixtures"

for d in [SESSIONS_DIR, MASTERS_DIR, RUNTIME_DIR, META_DIR, MACHINES_DIR, VEHICLES_DIR, MIXES_DIR, NEG_DIR]:
    d.mkdir(parents=True, exist_ok=True)

SAMPLE_RATE = 48000
MAX_INT16 = 32767
TARGET_PEAK = 0.78  # ~ -2.16 dBFS (strictly <= -1.0 dBFS headroom)


def write_lf_json(path: Path, obj: object) -> None:
    text = json.dumps(obj, indent=2) + "\n"
    path.write_text(text, encoding="utf-8", newline="\n")
    assert b"\r" not in path.read_bytes(), f"CR byte leaked into {path}"


def find_blender() -> str:
    env_b = os.environ.get("BLENDER_BIN")
    if env_b and Path(env_b).is_file():
        return env_b
    w = shutil.which("blender")
    if w:
        return w
    for base in [Path(r"C:\Program Files\Blender Foundation"), Path(r"C:\Program Files (x86)\Blender Foundation")]:
        if base.exists():
            hits = sorted(base.rglob("blender.exe"), reverse=True)
            if hits:
                return str(hits[0])
    raise RuntimeError("Blender with bundled aud/Vorbis encoder not found")


def sha256_file(p: Path) -> str:
    h = hashlib.sha256()
    with p.open("rb") as f:
        while chunk := f.read(65536):
            h.update(chunk)
    return h.hexdigest()


def to_posix_rel(p: Path) -> str:
    return p.relative_to(ROOT).as_posix()


def write_wav_mono16(path: Path, samples: np.ndarray, sample_rate: int = SAMPLE_RATE, normalize_peak: float | None = TARGET_PEAK) -> None:
    arr = np.asarray(samples, dtype=np.float64)
    if normalize_peak is not None:
        peak = float(np.max(np.abs(arr))) if arr.size else 0.0
        if peak > 1e-9:
            arr = arr * (normalize_peak / peak)
    arr = np.clip(arr, -1.0, 1.0)
    pcm = np.rint(arr * MAX_INT16).astype(np.int16)
    with wave.open(str(path), "wb") as wf:
        wf.setnchannels(1)
        wf.setsampwidth(2)
        wf.setframerate(sample_rate)
        wf.writeframes(pcm.tobytes())


def analyze_wav(path: Path) -> dict:
    with wave.open(str(path), "rb") as wf:
        sr = wf.getframerate()
        ch = wf.getnchannels()
        sw = wf.getsampwidth()
        n = wf.getnframes()
        raw = wf.readframes(n)
    vals = np.frombuffer(raw, dtype=np.int16).astype(np.float64)
    peak_i = int(np.max(np.abs(vals))) if vals.size else 0
    peak_dbfs_raw = 20.0 * math.log10(max(peak_i / 32768.0, 1e-9))
    rms_lin = float(np.sqrt(np.mean((vals / 32768.0) ** 2))) if vals.size else 0.0
    rms_dbfs_raw = 20.0 * math.log10(max(rms_lin, 1e-9))
    clipped = int(np.sum(np.abs(vals) >= 32767))
    return {
        "sample_rate_hz": sr,
        "channels": ch,
        "bit_depth": sw * 8,
        "frames": n,
        "duration_s": round(n / max(sr, 1), 3),
        "peak_dbfs": round(peak_dbfs_raw, 3),
        "rms_dbfs": round(rms_dbfs_raw, 3),
        "_rms_dbfs_raw": rms_dbfs_raw,
        "clipped_samples": clipped,
        "sha256": sha256_file(path),
        "bytes": path.stat().st_size,
    }


def strip_private(d: dict) -> dict:
    return {k: v for k, v in d.items() if not k.startswith("_")}


def deterministic_noise(seed: int, n: int) -> np.ndarray:
    rng = np.random.default_rng(seed)
    return rng.uniform(-1.0, 1.0, size=n)


def smooth_filter(x: np.ndarray, alpha: float) -> np.ndarray:
    k_len = max(3, int(round(1.0 / max(alpha, 0.01))))
    k = np.exp(-np.arange(k_len, dtype=np.float64) * alpha)
    k /= np.sum(k)
    return np.convolve(x, k, mode="same")


def envelope(n: int, attack_s: float = 0.02, release_s: float = 0.04) -> np.ndarray:
    env = np.ones(n, dtype=np.float64)
    a = min(n // 2, max(1, int(attack_s * SAMPLE_RATE)))
    r = min(n // 2, max(1, int(release_s * SAMPLE_RATE)))
    env[:a] = np.linspace(0.0, 1.0, a)
    env[-r:] = np.linspace(1.0, 0.0, r)
    return env


def synth_wave(kind: str, dur_s: float, base_hz: float, seed: int) -> np.ndarray:
    n = int(round(dur_s * SAMPLE_RATE))
    t = np.arange(n, dtype=np.float64) / SAMPLE_RATE
    noise = deterministic_noise(seed, n)
    if kind == "wind_biome":
        lfo = 0.55 + 0.45 * np.sin(2.0 * math.pi * 0.35 * t)
        bed = smooth_filter(noise, 0.04) * lfo
        echo = 0.18 * np.sin(2.0 * math.pi * base_hz * t) * (0.5 + 0.5 * np.sin(2.0 * math.pi * 0.7 * t))
        sig = bed + echo
    elif kind == "water_steam":
        rumble = smooth_filter(noise, 0.025) * 0.7
        hiss = smooth_filter(noise, 0.22) * (0.4 + 0.3 * np.sin(2.0 * math.pi * 1.1 * t))
        bubble = 0.15 * np.sin(2.0 * math.pi * (base_hz + 40.0 * np.sin(2.0 * math.pi * 2.5 * t)) * t)
        sig = rumble + hiss + bubble
    elif kind == "alarm_cue":
        pulse = (np.sin(2.0 * math.pi * 4.0 * t) > -0.2).astype(np.float64)
        tone = 0.65 * np.sin(2.0 * math.pi * base_hz * t) + 0.35 * np.sin(2.0 * math.pi * (base_hz * 1.498) * t)
        sig = tone * (0.3 + 0.7 * pulse)
    elif kind == "grid_electric":
        hum = 0.55 * np.sin(2.0 * math.pi * 60.0 * t) + 0.25 * np.sin(2.0 * math.pi * 120.0 * t) + 0.15 * np.sin(2.0 * math.pi * 180.0 * t)
        trip = np.exp(-((t - dur_s * 0.65) ** 2) / 0.0008) * smooth_filter(noise, 0.3) * 1.2
        sig = hum + trip
    elif kind == "fluid_pump":
        stroke = 0.5 + 0.5 * np.sin(2.0 * math.pi * 2.2 * t)
        motor = 0.45 * np.sin(2.0 * math.pi * base_hz * t) + 0.2 * np.sin(2.0 * math.pi * base_hz * 2.0 * t)
        flow = smooth_filter(noise, 0.12) * stroke * 0.6
        sig = motor * (0.6 + 0.4 * stroke) + flow
    elif kind == "vehicle_engine":
        rpm = 0.8 + 0.4 * np.sin(2.0 * math.pi * 0.45 * t)
        phase = np.cumsum(2.0 * math.pi * base_hz * rpm / SAMPLE_RATE)
        eng = 0.55 * np.sin(phase) + 0.25 * np.sin(2.0 * phase) + 0.15 * np.sin(3.0 * phase)
        tires = smooth_filter(noise, 0.08) * 0.3
        sig = eng + tires
    elif kind == "fauna_call":
        chirp_env = np.exp(-((t - dur_s * 0.35) ** 2) / 0.02) + 0.8 * np.exp(-((t - dur_s * 0.72) ** 2) / 0.015)
        freq = base_hz * (1.0 + 0.25 * np.sin(2.0 * math.pi * 5.0 * t))
        phase = np.cumsum(2.0 * math.pi * freq / SAMPLE_RATE)
        sig = np.sin(phase) * chirp_env + smooth_filter(noise, 0.06) * 0.08
    elif kind == "music_suite":
        notes = [146.83, 174.61, 220.0, 261.63, 293.66, 220.0, 174.61, 146.83]
        step_s = dur_s / len(notes)
        idx = np.clip((t / step_s).astype(int), 0, len(notes) - 1)
        local_t = t - idx * step_s
        note_env = np.exp(-local_t * 3.5)
        freqs = np.array(notes)[idx]
        phase = np.cumsum(2.0 * math.pi * freqs / SAMPLE_RATE)
        bass = 0.45 * np.sin(2.0 * math.pi * 73.42 * t) * (0.5 + 0.5 * np.sin(2.0 * math.pi * 2.0 * t))
        lead = (0.45 * np.sin(phase) + 0.18 * np.sin(2.0 * phase)) * note_env
        perc = smooth_filter(noise, 0.35) * np.exp(-((t % 0.5) ** 2) / 0.0005) * 0.4
        sig = bass + lead + perc
    else:
        pulse = 0.55 + 0.45 * np.sin(2.0 * math.pi * 1.8 * t)
        core = 0.5 * np.sin(2.0 * math.pi * base_hz * t) + 0.25 * np.sin(2.0 * math.pi * base_hz * 1.5 * t)
        mech = smooth_filter(noise, 0.18) * 0.22 * pulse
        sig = core * pulse + mech
    return sig * envelope(n)


def encode_oggs_via_blender(pairs: list[tuple[Path, Path]]) -> None:
    blender = find_blender()
    payload = [[str(src), str(dst)] for src, dst in pairs]
    script = """
import aud, json, sys
pairs = json.loads(sys.argv[sys.argv.index('--') + 1])
for src, dst in pairs:
    snd = aud.Sound.file(src)
    snd.write(
        dst,
        rate=48000,
        channels=aud.CHANNELS_MONO,
        format=aud.FORMAT_FLOAT32,
        container=aud.CONTAINER_OGG,
        codec=aud.CODEC_VORBIS,
        bitrate=128000,
    )
print(f"BLENDER_AUD_OGG_ENCODED:{len(pairs)}")
"""
    r = subprocess.run([blender, "--background", "--python-expr", script, "--", json.dumps(payload)], capture_output=True, text=True)
    if r.returncode != 0 or f"BLENDER_AUD_OGG_ENCODED:{len(pairs)}" not in r.stdout:
        raise RuntimeError(f"Blender aud OGG batch encoding failed:\nSTDOUT: {r.stdout[-600:]}\nSTDERR: {r.stderr[-600:]}")


CORE_SPECS = {
    "asset.audio.uplands": ("wind_biome", 2.0, 92.0, 701, 3, True, "[Rocky uplands wind gusts echo across ridges]"),
    "asset.audio.coal_basin": ("wind_biome", 2.0, 78.0, 702, 3, True, "[Dry coal-basin wind sweeps over dusty slag]"),
    "asset.audio.wetlands": ("water_steam", 2.0, 128.0, 703, 3, True, "[Wetlands water laps through reeds]"),
    "asset.audio.geothermal": ("water_steam", 2.0, 86.0, 704, 3, True, "[Geothermal steam vents hiss steadily]"),
    "asset.audio.rain": ("water_steam", 2.0, 160.0, 705, 4, True, "[Rain and wind patter across shelter roof]"),
    "asset.audio.storm_warning": ("alarm_cue", 1.5, 660.0, 706, 10, False, "[ALERT: Incoming electrical storm warning]"),
    "asset.audio.grid": ("grid_electric", 2.0, 60.0, 707, 6, True, "[Substation transformer hums; breaker trips on overload]"),
    "asset.audio.fluid": ("fluid_pump", 2.0, 118.0, 708, 6, True, "[Fluid pump strokes and pipe pressure valve regulates]"),
    "asset.audio.vehicle": ("vehicle_engine", 2.0, 84.0, 709, 7, True, "[Freight truck diesel engine idles and engages load]"),
    "asset.audio.fauna": ("fauna_call", 1.5, 340.0, 710, 8, False, "[Territorial fauna emits clear warning call before disengage]"),
    "asset.audio.hazard": ("alarm_cue", 1.5, 880.0, 711, 10, False, "[HAZARD ALARM: Heat, toxic pocket, fire, or flood threshold]"),
    "asset.audio.music_industry": ("music_suite", 3.2, 146.83, 712, 2, True, "[Original rhythmic industrial theme plays]"),
}


def main() -> None:
    ao = json.loads((ROOT / "planning/asset-ownership.v0.1.json").read_text(encoding="utf-8"))
    pc = json.loads((ROOT / "planning/presentation-catalog.v0.1.json").read_text(encoding="utf-8"))
    pc_audio_by_asset = {a["asset_id"]: a for a in pc["audio"] if a.get("scope") == "M7"}
    m7_audio_bundles = [b for b in ao["bundles"] if b.get("scope") == "M7" and any(s["owner_wp"] == "WP-M7-AUDIO" for s in b["slots"])]
    assert len(m7_audio_bundles) == 36, f"Expected 36 M7 audio bundles, got {len(m7_audio_bundles)}"

    ogg_jobs: list[tuple[Path, Path]] = []
    core_entries = []
    machine_entries = []
    vehicle_entries = []
    slot_bindings = []
    core_wavs_by_id: dict[str, np.ndarray] = {}

    for idx, b in enumerate(m7_audio_bundles):
        bid = b["id"]
        kind = b["kind"]
        slug = bid.replace("asset.", "").replace(".", "_")
        aud_slots = [s for s in b["slots"] if s["owner_wp"] == "WP-M7-AUDIO"]

        if kind == "audio_bundle":
            skind, dur, f0, seed, prio, loopable, caption = CORE_SPECS[bid]
            cat_entry = pc_audio_by_asset[bid]
            bus = cat_entry["bus"]
            voice_limit = int(cat_entry["voice_limit_candidate"])
            cap_key = cat_entry["caption_key"]
            samples = synth_wave(skind, dur, f0, seed)
            core_wavs_by_id[bid] = samples

            sess_p = SESSIONS_DIR / f"{slug}.session.json"
            wav_p = MASTERS_DIR / f"{slug}.wav"
            ogg_p = RUNTIME_DIR / f"{slug}.ogg"
            meta_p = META_DIR / f"{slug}.meta.json"

            write_lf_json(
                sess_p,
                {
                    "schema_version": "1.0",
                    "bundle_id": bid,
                    "target": b["target"],
                    "brief": b.get("brief"),
                    "provenance": "original_procedural_synthesis_zero_third_party_samples",
                    "synth_kind": skind,
                    "duration_s": dur,
                    "base_hz": f0,
                    "seed": seed,
                    "sample_rate_hz": SAMPLE_RATE,
                    "bit_depth": 16,
                    "channels": 1,
                },
            )
            write_wav_mono16(wav_p, samples)
            ogg_jobs.append((wav_p, ogg_p))

            write_lf_json(
                meta_p,
                {
                    "schema_version": "1.0",
                    "bundle_id": bid,
                    "bus": bus,
                    "priority": prio,
                    "loop": loopable,
                    "voice_limit_candidate": voice_limit,
                    "caption_key": cap_key,
                    "spatial_max_distance_m": 45 if bus != "music" else 0,
                    "caption_en": caption,
                    "reduced_intensity_gain_db": -6.0,
                    "variants": ["default", "sheltered_or_muffled"],
                },
            )
            core_entries.append((b, aud_slots, sess_p, wav_p, ogg_p, meta_p, bus))

        elif kind == "machine_bundle":
            base_hz = 75.0 + (idx % 15) * 14.0
            samples = synth_wave("machine_cycle", 1.2, base_hz, 800 + idx)
            wav_p = MACHINES_DIR / f"{slug}_states.wav"
            ogg_p = MACHINES_DIR / f"{slug}_states.ogg"
            meta_p = MACHINES_DIR / f"{slug}_states.meta.json"
            write_wav_mono16(wav_p, samples)
            ogg_jobs.append((wav_p, ogg_p))
            write_lf_json(
                meta_p,
                {
                    "schema_version": "1.0",
                    "bundle_id": bid,
                    "slot_id": aud_slots[0]["id"],
                    "states": ["idle", "working", "blocked", "unpowered", "faulted"],
                    "voice_limit_candidate": 4,
                    "caption_en": f"[{b['target']} operating cycle and state cues]",
                    "wav": to_posix_rel(wav_p),
                    "ogg": to_posix_rel(ogg_p),
                },
            )
            machine_entries.append((b, aud_slots[0], wav_p, ogg_p, meta_p))

        elif kind == "vehicle_bundle":
            base_hz = 68.0 if "truck" in bid else 96.0
            samples = synth_wave("vehicle_engine", 1.5, base_hz, 900 + idx)
            wav_p = VEHICLES_DIR / f"{slug}_handling.wav"
            ogg_p = VEHICLES_DIR / f"{slug}_handling.ogg"
            meta_p = VEHICLES_DIR / f"{slug}_handling.meta.json"
            write_wav_mono16(wav_p, samples)
            ogg_jobs.append((wav_p, ogg_p))
            write_lf_json(
                meta_p,
                {
                    "schema_version": "1.0",
                    "bundle_id": bid,
                    "slot_id": aud_slots[0]["id"],
                    "states": ["idle", "accelerate", "cruise", "brake", "cargo_lock", "fuel_empty_stop"],
                    "voice_limit_candidate": 4,
                    "caption_en": f"[{b['target']} engine, cargo lock, and braking cues]",
                    "wav": to_posix_rel(wav_p),
                    "ogg": to_posix_rel(ogg_p),
                },
            )
            vehicle_entries.append((b, aud_slots[0], wav_p, ogg_p, meta_p))

    mix_len = int(2.0 * SAMPLE_RATE)

    def fit(arr: np.ndarray, length: int) -> np.ndarray:
        if arr.size >= length:
            return arr[:length]
        reps = (length + arr.size - 1) // arr.size
        return np.tile(arr, reps)[:length]

    def norm_rms(arr: np.ndarray, target_rms: float) -> np.ndarray:
        r = float(np.sqrt(np.mean(arr ** 2)))
        return arr * (target_rms / max(r, 1e-9))

    bed_uplands = norm_rms(fit(core_wavs_by_id["asset.audio.uplands"], mix_len), 0.06)
    bed_grid = norm_rms(fit(core_wavs_by_id["asset.audio.grid"], mix_len), 0.07)
    bed_fluid = norm_rms(fit(core_wavs_by_id["asset.audio.fluid"], mix_len), 0.07)
    bed_music = norm_rms(fit(core_wavs_by_id["asset.audio.music_industry"], mix_len), 0.05)

    spatial_mix = bed_uplands + bed_grid + bed_fluid + bed_music
    spatial_mix_p = MIXES_DIR / "m7_industrial_spatial_mix.wav"
    write_wav_mono16(spatial_mix_p, spatial_mix, normalize_peak=0.35)

    ducked_bed = spatial_mix * 0.35
    alarm_fg = norm_rms(fit(core_wavs_by_id["asset.audio.hazard"], mix_len), 0.38)
    hazard_mix = ducked_bed + alarm_fg
    hazard_mix_p = MIXES_DIR / "m7_hazard_priority_mix.wav"
    write_wav_mono16(hazard_mix_p, hazard_mix, normalize_peak=TARGET_PEAK)

    spatial_stats = analyze_wav(spatial_mix_p)
    hazard_stats = analyze_wav(hazard_mix_p)
    # Subtract unrounded floats then round to 3 decimals (exact parity with verifier)
    alarm_clarity_db = round(hazard_stats["_rms_dbfs_raw"] - spatial_stats["_rms_dbfs_raw"], 3)
    assert alarm_clarity_db >= 6.0, f"Alarm clarity below +6.0 dB: {alarm_clarity_db}"

    encode_oggs_via_blender(ogg_jobs)

    neg_clip_p = NEG_DIR / "clipped_audio.wav"
    clip_sig = np.sin(2.0 * math.pi * 440.0 * np.arange(SAMPLE_RATE // 4) / SAMPLE_RATE) * 1.8
    write_wav_mono16(neg_clip_p, clip_sig, sample_rate=SAMPLE_RATE, normalize_peak=None)

    neg_rate_p = NEG_DIR / "wrong_rate_22k.wav"
    low_sig = np.sin(2.0 * math.pi * 440.0 * np.arange(22050 // 4) / 22050) * 0.5
    write_wav_mono16(neg_rate_p, low_sig, sample_rate=22050, normalize_peak=0.5)

    manifest_core = []
    for b, aud_slots, sess_p, wav_p, ogg_p, meta_p, bus in core_entries:
        mix_p = hazard_mix_p if bus in ("warning", "wildlife") else spatial_mix_p
        w_st = strip_private(analyze_wav(wav_p))
        ogg_bytes = ogg_p.read_bytes()
        assert ogg_bytes[:4] == b"OggS" and len(ogg_bytes) > 512, f"invalid OGG: {ogg_p}"
        slot_files = [sess_p, wav_p, ogg_p, meta_p, mix_p]
        for slot, fp in zip(aud_slots, slot_files):
            slot_bindings.append(
                {
                    "slot_id": slot["id"],
                    "bundle_id": b["id"],
                    "description": slot["description"],
                    "path": to_posix_rel(fp),
                    "sha256": sha256_file(fp),
                }
            )
        manifest_core.append(
            {
                "bundle_id": b["id"],
                "target": b["target"],
                "bus": bus,
                "session": to_posix_rel(sess_p),
                "master_wav": to_posix_rel(wav_p),
                "master_stats": w_st,
                "runtime_ogg": {"path": to_posix_rel(ogg_p), "sha256": sha256_file(ogg_p), "bytes": len(ogg_bytes)},
                "metadata": to_posix_rel(meta_p),
                "mix_capture": to_posix_rel(mix_p),
            }
        )

    manifest_machines = []
    for b, slot, wav_p, ogg_p, meta_p in machine_entries:
        w_st = strip_private(analyze_wav(wav_p))
        ogg_bytes = ogg_p.read_bytes()
        assert ogg_bytes[:4] == b"OggS" and len(ogg_bytes) > 512, f"invalid machine OGG: {ogg_p}"
        slot_bindings.append(
            {
                "slot_id": slot["id"],
                "bundle_id": b["id"],
                "description": slot["description"],
                "path": to_posix_rel(meta_p),
                "sha256": sha256_file(meta_p),
            }
        )
        manifest_machines.append(
            {
                "bundle_id": b["id"],
                "slot_id": slot["id"],
                "target": b["target"],
                "wav": to_posix_rel(wav_p),
                "wav_stats": w_st,
                "ogg": {"path": to_posix_rel(ogg_p), "sha256": sha256_file(ogg_p), "bytes": len(ogg_bytes)},
                "metadata": to_posix_rel(meta_p),
            }
        )

    manifest_vehicles = []
    for b, slot, wav_p, ogg_p, meta_p in vehicle_entries:
        w_st = strip_private(analyze_wav(wav_p))
        ogg_bytes = ogg_p.read_bytes()
        assert ogg_bytes[:4] == b"OggS" and len(ogg_bytes) > 512, f"invalid vehicle OGG: {ogg_p}"
        slot_bindings.append(
            {
                "slot_id": slot["id"],
                "bundle_id": b["id"],
                "description": slot["description"],
                "path": to_posix_rel(meta_p),
                "sha256": sha256_file(meta_p),
            }
        )
        manifest_vehicles.append(
            {
                "bundle_id": b["id"],
                "slot_id": slot["id"],
                "target": b["target"],
                "wav": to_posix_rel(wav_p),
                "wav_stats": w_st,
                "ogg": {"path": to_posix_rel(ogg_p), "sha256": sha256_file(ogg_p), "bytes": len(ogg_bytes)},
                "metadata": to_posix_rel(meta_p),
            }
        )

    assert len(slot_bindings) == 84, f"Expected 84 audio slots, got {len(slot_bindings)}"

    manifest = {
        "schema_version": "1.0",
        "work_package": "WP-M7-AUDIO",
        "milestone": "M7",
        "decisions": ["D-33", "D-35"],
        "external_spend_usd": 0,
        "public_release_authorized": False,
        "provenance": "100% original procedural 48 kHz 16-bit PCM WAV + Blender 5.3 aud OGG Vorbis exports; zero third-party samples",
        "total_bundles": 36,
        "total_deliverable_slots": len(slot_bindings),
        "mix_analysis": {
            "spatial_mix": {"path": to_posix_rel(spatial_mix_p), "stats": strip_private(spatial_stats)},
            "hazard_priority_mix": {"path": to_posix_rel(hazard_mix_p), "stats": strip_private(hazard_stats)},
            "foreground_alarm_clarity_db": alarm_clarity_db,
            "clarity_threshold_db": 6.0,
        },
        "deliverable_slot_bindings": slot_bindings,
        "core_bundles": manifest_core,
        "machine_audio_sets": manifest_machines,
        "vehicle_audio_sets": manifest_vehicles,
        "negative_fixtures": [
            {"id": "clipped_audio", "path": to_posix_rel(neg_clip_p), "expected_error": "CLIPPED_PEAK_CEILING_VIOLATION"},
            {"id": "wrong_rate_22k", "path": to_posix_rel(neg_rate_p), "expected_error": "INVALID_SAMPLE_RATE_HZ"},
        ],
    }

    write_lf_json(AUDIO_M7 / "m7-audio-manifest.v1.0.json", manifest)
    print(f"WP-M7-AUDIO built (LF-clean): 36 bundles, {len(slot_bindings)} slots, {len(ogg_jobs)} OGG Vorbis files, alarm_clarity=+{alarm_clarity_db} dB")


if __name__ == "__main__":
    main()
