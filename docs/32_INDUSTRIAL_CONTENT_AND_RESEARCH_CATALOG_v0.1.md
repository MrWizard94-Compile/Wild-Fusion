# Wild Fusion — Industrial content, research and numerical design catalog
**Date:** 2026-12-08 | **Status:** Proposed candidate fixture, not frozen. Baseline c242cfba5b099f0b54ba165a2934c9040cf6952c.

Authoritative predecessor: 02 first playable, 08 economy, 12 pipeline, 29 release scope, 30 starter fixture, 31 world/content. The [structured catalog](../planning/industrial-catalog.v0.1.json) contains 40 item IDs, 12 technology IDs, 30 recipe IDs, 29 machine IDs, 34 non-machine construction definitions, 4 vehicle definitions and 107 asset briefs. No actual asset, production code or playtest is claimed. Separate gameplay, world, combat, flora/fauna, sound/music and full UI catalogs are still required.

## Namespace and numeric convention
Use resource.*, material.*, component.*, recipe.*, machine.*, build.*, vehicle.*, technology.* as candidate stable IDs. Preserve M6 item/recipe/build IDs, costs and timings from 30; machine station IDs receive explicit namespace in this projection, no save migration implied. resource.wood is the D-06 proposed canonical ID, label Timber. Fluid quantities are integer L in this fixture, not ordinary solid stack quantities; sample containers and industrial transfer require dedicated design. Item stack limits, costs, dimensions and all balance numbers are proposals. No fuel refund or resource regeneration implicit. All content changes remain data-defined.

## Research tree
Starter access is implicit; no research station in M6. Research lab may be built using M6 materials in M7 before the first research node; costs consumed atomically, progress persists, unlock idempotent and tied to D-13 ownership. No mandatory PvP or rare one-time loot. Technology inputs use manufactured samples, with survey discoveries providing optional routes/bonuses rather than mandatory scarce objects in this fixture.

| Node | Stage | Prerequisites | Costs | Duration (s) | Purpose |
|---|---:|---|---|---:|---|
| technology.starter | 0 | none | none | 0 | Initial M6 access; no research system required |
| technology.fabrication | 2 | technology.starter | 6 component.mechanical_parts; 2 component.basic_circuit | 30 | Press, lathe, sawmill, basic structural and routing upgrades |
| technology.survey | 2 | technology.starter | 2 component.basic_circuit; 4 component.wire | 25 | Survey station, mapping and deposit grades |
| technology.metallurgy | 2 | technology.fabrication | 4 material.iron_plate; 4 material.iron_rod | 45 | Alloy furnace, kiln, concrete and glass |
| technology.grid | 3 | technology.metallurgy | 4 material.steel_ingot; 8 component.wire | 45 | Cables, batteries, switches, substation |
| technology.freight | 3 | technology.metallurgy, technology.survey | 2 component.motor; 2 component.machine_frame | 60 | Roads, utility cart, freight truck, depot |
| technology.fluids | 3 | technology.metallurgy, technology.grid | 4 component.pipe; 1 component.motor | 50 | Pumps, tanks, valves, fluid transport |
| technology.chemistry | 4 | technology.fluids | 4 resource.crude_oil; 2 resource.sulfur; 2 material.glass | 75 | Refinery, chemical plant, polymers, rubber, insulation |
| technology.precision | 4 | technology.chemistry, technology.grid | 4 component.basic_circuit; 4 material.plastic; 4 material.glass | 90 | Advanced circuits, aluminum, servos, precision assembly |
| technology.rail | 5 | technology.freight, technology.grid | 12 material.steel_ingot; 4 component.motor; 4 component.basic_circuit | 100 | Rail, block signal, locomotive and wagon |
| technology.control | 5 | technology.precision | 4 component.advanced_circuit; 2 component.servo | 100 | Sensors, bounded declarative controller |
| technology.civilization | 6 | technology.rail, technology.control | 8 component.advanced_circuit; 8 component.machine_frame; 4 component.servo | 150 | Regional grid, freight hub, research array |

## Industrial recipes
M6 seven recipes preserved, 23 additional candidate recipes. No recipe grants net production without an explicit source or input; item counts are not conserved across declared transformations. Residue is a solid byproduct with bounded buffer; reprocess only when inputs available. No implicit discard. Press/lathe and advanced assembly introduce production routing rather than required M6 intermediates. Energy demand is rated active kW; utility devices and power supply require separate network fixture.

