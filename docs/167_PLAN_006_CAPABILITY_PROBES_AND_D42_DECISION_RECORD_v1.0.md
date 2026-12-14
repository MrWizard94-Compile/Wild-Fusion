# Wild Fusion — PLAN-006 Capability Probes (`CAP-01`–`CAP-16`) & `D-42` Decision Record (v1.0)

**Gate:** `PLAN-006` (`PF-06-A` / `PF-06-B`)  
**Status:** Candidate package awaiting `PF-06-B` independent audit receipt (tracked in [`planning/plan-006-capability-d42-adoption.v1.0.json`](../planning/plan-006-capability-d42-adoption.v1.0.json); `freeze_authorized: false`)  
**Verification Tools:** [`planning/tools/run-plan-case-05-probes.mjs`](../planning/tools/run-plan-case-05-probes.mjs), [`planning/tools/run-workstation-probes.mjs`](../planning/tools/run-workstation-probes.mjs)

---

## 1. Empirical Capability Matrix (`PLAN-CASE-05`, `16/16` Dispositions Recorded)

Executed real `3`-sample probes, missing-tool `PATH` negative controls, and explicit `PA-03` phase-bound checks across all `16` capabilities on the Linux x86_64 environment (`2` vCPU, `7.77 GiB` RAM, zero `/dev/dri` physical GPU) with raw logs and SHA-256 digests recorded in [`cap01-16-probe-results.v1.0.json`](../planning/evidence/plan-case-05/cap01-16-probe-results.v1.0.json):

| Capability | Disposition | Measured Probe Summary (`3` Samples) |
|---|---|---|
| `CAP-01` Repository & publication | `verified_in_prefreeze_vm` | `git 2.56.1` + `gh` ruleset/PR checks + `3/3` diverged stale-lease push rejections (`neg: true`) |
| `CAP-02` Build & shell execution | `verified_in_prefreeze_vm` | `rustc 1.100.0` deterministic binary builds (`bin_a` SHA-256 match `3/3`, `A:5050` / `B:42925`, `neg: true`) |
| `CAP-03` Automated tests & validation | `verified_in_prefreeze_vm` | `Node v22.23.5` structural suite (`20/20`) + corpus audit + intentional nonzero exit `17` (`neg: true`) |
| `CAP-04` Engine & graphics runtime | **`phase_bounded_PA_03`** | `godot3-server 3.5.2` headless tick + `Xvfb :99` Mesa `llvmpipe` framebuffer [`cap04_godot_llvmpipe_frame.png`](../planning/evidence/plan-case-05/cap04_godot_llvmpipe_frame.png) (`0` `/dev/dri`; hardware GPU timing blocked pending [`run-workstation-probes.mjs`](../planning/tools/run-workstation-probes.mjs) for `WP-102`, `WP-103`, `G-M5`) |
| `CAP-05` 3D source & runtime mesh | `verified_in_prefreeze_vm` | `Blender 4.0.2` scrubbed-env glTF exports (`cap05_smelter_{1..3}.glb`, `LOD0`/`LOD1`/`COL_smelter`/`socket_*`, `TEXCOORD_0` UVs verified, `neg: true`) |
| `CAP-06` Original concept & image | `verified_in_prefreeze_vm` | `3` treatments (`A`/`B`/`C`) procedural Cycles PNGs & SVG style sheets, `$0` external spend (`neg: true`) |
| `CAP-07` Rigging & animation | `verified_in_prefreeze_vm` | `Blender 4.0.2` 3-bone `WorkerRig`, vertex skin weights (`JOINTS_0`/`WEIGHTS_0`), tool bone attachment, `idle_breathe` & `work_swing` GLB clips (`cap07_rigged_{1..3}.glb`, `neg: true`) |
| `CAP-08` Audio generation & inspection | `verified_in_prefreeze_vm` | `24 kHz` 16-bit mono WAV stems (`cap08_stem_{1..3}.wav`, peak `-4.82 dBFS <= -1.5 dBFS`, `0` clipped samples via `ffmpeg 6.1.1`, `neg: true`) |
| `CAP-09` UI & visual accessibility | `verified_in_prefreeze_vm` | `Chrome 158` `qps-ploc` `1280x720@150%` `20`-box zero-overflow checks + `PLAN-004` `8` positive + `1` negative overflow renders (`neg: true`) |
| `CAP-10` Networking & multi-client | `verified_in_prefreeze_vm` | Loopback TCP authoritative server + jitter proxy + `3` concurrent clients + idempotent replay + forged-token rejection (`neg: true`) |
| `CAP-11` Persistence, crash & security | `verified_in_prefreeze_vm` | `node:sqlite` WAL real `SIGKILL` crash recovery (`integrity_check = ok`, `count=26, sum=260`), schema migration+rollback, `200/200` fuzzed unauthorized mutations rejected (`neg: true`) |
| `CAP-12` Performance profiling & soak | **`phase_bounded_PA_03`** | `3x3,000` VM server ticks (`p95 = 0.0036 ms`, `p99 = 0.1283 ms`, `39.68 MiB` RSS); hardware GPU FPS & 24h soak deferred under `PA-03` to `M5`/`M10` workstation |
| `CAP-13` Asset/content manifest & rights | `verified_in_prefreeze_vm` | SHA-256 + `$0` original-rights attestation verification + negative unlicensed third-party quarantine rejection (`neg: true`) |
| `CAP-14` Independent review & rehydration | `verified_in_prefreeze_vm` | Distinct subagent reviewer receipts (`PLAN-001`, `PLAN-002`) + `evaluateVerifiedDecision` self-review (`actor === reviewer`) rejection (`3/3`, `neg: true`) |
| `CAP-15` Packaging & operating systems | **`phase_bounded_PA_03`** | Linux dedicated-server `.tar.gz` install/health-check/backup/rollback/uninstall (`3/3` SHA-256 match); native Windows client installer deferred under `PA-03` to `M10`/`M11` workstation |
| `CAP-16` External hosting/distribution | **`blocked_awaiting_explicit_authority`** | `$0` spend enforced; Class `X` external action returns `external_authority_required` (`dispatch_allowed: false`); private local candidate fallback ready |

