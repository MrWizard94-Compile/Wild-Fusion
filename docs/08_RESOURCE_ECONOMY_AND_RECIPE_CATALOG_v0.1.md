# WILD FUSION
## Resource Economy and Recipe Catalog

**Document:** Detailed Economy Design  
**Version:** 0.1  
**Status:** Draft; quantities and rates are balance candidates, not final values.  
**Authority:** GDD v0.1 and First Playable Specification v0.1.

## 1. Economy design objectives

The economy must create meaningful reasons to explore, build, specialize, transport, trade, and defend infrastructure. It must not become an accounting chore or a grind wall.

Design objectives:

1. Every essential resource has a legible purpose and at least one sustainable acquisition path.
2. Early automation removes repetitive labor but does not remove all decisions.
3. Logistics capacity, power, land, and machine throughput create understandable bottlenecks.
4. Resource geography encourages transport and cooperation without creating permanent single-point monopolies.
5. Items remain useful across multiple recipes or systems wherever practical.
6. All production and inventory changes are server-authoritative and auditable.
7. Recipe data is externalized from machine code and can be validated before entering a build.

## 2. Economy layers

| Layer | Player question | Typical contents |
|---|---|---|
| Raw resources | What must I find or extract? | Timber, stone, ore, coal, water, salvage |
| Refined materials | What must I process? | Ingots, planks, glass, concrete, fuel |
| Components | What must I manufacture? | Plates, rods, gears, wire, circuits, motors |
| Capital goods | What infrastructure can I build? | Extractors, assemblers, generators, transport, vehicles |
| Consumables | What do I use, replenish, or risk losing? | Food, medical supplies, ammunition, fuel, repair supplies |
| Knowledge inputs | What lets me research new capabilities? | Survey records, samples, recovered technical data, manufactured research kits |

Avoid creating separate currencies for every system. A research item should represent a meaningful physical or informational input, not a generic number with no world presence.

## 3. Resource catalog

The following is the proposed full-game catalog direction. It is intentionally broader than the first playable. **FP** means a candidate first-playable item already present in the earlier specification. **Later** means excluded from first playable unless a formal scope change is approved.

### 3.1 Raw resources

| Stable ID | Display name | Source / geography | Main uses | Scope |
|---|---|---|---|---|
| `resource.timber` | Timber | Trees, salvage | Foundations, handles, early structures, biomass | FP (`resource.wood` alias to reconcile) |
| `resource.stone` | Stone | Surface outcrops, quarries | Foundations, simple tools, aggregate | FP |
| `resource.iron_ore` | Iron ore | Rock deposits, exposed seams | Iron materials | FP |
| `resource.copper_ore` | Copper ore | Veins, rocky formations | Conductive materials | FP |
| `resource.coal` | Coal | Sedimentary seams | Smelting and generator fuel | FP |
| `resource.scrap` | Scrap | Wrecks, abandoned facilities | Starter components, recycling | FP |
| `resource.water` | Water | Rivers, aquifers, lakes | Survival, cooling, later processing | FP as survival/refill only; industrial fluid later |
| `resource.silica` | Silica | Sand deposits, quartz-bearing rock | Glass, electronics later | Later |
| `resource.limestone` | Limestone | Sedimentary formations | Cement, flux, construction materials | Later |
| `resource.sulfur` | Sulfur | Geothermal/volcanic zones, mineral seams | Chemicals, industrial reagents, selected ammunition later | Later |
| `resource.crude_oil` | Crude oil | Subsurface reservoirs | Fuel and petrochemicals | Later |
| `resource.biomass` | Biomass | Forestry and organic waste | Compost, fuel, chemical feedstock | Later |
| `resource.bauxite` | Bauxite | Weathered deposits | Aluminum | Later |
| `resource.rare_earth_ore` | Rare-earth ore | Limited geological formations | Advanced motors/electronics | Later |
| `resource.uranium_ore` | Uranium-bearing ore | Restricted deposits | Advanced energy systems, only if design proves necessary | Future / optional |

**ID reconciliation required:** the existing first-playable document uses `resource.wood`; this document proposes `resource.timber`. Do not rename silently. Choose one canonical ID before content schema freeze and provide a migration/alias if any data has already shipped.

### 3.2 Refined materials

