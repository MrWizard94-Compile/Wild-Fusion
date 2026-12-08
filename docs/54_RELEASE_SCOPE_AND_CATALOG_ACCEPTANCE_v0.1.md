# Wild Fusion — Candidate release-scope manifest and per-definition acceptance
**Status:** Draft, not a frozen shipping promise. [Release manifest](../planning/release-scope.v0.1.json), [catalog assertions](../planning/catalog-assertions.v0.1.json).

All 43 feature families, 292 gameplay/presentation definitions (including five M6 embedded interfaces) and 241 asset bundles are registered by scope, source blob, owner, candidate disposition and case references. 531 individually instantiated assertion statements specify expected catalog values, constraints and failure checks. Asset ownership slots remain under 44. No actual runtime assertions executed.

## Release scope
- core_candidate: 32 feature families.
- conditional_core_candidate: 4 feature families.
- deferred_candidate: 7 feature families.
Rail, scheduled routes, bounded controls and civilization projects are conditional-core candidates: either accept connected dependencies or explicitly reconcile the intended endgame before freeze. Other core candidates not approved yet. Seven deferred feature families remain outside candidate base launch. High-risk profile is deferred. Major core siege, hydration/nutrition and extra robotics are explicit decision issues, not assumed launch content.

## Example assertion semantics
### recipe.plastic
- At machine.refinery, technology.chemistry, reserve/debit 6 resource.crude_oil; commit 4 material.plastic, 1 material.refinery_residue once after 25s at 10kW.
- Insufficient input, wrong station, unavailable technology, full output, insufficient power and retries cannot generate free/duplicated output; all byproducts accounted.
Cases: M7-003.

### machine.assembler
- Dimensions 4×2×4m; footprint 2×2 cells; clearance 1m; debit 8 material.iron_ingot, 4 component.wire, 4 resource.scrap once; enforce scope/unlock/permission and collisions.
- Each declared typed port matches authored runtime socket item_in:item/in@-2,0.65,0; item_out:item/out@2,0.65,0; power:power/in@0.5,1,2; reject incompatible connection.
- Mode batch, input 8 slots/output 8 slots; demand ≤4kW, generation ≤0kW; operational state and valid recipes/role; restart and removal conserve contents.
Cases: M6-011.

### vehicle.freight_truck
- 48 slots, dimensions 3×3×7m, build 12 material.steel_ingot, 3 component.motor, 3 component.machine_frame, 2 component.basic_circuit; one cargo owner through load, move, unload and restart.
- Speed cap 20m/s; 20 fuel capacity, 2 units/km; wagon towed only; stop safely at fuel zero; no unauthorized movement.
Cases: M7-011.

### fauna.mossback
- passive grazer; HP 45, speed cap 5m/s, damage 0, awareness 18m, pursuit ≤0s, cap 12/region; passive cannot attack.
- Activation/dormancy/migration cannot duplicate population; warning, retreat and habitat limits readable.
Cases: M7-009.

### project.regional_grid
- Pay 24 material.steel_ingot, 16 component.wire, 8 component.basic_circuit, 4 component.machine_frame exactly once; required 2 machine.substation, 2 machine.battery, 2 machine.wind_generator separately owned; verify {"duration_seconds":300,"sites":2,"critical_load_kw":4,"interruption_seconds":60,"unserved_critical_seconds_max":0} with actual telemetry.
- Persistent grid reliability dashboard and authorized alerts; no free energy.; recovery: Release unconsumed escrow only; commissioned equipment remains owned; repeat after repair.; retry cannot duplicate contribution, output or refund.
Cases: M9-004.

## Catalog audit findings
### CAT-01: Machine-specific inspector IDs are logical variants not registered full screens
Map variants to ui.machine_inspector with per-mode fields; define missing state contracts, localization and test traces before freeze.
Affected records: ["ui.machine.manual","ui.machine.batch","ui.machine.generator","ui.machine.source","ui.machine.research","ui.machine.survey","ui.machine.network","ui.machine.energy_store","ui.machine.fluid_source_or_transfer","ui.machine.fluid_source","ui.machine.fluid_store","ui.machine.fluid_network","ui.machine.cargo","ui.machine.control"].

### CAT-02: Starter forest includes later-stage resources/hazards
Scope-filter generation/manifest, not merely UI. Forest scenic water/wetness allowed without interactive M7 fluids/hazards.
Affected records: [{"biome":"biome.temperate_forest","id":"resource.water"},{"biome":"biome.temperate_forest","id":"resource.biomass"},{"biome":"biome.temperate_forest","id":"resource.silica"},{"biome":"biome.temperate_forest","id":"hazard.wet_ground"},{"biome":"biome.temperate_forest","id":"hazard.storm"}].

### CAT-03: Shared assembler has M7 recipes, precision assembler M9 recipe
Recipe milestone AND tech gating independently of station scope; negative test at each stage.
Affected records: ["recipe.mechanical_parts_advanced","recipe.machine_frame","recipe.motor","recipe.cable","recipe.sensor"].

### CAT-04: Asset bundle/slot owner may precede later animation/equipment variants
Stage-specific subdeliverables; do not claim entire later clip set accepted at M6.
Affected records: ["character.frontier_worker","ui.machine_inspector"].

### CAT-05: Candidate later content linked to earlier or differently scoped feature WP
Explicit milestone gate owner is temporary; create precise extension subpacket at later milestone.
Affected records: [].

### CAT-06: Machine socket bounds review
Confirm actual geometry/socket coordinate convention, clearance and authored asset; no automatic correction based only on bounds.
Affected records: [].
Bounds checks are screening, not proof of incorrect geometry. Some intentional connector projections may be valid. Must reconcile actual socket authoring, dimensions and clearance, not silently resize models. Candidate metadata does not establish a shipping renderer or test harness. All case and asset references checked for existence, no acceptance implied. Scope inheritance and per-entry coverage need further semantic review.