---

## 2. `D-42` Portfolio Disposition (`LOCAL_CONNECTED`) & Resource Budgets

[`evaluateVerifiedDecision`](../planning/tools/verify-bound-decision-evidence.mjs) evaluates `LOCAL_CONNECTED` (`C01=4, C02=5, C03=5, C04=5` -> weighted **`92`**, `risk=2`, `cost=1`) vs `FALLBACK` (`C01=2, C02=3, C03=4, C04=3` -> weighted **`56`**, `risk=4`, `cost=3`), recommending **`LOCAL_CONNECTED`** (`status: "recommendation_only"`, `authority_accepted: false`, `dispatch_allowed: false`):

- **Resource Ceilings:** `$0` external monetary spend, `2` vCPU / `7.77 GiB` RAM VM envelope, max `3` retries per step, strict non-substitution (`PA-03`: software `llvmpipe` and Linux server probes do NOT unlock hardware GPU or native Windows packages).
- **Director Workstation Follow-Up:** When checking out on Windows (`C:\WPAI\Software\Wild_fusion`), [`planning/tools/run-workstation-probes.mjs`](../planning/tools/run-workstation-probes.mjs) captures physical GPU and Windows OS telemetry for `M1`/`M5`/`M10` transition gates without modifying historical prefreeze proofs.

[`planning/plan-006-capability-d42-adoption.v1.0.json`](../planning/plan-006-capability-d42-adoption.v1.0.json) records the verifiable probe SHA-256s, `D-42` trust anchor, and `PF-06-B` independent review receipt.
