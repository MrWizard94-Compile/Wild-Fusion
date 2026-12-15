# Wild Fusion — Milestone `M1` Complete (`ACCEPT:WP-101`, `ACCEPT:WP-104`, `ACCEPT:WP-103`, `ACCEPT:WP-102`, `ACCEPT:G-M1`) (v1.0)

**Milestone:** `M1` (**Complete:** `ACCEPT:WP-101` ✅ · `ACCEPT:WP-104` ✅ · `PA-03` ✅ · `ACCEPT:WP-103` ✅ · `ACCEPT:WP-102` ✅ · `ACCEPT:G-M1` ✅)  
**Next Milestone:** `M2` (**Unlocked**, awaiting explicit Director execution approval)  
**Upstream Baselines:** [`docs/175_M1_WP101_WP104_COMPLETION_AND_PA03_BLOCKER_v1.0.md`](175_M1_WP101_WP104_COMPLETION_AND_PA03_BLOCKER_v1.0.md) (`f126bf3ce4e667b2b69d5e1fcdfc7b4ab9e093e1`) · [`docs/174_M0_WP000_FREEZE_ACTIVATION_AND_PRODUCTION_AUTHORIZATION_v1.0.md`](174_M0_WP000_FREEZE_ACTIVATION_AND_PRODUCTION_AUTHORIZATION_v1.0.md) (`ACCEPT:WP-000` at `9e33782c9be5c084549587d2ec0e8c44b49658c3`) · [`planning/current-baseline.v0.53.json`](../planning/current-baseline.v0.53.json). Zero `v0.52`, `v0.53`, or `M0` files were modified.

---

## 1. `PA-03` Director Workstation Resolution & Verification

Running `node planning/tools/run-workstation-probes.mjs` without `--write` printed the verified `MrWizard94` GPU receipt to stdout without creating `planning/evidence/plan-case-05/workstation-probe-receipt.json` (which must remain absent to preserve the frozen `v0.53` `planning/` tree and `WP-104` verifiers). Its verbatim cryptographically hashed output (`receipt_sha256: c6e32530019b0fa57b4fe71c23afec891625cf9248994ce45c4a9354be4a2e1b`) is archived under [`evidence/gates/M1/workstation-probe-receipt.json`](../evidence/gates/M1/workstation-probe-receipt.json) (commit `ba07ad5e5e2588b841014b7843847c33fdff6447`):

- **Host & GPU:** `MrWizard94` (`win32`, `x64`, `8` CPUs, `47.88 GiB` RAM) · `NVIDIA GeForce GTX 1660 Ti` (`DriverVersion 32.0.16.2147`).
- **`PA-03` Dispositions:** `CAP-04` (`workstation_gpu_detected_ready_for_M5_timing`), `CAP-12` (`workstation_gpu_detected_ready_for_benchmark`), `CAP-15` (`windows_os_verified`).
- **Workstation Authoring Tool Gaps Recorded:** `blender`, `ffmpeg`, `sox` were not installed on `MrWizard94` (`not_found`), recorded explicitly in `WP-103` and `G-M1/OUT-01` carry-forward notes.

---

## 2. Accepted `M1` Work Packages & `G-M1` Closure

