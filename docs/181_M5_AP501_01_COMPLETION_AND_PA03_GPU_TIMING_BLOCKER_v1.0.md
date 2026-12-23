# Wild Fusion — Milestone `M5` / `AP-501-01` Completion and `PA-03` Hardware GPU Timing Blocker (v1.0)

**Milestone:** `M5` (**Partial Progress:** `GAP-CLOSURE-M4` ✅ · `AP-501-01` ✅ · `AP-501-02` ⛔ · `WP-502` ⛔ · `WP-503` ⛔ · `WP-504` ⛔ · `G-M5` ⛔)  
**Upstream Baseline:**
- `ACCEPT:G-M4` (`09c73e0722e50351b397860bb3b5bb2258e48861`)
- `GAP-CLOSURE-M4-C` (`072003f8b47884664747b148bd3fed95ce830cfa`, CI `51084943878` `success`, [`docs/180`](180_M4_M2_GAP_CLOSURE_AND_HARDENING_RECORD_v1.0.md))
- Zero edits to frozen `planning/`, `production/governance/`, `build/`, `toolchain/`, `M0`–`M4`, or `README.md` line 3.

**Independent Reviewer:** `AP-501-01-B` (`58de7f276212404e35ca70ae191a6b61`, `VERDICT: independently_reviewed`, `22/22` pre-bind SHA-256 exact match, zero blocking defects).  
**All 11 `M5+` Decisions Remain Unselected** (`value_accepted: false`, `selection.value: null`) inside untouched [`planning/adopted-decision-contracts.v1.0.json`](../planning/adopted-decision-contracts.v1.0.json): `D-01`, `D-17`, `D-33`, `D-37`, `D-41`, `D-15`, `D-25`, `D-20`, `D-21`, `D-32`, `D-39`.

---

## 1. Completed Wave 1 Evidence (`AP-501-01`, `prototypes/benchmarks/`)

