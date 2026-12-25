# Wild Fusion — Milestone M5 Complete: Architecture Lock, Reference Visual/Audio Assets, Two-Player Cross-Seam Vertical Slice & `G-M5` Acceptance (`v1.0`)

**Status:** **ACCEPTED (`CLOSE:G-M5`, `ACCEPT:G-M5`)** — Milestone `M5` complete; `M6` (`WP-F-001`..`WP-F-013`, `WP-M6-ART`, `WP-M6-AUDIO`, `WP-M6-UX`, `G-M6`) unlocked pending explicit Director approval.  
**Governance Boundaries:** `$0` external spend (`external_spend_usd = 0`), `public_release_authorized = false`, `cap16_status = blocked`, zero mutations to frozen `planning/` contracts or `M0`–`M4` artifacts.

---

## 1. Milestone M5 Delivery & Independent Audit Chain

Every Phase 0 hardening slice and Milestone `M5` slice was built offline/reproducibly, validated by `prototypes/test-harness/evidence-schema-adapter.mjs` (`SCHEMA_VALID`), and independently audited read-only by a distinct reviewer subagent (zero blocking defects):

| Work Package | Integration Slice | Commit SHA | Distinct Reviewer ID | Key Outcome |
|---|---|---|---|---|
| `GAP-CLOSURE-M4` | `GAP-CLOSURE-M4-C` | `072003f8b47884664747b148bd3fed95ce830cfa` | `e544c70813165b7fe187a8f7bae8c803` | Hardened 7-crate coupled workflow, WAL escrow recovery, region lock, dormant divergence, cumulative terrain cap, HMAC session telemetry |
| `WP-501` | `AP-501-01-C` | `ccc8aa2a70c75b3380b8f7983e950a5b71dcac37` | `58de7f276212404e35ca70ae191a6b61` | 15-cell 30 Hz matrix, `60s + 3x600s` Linux soak (`0` drops), `D-17`, `D-37`, real 2/4 OS-client network comparator |
| `WP-501` (`PA-03` & Win Ref) | Workstation commits | `15baba7d01` .. `ee8fe6b942` | Director / Windows CI | Real Windows `GTX 1660 Ti` synchronized `1920x1080` GPU frames (`p95 <= 3.157 ms`, `p99 <= 3.464 ms`), Windows POT-06 soak (`p95 <= 0.301 ms`), matched `D-37` observer (`540` requests / `450` refusals), cross-OS `runtime-ci.yml`, Windows Bevy smoke |
| `WP-501` | `AP-501-02-C` (`ACCEPT:WP-501`) | `ddba24d2cf8edb7acea9257c47173fe466cfffa0` | `8b47074b04e6e7ab6acf18afb82195dd` | Separated operating envelope, 6 rejected/unqualified tiers, `CASE:POT-06:M5:ACCEPT` (`POT-06: PASS`) |
| `WP-502` | `AP-502-01-C` | `3f1c94cc91e3c5ea63b6780374cb4587704eaa5e` | `37fca9602fa3a38f6dde987fca4a0d50` | Evidence-backed ADR matrix (`D-01`, `D-17`, `D-33`, `D-37`, `D-41`) + dependency lock & invalidation map |
| `WP-502` | `AP-502-02-C` (`ACCEPT:WP-502`) | `78965f6d1014ace764936dafc1251cbbe234a1c1` | `4b68d795df9279df1f6f5a10f380418c` | Acyclic `IF-01..IF-10` registry, reconciled 17-WP disjoint M6 path ownership map, pure-Rust offline `wf-architecture-contracts` (`IF-08` + `D-17`) |
| `WP-503` | `AP-503-01-C` | `f0ba91a39bce0912041ccd0dc3911e4cf9f5504f` | `18e4b057d9d859af5626426a471151e0` | 4 original `$0` Blender 4.0.2 `D-35` Treatment `A` `.blend`+`.glb` assets (`LOD0`/`LOD1`/`COL`/sockets), 2 binary negative GLB fixtures, 3 visually audited `1280x720` Cycles renders |
| `WP-503` | `AP-503-02-C` (`ACCEPT:WP-503`) | `476a353432a7509c6d8774351d89fafe12456004` | `adf9a8fe710b45778205e70085634586` | Asset quality rubric (`4.8/5`), 3-entry rework log (`RW-01..RW-03`), `D-33` yields (`2000` combined LOD0 tris), Linux/Windows Blender delta, `CASE:RC-R-112:M5:ACCEPT` (M9 open) |
| `WP-504` | `AP-504-01-C` | `41026eda370ab64e46b5ccdc22207647c4c17711` | `234ff5118603e16eddd63d92849eb21a` | Real two-player cross-seam (`R(0,0)<->R(1,0)`) vertical slice (`wf-vertical-slice`), power cut + positive restoration, real OS `SIGKILL` dual idempotent recovery (`4/4` conserved, `0` dupes), 4 visually audited Chromium WCAG-AAA (`>= 9.68:1`) HUD captures (`100%` & `150%` scale, `0` overflow, remap conflict block) |
| `WP-504` | `AP-504-02-C` (`ACCEPT:WP-504`) | `bc2997546bbaa8185b8778505db6a82be90ef7a1` | `61fc7b081cb691839b7775f21e75a487` | 8 original `$0` `48 kHz` 16-bit PCM WAV stems, SoX distant factory aggregation mix (`+15.63 dB` foreground fault clarity, `0` clipping, `<= -1.50 dBFS`), synchronized WCAG-AAA captions (`18.99:1`), 2 binary negative WAV fixtures |
| `G-M5` | `AP-G-M5-01-C` | `733687c973ba4df93432e60c9232acbf8db5bf95` | `5196d274501cad70e9f6b45fc028cfe0` | Integrated `wf-m5-integration` offline crate + real OS `SIGKILL` parity matching M4 & WP-504 digests bit-for-bit (`b14267e1...`), 9 `SCHEMA_VALID` receipts, 3 Windows verifiers PASS |
| `G-M5` | `AP-G-M5-02-C` (`ACCEPT:G-M5`) | *(this commit)* | `8a728262d04797569afaee40b47ca1a9` | Locked M5 architecture decisions record (`D-01`, `D-17`, `D-33`, `D-37`, `D-41`), `IF-01..IF-10`, M6 path ownership map, `CLOSE:G-M5`, `ACCEPT:G-M5` |

