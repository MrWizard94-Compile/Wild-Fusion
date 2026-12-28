# Wild Fusion — Milestone M6 Complete: First Playable Core, Physical `PA-03 / M6-023` GTX 1660 Ti Hardware Soak, M6 Decisions & `G-M6` Acceptance (`v1.0`)

**Status:** **ACCEPTED (`CLOSE:G-M6`, `ACCEPT:G-M6`)** — Milestone `M6` (First Playable) complete across all **16/16** feature/asset work packages, **35/35** `gate === "M6"` verification cases, and physical `PA-03` hardware GPU qualification; **`M7`** unlocked pending explicit Director approval.  
**Governance Boundaries:** `$0` external spend (`external_spend_usd = 0`), `public_release_authorized = false`, `cap16_status = blocked`, zero mutations to frozen `planning/` contracts (`planning/adopted-decision-contracts.v1.0.json`, `planning/current-baseline.v0.52.json` 550 pinned files) or `M0`–`M5` receipts.  
**Honest Non-Human Disclosure (`D-32.H03`, `PA-05`, `docs/02 §16`):** `human_participants_tested = 0`, `human_enjoyment_claimed = false`, `actual_human_accessibility_feedback_available = false`. Zero human satisfaction or lived-experience participant feedback is claimed or fabricated.

---

## 1. Milestone M6 Delivery & Independent Read-Only Audit Chain (16/16 WPs + `G-M6`)

Every M6 work package and the `G-M6` gate was built offline/reproducibly with locked Cargo manifests (`RUSTFLAGS="-D warnings"`), validated through `prototypes/test-harness/evidence-schema-adapter.mjs` (`SCHEMA_VALID`), and independently audited read-only by a distinct reviewer subagent (zero self-certification; prior rejected audits and remediations preserved on record):

