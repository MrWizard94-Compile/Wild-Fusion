# Wild Fusion — First-playable bootstrap and balance fixture
**Status:** Proposed numerical fixture only; no game implementation or empirical test. Sources 02, 08, D-04, D-06, D-11.

## Resolve the bootstrap dependency
Document 02 includes mechanical parts and belts but does not require separate plate/rod items. Document 08 proposes plates/rods/gears and machine-building dependencies that can introduce a circular unlock. For M6 use only the existing six raw and six manufactured IDs, canonical candidate resource.wood (display Timber). Smelter is built from raw materials/scrap. Manually gather and smelt ore, craft wire at workbench, build generator/extractor/assembler without assembler-produced parts, and use a costly manual parts recipe to create the first belts. Automated parts are faster and avoid scarce scrap. Plate, rod, gear and advanced material families enter after M6. D-06 reference reconciliation remains open; this is a proposed fixture not a rename of original docs.

## Recipe fixture
All quantities are integer game units, durations in seconds; kW is logical power demand, not physics. Fuel is consumed per smelting batch; reserved inputs and outputs commit per accepted transaction policy.

| ID | Station | Inputs | Output | Seconds | kW |
|---|---|---|---|---:|---:|
| recipe.iron_ingot | smelter | 4 resource.iron_ore; 1 resource.coal | 4 material.iron_ingot | 20 | 0 |
| recipe.copper_ingot | smelter | 4 resource.copper_ore; 1 resource.coal | 4 material.copper_ingot | 20 | 0 |
| recipe.wire | workbench | 1 material.copper_ingot | 2 component.wire | 3 | 0 |
| recipe.mechanical_parts_manual | workbench | 2 material.iron_ingot; 1 resource.scrap | 1 component.mechanical_parts | 12 | 0 |
| recipe.mechanical_parts | assembler | 2 material.iron_ingot | 1 component.mechanical_parts | 6 | 4 |
| recipe.basic_circuit | assembler | 1 material.iron_ingot; 2 component.wire | 1 component.basic_circuit | 8 | 4 |
| recipe.conveyor_segment | workbench | 1 material.iron_ingot; 1 component.mechanical_parts | 2 component.conveyor_segment | 5 | 0 |

## Construction fixture
| Build | Cost |
|---|---|
| build.foundation | 4 resource.wood; 2 resource.stone |
| build.wall | 3 resource.wood |
| build.opening | 4 resource.wood |
| build.storage | 6 resource.wood; 2 resource.scrap |
| build.workbench | 6 resource.wood; 4 resource.stone; 2 resource.scrap |
| build.smelter | 12 resource.stone; 4 resource.scrap; 2 resource.wood |
| build.generator | 8 material.iron_ingot; 4 component.wire; 4 resource.scrap |
| build.extractor | 6 material.iron_ingot; 2 component.wire; 3 resource.scrap |
| build.assembler | 8 material.iron_ingot; 4 component.wire; 4 resource.scrap |
| build.power_node | 2 resource.wood; 1 component.wire |
| build.conveyor | 1 component.conveyor_segment |
| build.obstacle | 4 resource.wood; 2 resource.stone |

## Power and throughput example
One generator provides 10 kW for 60 seconds per coal (candidate); one extractor requires 2 kW and produces one ore per 3 seconds; one assembler requires 4 kW. Passive belt capacity 2 items/s. Extractor produces 20 ore/min; smelter batch 4 in 20 seconds gives 12 ingots/min and consumes 3 coal/min; assembler consumes 2 ingots per 6 seconds = 20 ingots/min, thus smelter is limiting at 6 mechanical parts/min, before other uses. Generator consumes 1 coal/min at full-cycle operation; combined minimum 4 coal/min when smelting at full throughput. Two smelters can process 24 ore/min and remove the first bottleneck, after which ore supply limits parts to 10/min. Generator covers extractor + assembler = 6 kW, 4 kW margin. These are ideal calculations, not measured simulation. Define partial batches, idle fuel, shutdown, reservation/refund and energy scheduling in future machine contract; no refund assumed.

## Validation to implement after freeze
- Reachability: starting six resources, seven recipes, twelve construction definitions; all recipe inputs and build inputs reachable by ID. This static check alone ignores station/technology ordering. Explicit order is workbench → smelter → wire/manual parts → generator/extractor/assembler → belts → automated output. No circular construction requirement in this fixture. Verify ordering via dependency simulation and resource budget.
- Check integer conservation per recipe, accounting for source, fuel, sinks and outputs; item-count changes are allowed only through declared recipes. Never treat generic item counts as mass conservation.
- Compare passive/powered belt fixture; power off mid-cycle, blocked output, topology removal, reconnect and crash; no duplicate or negative stock.
- Compare alternative starting material quantities, gather rates and goal timing with agent and optional real playtest evidence. Do not lock balance on this spreadsheet arithmetic alone.
- Exclude future plate/rod/gear/industrial fluid items from M6 manifest; preserve later catalog IDs as future scope.

The JSON fixture is intended for a future deterministic economy validator; no gameplay code or test harness added here.
