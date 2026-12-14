# Wild Fusion — PLAN-003 Creative Direction & `D-35` Decision Record (v1.0)

**Gate:** `PLAN-003` (`PF-03-A` / `D35-REV-1` & `D35-REV-2`)  
**Status:** Accepted prefreeze (`status: "accepted_prefreeze"` tracked in [`planning/plan-003-d35-adoption.v1.0.json`](../planning/plan-003-d35-adoption.v1.0.json); `freeze_authorized: false`)  
**Verification Tools:** [`planning/tools/generate-plan-case-06-treatments.py`](../planning/tools/generate-plan-case-06-treatments.py), [`planning/tools/verify-d35-bundle.mjs`](../planning/tools/verify-d35-bundle.mjs)

---

## 1. Preregistration & Comparative Protocol (`PLAN-CASE-06`)

Prior to asset generation, [`planning/evidence/plan-case-06/d35-preregistration.v1.0.json`](../planning/evidence/plan-case-06/d35-preregistration.v1.0.json) froze the evaluation protocol across Treatments **`A`** (`Abandoned industrial frontier`), **`B`** (`Fractured expedition`), and **`C`** (`Reclaiming wild`) per [doc 49](49_CREATIVE_TREATMENTS_AND_QUALITY_BENCHMARKS_v0.1.md) and [doc 22](22_CREATIVE_DIRECTION_AND_FULL_GAME_SCOPE_v0.1.md):

- **Hard Gates (`pass`/`fail`):** `H01` (`$0` original cleared procedural provenance & editable source), `H02` (colorblind-safe shape+icon+text machine diagnostics, UI contrast & audio captions), `H03` (open unclaimed starter loop with zero mandatory faction/story gates).
- **Weighted Criteria (`0..5` integer rubric):** `C01` Distinctiveness (`30%`), `C02` Gameplay Fit (`30%`), `C03` Coherence (`25%`), `C04` Production Feasibility (`15%`); registered default **`A`**.
- **Generated Evidence (`30` Artifacts, `0` Clipped Audio Samples, `$0` Spend):** Each treatment generated `scene.glb`, `qsc01_terrace_day.png`, `qsc02_workshop_night.png`, `style_sheet.svg`, `style_sheet.png`, `stem_ambience.wav`, `stem_industrial_motif.wav`, `stem_warning_cue.wav`, `master_mix.wav` (`24 kHz` 16-bit mono `8.0 s`, `0` clipped samples), `provenance.json`, and `audio_analysis.json`.

---

## 2. Independent Review Results (`D35-REV-1` & `D35-REV-2`)

Two separate fresh-context independent review invocations inspected all `9` rendered PNGs (`1280x720`), provenance digests, and audio telemetry:

| Treatment | `D35-REV-1` (`ce8331cf1cc1e1a68588ef22bb4ed47b`) | `D35-REV-2` (`ca376442c982409f27e69431b3dedad8`) | Conservative Consensus | Tie-Break Risk / Rework | Hard Gates (`H01..H03`) |
|---|---:|---:|---:|---:|---|
| **`A` — Abandoned industrial frontier** | **`71`** (`3/4/4/3`) | **`80`** (`4/4/4/4`) | **`71`** (`3/4/4/3`) | `2` / `2` | `pass / pass / pass` |
| **`B` — Fractured expedition** | `66` (`4/3/3/3`) | `60` (`3/3/3/3`) | `60` (`3/3/3/3`) | `4` / `4` | `pass / pass / pass` |
| **`C` — Reclaiming wild** | `60` (`3/3/3/3`) | `66` (`4/3/3/3`) | `60` (`3/3/3/3`) | `4` / `4` | `pass / pass / pass` |

- **Comparative Visual & Audio Findings:**
  - **Treatment `A`** delivers the clearest unobstructed day/night relay-tower skyline, strongest WCAG AAA style-sheet typography contrast (`7.62:1`–`12.25:1`), aligned `POI Anchor` silhouette icon, clean warning-chirp headroom (`-5.07 dBFS` master peak, `0` clipped), and lowest `lifecycle_risk` (`2`) / `cost_rework` (`2`).
  - **Treatment `B`** exhibited WCAG AA contrast failures (`2.73:1` banner / `3.06:1` panel text) when reusing `#55778C` foreground text over dark backgrounds, blended player-head/service-bay contrast at night, and mismatched `POI Anchor` diagram.
  - **Treatment `C`** suffered canopy crowding (`BioCanopy_3` impinging near the gantry/Precision Cell/Waterworks pier), bright daytime path washout, and unmodeled 3D weather-hood/survey-rig silhouettes.

---

## 3. Selected Baseline & Deferred `M6` Craft Refinements

- **Verified `D-35` Recommendation:** Treatment **`A`** (`Abandoned industrial frontier`), confirmed unanimously by `D35-REV-1`, `D35-REV-2`, and conservative consensus via [`verify-bound-decision-evidence.mjs`](../planning/tools/verify-bound-decision-evidence.mjs) (`status: "recommendation_only"`, `authority_accepted: false`, `dispatch_allowed: false`, `5/5` negative mutation controls detected).
- **Recorded `M6` Art/Audio Refinements (tracked for production asset passes, non-blocking to prefreeze concept lock):**
  1. Remove starter-path coplanar Z-fighting near the player footstep in blockout scene transitions.
  2. Tune daytime albedo of `QSC-01` path/dish, expose `PrecisionPort_Output` in secondary angles, and add discrete metallic creak transients to `stem_ambience.wav`.
  3. Synchronize caption timestamp notation (`4.0–6.2s`) identically across UI sheets and `audio_analysis.json`.

**Prefreeze Boundary:** [`planning/plan-003-d35-adoption.v1.0.json`](../planning/plan-003-d35-adoption.v1.0.json) and [`planning/evidence/plan-case-06/d35-verified-bundle.v1.0.json`](../planning/evidence/plan-case-06/d35-verified-bundle.v1.0.json) bind both independent reviewer receipts without authorizing `PLAN-010` freeze.