| Stable ID | Display name | Inputs / process | Main uses | Scope |
|---|---|---|---|---|
| `material.iron_ingot` | Iron ingot | Iron ore + smelting energy | Plates, rods, tools, machine frames | FP |
| `material.copper_ingot` | Copper ingot | Copper ore + smelting energy | Wire and electrical parts | FP |
| `material.iron_plate` | Iron plate | Iron ingot, rolling/pressing | Frames, structures, machines | FP candidate |
| `material.iron_rod` | Iron rod | Iron ingot, shaping | Gears, shafts, fasteners | FP candidate |
| `material.plank` | Plank | Timber, sawmill | Construction, crates, early equipment | Later unless needed for starter building |
| `material.steel_ingot` | Steel ingot | Iron + carbon input, furnace | Heavy machines, rail, vehicles | Later |
| `material.glass` | Glass | Silica + heat | Windows, optics, electronics | Later |
| `material.concrete` | Concrete | Aggregate + binder + water | Foundations, heavy structures | Later |
| `material.rubber` | Rubber | Oil/biomass processing | Belts, tires, seals | Later |
| `material.plastic` | Polymer | Oil processing | Housings, pipes, electronics | Later |
| `material.aluminum_ingot` | Aluminum ingot | Bauxite refining | Light frames, vehicles, aircraft/drones | Later |

### 3.3 Components

| Stable ID | Display name | Typical inputs | Main uses | Scope |
|---|---|---|---|---|
| `component.mechanical_parts` | Mechanical parts | Plates + rods/gears | Machine construction and repair | FP |
| `component.wire` | Wire | Copper ingot | Power and circuits | FP |
| `component.basic_circuit` | Basic circuit | Wire + plate / electronic substrate | Assembler, control devices | FP candidate |
| `component.conveyor_segment` | Conveyor segment | Plate + mechanical parts | Item transport | FP |
| `component.gear` | Gear | Rod/plate | Motion transfer, machines | Later or hidden intermediate |
| `component.cable` | Cable | Wire + insulating material | Power distribution | Later |
| `component.motor` | Motor | Copper + steel/mechanical parts | Extractors, vehicles, advanced equipment | Later |
| `component.machine_frame` | Machine frame | Plates + mechanical parts | Industrial machines | Later |
| `component.pipe` | Pipe | Metal/plastic | Fluids | Later |
| `component.advanced_circuit` | Advanced circuit | Basic circuits + refined materials | Robotics, control systems | Later |
| `component.servo` | Servo actuator | Motor + precision parts | Robotics and automated logistics | Later |

### 3.4 Consumables, equipment, and capital goods

Keep these categories distinct in definitions and balance tools. Examples include food/water, bandages/medical supplies, fuel, repair kits, tools, protective equipment, weapons, ammunition, storage, generators, extractors, vehicles, and research stations. Their exact catalogs require separate combat, survival, and vehicle design reviews; do not let the industrial recipe catalog silently define combat balance.

## 4. First-playable economic loop

The existing First Playable Specification remains authoritative. The following is a clarified target sequence, with one provisional implementation choice to eliminate the current smelter/power ambiguity:

1. The player manually gathers timber/wood, stone, scrap, iron ore, copper ore, and coal.
2. A workbench supports starter tools, basic construction, and the components needed to establish the first production equipment.
3. A fuel-fired smelter converts iron and copper ore into ingots. It has no electrical dependency in this milestone.
4. A coal generator powers the electrical network.
5. The powered extractor automates extraction from a deposit.
6. The powered assembler manufactures selected intermediate components and machine parts.
7. Conveyors move item batches between machines and containers. For the first playable they may be passive/logically driven to avoid coupling belt transport to the electrical model; validate whether this feels coherent before locking.
8. The player diagnoses one real bottleneck: missing input, blocked output, or insufficient electrical supply.
9. The player expands the production line and creates a visible improvement.

**Open design choice:** passive versus powered conveyor transport. Test both in a small greybox. Do not add a second fuel or energy model to every machine merely to make the chain appear more complex.

## 5. Candidate recipe graph

Recipes below are illustrative relationships, not final quantities or times. The balance simulator should be able to change quantities, durations, energy, and machine compatibility without source-code changes.

### 5.1 Early materials

