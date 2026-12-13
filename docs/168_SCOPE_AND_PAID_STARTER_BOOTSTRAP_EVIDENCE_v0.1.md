# D-36 scope and paid starter bootstrap evidence — bounded PF-04-A preparation

**Date:** 2026-12-13. Input HEAD `4cfa90e75e2338863ad4d72b5b896a6635fa3052`. Candidate preparation, not adoption. PLAN-001/002/003 prerequisites remain open; no production dispatch. No new registry, schema, runner, game code or requirement. Existing v0.52 remains intact. Prior creative commit [CI run 49160968553](https://github.com/MrWizard94-Compile/Wild-Fusion/actions/runs/49160968553) completed successfully, all steps green. That check does not exercise the unpinned concept generator or judge creative samples.

## 1. D-36 reference inventory and scope disposition

Executed dependency traversal directly against release-scope.v0.2 (blob 87f7f66d3a0e0432a303365601ae4d8992fd580f). Exactly 43 unique feature IDs; candidate BASE retains all 32 core and 4 conditional-core = 36. All selected feature dependencies retained, no cycle, zero missing feature edges. 292 definitions (273 core, 18 conditional, one deferred), 241 asset bundles (227 core, 14 conditional), 1292 delivery slots, 14 embedded machine variants. The existing ledger itself gives the per-ID disposition; this recommendation changes none of those IDs. This traversal is not proof that each recipe, art, locale, UX, case or supplemental overlay is accepted or that a playable path exists.

Recommend BASE retain F-030 rail, F-031 scheduled transport, F-032 controls, F-033 civilization together. All 18 conditional definitions retained as candidate: technology.rail/control/civilization; recipe.sensor; machine.rail_station/controller; build.rail_segment/rail_signal/sensor_block; vehicle.locomotive/freight_wagon; ui.routes/rail/controls/projects; project.regional_grid/freight_hub/research_array. Existing 14 conditional asset bundles and their slots likewise retained. No silent scope reduction or replacement endgame. Preserve all other core IDs. No VARIANT selected or scored; a bounded revised alternative would require complete per-ID diff, equivalent core payoff, actual resource envelope and authority before evaluation.

Seven explicitly deferred F-101–107 as already registered: global auctions/tax/complex economy; aircraft/drones/maritime/special cranes; full voxel/orbital; executable modding/global cross-server; complex NPC factions/voiced campaign; deep ecology/large-scale collapse; coastal/marine-specific systems. profile.high_risk remains separately deferred, not a launch-required profile or reason to skip other M8-004 checks. Nuclear/uranium and autonomous robotic cells are absent from current definitions; explicitly recommend excluding those absent features from launch rather than claiming they are already registered as deferred. Preserve existing precision components and controls. Optional hydration and bounded conflict remain D-14/D-12 phase choices, not silent deletions.

## 2. Executed paid bootstrap replay

The concurrent starter screen previously had 60/384 passing post-capital rows, but its capital collection is an abstract debit, not actual workshop construction. Here the existing economy-report.v0.2 ordered event trace is replayed for S0 arrival and S1 workshop, with finite source capacities, stack limits, serial processing, actual existing construction costs, station prerequisites, fuel and travel. This is independent author arithmetic against pinned data, not an independent reviewer or game execution.

Source pins:
- industrial-catalog.v0.1.json feee02107e1abe095ffa35ad94b1cadc85e44b2c
- world-catalog.v0.1.json 7bb2563e97108ca3d94f242209f7027e1b49ce8a
- economy-fixture.v0.2.json 9957b5fd97e9cae2eea75b75ae8e1d6d621fad0c
- economy-report.v0.2.json 3edfee7a891de20ee67a1fd6ccacc569dcca738a
- concurrent-starter-economy-screen.v0.1.json f8f380181c03c598dffecf5eccf3fbbd46d77a26

Reproduction method (executed in connector JavaScript, no full local shell checkout):
1. Read report.result.events indices 0–56 inclusive, last event recipe.basic_circuit batches 2; S0 ends at index 13. Start empty inventory, no equipment gratis beyond fixture assumptions, one deposit per M6 raw item at min or max catalog capacity; warehouse 12 stack slots. First attempt mistakenly used only 56 events; closing stock oracle rejected all 24 rows. Corrected the event boundary, not the oracle; retained this failure here.
2. For each source event, require finite remaining quantity, decrement source, add gathered stock. Manual time = quantity / yield_per_action * action_seconds (require exact whole action count). Automatic iron requires built generator and extractor, 3s/unit; consume generator cycle before progress. Every source event incurs travel = ceil(quantity/stack_capacity)*ceil(distance/2) + ceil(quantity/2) seconds, the existing 4m/s roundtrip plus handling proxy. This is per-event serial hauling, not actual terrain or conveyor timing.
3. For each build event, debit exact catalog cost * count from available stock, reject non-M6, increment built count; add explicit unvalidated placement-time sensitivity of 0, 5 or 15 seconds per piece. For each recipe, require built station, debit all inputs, advance exact batch duration, add exact outputs; powered work requires built generator, demand <=10kW, carry remaining fuel time, consume ceil(max(0, required_seconds - remainder)/60) coal cycles. No negative stock, no later-scope item, no excess 12-stack slot count. Check source conservation after every replay; source events are replayed as recorded, not player behavior.
4. Compare normalized nonzero final stock, raw gathered, builds, recipe batches and total work/powered seconds/generator coal against report.result.stages[1].cumulative; require exact equality and fuel conservation. Record first build, S0 completion, S1 completion, last whole event <=900s. Repeat the full 24-row matrix and require exact serialized equality. This is a conservative event-ledger storage screen; intermediate reservation semantics, per-machine buffers, terrain and actual checkpoint persistence not executed.

24 combinations: distances 16/64/128/180m; placement seconds 0/5/15; site capacity min/max. All 24 reconciled exact ledger and warehouse constraints; 24/24 first useful build within 900s, 20/24 S0 complete by 900s, 2/24 S1 complete by 900s (zero placement assumption only), 10/24 S1 by 1800s. Identical min/max capacity outcomes because the bootstrap fits one site for each input; no proof of actual accessible map location. Deterministic repeat equality. The 12 distinct distance/time rows below each occurred twice (min/max capacity).

| Distance m | Placement s/piece | First build s | Arrival s | Workshop s | Last whole event <=900s |
|---:|---:|---:|---:|---:|---:|
| 16 | 0 | 48 | 153 | 884 | 57 |
| 16 | 5 | 53 | 188 | 969 | 52 |
| 16 | 15 | 63 | 258 | 1139 | 48 |
| 64 | 0 | 120 | 369 | 1580 | 32 |
| 64 | 5 | 125 | 404 | 1665 | 30 |
| 64 | 15 | 135 | 474 | 1835 | 26 |
| 128 | 0 | 216 | 657 | 2508 | 18 |
| 128 | 5 | 221 | 692 | 2593 | 16 |
| 128 | 15 | 231 | 762 | 2763 | 15 |
| 180 | 0 | 294 | 891 | 3262 | 14 |
| 180 | 5 | 299 | 926 | 3347 | 12 |
| 180 | 15 | 309 | 996 | 3517 | 12 |

All normal rows: 577s original work, 17 placed pieces (0/85/255s sensitivity), peak seven stack slots, 100 powered seconds, two generator coal, 20s fuel remainder. Gathered 36 timber, 21 stone, 20 scrap, 44 iron ore, 15 coal, 8 copper ore. Closing positive stock: one stone, one scrap, two iron ingots, six mechanical parts, two basic circuits. Builds: one each workbench, opening, storage, smelter, generator, extractor, assembler; two foundations/walls/power nodes each; four conveyors. Batches: iron 11, copper 2, wire 8, parts 8, conveyor 2, circuits 2. Every nonzero field matches the historical exact oracle. No finished tool/recipe/item granted by this replay.

Four additional actual negative probes detected: omit generator coal debit (two unexpected coal at closing); remove available coal (source exhausted); one-slot warehouse (capacity); duplicate one circuit (three vs two at closing). These are arithmetic fault controls, not a runtime transaction claim. Initial 56-event failure was independently informative: a truncated workload cannot be accepted just because all earlier debits balance.

## 3. Bounded viable candidate and honest remaining integration gap

J-01 requires one durable useful improvement in 15 minutes, not full automation. At 16m with 5–15s placement sensitivity, first build in 53–63s and S0 in 188–258s, S1 in 969–1139s. At 64m/5s, S1 1665s. No daily deadline or mandatory login; longer variants need retained checkpoints and actual save/rejoin proof. 180m/15s S0 exceeds 900s but first build occurs within 900s. No evidence for traversal hazards, collision, equip costs, placement correctness, network, actual belt transfer, power topology, user comprehension or accepted source geometry. Zero-placement rows are lower-bound controls only. Choose no new final rate.

Re-inspected existing CI-replayed 384-row concurrent starter fixture: 60 passes (20 manual, 40 automated), by distance 28/128 at 16m, 20/128 at 64m, 12/128 at 128m. Matched passing post-capital candidates at 16m, 1800s session, 60 coal/player-day finite reserve, 12 slots, carry one, max site capacity:
- Manual: 30/30 modeled days, 35,158s elapsed, 15,358s active operator, worst day 1212s, 210 generator coal, 1125 smelter coal, 465 coal left.
- Automated (60s relocation): 30/30 days, 41,187s elapsed, 10,587s active operator, worst day 1442s, 390 generator coal, 1125 smelter coal, 285 coal left; six relocations. Automation reduces active labor by 4771s (31.1%) but increases elapsed time by 6029s (17.1%) in this model. Both deliver 900 each mechanical parts, circuits and iron ingots. Peak 8 slots.
- Both use prior proxy initial raw capital 40 timber/24 stone/24 scrap/44 iron/15 coal/8 copper and empty opening stock; this exact bootstrap instead uses 36/21/20/44/15/8 and retains outputs and fuel remainder. Do not sum the old proxy and new bootstrap or claim an integrated campaign pass: source layout/depletion and carried inventory/fuel must be handed across in a single model. A real 30-day daily-output target is not a gameplay attendance requirement.

These two linked but separate positive screens establish a plausible candidate route and an explicit bounded next test, not completed PF-04. The next integrated proof must use one opening state, real finite site layout and travel/outage, paid capital, carried stock, powered/blocked machinery, actual transport, resource depletion, useful output and no free capital. Preserve all failed regional and freight scenarios; if the fixed bounded comparison fails, report blocker rather than iterate speculative systems.

## 4. Remaining six conflict dispositions

EW-01: M6 ledger has no industrial water/plate/rod or fluid network; optional survival hydration not prohibited, D-14 later. Exact replay uses M6 only. EW-02: actual catalog sulfur is geothermal-only (capacity 60–300); two geothermal sites cannot establish multi-biome access. Preserve two explicit candidate paths: alternate low-grade coal basin source or explicit reviewed equivalent source rule, require safe no-sulfur-gear path and actual capacity; no new catalog entry selected. EW-03: scope exclusions as §1, preserve precision/controls. EW-04: coast/maritime deferred independently of survival refill. EW-05: exact starter conservation verified only within seven M6 recipes; no general recycling or residue proof, later D-40 full cycle/capacity oracle. EW-06: finite source counts are not actual geography/fairness, test independent routes with outage and solo/group access at owner phase; no supported player count. D-36 approved envelope, D-43 named locale and translation/review feasibility, PLAN-003 distinct visual/listening reviews, PF-01 governance and PF-02 semantic adoption remain open.

## 5. Acceptance boundary

Actual 24 paid bootstrap arithmetic replays, four detected negative mutations, one corrected event-boundary mistake, exact BASE feature dependency traversal, and two documented prior post-capital comparators. No score or adopted D-36 value, no changed threshold or scope, no final recipe/rate, no claim runtime proof. No independently accepted PLAN gates or decisions. Source-verified CI is not independent reviewer acceptance; branch-rule and mirror enforcement remain unresolved. Keep all original pinned artifacts and failed rows. This record narrows one substantive feasibility gap, not an additional planning platform.