| Work Package | Commit SHA | Distinct Accepted Reviewer ID | Cases Verified | Key Outcome |
|---|---|---|---|---|
| `WP-M6-ART` | `ad94fc3cf83b913a9dc536c0ff473ad19c512bc4` | `b3d47706bf503146ed36e96faa27be43` | *(assets)* | 21 `$0` M6 GLBs (`LOD0`/`LOD1`/`COL`/sockets) within `D-33` budgets |
| `WP-M6-AUDIO` | `f61ac43149bd880de4739233981ba1219c3dc310` | `38a31afd307ab396f772bc0c55c8a296` | *(audio)* | 17 bundles / 65 deliverable slots, 48 kHz PCM WAVs + synchronized captions |
| `WP-M6-UX` | `62deecadacdbda5e537873ab6b25cb83d8f2d62e` | `36a19419cce4d9ad47f521d623305893` | `M6-021` | 12 UX bundles / 48 slots, 100%/150% UI scale at 720p/1080p, deterministic keyboard focus |
| `WP-F-001` | `5aeec2a34e96bac4ac18735e0ab7a5377bfa170f` | `2be69718c7bb0cf31724793c23f27ab7` | `M6-002`, `RC-R-093` | Server-authoritative movement, collision, bounds, camera/input remap |
| `WP-F-002` | `ffde70fd6d3c1bba48a2b6ceedfa237ba548a09c` | `fd34ed75591e64a0a37a2a2bcd25b61d` | `M6-018`, `M6-029` | Health/stamina (`D-14` comparator `HS` +14.8 over `HSH`), tool condition, recoverable death container |
| `WP-F-003` | `d41bb1fc4cce3d399ffb763af34550915d0d8ac3` | `3b219b786acba87aa8afd25a42dbd3a6` | `M6-004` | Finite surface deposit gathering, conservation, non-negative bounds |
| `WP-F-004` | `d0a97b8eb44da7e377675e8ad4e9ed38d687120d` | `7ff09e504c85bd5f0bf2adf10b3c86f0` | `M6-005`, `M6-006`, `RC-R-154` | Inventory/storage/workbench crafting, conservation & atomic reservation |
| `WP-F-005` | `92a6dc731436899f3e0f691b6bac9926d74089b9` | `9686853f38fd54fcc4587e0cc27a652e` | `M6-007`, `RC-R-115` | `D-17` hybrid grid/fine-snap construction, atomic overlap refusal |
| `WP-F-006` | `ae1dc96d04e5483a3073007b21455b6c803f195a` | `0168d954e48c29b4c8bccf2f3898d1db` | `M6-008`, `M6-009` | 2 kW Extractor (`3000 ms/unit`) & fuel-fired Smelter (`4 ore + 1 coal -> 4 ingot`) + SIGKILL recovery |
| `WP-F-007` | `ddb34a21f97dfb51033a3a88da2b6407981ba563` | `95cb35ce-b978-4013-9b8b-d2c37a5702bd` | `M6-010`, `M6-011` | Exact `2 items/s` belts (`500 ms/cell`, backpressure clamp, HOL escrow, 20-digit FIFO tx IDs), 4 kW Assembler, paid expansion, full canonical digest & fallible power solver (remediated after 2 prior audits) |
| `WP-F-008` | `c545ed71ee90f76b2a54c0fb15cf929af5954fbd` | `0195ea015fedb74fbf0bc323e2989c02` | `M6-012`, `RC-R-104` | 10 kW Coal Generator starter power grid (`RC-R-104` M6 bounded; M7+ open) |
| `WP-F-009` | `6afb283363484ab87a9f8c7441dcf1da75e80811` | `9b3dad93-ff9b-4b4f-811a-8bfefd9586fb` | `M6-013`, `RC-R-102` | 7 machine states + denied action, cross-OS canonical 960×540 RGB pixel + PNG hash verification across 6 visually audited captures (`RC-R-102` M6 bounded; `WP-F-017` M7 open) |
| `WP-F-010` | `53d6944a5bd69c4a9450cc9c340e7a99e905dcb2` | `b3f569b3e4043457303c6574c7ab7340` | `M6-003` | 100-seed temperate forest starter world gen, seam load-order invariance, delta reload |
| `WP-F-011` | `a2c3329afd8926bf3f7cd5c42ebd91ff39d6a7f8` | `56055a167a873ac82af38bb764c886d6` | `M6-015`, `M6-016`, `M6-019`, `M6-020`, `M6-026` | Live 3-client TCP multiplayer, reconnect-epoch monotonicity, real OS SIGKILL WAL recovery, staged migration |
| `WP-F-012` | `1a6732ab312f4b6aee1abbb0d06a3225c1d05a2e` | `fdc41470-29f5-4025-a69f-7e3ffc1fe5a0` | `M6-014`, `M6-017` | 4-tier starter permission matrix (32 cells, mid-action revocation, zero state leak), overflow-safe `u128` controlled conflict & paid repair (remediated after prior audit) |
| `WP-F-013` | `1e4b7efcaa43b41438f35f7a937967af62d3d7b6` | `c1f586e0-f155-497f-872d-f3ddee5f573a` | `M6-027` | Zero-instruction onboarding, skip/replay, restart + `1.0 -> 1.1` settings migration, `D-03` & `D-32` evidence bundles with honest non-human disclosures |
| `PA-03 / M6-023` | `4a5cac4c5f47b6473e4c7fea58d49a3ce08a2864` | `b4661f85-cd8a-4380-bd60-ef8770403ae0` | `M6-023` | Physical `MrWizard94` Windows 11 + `NVIDIA GeForce GTX 1660 Ti` 3×600 s per scene @ 1920×1080 Vulkan soak (`p95 = 4.895 ms`, `p99 = 5.976 ms`, 6 visually verified PNG captures) |
| `G-M6` | *(this commit)* | `b4661f85-cd8a-4380-bd60-ef8770403ae0` | `M6-001`, `M6-022`, `M6-023`, `M6-024`, `M6-025`, `M6-028`, `M6-030` | Full 35/35 case rollup, real-domain 30 Hz server scaling & CPU/RSS soak, live catalog/scope/gameplay/journey integration, locked `D-03`/`D-14`/`D-32` record, `CLOSE:G-M6`, `ACCEPT:G-M6` (remediated after Round 1 audit `60554493...`) |

---

## 2. Physical Workstation `PA-03 / M6-023` Hardware GPU Qualification (`MrWizard94`)

Executed natively on `MrWizard94` (Windows 11 x64, 8-core CPU, 48 GiB RAM, **`NVIDIA GeForce GTX 1660 Ti`**, Vulkan driver `621.47`) via `.\evidence\gates\M6\run-m6-023-workstation-gpu-soak.ps1` against locked Bevy `0.20.1` (`wf-m6-client-bench`, synchronized GPU queue completion, real M6 GLB assets, `1920x1080`). Receipt: [`evidence/gates/M6/m6-023-workstation-gpu-receipt.v1.0.json`](../evidence/gates/M6/m6-023-workstation-gpu-receipt.v1.0.json) (internal `receipt_sha256: 116a8a6e324da328721090f4d64914771210ce673f571965a45d1646da4f0e71`, `baseline_sha: 258124bf0182f049826619ba2bddb739b2befefc`):

| Scene | Run | Elapsed (s) | Measured Frames | `p50` (ms) | `p95` (ms, `<= 16.7`) | `p99` (ms, `<= 33.3`) | `max` (ms) | PNG SHA-256 (1920×1080, 129 colors) |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| `m6_workshop` | 1 | `600.026` | `156,925` | `3.722` | **`4.895`** | **`5.976`** | `63.166` | `955d057d...` |
| `m6_workshop` | 2 | `600.030` | `157,243` | `3.716` | `4.714` | `5.592` | `39.562` | `955d057d...` |
| `m6_workshop` | 3 | `600.026` | `157,486` | `3.713` | `4.596` | `5.406` | `40.470` | `955d057d...` |
| `m6_wilderness` | 1 | `600.025` | `157,012` | `3.723` | `4.621` | `5.473` | `51.039` | `3b92369e...` |
| `m6_wilderness` | 2 | `600.027` | `158,707` | `3.703` | `4.602` | `5.504` | `52.309` | `3b92369e...` |
| `m6_wilderness` | 3 | `600.026` | `158,957` | `3.688` | `4.489` | `5.183` | `36.689` | `3b92369e...` |