| Recipe ID | Inputs | Output | Machine / method | Design purpose |
|---|---|---|---|---|
| `recipe.iron_ingot` | Iron ore + smelting fuel/energy | Iron ingot | Smelter | Core structural metal |
| `recipe.copper_ingot` | Copper ore + smelting fuel/energy | Copper ingot | Smelter | Core electrical metal |
| `recipe.iron_plate` | Iron ingot | Iron plate | Workbench early; press later | Flat structural component |
| `recipe.iron_rod` | Iron ingot | Iron rod | Workbench early; lathe later | Shafts and fasteners |
| `recipe.wire` | Copper ingot | Wire | Workbench early; wire machine later | Electrical distribution |
| `recipe.mechanical_parts` | Iron plate + iron rod or gear | Mechanical parts | Assembler | General machine component |
| `recipe.basic_circuit` | Wire + conductive/structural component | Basic circuit | Assembler | Automation/control progression |
| `recipe.conveyor_segment` | Iron plate + mechanical parts | Conveyor segment | Workbench/assembler | Physical logistics |

### 5.2 Midgame direction

| Recipe family | Required concepts | Enables |
|---|---|---|
| Steel production | Alloying, furnace control, carbon source | Heavy construction, rail, large machines |
| Motor production | Coils, steel parts, precision assembly | Vehicles, pumps, powered logistics |
| Chemical refining | Crude feedstock, process fluids, catalysts/byproducts | Plastics, rubber, industrial reagents |
| Glass/electronics | Silica, controlled heat, refined conductors | Sensors, advanced circuits, optics |
| Concrete production | Aggregate, binder, water, batching | Foundations and heavy infrastructure |
| Precision manufacturing | Advanced machine tools and tolerances | Robotics and high-tier equipment |

### 5.3 Recipe requirements

Every recipe definition must contain:

- `id`, `schema_version`, `content_version`.
- Input item IDs and integer quantities.
- Output item IDs and integer quantities.
- Optional byproducts and waste outputs.
- Base duration and throughput interpretation.
- Required machine family and compatible variants.
- Power/fuel requirements expressed in a documented unit.
- Technology prerequisite IDs.
- Optional environment/process constraints.
- Recipe category, display name localization key, and icon reference.
- Balance metadata: intended tier, role, expected bottleneck, and test notes.

Recipe rules:

- Inputs are reserved/consumed and outputs committed atomically.
- A recipe cannot consume an item that is also created from the same incomplete operation unless explicitly designed as a closed-loop process.
- Byproducts must have a sink or a clear storage/overflow policy.
- All outputs are bounded integer quantities unless a later fluid/continuous-process system explicitly requires fixed-point quantities.
- Recipes do not grant research merely by repeating an unlimited trivial action.

## 6. Machine family progression

| Family | Early implementation | Later variants | Gameplay problem introduced |
|---|---|---|---|
| Extraction | Manual tools; one powered extractor | Deep drill, quarry, pumpjack | Deposit location, depletion, power, maintenance |
| Thermal processing | Fuel-fired smelter | Electric furnace, alloy furnace, kiln | Fuel routing, throughput, heat capacity abstracted |
| Mechanical assembly | Assembler | Precision assembler, robotic cell | Input ratio, recipe selection, output logistics |
| Electrical | Generator and simple poles | Substation, battery, transformer-like capacity nodes | Supply/demand, priority, storage |
| Logistics | Belts, containers | Splitters, filters, loaders, drones | Throughput, route design, congestion |
| Chemical | None in first playable | Refinery, chemical plant, fluid tanks | Fluid networks, dangerous processes, byproducts |
| Fabrication | Workbench | Press, lathe, foundry, additive fabrication | Specialized intermediate production |
| Research | None or simple terminal in first playable | Research lab, survey station | Physical research inputs and group unlocks |
| Transport | Player carry and simple carts later | Trucks, trains, ships/aircraft if justified | Distance, cargo security, route capacity |

Each machine needs a distinct reason to exist. Avoid a catalog of cosmetic variants with identical rules and only higher throughput.

## 7. Industrial network behavior

### 7.1 Items and storage

- Inventory is represented as item stacks with integer quantities.
- Containers have slot or volume capacity; select one primary capacity model first.
- Filters are explicit and inspectable.
- Access permissions are checked for every authoritative transfer.
- Output overflow never deletes items silently. It blocks, routes to an overflow buffer, or uses a clearly documented spill/drop rule.

### 7.2 Conveyor rules