| Deliverable | File | Key Measured Results | Digest / Status |
|---|---|---|---|
| `POT-06` 30 Hz Workload Matrix | [`pot06-workload-matrix.v1.0.json`](../prototypes/benchmarks/pot06-workload-matrix.v1.0.json) | 15 cells (`100/500/1000` × `idle`/`active`/`blocked`/`topology_change`/`save_region_spike`); `worst_p95_ms = 11.835`, `worst_p99_ms = 13.798` (`500_saveregionspike`, `max_ms = 30.3`); `131,050` B WAL (`1,284` B baseline snapshot + `129,766` B fsync'd frames); `0` dropped critical txs; peak `6 MiB` RSS | `ddbf87234d3a...` · PASS |
| `POT-06` Real Wall-Clock Server Soak (`60s + 3×600s`) | [`pot06-server-soak-3x600s.v1.0.json`](../prototypes/benchmarks/pot06-server-soak-3x600s.v1.0.json) | `1,000` active machines + `1 Hz` fsync'd WAL spike + `5s` topology update across `1,860.111s` wall clock (`15:38:34.507Z -> 16:09:34.618Z`); `18,000` ticks/run; `worst_p95_ms = 0.937` (`<= 16.67`), `worst_p99_ms = 8.595` (`<= 33.33`); `600/600` WAL frames recovered & verified per run (`1,800/1,800` total); `0` dropped critical txs; `overrun_ticks`: `1 / 0 / 2` (`max_ms = 35.488 / 27.413 / 39.48`) | `9cc2c9961328...` · PASS |
| `D-17` Placement Comparator (`T-BUILD`) | [`d17-placement-comparison.v1.0.json`](../prototypes/benchmarks/d17-placement-comparison.v1.0.json) | `GRID` / `HYBRID` / `FREE`, `200` ops each, `all_undo_exact = true`, per-mode `determinism_digest_sha256` matched live replay | `3833763497d4...` · Unselected |
| `D-37` CMSP Empirical Probe | [`d37-cmsp-comparison.v1.0.json`](../prototypes/benchmarks/d37-cmsp-comparison.v1.0.json) | Shallow-cloned pinned `c60bb2d483738840587ca0fba80877f580516742`: `semver.test.ts` (`1/1`), `host.test.ts` (`33/33`), `event-replay.test.ts` (`4/4`) all PASS; `cargo_toml_count = 5`, `rust_source_count = 4`, `godot_project_count = 0`, `provides_3d_engine_or_udp_runtime = false` | `c14575c18a74...` · Unselected |
| `POT-06` Multi-Stack Network Comparator | [`pot06-network-comparator.v1.0.json`](../prototypes/benchmarks/pot06-network-comparator.v1.0.json) | `LIGHTYEAR` (`2` PIDs: `p50=113, p95=126 ms`; `4` PIDs: `p50=113, p95=122 ms`) and `NATIVE` (`godot3-server` `ENet`, `2` PIDs: `p50=124, p95=131 ms`; `4` PIDs: `p50=118, p95=131 ms`); `competing_race_valid = true`, `owner_privacy_ok = true`, `unauthorized_accepted_total = 0` (`4`-client); `22` unique OS PIDs strictly separated from synthetic `16/32` sweeps (`synthetic_sweep_not_real_os_clients`) | `e2cc815d9b9b...` · PASS |
| `PA-03` VM Software GPU Smoke (QUARANTINED) | [`gpu-bench-vm-smoke.v1.0.json`](../prototypes/benchmarks/gpu-bench-vm-smoke.v1.0.json) · [`gpu-bench-vm-smoke.png`](../prototypes/benchmarks/gpu-bench-vm-smoke.png) | `bevy 0.20.1`, `1920x1080`, 4 scenes, `Duration::ZERO` uncapped timing, `adapter = llvmpipe (LLVM 20.1.2, 256 bits)` (`device_type = Cpu`); `dense_factory_1000` `p50 = 47.092 ms, p95 = 141.773 ms`; non-blank PNG (`145,750` B, `129` unique colors). Omitting `--smoke-software` exited **`4`** (`PA03_SOFTWARE_RASTERIZER_REJECTED`). **`renderer_class = "vm_software_rasterizer"`, `hardware_gpu_verified = false`** | `042bcc33e8a6...` · **NOT Hardware GPU Proof** |

**Transparent Soak RSS Curve Disclosure:**
- `run_1`: cold-start `10,004 KiB` (`9.8 MiB`) → minute 1 `16,336 KiB` (`16.0 MiB`) → minute 10 `16,612 KiB` (`16.2 MiB`) — raw start-to-end `+66.05%` due to initial minute-1 population of the bounded `64`-entry `completed_ops` buffer across `1,000` machines; steady-state minute 1 → minute 10 was **`+1.69%`**.
- `run_2`: `16,376 KiB` → `16,800 KiB` (**`+2.59%`** start-to-end, **`+0.82%`** min 1 → min 10).
- `run_3`: `16,916 KiB` → **`16,916 KiB` (`0.00%` flat across all 10 minutes)**; peak RSS `16.5 MiB` (well below `64 MiB` ceiling).

**Non-Blocking Audit Findings (`AP-501-01-B`):**
1. Minor tick overruns (`1` in `run_1` `35.488 ms`, `2` in `run_3` `39.48 ms`) occurred under fsync variance; `p99` remained `<= 8.595 ms` (`<= 33.33 ms`).
2. `verify-ap-501-01-workloads.mjs` can be tightened in later slices to check peak RSS across `per_minute[1..9]` and re-derive `new Set(run.pids).size`.
3. `wal_bytes_written` includes the initial `1,284` B `snapshot.json` header across non-WAL matrix cells (`proc_write_bytes_delta: 0`).
4. `pot06-network-comparator.v1.0.json` omits `unauthorized_accepted_total` on 2-client runs and records `owner_secret_visible: true` on `synthetic_scale` (`owner_secret_leaked: false`). `wf-gpu-bench` exit-code-4 rejection was verified live by the author and statically by the read-only auditor.

---

## 2. Fail-Closed `PA-03` Quarantine (`AP-501-02` .. `G-M5`)

This cloud VM has **no `/dev/dri`** (CPU-only `llvmpipe`). Under `PA-03`, software rasterizer output MUST NOT substitute for discrete hardware GPU timing (`CAP-04` / `CAP-12`) required to score `D-01`, `D-33`, and `D-41`.

- **`AP-501-02`** (*Consolidated `POT-06` & Hardware GPU Evidence*) → **`blocked_pa03_workstation_gpu`**
- **`WP-502`**, **`WP-503`**, **`WP-504`**, **`G-M5`** → **`blocked_awaiting_pa03_gpu_receipt_or_director_waiver`**

---

## 3. Director Action Required (`MrWizard94` — `NVIDIA GeForce GTX 1660 Ti`)

Run the turnkey cross-platform benchmark harness on `MrWizard94` (`C:\WPAI\Software\Wild_fusion`). `run-workstation-gpu-bench.mjs` defaults to strict hardware-GPU mode (refuses CPU/software renderers) and renders `1920x1080` uncapped (`15` warmup + `60` measured frames per scene):

```powershell
Set-Location C:\WPAI\Software\Wild_fusion
git pull --ff-only origin main
node prototypes/benchmarks/run-workstation-gpu-bench.mjs
git add prototypes/benchmarks/gpu-bench-workstation-receipt.v1.0.json prototypes/benchmarks/gpu-bench-workstation-preview.png
git commit -m "PA-03: add MrWizard94 GTX 1660 Ti hardware GPU benchmark receipt"
git push origin main
```

Alternatively, the Director may issue an explicit `PA-03` deferral waiver allowing `AP-501-02`..`G-M5` to proceed with `D-01`/`D-33`/`D-41` explicitly stamped provisional pending hardware GPU timing.
