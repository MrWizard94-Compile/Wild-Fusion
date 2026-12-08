# Wild Fusion — Economy and world requirement normalization
**Status:** Draft partial semantic review. [Requirements v0.8](../planning/requirements.v0.8.json), [test families v0.7](../planning/tests.v0.7.json), [bindings v0.11](../planning/work-package-bindings.v0.11.json).

| Source | Nonblank | Mapped | Structural | Unresolved |
|---|---:|---:|---:|---:|
| docs/08_RESOURCE_ECONOMY_AND_RECIPE_CATALOG_v0.1.md | 225 | 197 | 28 | 0 |
| docs/09_WORLD_GENERATION_AND_ENVIRONMENT_v0.1.md | 159 | 135 | 24 | 0 |

18 new candidate requirements; 170 total. Source line dispositions do not prove exhaustive atomic extraction.

| ID | Obligation | Families |
|---|---|---|
| R-153 | Essential resources sustainable and legible; useful automation, geography and bottlenecks without grind or monopoly; authoritative and auditable data-driven recipes | T-ECONOMY, T-CONTENT, T-PLAY-JOURNEY |
| R-154 | Distinguish raw/refined/components/capital/consumables/knowledge; explicit first-playable scope, stable canonical wood ID and migration; broader catalogs candidates not implied launch content | T-CONTENT, T-STARTER-SCOPE |
| R-155 | Starter manual bootstrap then fuel smelter, generator, extractor, assembler, conveyors; identify bottleneck and expand visibly; compare passive/powered belts | T-FIRST-LOOP, T-DIAGNOSTICS, T-POWER |
| R-156 | Recipe definitions specify versions, integer quantities, outputs/byproducts, duration, compatibility, energy, unlock, category and balance metadata; atomic reservation and no free positive cycle | T-CONTENT, T-TRANSACTIONS, T-ECONOMY |
| R-157 | Each machine family solves distinct gameplay problem; scope progression explicit; logistics stack capacity, permissions, filters and no silent overflow; deterministic backpressure and removal | T-LOGISTICS, T-TRANSACTIONS, T-CONTENT |
| R-158 | Power capacity/storage/priority and documented shedding; fluids after first playable, typed volume with explicit mixing/overflow; no waveform or particle requirement | T-POWER, T-FLUID |
| R-159 | Research inputs relate to technology, industry and exploration, with personal/group/settlement ownership; no mandatory trivial repetition or member-presence lock | T-ECONOMY, T-SOCIETY |
| R-160 | Measure sources/sinks, stocks, depletion, utilization, throughput, concentration and exchange; balance graph validates unreachable inputs, unlocks, positive cycles, waste and bootstrap depth | T-ECONOMY, T-CONTENT |
| R-161 | Verify solo and small groups, alternate essential access, short-session improvement, transaction integrity and clear bottlenecks; keep open decisions evidence-based | T-PLAY-JOURNEY, T-ECONOMY, T-TRANSACTIONS |
| R-162 | World geography shapes industrial opportunity, constraints, travel, trade and alternate counterplay; bounded frontier setting and tone remain provisional | T-WORLD-SEED, T-CREATIVE, T-PLAY-JOURNEY |
| R-163 | Logical regions independent of render tiles; benchmark granularities; explicit unloaded/active/warm/dormant/loading state and single-owner transitions | T-WORLD-SEED, T-SAVE-CRASH, T-SERVER-PERF |
| R-164 | Biome diversity has meaningful advantages and constraints; one compact M6 biome; no essential resource exclusively inaccessible by biome, multiple regions or alternative acquisition | T-WORLD-SEED, T-ECONOMY |
| R-165 | Survey conveys approximate deposit type/location/depth/grade/difficulty/confidence; terrain slopes, wetness, elevation and bounded persistent changes govern traversal and buildability | T-WORLD-SEED, T-BUILD |
| R-166 | Weather, temperature, water, local signals, hazards and day/night yield choices, not arbitrary constant penalties; telegraph and provide alternate counterplay | T-HAZARD, T-FAUNA, T-PLAY-JOURNEY |
| R-167 | POIs reusable templates with placement, loot budgets, interactions and localization; exploration capability progresses via tools and maps, private information protected | T-WORLD-SEED, T-SOCIETY, T-UX-ACCESS |
| R-168 | Spawn fairness considers resource distance, terrain, water where in scope, alternate routes, existing claims, camping and population; safe respawn protects private coordinates | T-WORLD-SEED, T-PLAYER, T-SOCIETY |
| R-169 | Seed/version/content/region metadata, terrain deltas, depletion, POI, ownership and environmental state persist; generator update never silently regenerates existing region | T-WORLD-SEED, T-SAVE-CRASH, T-CONTENT |
| R-170 | Client presentation and simulation activation separate; relevant distant systems bounded; region boundaries preserve collision/ownership, logistics and state; test restart, surveying, comparable starts and alternate routes | T-WORLD-SEED, T-SERVER-PERF, T-CARGO, T-SAVE-CRASH |

## Explicit reconciliation issues
| ID | Conflict | Decision | Candidate treatment |
|---|---|---|---|
| EW-01 | 08 lists FP water, plate/rod and alternative recipe inputs; 02 and 30 exclude industrial water/plate/rod and set exact starter recipes | D-06/D-14/D-36 | Keep 02 starter boundary, water scenery only; no hydration system; 30 exact candidate numerical fixture. Water as typed M7 sample. |
| EW-02 | 09 requires essentials not exclusive to one biome; sulfur catalog geothermal only | D-07/D-08 | Two separate geothermal regions and a safe public approach meet geographic resilience but not literal multi-biome rule; propose low-grade sulfur seam in coal basin (catalog change and art/terrain review) or explicit alternative source. Test both; no silent acceptance. |
| EW-03 | 08 mentions uranium, drones/robotic cells and broader consumables; 29 defers or omits | D-36 | No nuclear, aircraft or robotics expansion by implication; explicit deferred classification, preserve bounded control. |
| EW-04 | 09 includes coastal and survival refill; scope 29 defers coast, no hydration | D-14/D-36 | Keep five biome candidate, coast/waterways transport deferred; M6 dry-land survival baseline. |
| EW-05 | 08 expects positive-cycle and byproduct checks; prior arithmetic ledger excludes reprocess recipe and assumes storage | D-40 | Add explicit cycle and residue capacity audit; no claim full economy safety from reachability. |
| EW-06 | 09 starting fairness and persistent population vs 61 abstract reserve counts | D-07/D-08/D-15 | Test candidate spatial fixtures with two distinct resource regions, safe corridors, one unavailable site; actual generator, settlement capacity, travel and player fairness require evidence. |
None accepted. Preserve first playable and existing base catalog; source 08 illustrative quantities and 09 broader biome examples do not override boundary. Sulfur alternative requires explicit content decision; two sites in one biome alone do not settle cross-biome requirement.