- **Worst-run `p95`:** **`4.895 ms`** (`<= 16.7 ms` gate — **3.4× headroom**)
- **Worst-run `p99`:** **`5.976 ms`** (`<= 33.3 ms` gate — **5.5× headroom**)
- **Visual inspection:** All 6 PNG captures visually verified non-blank (both integrator and independent auditor) rendering all 13 workshop GLBs + 64-unit production line and all 9 wilderness forest/deposit/salvage GLBs.

---

## 3. Real-Domain `M6-022` Server Scaling & Integrated Gate Summary

Recorded in [`evidence/gates/M6/g-m6-gate-status-report.v1.0.json`](../evidence/gates/M6/g-m6-gate-status-report.v1.0.json) (`deterministic_gameplay_digest_sha256: 2b87d9e15a8136d51f2b7a172d35ebf6d707ac866118093828e09f1bde0d3921`, `27/27` input hashes, `14/14` negative controls, `SCHEMA_VALID`):

- **Real-domain 30 Hz server rig (`wf-industry-core`, `wf-power-core`, `wf-persistence-core`):** 100/500/1000 idle & active machines, genuine per-client `4 -> 8 -> 16 -> 32` interest-culled delta serialization (`7,712 -> 61,718 B/tick`, `p50: 0.08 -> 0.172 ms`, `p95: 0.091 -> 0.215 ms`), and 3×18,000-tick 1,000-active-machine soak (`900,000` events & `30` WAL commits per run; worst `p95 <= 0.101 ms`, worst `p99 <= 0.145 ms`, total OS CPU `4,187–4,484 ms`, peak RSS `~16,120 KiB`), paired and hash-bound with the M5 wall-clock 3×600 s Linux & Windows soaks and accepted `WP-F-011` live 3-client TCP receipt (`M6-015`).
- **Live end-to-end verification (`M6-001`, `M6-024`, `M6-028`, `M6-030`):** Live `fp-catalog.v1.0.json` strict validation + injected M7 entry denial, 11 stateful prohibited/excluded command rejections with zero state mutation, all 13 gameplay + 9 correctness criteria executed live (real `ExtractorUnit`, real `wf-diagnostics-core` `MACHINE_NO_POWER`, live reconnect-epoch bump/replay, live WAL + 53-byte torn-tail crash recovery), live seed-`6030` 256×256 m region generation, live derived `MACHINE_OUTPUT_BLOCKED` diagnostics, live throughput recovery (`0 -> 8 items/min`), and live 2-player `J-M6-03` shared factory + controlled conflict.

---

## 4. Locked M6 Decisions & Preserved Open Boundaries

Recorded in [`evidence/gates/M6/m6-decisions-record.v1.0.json`](../evidence/gates/M6/m6-decisions-record.v1.0.json) (preserving frozen `planning/adopted-decision-contracts.v1.0.json` untouched):

- **`D-03` (Camera/Input, `A1`):** **`FP`** (`470/500 = 94.0`; `FP_EXTRA` disqualified on `D-03.H02`).
- **`D-14` (Survival, `A1`):** **`HS`** (`480/500 = 96.0`, `WP-F-002` `0..100` provenance `91.8` vs `HSH` `77.0`; `SIMPLER` disqualified on `D-14.H01`).
- **`D-32` (Accessibility, `A1`):** **`MANDATORY` (M6 baseline accepted)** (`420/500 = 84.0`; `H01`/`H02`/`H03` PASS; **M7+ regressions and human accessibility participant validation remain explicitly open**).
- **Explicitly Disclosed Non-Human & Downstream Boundaries:**
  - `human_participants_tested = 0`, `human_enjoyment_claimed = false`, `actual_human_accessibility_feedback_available = false` (`docs/02 §16`, `M6-027`, `M6-030`, `D-32.H03`).
  - Open downstream rechecks: `RC-R-102` (`WP-F-017` M7+), `RC-R-104` (M7+ power variants), `D-32` (M7+ milestone regressions), `D-33` (M9 full density recheck), `D-41` (M10 physical Low/Mid/High `TIER_SET`).
  - Later decisions preserved unselected: `M7` (`D-07/13/18/24/25/27/28/29`), `M8` (`D-12/19/20/21/22/23`), `M9` (`D-26`), `M10` (`D-15/30/31/34/38`), `M11` Class `X` (`D-39`), `POST-1.0` (`D-16`).
- **Next Gate:** Milestone `M7` requires explicit Director authorization before initiating implementation.
