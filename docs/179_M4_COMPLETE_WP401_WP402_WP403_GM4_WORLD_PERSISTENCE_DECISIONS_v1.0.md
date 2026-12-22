# Wild Fusion — Milestone M4 Complete (`WP-401`, `WP-402`, `WP-403`, `G-M4`, World & Persistence Decisions)

**Status:** `ACCEPT:G-M4` (`accepted`) — Milestone `M4` complete; unlocking `M5` pending explicit Director approval.  
**Predecessor:** `ACCEPT:G-M3` (`08f8d9182ce00c1b211e4c025b3ca3f63ad3fde9`, [docs/178](178_M3_COMPLETE_WP301_WP302_WP303_GM3_INDUSTRIAL_DECISIONS_v1.0.md)).  
**Governance Boundaries:** `external_spend_usd = 0`, `public_release_authorized = false`, `cap16_status = blocked`, `unvalidated_launch_player_claim = false`; frozen `planning/` (`v0.52` / `v0.53`), `production/governance/`, `build/`, `toolchain/`, `M0`–`M3` evidence, and `README.md` line 3 CMSP note (`afb7a47d3ae1786ffc18cd6526340e6947e37127`) remain untouched.

## 1. Completed Work Packages & Slice Commits (8/8 Slices Independently Reviewed)

| WP / Gate | Slice | Commit SHA | Auditor Conversation ID | Verdict / Key Outputs |
|---|---|---|---|---|
| `WP-401` | `AP-401-01-C` | `a50d673ccb56cd42b33727fd729ba89aaa81d6e0` | `ab17ca4ea8cb8e67942e40b15b938bda` | `independently_reviewed` — immutable `wf-world-core`, `WP-401/OUT-02` 100-seed manifest (`97` pass, `3` explicit rejects `[28, 56, 90]`, zero silent reroll, load-order parity), `D-08` 5-config sweep (`launch_player_scale_proven: false`) |
| `WP-401` | `AP-401-02-C` | `111635de3c3b34ace9aa1c227faee5569f88bf3c` | `d8a3d52ef16f9258f3ae34bcfe7f3d76` | `ACCEPT:WP-401`, `POT-04: PASS`, `RC-R-163: PASS` — `WP-401/OUT-01`, `STATIC` (`2/4`), `LOCAL_EDIT` (`4/4`), `VOXEL` (`4/4`, `2 MiB`) comparator, `8/8` placement checks, `6/6` cross-region items |
| `WP-402` | `AP-402-01-C` | `adacfdb3918a84a7a8fb419cb8192345b5fbb240` | `388b986282f2ae139ef31e15ca86639e` | `independently_reviewed` (re-audit after fixing blocking WAL payload corruption bypass + 6 hardenings) — immutable `wf-persistence-core`, **31/31 real OS `SIGKILL`s**, `0` ACKed critical loss, `0` dupes |
| `WP-402` | `AP-402-02-C` | `3325b25dd765acb3c634c601726004bc06a99e5f` | `5f2a5020071fc8ad375e761d973e6a0b` | `ACCEPT:WP-402`, `POT-05: PASS`, `RC-R-007: PASS` — `WP-402/OUT-01`, backup/restore exact `v1.0` match, staged migration `v1.0 -> v1.1`, non-mutating refusal on failed/corrupt/`99.0`/downgrade (`M6-020` deferred to `M6`) |
| `WP-403` | `AP-403-01-C` | `b0f093c3963afc7278bdcb7053f819fa670e10a2` | `c529220fde6c98a42704181c24cc3939` | `independently_reviewed` — immutable `wf-handoff-core`, `WP-403/OUT-02`, `handoff-interface/v1.0`, monotonic `owner_epoch` (`1 -> 2 -> 3` across restart), dormant dup-load/stale-epoch/unauth-wake/catalog-mismatch refusals, `5/5` real OS `SIGKILL` escrow crash recoveries |
| `WP-403` | `AP-403-02-C` | `5ddc98693c5c4fa805c4a943eb45992248e5e1a4` | `285aae5f2af69af1a00ebb928d2c290e` | `ACCEPT:WP-403` — `WP-403/OUT-01`, 4 `D-10` dormant families vs active oracle across `[60, 600, 86400]s` (`12/12` conserved & bounded, deterministic repeat), 3 rejected negative CLI probes |
| `G-M4` | `AP-G-M4-01-C` | `70795772fb7e057fab48384bcd435afbceaf9474` | `5cab8616e7b1d3044aa606a0410e6bf3` | `G-M4/OUT-01: PASS` (re-audit after fixing 3 blocking defects: canonical `recipe.iron_ingot`/`recipe.mechanical_parts`, active `InventoryLedger`, real `PermissionRegistry`) — offline 7-crate `wf-m4-integration`, `2/2` real OS `SIGKILL` probes (`203` torn bytes discarded; `tx:op0`+`tx:op1` preserved), zero render/net deps |
| `G-M4` | `AP-G-M4-02-C` | *(this commit)* | `c786dac856549e5b9e73511579487a8d` | `G-M4/OUT-02: PASS`, `CLOSE:G-M4`, `ACCEPT:G-M4`, `CASE:RC-R-163:M4:ACCEPT`, `CASE:RC-R-007:M4:ACCEPT` — 3 M4 decisions recorded, frozen `v1.0` candidate interfaces `IF-05`/`IF-06`/`IF-07` |