---

## 2. Locked M5 Architecture Decisions & Interfaces

Recorded in [`evidence/gates/M5/m5-architecture-decisions-record.v1.0.json`](../evidence/gates/M5/m5-architecture-decisions-record.v1.0.json) (preserving frozen `planning/adopted-decision-contracts.v1.0.json` unmodified):

- **`D-01` (Engine, `A2`):** **`BEVY` (`bevy 0.20.1`)** — `470/500 (94.0)` (`GODOT` `345/500`; `UNREAL` disqualified `H01`–`H03`). Strictly isolated from pure-Rust headless domain crates (`0` `FORBIDDEN_RE` dependencies).
- **`D-17` (Placement, `A1`):** **`HYBRID`** (`wf-architecture-contracts::HybridPlacementEngine`) — `480/500 (96.0)` (`GRID` `455/500`, `FREE` `220/500`). Integer-mm coordinates, atomic `H01` overlap refusal with zero double debit, `H02` bit-exact save/reload and cross-seam blueprint roundtrip.
- **`D-33` (Asset Budgets, `A2`):** **`TIER_SWEEP` / `M5_REFERENCE_BUDGET_v1.0`** — `440/500 (88.0)`. Hero `<= 6000/1800` tris, modular `<= 4000/1800` tris, `<= 4` materials, `48 kHz` WAV `<= -1.0 dBFS`, `0` clipping. **Mandatory M9 full-density recheck remains explicitly open.**
- **`D-37` (CMSP Reuse, `A2`):** **`STANDALONE`** — `475/500 (95.0)` (`ISOLATED` `335/500`; `FULL` disqualified `H01`/`H02`). Zero vendored CMSP files; pinned CMSP commit `c60bb2d483738840587ca0fba80877f580516742` (MIT); optional out-of-process `ISOLATED` tooling permitted strictly outside core tick/server loop under new review.
- **`D-41` (Hardware/Perf Tiers, `A2`):** **`REFERENCE`** (`MrWizard94`: Windows 11, Core i7-9700, 47.9 GiB RAM, NVIDIA GeForce GTX 1660 Ti, Vulkan 621.47) — `425/500 (85.0)` (`TIER_SET` disqualified `H01`/`H02` at M5). **Physical Low/Mid/High `TIER_SET` qualification remains explicitly open until M10.**
- **Locked Interfaces (`IF-01..IF-10`):** Acyclic registry in [`architecture/interface-registry.v1.0.json`](../architecture/interface-registry.v1.0.json) including read-only presentation projection **`IF-08`** (`architecture/wf-architecture-contracts/src/projection.rs`).
- **M6 Disjoint Path Ownership Map:** Reconciled 17-WP map in [`architecture/m6-path-ownership-map.v1.0.json`](../architecture/m6-path-ownership-map.v1.0.json).

---

## 3. Mandatory Verification Cases & Deferred Scope

- **`POT-06` (`WP-501`):** **`PASS`** (`CASE:POT-06:M5:ACCEPT`) — Cross-OS 30 Hz simulation matrices, `60s + 3x600s` Linux & Windows paced server soaks, Windows `GTX 1660 Ti` hardware GPU qualification, real 2/4 OS-client network comparator, matched `D-37` observer, and 6 explicit rejected/unqualified tiers.
- **`RC-R-112` (`WP-503` + `WP-504` audio pairing):** **`PASS` (M5 bounded presentation PoT, `CASE:RC-R-112:M5:ACCEPT`)** — Full compound `RC-R-112` review remains open until `M9` (`M9P-F-034-018/019/020`, `M9P-G-M9-024`).
- **Later Decisions Preserved Unselected:** `D-03`/`D-14` (`M6`), `D-32` (`M6+`), `D-07`/`D-13`/`D-18`/`D-24`/`D-25`/`D-27`/`D-28`/`D-29` (`M7`), `D-12`/`D-19`/`D-20`/`D-21`/`D-22`/`D-23` (`M8`), `D-26` + `D-33` full recheck (`M9`), `D-15`/`D-30`/`D-31`/`D-34`/`D-38` + `D-41` multi-tier (`M10`), `D-39` Class `X` (`M11`), `D-16` (`POST-1.0`).
- **Next Gate:** Milestone `M6` (First Playable implementation) requires explicit Director authorization before initiating `WP-F-001`..`WP-M6-UX`.
