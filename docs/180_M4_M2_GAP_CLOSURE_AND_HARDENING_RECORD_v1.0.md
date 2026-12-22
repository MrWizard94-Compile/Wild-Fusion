# Wild Fusion — Phase 0: `M4` & `M2` Gap Closure and Hardening Record (v1.0)

**Phase:** `GAP-CLOSURE-M4` (`production/hardening/wf-domain-hardened/`)  
**Upstream Baseline:** [`evidence/gates/M4/g-m4-completion-acceptance.v1.0.json`](../evidence/gates/M4/g-m4-completion-acceptance.v1.0.json) (`ACCEPT:G-M4`, commit `09c73e0722e50351b397860bb3b5bb2258e48861`)  
**Policy:** Forward-only closure. Zero historical `planning/`, `production/governance/`, `build/`, `toolchain/`, `M0`–`M4` crates/receipts/artifacts, or `README.md` line 3 were modified.  
**Independent Reviewer:** `GAP-CLOSURE-M4-B` (`e544c70813165b7fe187a8f7bae8c803`, `VERDICT: independently_reviewed`, zero blocking defects)  
**Verified Report Digest:** `77e8f234824a4ab14323ba020114315e1e4d4fcff42db3d9e525f63e7a691e8c`

---

## 1. Closed `M4` & `M2` Hardening Gaps (Forward-Only in `wf-domain-hardened`)

| # | Gap Closed | Implementation | Empirical Proof |
|---|---|---|---|
| 1 | Escrow WAL replay before reconciliation & length-prefixed manifest seal | [`escrow.rs`](../production/hardening/wf-domain-hardened/src/escrow.rs) (`HardenedCargoManifest::seal`, `last_wal_seq`, `manifest.qty == ledger.escrow_qty`, durable recovery WAL frame append) | 7/7 crash points unit-tested; **3 real OS `SIGKILL`s** (`between_wal_and_state_write_prep` -> `aborted` `20/0/0`, `between_wal_and_state_write_transit` -> `settled` `14/6/0`, `missing_state_file_wal_only` -> `settled` `14/6/0`); dual-recovery idempotent (`second_recover_replayed === 0`) |
| 2 | Authority transition matrix, actor restriction, `HandoffInProgress` duplicate load & cross-process lock | [`authority.rs`](../production/hardening/wf-domain-hardened/src/authority.rs) (`is_legal_transition`, `allowed_actors = ["system", "region_controller"]` excluding `"p1"`, `checked_add` `EPOCH_OVERFLOW`, `O_CREAT \| O_EXCL` `create_new(true)` lock) | Rejects `p1` (`UNAUTHORIZED_TRANSITION_MUTATION`), illegal transitions (`ILLEGAL_STATE_TRANSITION`), duplicate load during handoff (`DUPLICATE_LOAD_REJECTED`), second lock (`CROSS_PROCESS_LOCK_HELD`), and `u64::MAX` overflow (`EPOCH_OVERFLOW`) |
| 3 | Dormant `REDUCED` cadence differentiation & computed conservation deficits | [`dormant.rs`](../production/hardening/wf-domain-hardened/src/dormant.rs) (`REDUCED_STEP_SECONDS = 30`, `REDUCED_MAX_STEPS = 60`, `Scheduled` remainders, `compute_conservation_deficits`) | Distinct step counts at `86400s`: `PAUSE = 0`, `SCHEDULED = 16`, `REDUCED = 60`, `CAPPED = 180`; remainder test at `25s` (`5s`/`25s`); tamper test detects invented inputs / duplicate outputs |
| 4 | Cumulative terrain `LOCAL_EDIT` cap & seam synchronization | [`terrain.rs`](../production/hardening/wf-domain-hardened/src/terrain.rs) (`CUMULATIVE_EDIT_CAP_MM = 2_000`) | First `-1200mm` succeeds; cumulative `-1000mm` fails closed (`CUMULATIVE_EDIT_DEPTH_EXCEEDED:2200mm`) without mutating state (`delta_at(256, 128) == -1200`, `seam_mismatch_count() == 0`) |
| 5 | `M2` loopback `owner_private_secret` echo boundary & session-bound telemetry | [`telemetry.rs`](../production/hardening/wf-domain-hardened/src/telemetry.rs) (`HardenedSessionTelemetry` recomputing `compute_session_token` from server `secret`, dual `constant_time_eq`, `RoleTier::Owner`, non-revoked check) | Allows authentic owner session; rejects forged MAC, missing session, wrong-secret session (`AuthSession::issue("wrong-secret", ...)`), and revoked session (`PRIVATE_TELEMETRY_DENIED`) |
| 6 | Continuous 7-crate coupled workflow | [`coupled.rs`](../production/hardening/wf-domain-hardened/src/coupled.rs) | Exact `2 component.mechanical_parts` flow through `wf-power-core` / `wf-industry-core` / `wf-content-core` `InventoryLedger` -> `StorageLayout::RegionShardedWal` (`OpKind::HandoffEscrow`) -> disk recovery -> hardened escrow transfer -> authority/lock/dormant/terrain/telemetry |
| 7 | Offline dependency & governance hygiene | [`verify-gap-closure-m4.mjs`](../production/hardening/verify-gap-closure-m4.mjs) | `cargo tree --offline --locked` zero `FORBIDDEN_RE` deps (`wgpu`, `winit`, `bevy_render`, `tokio`, `quinn`, `lightyear`, `renet`, `reqwest`, etc.); `RUSTFLAGS="-D warnings"`; `6/6` unit tests; `8/8` negative controls; 11 `M5+` decisions unselected (`value_accepted: false`) |