| Work Package / Slice | Write Set | Key Deliverables & Verifiers | Mandatory Case | Independent Reviewer (`*-B`) & Commit |
|---|---|---|---|---|
| `WP-101` / `AP-101-01..02` (`ACCEPT:WP-101`) | `toolchain/`, `build/` | [`toolchain-manifest.v1.0.json`](../toolchain/toolchain-manifest.v1.0.json), [`run-workspace-pipeline.mjs`](../build/run-workspace-pipeline.mjs), [`wp-101-completion-acceptance.v1.0.json`](../build/wp-101-completion-acceptance.v1.0.json) | `POT-00` ✅ | `a4950c22...` / `f45b9ac3...` (`9b480914`, `cf0b9e72`) |
| `WP-104` / `AP-104-01..02` (`ACCEPT:WP-104`) | `prototypes/test-harness/` | [`scenario-runner.mjs`](../prototypes/test-harness/scenario-runner.mjs), [`evidence-schema-adapter.mjs`](../prototypes/test-harness/evidence-schema-adapter.mjs), [`wp-104-completion-acceptance.v1.0.json`](../prototypes/test-harness/wp-104-completion-acceptance.v1.0.json) | `PLAN-CASE-03` ✅ | `aa13f39e...` / `b3b551b4...` (`8a1c8340`, `f126bf3c`) |
| `WP-103` / `AP-103-01` | `prototypes/assets/` | Editable Blender `.blend` + `.glb` (`machine_smelter`, `modular_bay`, `worker_rig`), fixtures, SVG/PNG UI card, `24 kHz` WAV stem, Godot runtime import (`asset_import_inspection.png`), [`asset-rights-manifest.v1.0.json`](../prototypes/assets/asset-rights-manifest.v1.0.json), [`verify-ap-103-01-import.mjs`](../prototypes/assets/verify-ap-103-01-import.mjs) | `POT-07` (Slice 1) | `AP-103-01-B`: `38b13d761b94ee1eb8db3acf48f5f9b5` · `a71fcba20a3ff5be98e687d97e4f78104d637c0a` |
| `WP-103` / `AP-103-02` (`ACCEPT:WP-103`) | `prototypes/assets/` | [`asset-yield-ledger.v1.0.json`](../prototypes/assets/asset-yield-ledger.v1.0.json) (`9` attempts, `8` accepted, `1` real `missing_socket_smelter.glb` rejection), [`verify-ap-103-02-yield.mjs`](../prototypes/assets/verify-ap-103-02-yield.mjs), [`wp-103-completion-acceptance.v1.0.json`](../prototypes/assets/wp-103-completion-acceptance.v1.0.json) | `POT-07` ✅ (`16/16` neg) | `AP-103-02-B`: `d6ad06da7a4fa8ef5e49a7f0a4adaff5` · `583e9a6678b2692c986cdf93ec9863490ebc7fea` |
| `WP-102` / `AP-102-01` | `prototypes/engine/` | Bevy `0.20.1` Vulkan `lavapipe` client + stripped `wf-bevy-server`, Godot `3.5.2` GLES3 `llvmpipe` client + `pot01_server.gd`, Unreal probe, captures [`bevy_pot01_scene.png`](../prototypes/engine/captures/bevy_pot01_scene.png) & [`godot_pot01_scene.png`](../prototypes/engine/captures/godot_pot01_scene.png), [`verify-ap-102-01-scene.mjs`](../prototypes/engine/verify-ap-102-01-scene.mjs) | `POT-01` (Slice 1) | `AP-102-01-B`: `16d8375720ff063a2a0a4096383e0486` · `d66d119502ad3e129cfdefc3abffbc74920cc50f` |
| `WP-102` / `AP-102-02` (`ACCEPT:WP-102`) | `prototypes/engine/` | [`engine-viability-report.v1.0.json`](../prototypes/engine/engine-viability-report.v1.0.json) (`OUT-02`/`OUT-03`), [`verify-ap-102-02-viability.mjs`](../prototypes/engine/verify-ap-102-02-viability.mjs), [`wp-102-completion-acceptance.v1.0.json`](../prototypes/engine/wp-102-completion-acceptance.v1.0.json) | `POT-01` ✅ (`16/16` neg) | `AP-102-02-B`: `4d2eefb17a4e1a65dff18dc5f885c7be` · `510074b0416a680d396ca9cb970f4ea168a09a28` |
| `G-M1` / `AP-G-M1-01` | `evidence/gates/M1/` | [`m1-gate-matrix.v1.0.json`](../evidence/gates/M1/m1-gate-matrix.v1.0.json), [`verify-ap-g-m1-01-bundle.mjs`](../evidence/gates/M1/verify-ap-g-m1-01-bundle.mjs) (`validateSliceReceipt` across all 10 slices + 5 acceptances) | All 6 `M0`/`M1` cases ✅ | `AP-G-M1-01-B`: `726d628c29fe09b7ccf3a4dc4716a788` · `aee1839b1a8e08977fb79c6605bdf732665f79db` |
| `G-M1` / `AP-G-M1-02` (`ACCEPT:G-M1`) | `evidence/gates/M1/` | [`m1-candidate-continuation.v1.0.json`](../evidence/gates/M1/m1-candidate-continuation.v1.0.json) (`G-M1/OUT-01`), [`verify-ap-g-m1-02-continuation.mjs`](../evidence/gates/M1/verify-ap-g-m1-02-continuation.mjs), [`g-m1-completion-acceptance.v1.0.json`](../evidence/gates/M1/g-m1-completion-acceptance.v1.0.json) | `CLOSE:G-M1` / `ACCEPT:G-M1` ✅ | `AP-G-M1-02-B`: `e553aa7b5b16c434e706f2d177720293` · Integrated in `AP-G-M1-02-C` |

---

## 3. Provisional Engine Route & Carry-Forward Bounds (`D-01` Unlocked)

- **Provisional `M2` Track (`D-01` remains unselected until `M5`):** `BEVY` (`0.20.1`) provisional primary candidate + `GODOT` (`3.5.2.stable.custom_build`) bounded fallback (`M2` experiments only; zero silent final engine lock). `UNREAL` remains `blocked_unavailable_in_local_env` (`aggregate_override_attempted = false`).
- **Locked Decisions Unchanged:** `D-01` (`M5`), `D-37` (`M5`), and `D-39` (`M11`, Class `X`) remain `value_accepted: false`, `selection.value: null`.
- **Environment & Capability Carry-Forward:** Cloud CI captures use `vm_software_rasterizer` (`lavapipe` Vulkan / `llvmpipe` GLES3); `CAP-04`/`CAP-12` NVIDIA GeForce GTX 1660 Ti timing/soak is carried forward to `M5`, `CAP-15` Windows packaging smoke to `M10`/`M11`, `CAP-16` remains `blocked`, `external_spend_usd = 0`, and `public_release_authorized = false`.
- **Entry to `M2`:** `G-M1` is accepted (`ACCEPT:G-M1`), unlocking `M2` pending explicit Director approval.
