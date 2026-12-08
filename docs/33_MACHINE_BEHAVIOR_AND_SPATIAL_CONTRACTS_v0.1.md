# Wild Fusion — Machine behavior, spatial and presentation contracts
**Status:** Proposed design contract for AI implementation after final freeze. See 05, 08, 14, 19, 23, 30, 32; all numeric values provisional.

## Common coordinate and build contract
Right-handed logical meters, Y up, front -Z, back +Z, left -X; engine adapters may convert coordinates without changing gameplay IDs. Machine placement grid candidate 2 m, 90-degree rotations for anchored devices (D-17). Asset local origin is ground-center. Footprint cells define width and depth; clearance 1 m on service side, not a claimed final balance target. Use logical collision/placement volume, never render mesh as authority. Ports have explicit type, direction, side and coordinates; socket connections require compatible media/direction and unoccupied endpoints, and authoritative topology update. Only service front requires user-access clearance; side ports need compatible connector clearance validated by placement tests. Preview returns exact cost, valid/blocked status and reason; server validates again and atomically commits cost/entity. Resource extractors also require eligible deposit, no duplicate deposit reservation. Deconstruction reconciles contents and pending jobs exactly once; refund ratio pending D-18/14.

## Authoritative batch state machine
States: disabled, idle, input_starved, power_starved, output_blocked, running, paused, faulted, pending_removal. Priority for display: pending_removal > faulted > disabled > paused > output_blocked > input_starved > power_starved > running > idle; retain independent reasons in diagnostics. A job records stable job ID, recipe/version, reserved input quantities, reserved output capacity, elapsed work, fuel debit/commit state, owning machine and transaction ID. Candidate reserve inputs and outputs atomically when eligible; no job starts if any output (including byproduct) cannot fit. Advance only with full allocated power/fuel under D-11; pause on power loss, do not accrue work or consume unallocated energy. On completion, consume reservation and commit outputs exactly once; repeated event or reconnect does not replay output. A recipe change while running requires finish or explicit cancellation; cancellation returns unconsumed inputs only to same authoritative container or a deterministic protected recovery container, releases output reservation, does not refund spent energy/fuel. Destruction cancels or completes according to committed state; no simultaneous refund and output. Crash restores job, reservations and progress from durable state; restart cannot reroll recipe or consume fuel twice. UI must distinguish predicted and confirmed status.

## Non-batch modes
- Manual station: one player-visible job per station/user lock candidate; no AFK infinite crafting; server validates recipe, access and ingredients; cancel on explicit action or incompatible disconnect policy, with exact reservation recovery.
- Source: extraction cycle reserves remaining deposit and output capacity, consumes power as specified, commits source debit and item together; pause when depleted or blocked. Candidate starter 1 ore/3s, quarry 4 stone/10s, deep drill 4 ore/12s; no free output across unload. Pump/source modes transfer L, not solid stacks; candidate pump water 4 L/s and pumpjack 2 L/s, rates limited by source/pipe/tank.
- Generator: starter 10 kW, coal cycle 60 s; no double debit on resume. Candidate generator burns only when enabled and has demand; spent fuel is never refunded; remainder persists. Wind generator output 0–12 kW based on bounded weather signal, no fuel consumption, exact curve D-33/D-11 pending. Network separates generation, allocation, demand, storage and loss. Battery candidate 10 kWh, 4 kW charge/discharge limit, 90% round-trip efficiency (derive separate charge/discharge accounting); prohibit same-step charge and discharge; clamp capacity; persistence saves energy and allocation version. Substation logical capacity candidate 40 kW; reject unsafe topology or mark overload, no free energy.
- Fluid network: type-tagged volumes, directional valves, bounded flow, tank candidate 1,000 L; no mixing different fluids in a component unless validated reaction recipe; invalid connection rejected; pump rate bounded by power, source, destination and edge capacity. Disconnect drains to authoritative recovery storage or explicitly recorded bounded spill; no silent discard. Residue is solid and follows batch buffer.
- Research: validate owner/prereqs/cost; reserve inputs, allocate 2 kW, progress and unlock atomically; no multiple owners gaining duplicate same transaction; member exit semantics D-13. Survey station marks known deposit records and confidence, never reveals private ownership data.
- Cargo: reserve source/destination capacities, one authority per manifest, durable transfer ID; blocked, in transit, delivered, cancelled/recovery states. Never unload to inaccessible or full destination. Controller: bounded declarative rules (comparison on typed local sensor, boolean gate, output toggle/priority), no executable scripts, maximum 16 rules and 4 evaluations/s/device candidate, deterministic order, fault on invalid cycle/range, visible cause, no permission bypass.