---

## 2. Historical `M4` Wording Errata (Forward-Only Record)

Historical `M4` artifacts remain immutable; the following two wording precisions are recorded forward-only:
1. **`REL_8192_R256` scaling wording:** Scaling from `4096m` (`256` regions, `480` interior boundary edges) to `8192m` (`1024` regions, `1984` interior boundary edges) scales total regions **`4.00x`** (`1024 / 256`) and interior boundary edges **`4.13x`** (`1984 / 480`).
2. **`PAUSE` oracle fauna ceiling:** Under the `M4` dormant reference oracle (`FAUNA_INITIAL = 9`, `FAUNA_CAP = 12`, `FAUNA_RECOVERY_SECONDS = 600`), fauna count reaches **`12`** at `86400s` (`9` at `60s`, `10` at `600s`).

---

## 3. Non-Blocking Reviewer Follow-Ups (`M5+` / `M6` Hardening Backlog)

1. `telemetry.rs:60-62`: Replace short-circuit `||` on dual `constant_time_eq` checks if constant-time combination is desired; upgrade prototype `wf_authority_core::identity::compute_session_token` from `|`-delimited SHA-256 to length-prefixed HMAC-SHA256.
2. `escrow.rs:117-127, 314-366`: Upgrade `encode_key`/`decode_key` from `splitn(3, '|')` to length-prefixed framing; carry `owner_id`/region/epoch metadata in `WorldOp` for WAL-only `prep` replay; reject unexpected skipped replay transitions explicitly.
3. `authority.rs:38-42, 152-155`: Add stale-lock PID liveness/lease recovery for `.owner.lock` files after a `SIGKILL`'d owner process; route `load_region` through `transition_state`.
4. `dormant.rs:70-78, 183-192`: Check `fuel_used % FUEL_MJ_PER_CYCLE == 0` in `compute_conservation_deficits`; align `cycle_remainder_s` handling when `output_buffer_used == OUTPUT_BUFFER_SLOTS`.
5. `terrain.rs:48-62`: Enforce bounds and `SAMPLE_STEP_M` alignment checks before recording `(wx, wy)` in `self.deltas`.
6. `coupled.rs:74, 158-167, 203-219`: Add explicit `esc_rec.final_state == EscrowState::Settled` check in `all_ok` and persist into a dedicated inventory table once persistence schema v2 lands.
7. `verify-gap-closure-m4.mjs:457-458`: Detached `HEAD` matching `origin/main` is normalized to `branch = 'main'`.

---

## 4. Verification & Evidence Receipts

- Verifier: [`production/hardening/verify-gap-closure-m4.mjs`](../production/hardening/verify-gap-closure-m4.mjs) (`6182e8d5f8454c4a445e29837947574c5e83292df43465786a45da9eb39f3b97`)
- Report: [`production/hardening/gap-closure-report.v1.0.json`](../production/hardening/gap-closure-report.v1.0.json) (`e1b802b14dd9ac0f8d6f5d7dd646657fd3f5a0eda6c19dc7321cd90b9bf2ffe6`)
- Bound Slice Receipt: [`production/hardening/gap-closure-receipt.v1.0.json`](../production/hardening/gap-closure-receipt.v1.0.json)
- Independent Review Bundle: [`evidence/architecture-planning/GAP-CLOSURE-M4/review-receipt.v1.0.json`](../evidence/architecture-planning/GAP-CLOSURE-M4/review-receipt.v1.0.json) and [`verifier-output.json`](../evidence/architecture-planning/GAP-CLOSURE-M4/verifier-output.json)
- Governance flags preserved: `external_spend_usd = 0`, `public_release_authorized = false`, `cap16_status = blocked`.
