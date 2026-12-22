# Wild Fusion — Milestone M3 Complete (`WP-301`, `WP-302`, `WP-303`, `G-M3`, Industrial Decisions)

**Status:** `ACCEPT:G-M3` (`accepted`) — Milestone `M3` complete; unlocking `M4` pending explicit Director approval.  
**Predecessor:** `ACCEPT:G-M2` (`db55f939dc6e0c316adab6014a45c30873c2f9f5`, [docs/177](177_M2_COMPLETE_WP202_WP201_GM2_D02_NETWORKING_DECISION_v1.0.md)).  
**Governance Boundaries:** `external_spend_usd = 0`, `public_release_authorized = false`, `cap16_status = blocked`; frozen `planning/` (`v0.52` / `v0.53`), `M0`–`M2` evidence, and `README.md` line 3 CMSP note (`afb7a47d3ae1786ffc18cd6526340e6947e37127`) remain untouched.

## 1. Completed Work Packages & Slice Commits (8/8 Slices Independently Reviewed)

| WP / Gate | Slice | Commit SHA | Auditor Conversation ID | Verdict / Key Outputs |
|---|---|---|---|---|
| `WP-301` | `AP-301-01-C` | `968541d0f109388bf5484d64ad3e2ddf587074d3` | `6462e36faa0366b7329ee58542b5636d` | `independently_reviewed` — `wf-content-core`, `content-schema/v1.0`, `R-057` 6+6 FP catalog, 7 `docs/30` recipes, `ddd4abbb...` canonical SHA-256 parity |
| `WP-301` | `AP-301-02-C` | `d76574e158bc19ab6276e80c8977e3dfa0dea5b9` | `82243c38f9c5b4a53360dec9fe47cebb` | `ACCEPT:WP-301`, `RC-R-100: PASS` (M3 generic provenance scope; `M8`/`M10` later), 10k-op fuzz conserved (`4d62c441...`; `M6-026` remains at `M6`) |
| `WP-302` | `AP-302-01-C` | `046e3de4bda30ed3743bd99df5a68ba1c521000d` | `8bbe7ee23e131825a6cdbed17fbc674b` | `independently_reviewed` — `wf-industry-core`, discrete-event scheduler, Extractor/Smelter/Assembler state machine, non-color diagnostics |
| `WP-302` | `AP-302-02-C` | `dac622d3a5515a853ddf5f0423f539fb8af0a1b7` | `8d60c084781a51a8f7f9a7e8eda6865a` | `ACCEPT:WP-302`, `POT-03: PASS` — `PASSIVE` vs `POWERED` compact belts; 100/500/1000 scaling curve strictly separated from correctness |
| `WP-303` | `AP-303-01-C` | `e2ba3224158667c962aca572642d33452948ac83` | `5a3e087134888ad32fb1abfea3aa8874` | `independently_reviewed` — `wf-power-core`, bounded logical graph (`MAX_NODES_PER_COMPONENT=256`), event-only rebuilds (`1 -> 1 -> 2`), `D-11` shedding comparison |
| `WP-303` | `AP-303-02-C` | `07dc0cbf33c5c177bffa08ee26a1e205fb066ae6` | `d18fdfd71d3b1fa554e1221c6cf40c3d` | `ACCEPT:WP-303` — fixed-point integer fuel (`600,000,000 mJ/coal`), `10 kW` `2+4+4` admitted, `14 kW` overload, restart SHA-256 `5639bfe4...` |
| `G-M3` | `AP-G-M3-01-C` | `79d1e9d3b02de4deb8f5249ad4ff8d868a1189f9` | `4ec1baa46ad182ffe5ffb91e99808570` | `G-M3/OUT-01: PASS` — rendering-free `wf-m3-integration` linking all 3 crates, 2 `component.mechanical_parts`, 5/5 conserved fault fixtures, zero hidden parallel budget |
| `G-M3` | `AP-G-M3-02-C` | *(this commit)* | `3f723cf320fe460236c08d70e4113685` | `G-M3/OUT-02: PASS`, `CLOSE:G-M3`, `ACCEPT:G-M3` — 5 M3 decisions recorded, frozen v1.0 candidate interfaces |

## 2. M3 Industrial Decisions (`G-M3/OUT-02`, Hard-Gate-First)

Recorded in [evidence/gates/M3/m3-industrial-decisions-record.v1.0.json](../evidence/gates/M3/m3-industrial-decisions-record.v1.0.json) with untouched frozen `planning/adopted-decision-contracts.v1.0.json`:

| Decision | Authority | Winner | Score | Measured Evidence Summary |
|---|---|---|---|---|
| `D-04` Belts | `A1` | `PASSIVE` | `465/500 (93.0)` | `0 kW`, 3 states (`[EMPTY]`/`[FULL]`/`[RUN]`), equal-geometry conserved vs `POWERED` (`375/500`, `1 kW`, 4 states) |
| `D-05` Capacity | `A1` | `SLOTS` | `440/500 (88.0)` | 1 UI field (`Storage full: needs 4 slots, limit is 3`), matches FP `stack_limit_candidate` vs `VOLUME`/`MASS` (`330/500`) |
| `D-06` Wood identifier | `A1` | `WOOD` | `500/500 (100.0)` | Canonical `resource.wood` (display `"Timber"`, alias `resource.timber -> resource.wood`; `C-005` remains candidate); `4,676` vs `34` repo hits across 633 `docs/`+`planning/` files vs `TIMBER` (`220/500`) |
| `D-11` Power shedding | `A1` | `PRIORITY` | `470/500 (94.0)` | `10/10 kW` utilized on `14 kW` overload, keeps critical tier-1 extractor full, 2 states vs `PROPORTIONAL` (`300/500`, `7/10 kW` integer floor, 3 states) |
| `D-40` Content schema | `A2` | `TYPED` | `500/500 (100.0)` | Fastest median (`2,195 us` vs `2,697 us` `JSON` / `2,937 us` `COMPILED`), smallest (`9,119 B`), git-diffable, structured field diagnostics, `7/7` rejected, lossless roundtrip |

**Frozen candidate interfaces for `M4`/`M5`:** `content-schema/v1.0`, `belt-interface/v1.0`, `power-interface/v1.0` (`canonical_fp_catalog_sha256 = ddd4abbb51ae480a7f85b1d9aaee7e6169da0a88f62f69b1576cd29b319af600`).

## 3. Unselected Future Decisions & Deferred Gates

- `D-01` (`M5`), `D-20` (`M8`), `D-21` (`M8`), `D-37` (`M5`, CMSP), and `D-39` (`M11`, Class `X`) remain unselected (`value_accepted = false`, `selection.value = null`) in frozen `planning/`.
- `RC-R-100` closes bounded `M3` generic provenance only (`M8` trade/theft and `M10` admin privacy regression remain later gates).
- `M6-026` remains owned by `M6` (10,000-op conservation fuzz pre-verified in `M3`).
- `CAP-16` remains `blocked`; `external_spend_usd = 0`; `public_release_authorized = false`.
- **Next Milestone:** `M4` requires explicit Director approval before starting.