- The authoritative model moves item batches/slots along a path with defined capacity and speed.
- Client-side item meshes are presentation only.
- Splitter/merger priority and tie-breaking must be deterministic and visible.
- If a downstream buffer is full, upstream behavior is backpressure, not duplication or deletion.
- Removal/destruction must reconcile in-flight items exactly once.
- Network topology changes invalidate affected local graphs, not the entire world where avoidable.

### 7.3 Power rules

Represent a power network with generation, demand, connection capacity, stored energy (when present), and consumer priority. Do not simulate electrical waveforms. When supply is insufficient, apply a documented policy: priority-based shedding or proportional reduction. For the first playable, priority-based on/off shedding is simpler to inspect.

### 7.4 Fluids

Deferred beyond the first playable. When introduced, use network volumes and throughput, not particle fluid bodies. Decide mixing, contamination, pressure, pump behavior, and overflow as separate explicit rules.

## 8. Research and unlock graph

Research should be connected to actual industry and exploration.

Candidate research inputs:

- Manufactured test kits or component samples.
- Recovered technical documents from world points of interest.
- Survey data from new geological formations or environmental zones.
- Power and material capacity for laboratory operation.

Do not require all inputs for every technology. Use a combination appropriate to the capability being unlocked.

| Research group | Example unlocks | Typical evidence/input |
|---|---|---|
| Basic fabrication | Better workbench recipes, structural parts | Starter salvage and crafted components |
| Mechanization | Extractors, assemblers, conveyors | Motors/parts and operating machinery |
| Electrical systems | Improved generators, storage, grid management | Copper components and energy tests |
| Materials science | Steel, concrete, glass | Samples and refined materials |
| Industrial logistics | Loaders, routing filters, vehicles | Transport trials and mechanical components |
| Chemical processing | Refineries, polymers, industrial fluids | Survey data and chemical samples |
| Automation control | Sensors, logic, programmable control | Circuits and machine data |
| Advanced manufacturing | Robotics, precision components | Advanced research infrastructure |

Unlock scope is owned by a player, group, or settlement according to server rules. Core technology should not disappear from the world when one member leaves.

## 9. Economy balance model

Track at least:

- Source rate by resource, region, and acquisition method.
- Sink rate by crafting, fuel consumption, repair, construction, death/loss, and conflict.
- Stockpiled quantity and time-to-depletion for finite deposits.
- Recipe output/input ratios.
- Machine utilization, idle time, and blocked time.
- Transport throughput, congestion, and loss.
- Player/group concentration of essential deposits.
- Price or exchange ratios where player trading emerges.

A simple spreadsheet or headless balance simulator should calculate recipes as a directed production graph. It must detect:

- Missing recipe inputs or outputs.
- Unreachable items.
- Cycles with positive net output and no external input.
- Recipes that require unavailable technology.
- Single-point essential resource dependencies.
- Byproducts with no storage or sink.
- Excessive number of steps between a new player and their first automation payoff.

## 10. Economic anti-patterns to avoid

- One-use items with no strategic role.
- Artificial recipe quantities used only to add grind.
- Permanent scarcity controlled by a single map coordinate.
- Endless maintenance costs on all structures.
- NPC vendor buy/sell loops that make player trade irrelevant.
- Recipe unlocks that require a player to be present at every stage forever.
- Inventory overflow that silently destroys output.
- Unbounded item duplication from concurrent transfer, retry, reconnect, or rollback.

## 11. Economy validation tests

1. A solo player can reach the first automation payoff without trading.
2. A small group can specialize without creating a mandatory role.
3. An essential input can be acquired through at least two viable paths or from several geographically separate areas.
4. A broken conveyor or full container cannot duplicate or delete inventory.
5. A machine restart or server crash cannot award the same recipe output twice.
6. Production bottlenecks are visible in UI and telemetry.
7. The economy supports a short session with a meaningful improvement.
8. A resource-rich group cannot permanently prevent all other groups from accessing every path to core progression.

## 12. Decisions still open

- Canonical ID for wood/timber.
- Fuel-per-cycle versus continuous energy cost for the smelter.
- Passive versus powered belts.
- Slot-based versus volume-based container capacity.
- Exact first-playable build recipes and timings.
- Whether deposits are finite, slowly regenerating, or mixed by resource class.
- Which research unlocks are personal, group-shared, or server-wide.

These decisions are recorded in the design decision matrix and should be closed only with prototype or balance evidence where possible.