## 2. M4 World & Persistence Decisions (`G-M4/OUT-02`, Hard-Gate-First)

Recorded in [evidence/gates/M4/m4-world-decisions-record.v1.0.json](../evidence/gates/M4/m4-world-decisions-record.v1.0.json) with untouched frozen `planning/adopted-decision-contracts.v1.0.json`:

| Decision | Authority | Winner | Score | Measured Evidence Summary |
|---|---|---|---|---|
| `D-08` World/regions | `A2` | `EXTENT_REGION_SWEEP` / `REL_4096_R256` | `450/500 (90.0)` | `4096 m`, `256` regions, `480` edges, `168 KiB` active window, shares exact `256 m` edge with M6 `FP_1024_R256` (`395/500`). All 5 configs retained (`REL_4096_R128` `365/500`, `REL_4096_R512` `355/500`, `REL_8192_R256` `385/500`); all marked `launch_player_scale_proven: false`. |
| `D-09` Terrain | `A2` | `LOCAL_EDIT` | `465/500 (93.0)` | Sole eligible candidate (`4/4` objectives, `16945 B` memory, `45 B` delta, synced `x=256m` seam). `STATIC` (`360/500`) ineligible on `H02` (`0/4` edits applied); `VOXEL` (`310/500`) ineligible on `H03` (`2,097,152 B` = `123.8x` memory & unrun cross-region voxel seam meshing). |
| `D-10` Dormant industry | `A2` | `CAPPED` | `470/500 (94.0)` | Exact oracle parity (`0` ingot/fauna divergence across `[60, 600, 86400]s`), preserves remainder counters, bounded `6/60/180 <= 500` steps & `1800s`. Retained: `SCHEDULED` (`465/500`, `6/14/16` steps, omits remainder counters), `REDUCED` (`405/500`, `REDUCED==CAPPED` in M4 fixture), `PAUSE` (`360/500`, `0` steps, frozen output). |

**Frozen candidate interfaces for `M5`/`M6`:**
- `IF-05`: `world-region-interface/v1.0` (`wf-worldgen/1.0`, `REL_4096_R256` / `FP_1024_R256`, `256 m` edge, `LOCAL_EDIT`)
- `IF-06`: `durable-mutation-interface/v1.0` (`REGION_SHARDED_WAL`, schemas `1.0`/`1.1`, `31` real OS `SIGKILL`s)
- `IF-07`: `authority-handoff-interface/v1.0` (`handoff-interface/v1.0`, `CAPPED`, `5` real OS `SIGKILL` escrow recoveries)

## 3. Residual Disclosures, Unselected Future Decisions & Deferred Gates

- **Honest residual disclosures carried forward:**
  - `escrow.rs`: `recover_escrow` verifies `escrow.wal` hash chain integrity; WAL-frame replay into `escrow-state.json` for a crash strictly between `append_wal_frame` and `atomic_write_bytes` is scheduled before `M7`.
  - `authority.rs`: single-owner enforced in-process via `BTreeMap` key uniqueness; full state-transition matrix and removing `"p1"` from `allowed_actors` scheduled before `M7`/`M8`.
  - `dormant.rs`: `REDUCED_STEP_SECONDS=10 == CYCLE_SECONDS` (`180 * 10 = 1800s == MAX_CATCHUP_SECONDS`) made `REDUCED` and `CAPPED` identical on M4 fixtures; `DormantPolicy::Scheduled` omits incrementing remainder counters.
  - `LOCAL_EDIT`: cumulative coordinate cap deferred to `M6` build layer.
  - `D-08` minor wording note (`m4-world-decisions-record.v1.0.json:161,263`): `REL_8192_R256` scales total regions `4.00x` (`1024/256`) and interior boundary edges `4.13x` (`1984/480`); `PAUSE` oracle fauna reaches `12` at `86400s` (`9` at `60s`, `10` at `600s`).
- **Unselected future decisions in untouched `planning/`:** `D-01` (`M5`), `D-17` (`M5`), `D-37` (`M5`, CMSP), `D-25` (`M7`), `D-20` (`M8`), `D-21` (`M8`), `D-39` (`M11`, Class `X`) remain `value_accepted = false`, `selection.value = null`.
- `M6-020` remains owned by `M6` (pre-verified in `M4`).
- `CAP-16` remains `blocked`; `external_spend_usd = 0`; `public_release_authorized = false`.
- **Negative controls:** `64/64` (`8` M4 slices × `8` assertion-throwing controls).
- **Next Milestone:** `M5` requires explicit Director approval before starting.