| Recipe | Station | Technology | Inputs | Outputs | s | kW |
|---|---|---|---|---|---:|---:|
| recipe.iron_ingot | machine.smelter | technology.starter | 4 resource.iron_ore; 1 resource.coal | 4 material.iron_ingot | 20 | 0 |
| recipe.copper_ingot | machine.smelter | technology.starter | 4 resource.copper_ore; 1 resource.coal | 4 material.copper_ingot | 20 | 0 |
| recipe.wire | machine.workbench | technology.starter | 1 material.copper_ingot | 2 component.wire | 3 | 0 |
| recipe.mechanical_parts_manual | machine.workbench | technology.starter | 2 material.iron_ingot; 1 resource.scrap | 1 component.mechanical_parts | 12 | 0 |
| recipe.mechanical_parts | machine.assembler | technology.starter | 2 material.iron_ingot | 1 component.mechanical_parts | 6 | 4 |
| recipe.basic_circuit | machine.assembler | technology.starter | 1 material.iron_ingot; 2 component.wire | 1 component.basic_circuit | 8 | 4 |
| recipe.conveyor_segment | machine.workbench | technology.starter | 1 material.iron_ingot; 1 component.mechanical_parts | 2 component.conveyor_segment | 5 | 0 |
| recipe.plank | machine.sawmill | technology.fabrication | 2 resource.wood | 4 material.plank | 8 | 3 |
| recipe.iron_plate | machine.press | technology.fabrication | 2 material.iron_ingot | 2 material.iron_plate | 6 | 5 |
| recipe.iron_rod | machine.lathe | technology.fabrication | 1 material.iron_ingot | 2 material.iron_rod | 6 | 4 |
| recipe.gear | machine.lathe | technology.fabrication | 2 material.iron_rod; 1 material.iron_plate | 1 component.gear | 8 | 4 |
| recipe.mechanical_parts_advanced | machine.assembler | technology.fabrication | 1 material.iron_plate; 1 material.iron_rod | 2 component.mechanical_parts | 8 | 4 |
| recipe.machine_frame | machine.assembler | technology.fabrication | 4 material.iron_plate; 2 component.mechanical_parts | 1 component.machine_frame | 10 | 4 |
| recipe.steel_ingot | machine.alloy_furnace | technology.metallurgy | 4 material.iron_ingot; 2 resource.coal | 4 material.steel_ingot | 30 | 8 |
| recipe.motor | machine.assembler | technology.metallurgy | 2 material.steel_ingot; 4 component.wire; 1 component.gear | 1 component.motor | 12 | 4 |
| recipe.pipe | machine.press | technology.metallurgy | 2 material.steel_ingot | 3 component.pipe | 8 | 5 |
| recipe.glass | machine.kiln | technology.metallurgy | 4 resource.silica | 4 material.glass | 24 | 6 |
| recipe.cement | machine.kiln | technology.metallurgy | 4 resource.limestone | 3 material.cement | 24 | 6 |
| recipe.concrete | machine.concrete_mixer | technology.metallurgy | 3 resource.stone; 1 material.cement; 2 resource.water | 4 material.concrete | 15 | 3 |
| recipe.iron_ingot_electric | machine.electric_furnace | technology.metallurgy | 4 resource.iron_ore | 4 material.iron_ingot | 15 | 6 |
| recipe.copper_ingot_electric | machine.electric_furnace | technology.metallurgy | 4 resource.copper_ore | 4 material.copper_ingot | 15 | 6 |
| recipe.plastic | machine.refinery | technology.chemistry | 6 resource.crude_oil | 4 material.plastic; 1 material.refinery_residue | 25 | 10 |
| recipe.rubber | machine.chemical_plant | technology.chemistry | 3 resource.crude_oil; 1 resource.sulfur; 2 resource.biomass | 3 material.rubber; 1 material.refinery_residue | 25 | 8 |
| recipe.cable | machine.assembler | technology.chemistry | 4 component.wire; 1 material.rubber | 4 component.cable | 8 | 4 |
| recipe.residue_reprocess | machine.chemical_plant | technology.chemistry | 4 material.refinery_residue; 2 resource.biomass | 1 material.plastic | 30 | 8 |
| recipe.aluminum_ingot | machine.electric_furnace | technology.precision | 4 resource.bauxite; 1 resource.coal | 2 material.aluminum_ingot | 30 | 6 |
| recipe.rare_earth_concentrate | machine.chemical_plant | technology.precision | 4 resource.rare_earth_ore; 2 resource.water | 2 material.rare_earth_concentrate; 1 material.refinery_residue | 30 | 8 |
| recipe.advanced_circuit | machine.precision_assembler | technology.precision | 2 component.basic_circuit; 1 material.glass; 2 material.plastic; 1 material.rare_earth_concentrate | 1 component.advanced_circuit | 20 | 10 |
| recipe.servo | machine.precision_assembler | technology.precision | 1 component.motor; 2 material.aluminum_ingot; 1 component.advanced_circuit | 1 component.servo | 20 | 10 |
| recipe.sensor | machine.precision_assembler | technology.control | 1 component.advanced_circuit; 1 material.glass; 2 component.cable | 2 component.sensor | 15 | 10 |

## Static reachability report
All 40 items, 12 tech nodes, 29 machines and 30 recipes reachable in a monotone fixed-point check starting with accessible raw-resource samples and starter tech. Research station existence, construction input availability, recipe station and unlock are checked; all costs and quantities positive integers, references resolve, active recipe kW <= station rated demand. This is not a resource-budget, power, transport, world accessibility or runtime test. Raw sample accessibility is an explicit hypothesis to validate. Structural and vehicle costs reference known items and unlocks; finite material availability and construction placement remain untested.

## Important remaining balancing questions
D-07 resource renewal/alternate sourcing, D-10 offline simulation, D-11 power allocation, D-13 ownership, D-40 schema/migration, precise per-era player labor and throughput, fuel/energy economics, recovery, logistics capacity, sustained loop exploits, and scarcity tests must be specified and validated before acceptance. The rail/control civilization gate is a candidate 1.0 requirement and depends on D-36; no silent deferral after freeze. D-35 still needs actual comparable art samples.
