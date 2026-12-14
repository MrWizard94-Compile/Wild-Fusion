# Wild Fusion — PLAN-004 Release Scope (`D-36`), Localization (`D-43`) & Economy Rules (v1.0)

**Gate:** `PLAN-004` (`PF-04-A` / `PF-04-B`)  
**Status:** Candidate package awaiting `PF-04-B` independent audit receipt (tracked in [`planning/plan-004-scope-localization-economy.v1.0.json`](../planning/plan-004-scope-localization-economy.v1.0.json))  
**Verification Tool:** [`planning/tools/verify-d43-localization-fixture.mjs`](../planning/tools/verify-d43-localization-fixture.mjs)

---

## 1. `D-36` Release Scope Baseline (`BASE`)

Per [`planning/release-scope.v0.2.json`](../planning/release-scope.v0.2.json) and the `C-007` feature-coherence rule retaining `F-030`–`F-033` as a unified launch group, `PLAN-004` evaluates `D-36` (`BASE` vs `VARIANT_REDUCED`) using [`verify-bound-decision-evidence.mjs`](../planning/tools/verify-bound-decision-evidence.mjs):

- **Recommended Baseline (`BASE`, score `88`, `VARIANT_REDUCED` excluded at `H01`/`H03`):**
  - **`36` Launch Features:** `32` core features (`core_candidate`) + `4` conditional-core features (`F-030`–`F-033`, `conditional_core_candidate` retained together).
  - **`7` Deferred Post-1.0 Features:** `F-101`–`F-107` (`deferred_candidate`).
  - **Scope & Catalog Counts:** `292` base definitions, `241` asset bundles, `14` embedded machine inspector variants, `10` supplemental environmental event contracts ([`structural-transport-event-contracts.v0.1.json`](../planning/structural-transport-event-contracts.v0.1.json)), and `8` reconciled GDD conflicts (`GD-01`–`GD-08`).
  - **Explicit Exclusions from `1.0`:** `uranium_nuclear_power`, `autonomous_robotics`, `full_voxel_terrain`, `orbital_travel`, and `arbitrary_executable_mods`.

---

## 2. `D-43` Localization Architecture & Pseudo-Locale Layout Verification (`EN`)

`PLAN-004` evaluates `D-43` (`EN` vs `EN_PLUS_FIGS_CJK`) and verifies a real headless Chromium UI/HUD layout fixture across `45` externalized localization keys ([`catalog.v1.0.json`](../planning/evidence/plan-004-d43/catalog.v1.0.json)):

- **Recommended Baseline (`EN`, score `94`, `EN_PLUS_FIGS_CJK` excluded at `H01` due to `$0` unallocated human translation ceiling):**
  - **Architecture:** Externalized localization keys and typed template parameters are mandatory across all runtime UI and content schemas (`R-172`); string-fragment concatenation is prohibited.
  - **Launch Text Baseline & Mandatory Gate:** `en-US` is the shipped `1.0` language baseline; `qps-ploc` (`>= 1.35x` length expansion with accented Latin and CJK glyph coverage) is enforced at `M6`–`M11` layout gates.
  - **Headless Chromium Verification (`8` Positive Renders + `1` Negative Control):** Both `hud_inspector` and `build_a11y_ops` screens (covering all `45/45` keys with `100%` placeholder preservation) pass DOM scroll overflow and viewport bounding-rect checks (`overflowCount = 0`) across `en-US` (`100%`) and `qps-ploc` (`150%`) at `1280x720` and `1920x1080`. The deliberate `110px`-clipped negative control [`neg_overflow_control.png`](../planning/evidence/plan-004-d43/neg_overflow_control.png) triggers `20` overflows as expected.

---

## 3. Economy & World Rule Dispositions (`EW-01`–`EW-06`) & Empirical Screen Envelopes

1. **`EW-01`:** Preserve the `M6` `12`-item / `7`-recipe first-playable ledger; survival hydration remains an optional `M6` parameter and mandatory multi-resource tracking begins at `M7+`.
2. **`EW-02`:** Multi-biome essential-resource redundancy and alternate acquisition routes are mandatory at `M4`/`M7` world generation; single-region resource/sulfur monopoly is prohibited.
3. **`EW-03` & `EW-04`:** Aircraft/drones/maritime freight (`F-102`) and coastal industry (`F-107`) remain `POST-1.0`; fluids remain explicitly post-`M6` (`M7+`).
4. **`EW-05` & `EW-06`:** Strict positive-integer potential decrease across all `30` recipes and sink/salvage/refund conservation invariants apply at `M3`/`M6`/`M7`; copper demand cohorts (`1p`: `1,204`, `4p`: `3,944`, `8p`: `7,600`) keep unchanged useful-output targets while empirical tuning adjusts source counts and relay infrastructure.

| Screen Artifact | Measured Envelope Result | Binding Preproduction Design Consequence |
|---|---|---|
| [`concurrent-starter-economy-screen.v0.1.json`](../planning/concurrent-starter-economy-screen.v0.1.json) | `40 / 288` relocation variants pass (`0s`: `16/96`, `60s`: `16/96`, `180s`: `8/96`; `60/384` including baseline) | Restricts `M6` starter layouts to verified passing parameter envelope without reducing useful-output targets |
| [`stage-inventory-report.v0.1.json`](../planning/stage-inventory-report.v0.1.json) | `29 / 216` configurations pass (`1p`, `4p`, `8p` under `100%/1-day` + `P7`/`P7L`; `staged_25_4` fails) | Mandates `100%/1-day` replenishment with `P7`/`P7L` buffer policies; `staged_25_4` excluded |
| [`freight-storage-report.v0.1.json`](../planning/freight-storage-report.v0.1.json) | `0 / 384` single-vehicle configs meet `M7` fluid + throughput thresholds within ceiling (`96/192` canister complete over threshold) | Proves single-vehicle hauling alone cannot satisfy `M7`; mandates `M7` multimodal pipeline, local refining & relay depots |

[`planning/plan-004-scope-localization-economy.v1.0.json`](../planning/plan-004-scope-localization-economy.v1.0.json) records the verifiable hash bundles and `PF-04-B` independent review receipt without authorizing `PLAN-010` freeze.