## Machine ledger
| Machine | Mode | W x H x D (m) | Max demand/generation kW | Asset silhouette |
|---|---|---|---|---|
| machine.workbench | manual | 4 x 1.2 x 2 | 0/0 | Broad timber bench, vise and tool tray |
| machine.smelter | batch | 4 x 2.4 x 4 | 0/0 | Insulated squat refractory furnace with visible feed and exhaust |
| machine.generator | generator | 4 x 1.8 x 4 | 0/10 | Compact rugged fuel generator with flywheel guard and exhaust |
| machine.extractor | source | 4 x 2.8 x 4 | 2/0 | Tripod drill head and rock-contact shaft |
| machine.assembler | batch | 4 x 2 x 4 | 4/0 | Enclosed reciprocating assembly head and product chute |
| machine.research_lab | research | 4 x 2.2 x 4 | 2/0 | Sealed test bench, instrument panel and sample rack |
| machine.press | batch | 4 x 2.5 x 4 | 5/0 | Heavy C-frame and guarded ram |
| machine.lathe | batch | 4 x 1.8 x 4 | 4/0 | Horizontal guarded spindle and tool carriage |
| machine.sawmill | batch | 6 x 1.8 x 4 | 3/0 | Roller bed and enclosed saw housing |
| machine.survey_station | survey | 4 x 2 x 2 | 2/0 | Tripod sensor mast and field terminal |
| machine.alloy_furnace | batch | 6 x 3.2 x 4 | 8/0 | Tall insulated crucible enclosure and pour channel |
| machine.kiln | batch | 6 x 2.8 x 4 | 6/0 | Long insulated chamber and refractory doors |
| machine.concrete_mixer | batch | 4 x 2.3 x 4 | 3/0 | Drum, stone hopper and water intake |
| machine.electric_furnace | batch | 4 x 2.5 x 4 | 6/0 | Insulated electric chamber, bus terminals and vent |
| machine.quarry | source | 8 x 4 x 8 | 8/0 | Tracked stationary cutter gantry and rock chute |
| machine.deep_drill | source | 6 x 5 x 6 | 8/0 | Tall drill tower and enclosed rotary drive |
| machine.substation | network | 4 x 2.2 x 4 | 0/0 | Guarded busbars, breaker cabinet and insulators |
| machine.battery | energy_store | 4 x 1.6 x 2 | 0/0 | Sealed modular battery cabinet with charge display |
| machine.wind_generator | generator | 6 x 8 x 6 | 0/12 | Lattice mast, three-blade rotor and service nacelle |
| machine.pump | fluid_source_or_transfer | 2 x 1 x 2 | 2/0 | Centrifugal pump casing and flange pair |
| machine.pumpjack | fluid_source | 6 x 4.5 x 6 | 5/0 | Counterweighted beam on guarded pedestal |
| machine.tank | fluid_store | 4 x 3 x 4 | 0/0 | Cylindrical bolted tank, level gauge and vent |
| machine.valve | fluid_network | 2 x 0.8 x 2 | 0/0 | Flanged isolation valve and visible position handle |
| machine.refinery | batch | 8 x 5 x 6 | 10/0 | Fractionating column, insulated manifold and residue bin |
| machine.chemical_plant | batch | 6 x 3.5 x 6 | 8/0 | Sealed process vessels, accessible gauges and containment tray |
| machine.precision_assembler | batch | 6 x 2.5 x 4 | 10/0 | Enclosed multi-axis cell, inspection window and precision feeder |
| machine.freight_depot | cargo | 8 x 3.5 x 8 | 3/0 | Loading bay canopy, dock bumpers and cargo console |
| machine.rail_station | cargo | 12 x 3.5 x 6 | 5/0 | Long platform, guarded loader and signal cabinet |
| machine.controller | control | 2 x 1.4 x 2 | 1/0 | Sealed logic cabinet with labeled I/O status panel |

Full cost, port positions, buffer sizes, technology, feature ID, UI and tests in industrial catalog. Fluid batch recipes require fluid in addition to item ports; recipes with multiple fluids need distinct input manifold semantics before implementation. Common presentation: idle static/no loop, running characteristic motion + spatial loop, blocked output icon and no flow, power-starved icon and subdued motion, fault signal + caption; never color-only. UI shows recipe, input/output/reservation, progress, demand/allocation, fault reason, permissions and relevant controls. Asset animation follows state; never drives simulation. Source export, collision, socket checks, LOD and runtime captures mandatory.

## Verification cases
T-MACHINE-COMMON: validate authoritative placement, cost, concurrent use, input reservation, blockage, power interruption, exact completion, cancel, removal, save/load, reconnect, retry, malformed command and invalid topology. Per-machine T-MACHINE-* adds mode-specific acceptance and actual visual/audio runtime evidence; T-RECIPE-* checks exact quantities/declared units, cycle, power/fuel and output capacity, interrupted/resumed state; these are test identifiers and protocol drafts, not executed tests. Mode-specific thresholds and test fixtures must be fully enumerated in PLAN-007. For workbench, storage and cargo tests use applicable mode cases, not unrelated batch assumptions.
