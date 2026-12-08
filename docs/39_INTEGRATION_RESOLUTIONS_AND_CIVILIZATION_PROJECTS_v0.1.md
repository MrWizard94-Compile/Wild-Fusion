# Wild Fusion — Integration resolutions and civilization projects
**Status:** Proposed, no accepted decisions. Sources 38 and prior catalogs. [Structured contracts](../planning/integration-contracts.v0.1.json).

| Issue | Disposition | Gate | Handling |
| --- | --- | --- | --- |
| IC-001 | specified_fixture | D-07/D-08 | 100-seed access and 2 independent essential sites; sulfur alternative; use ledger deposit counts but prove replenishment and actual access. |
| IC-002 | proposed_resolution | D-40 | 10 L typed sample canister, fabrication unlock, manual mixer service fill before pump technology; atomic typed volume, no solid conversion. |
| IC-003 | proposed_resolution | D-11/D-40 | Early wire edge 10 kW, substation 40 kW, later insulated cable edge 20 kW candidate; early wire stays valid. |
| IC-004 | proposed_resolution | D-24 | Abstract coal drive for cart/truck/locomotive; capacity and distance debit in fixture, integer milliunits accumulator, stop at zero. Wagon towed. |
| IC-005 | proposed_resolution | D-14 | Minimal two tool candidates separate from 12 industrial M6 IDs; hand gathering and nontradeable recovery fallback. |
| IC-006 | proposed_resolution | D-36 | M6 forest scenery only; exclude M7 hazard simulation/fauna from manifest. |
| IC-007 | proposed_resolution | D-40 | Server requires milestone AND technology AND profile/permissions; UI hiding insufficient. |
| IC-008 | specified_fixture | D-36 | Three project definitions, contribution costs, trial, persistent payoff and recovery. |
| IC-009 | proposed_resolution | D-12/D-23/D-36 | Mixed default exposed contests and protected core; major siege conditional alternative explicitly classify before freeze. |
| IC-010 | proposed_resolution | D-40 | Typed fluid input buffers mixer 20 L, refinery 60 L, chemical plant 40 L; one fluid type per buffer, drain/recover before switching; solid byproducts. |
| IC-011 | assigned | D-33/D-35 | File-level canonical ownership, shared references, source/export hashes; depends on style/capability. |
| IC-012 | specified_fixture | D-40 | Lab before first research; ledger models station and tech. Equipment station integration still required. |
| IC-013 | specified_fixture | D-07/D-36 | Executed quantity ledger plus negative missing-recipe case; spatial, concurrent, sustainable economy pending. |
| IC-014 | proposed_resolution | D-20/D-31 | One capability evaluator on query and commit; server filters private map/notifications, revoke invalidates cached/queued grants. |
| IC-015 | assigned | PLAN-002 | Incremental source index and full semantic disposition remain open. |

All 15 issues have proposed handling or an assigned task; none is closed. IC-011/015 still lack complete resolution specifications. Numeric fixtures subject to gates.

## Sample canister
10 L; 2 iron plates + 1 mechanical part, workbench 8s, fabrication. Durable owner and type/volume; filled cannot stack. Fill/deposit debit and credit atomically; reject incompatible type/overflow; recover in authorized storage. Mixer manual service port allows concrete before pump technology; crude seep sample before industrial extraction. Recipe/research reserve typed volume. Quantity model assumes sample access and excludes container acquisition/transport; later spatial/slot model must include it.

## Civilization projects
Register authorized owner and stable project ID. Versioned contribution escrow; consume costs exactly once at activation. Commission separately owned infrastructure; trial measures actual telemetry, then commit once. Solo-scale requirements, group optional. No required PvP victory or rare one-time reward. No material payout or hidden stat advantage; player usefulness still needs validation.
### project.regional_grid
- Cost: 24 material.steel_ingot, 16 component.wire, 8 component.basic_circuit, 4 component.machine_frame.
- Infrastructure: 2 machine.substation, 2 machine.battery, 2 machine.wind_generator.
- Trial: {"duration_seconds":300,"sites":2,"critical_load_kw":4,"interruption_seconds":60,"unserved_critical_seconds_max":0}.
- Phases: register and reserve contributions → commission infrastructure → run operational trial → commit verified completion.
- Payoff: Persistent grid reliability dashboard and authorized alerts; no free energy.
- Recovery: Release unconsumed escrow only; commissioned equipment remains owned; repeat after repair.
- Test: T-PROJECT-REGIONAL_GRID; asset: asset.project.regional_grid.

### project.freight_hub
- Cost: 20 material.steel_ingot, 4 component.motor, 4 component.machine_frame, 16 material.concrete.
- Infrastructure: 2 machine.rail_station, 1 vehicle.locomotive, 1 vehicle.freight_wagon, 10 build.rail_segment, 2 build.rail_signal.
- Trial: {"deliveries":3,"units_per_delivery":20,"cargo":"material.iron_ingot","min_route_m":40,"blocked_route_recoveries":1}.
- Phases: register and reserve contributions → commission infrastructure → run operational trial → commit verified completion.
- Payoff: Reusable route schedule and reliability dashboard; no duplicated cargo or free fuel.
- Recovery: Return undelivered cargo to authorized storage, no duplicate payout or construction refund.
- Test: T-PROJECT-FREIGHT_HUB; asset: asset.project.freight_hub.

### project.research_array
- Cost: 6 component.advanced_circuit, 4 component.servo, 4 component.sensor, 12 material.glass, 4 component.machine_frame.
- Infrastructure: 1 machine.research_lab, 1 machine.survey_station, 1 machine.controller.
- Trial: {"distinct_survey_records":3,"analysis_seconds":180,"min_power_kw":5,"restart_tests":1}.
- Phases: register and reserve contributions → commission infrastructure → run operational trial → commit verified completion.
- Payoff: Reusable survey comparison and process analysis; no generated resources or hidden combat advantage.
- Recovery: Persist progress and committed inputs; release unconsumed reservations; repeat with new samples.
- Test: T-PROJECT-RESEARCH_ARRAY; asset: asset.project.research_array.

40 m rail is minimal commissioning fixture, not regional shipping scale. D-36 requires endgame benefits, trials and repeatability validated; no silent scope cuts after freeze.
