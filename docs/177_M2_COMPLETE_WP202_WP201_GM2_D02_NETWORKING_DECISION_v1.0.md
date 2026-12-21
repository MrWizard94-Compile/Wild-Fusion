# Milestone M2 Complete — `WP-202`, `WP-201` (`POT-02`), `G-M2`, and `D-02` Networking Selection (`v1.0`)

**Status:** `ACCEPT:G-M2` (complete, awaiting Director approval to proceed to `M3`)  
**Activation ID:** `WF-M0-ACT-88ec528c`  
**Prior Accepted Gate:** `ACCEPT:G-M1` ([`507c52b586fc4970ff10209af9235198f9ea154c`](https://github.com/MrWizard94-Compile/Wild-Fusion/commit/507c52b586fc4970ff10209af9235198f9ea154c))  
**Director CMSP Naming Note:** Commit [`afb7a47d3ae1786ffc18cd6526340e6947e37127`](https://github.com/MrWizard94-Compile/Wild-Fusion/commit/afb7a47d3ae1786ffc18cd6526340e6947e37127) identifies [Composable Modularized Software Platform (CMSP)](https://github.com/MrWizard94-Compile/Composable-Modularized-Software-Platform) as the current name of Composable Game Platform (CGP) for `D-37` and `M5` without modifying any hash-pinned `planning/` files.

## 1. Work Package & Slice Integrations

| Work Package | Slice | Commit SHA | Independent Auditor | Receipt | Verdict |
|---|---|---|---|---|---|
| `WP-202` | `AP-202-01-C` | `a7b7f80392870650de7259f7b9db6d0c59a6cc7f` | `3167cd91e7e34de441d2efe76cd8d8b4` | `prototypes/authority/ap-202-01-envelope-receipt.v1.0.json` | `independently_reviewed` |
| `WP-202` | `AP-202-02-C` (`ACCEPT:WP-202`) | `231a3198ef2502590e4e446a8339848980c28b25` | `d850fdb9c318ac10b8b8a5d257e7387e` | `prototypes/authority/ap-202-02-transactions-receipt.v1.0.json` | `independently_reviewed` |
| `WP-201` | `AP-201-01-C` | `1511c51b371a3d7ffd49af11c8561ad7ef4514bc` | `b3d49c9e196e9ed7f2db239584e6b204` | `prototypes/network/ap-201-01-multiplayer-receipt.v1.0.json` | `independently_reviewed` |
| `WP-201` | `AP-201-02-C` (`ACCEPT:WP-201`, `POT-02`) | `f35eda5f34dc416fdde95e8045cefb9f2b6ffe5f` | `a459a07687a5caba9cccff6d25e14ca8` | `prototypes/network/ap-201-02-sweep-receipt.v1.0.json` | `independently_reviewed` |
| `G-M2` | `AP-G-M2-01-C` (`G-M2/OUT-01`) | `7ee6f0dd1b0d2f37b03b534bfa416edb8d1f0356` | `d4196543e3e20112d76c272d1d4ccf13` | `evidence/gates/M2/ap-g-m2-01-integration-receipt.v1.0.json` | `independently_reviewed` |
| `G-M2` | `AP-G-M2-02-C` (`G-M2/OUT-02`, `ACCEPT:G-M2`) | *(commit adding this doc)* | `62c5ba61e126e886d22822e1e4d6b3ed` | `evidence/gates/M2/ap-g-m2-02-decision-receipt.v1.0.json` | `independently_reviewed` |

All 6 M2 slice receipts pass `prototypes/test-harness/evidence-schema-adapter.mjs` (`SCHEMA_VALID`), enforce strict read-only parity, zero symlinks, zero committed `target/` directories, zero render/window crates in headless builds (`wf-authority-core`, `wf-lightyear-stack`, `wf-renet-stack`), and `48/48` negative controls (`8/8` per verifier).

## 2. Authoritative Protocol & Multiplayer Proof (`WP-202`, `WP-201`, `POT-02`)

- **`WP-202` (`OUT-01` & `OUT-02`):** Pure Rust `wf-authority-core` implements decoupled `PlayerIdentity` / `AuthSession` (keyed SHA-256 constant-time check, immediate revocation, reconnect epoch, rate limits), `PermissionRegistry`, `CommandEnvelope` validation, idempotent replay vs `IdempotencyKeyConflict`, two-phase `reserve -> commit | rollback` conservation ledger (`TakeItem` and `DepositItem`), and SHA-256 hash-chained `TransactionJournal`.
- **`WP-201` (`POT-02: PASS`, `WP-201/OUT-01`):** Real multi-process dedicated headless server + independent OS client processes routed through `wf-impairment-proxy` (real UDP sockets, deterministic LCG delay/jitter/loss, wire byte/drop telemetry) across all 3 preregistered `D-02` families (`LIGHTYEAR 0.31.0`, `INDEPENDENT` `renet 2.0.1 / renet_netcode 2.0.1`, `NATIVE` `Godot 3.5.2 ENet`).
  - `R-085` message catalogue (`prototypes/network/message-catalogue.v1.0.json`): 16/16 messages (`8` `ClientWireMsg`, `8` `ServerWireMsg`), `max_wire_bytes <= 4096`, `queue_bound = 64`.
  - Fixed real privacy defect caught during testing: `OWNER_PRIVATE_SECRET` on `EnvelopeAck` is strictly gated on `receipt_accepted` in both Rust (`wf-net-common`) and GDScript (`enet_server.gd`).
  - Real `stress_150ms_1pct` race coverage: `p1_core` falls back to replaying accepted `PlaceStructure` when `p2_competitor` wins the concurrent `TakeItem(7)` race (`NATIVE` `G-M2/OUT-01` confirmed `p2` winning order; `LIGHTYEAR`/`INDEPENDENT` confirmed `p1` winning order; all runs converged to `stock_remaining = 3`, `conserved_total = 10`, `unauthorized_mutations = 0`, `journal_chain_verified = true`).
  - Abuse & scale: malformed JSON, `5120 B` oversized frame, and `110`-msg burst all rejected cleanly (`peak_queue_depth = 64`, `accepted_during_abuse = 0`). Real OS client evidence (`[2, 4]`, distinct PIDs; `24/24` globally unique PIDs in `G-M2/OUT-01`) is reported **strictly separately** from isolated in-process synthetic probes (`[16, 32]`).

## 3. `D-02` Networking Decision Record (`G-M2/OUT-02`)

**Contract:** `authority: A2`, `source_gate: M2`, `contract_hash_sha256: cc70e9f069f1fe693cf5e3b088ae448f7ada856a8809e9a9458bb43e26303fd8`  
**Evaluation rule:** Hard gates (`H01`–`H03`) evaluated first from raw evidence before weighted scoring (`C01: 35`, `C02: 30`, `C03: 20`, `C04: 15`, 0–5 integer anchor scale).

| Family | Engine / Stack | `H01–H03` | Base `100ms` `p50/p95/p99` | Stress `150ms/1%` `p50/p95/p99` | `4`-Client `p50/p95/p99` | RSS (MiB) | Idle / Active (bps) | Crosstest Pkts / Drops | Scores (`C01/C02/C03/C04`) | Weighted Score | Disposition |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `LIGHTYEAR` | `BEVY 0.20.1` / `lightyear 0.31.0` | PASS | `111 / 120 / 121` | `170 / 187 / 187` | `114 / 121 / 126` | `6.98–7.11` | `4342.18 / 8920.17` | `652 / 3` | `5 / 4 / 5 / 5` | **`470 / 500` (`94.0`)** | **SELECTED** (`LIGHTYEAR_0_31_0_FOR_BEVY_0_20_1`) |
| `INDEPENDENT` | `BEVY 0.20.1` / `renet 2.0.1` | PASS | `116 / 126 / 132` | `163 / 177 / 465` | `111 / 124 / 127` | `4.21–4.29` | `21155.93 / 25649.12` | `5316 / 40` | `4 / 4 / 4 / 4` | `400 / 500` (`80.0`) | Retained Bevy fallback |
| `NATIVE` | `GODOT 3.5.2` / `ENet` | PASS | `119 / 125 / 125` | `169 / 186 / 187` | `119 / 132 / 134` | `56.04–56.77` | `329.85 / 3430.99` | `183 / 2` | `4 / 3 / 3 / 3` | `335 / 500` (`67.0`) | Retained engine-native fallback |

- **`D-01` (`M5`) Dependence Retained:** `d01_final_selection_locked = false`. If `D-01` selects `GODOT` at `M5`, activate `NATIVE` Godot ENet fallback with full authority/journal parity port; if Lightyear blocks in `M3`–`M5`, activate `INDEPENDENT` `renet` fallback after idle-keepalive tuning.
- **Known Test-Harness Boundaries (non-blocking, tracked from `AP-201-01-B`/`AP-201-02-B`):** `AuthHello`/`GetSnapshot` echo `owner_private_secret` by client-supplied `player_id` on loopback; `RunSyntheticScale` is an isolated in-process probe (integer loop in `enet_server.gd`); `enet_server.gd` has minor journal-hash/cache parity deltas vs Rust `wf-authority-core`. All require hardening/porting before any non-harness or production runtime use.

## 4. Governance & Unselected Decision Boundaries

- Frozen `planning/` (`v0.52` 553 refs / `v0.53` 665 refs) is byte-identical to `507c52b586fc4970ff10209af9235198f9ea154c`.
- Unselected in frozen `planning/`: `D-01` (`M5`), `D-02` (value recorded in `evidence/gates/M2/` without mutating frozen `planning/`), `D-20` (`M8`), `D-21` (`M8`), `D-37` (`M5`, CMSP formerly CGP), `D-39` (`M11`, Class `X`).
- `external_spend_usd = 0`, `public_release_authorized = false`, `cap16_status = blocked`.
- **Next Gate:** `M3` (awaiting explicit Director approval before starting `M3`).
