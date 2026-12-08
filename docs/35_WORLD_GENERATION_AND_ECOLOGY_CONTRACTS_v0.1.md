# Wild Fusion — World generation and ecology contracts
**Status:** Draft numerical fixtures; no world generated. Sources 02, 09, 17, 29, 31, 32. [Structured world catalog](../planning/world-catalog.v0.1.json).

## Generation and persistence
Input seed + generator version + profile + extent + region configuration. Generate macro elevation/drainage, biome masks, traversable corridors, deposits, spawn sites, POIs, vegetation and habitat anchors using independent named random substreams. Stable IDs derive from seed/version/logical coordinates; quantize shared boundary samples identically. Region generation order must not affect baseline. Save generated baseline hash and authoritative deltas; version change cannot silently regenerate existing world. Separate client presentation streaming from server region activation. Unloaded/dormant/warm/active transitions idempotent; cross-boundary graph endpoints use stable IDs and single-owner handoff. No unrestricted voxel deformation in baseline.

M6 benchmark candidate 1024×1024 m, region edge 256 m, one forest biome and one spawn zone. All six starter raw IDs reachable within 180 m walking radius; at least two resource sites and one remote deposit 250–450 m; reachable build pads and alternate routes. Wreck and landmark are flavor, not technology prerequisites. No M7 hazards, fauna or fluid simulation in M6. Release experiment compares 4/8 km worlds and 128/256/512 m regions; D-08 chooses on evidence, not this fixture. Candidate test 100 fixed seeds, each checking connectivity, safe spawn, alternative resource access, buildable pads and cross-region networks; record seed/version/hash, failure and bounded regeneration attempts (max 8 candidate); never conceal failed seeds.

## Biomes
| Biome | Scope | Resources | Visual/strategic brief |
| --- | --- | --- | --- |
| Temperate Forest | M6 | wood, stone, iron_ore, copper_ore, coal, scrap, water, biomass, silica | Conifers, moss, river terraces, old pump towers; sheltered starter building pads |
| Rocky Uplands | M7 | stone, iron_ore, copper_ore, coal, silica, limestone, bauxite, rare_earth_ore, scrap | Slate ridges, mineral cliffs, old hoists; contour roads and alternate mineral access |
| Coal Basin | M7 | coal, iron_ore, stone, limestone, copper_ore, crude_oil, scrap | Layered escarpments, rusted loaders, broad factory flats with marked unstable pockets |
| Wetlands | M7 | water, biomass, wood, silica, crude_oil, scrap | Reed channels, alder stands, mist, abandoned waterworks; raised routes |
| Geothermal Basin | M7 | sulfur, stone, silica, rare_earth_ore, bauxite, limestone, scrap | Mineral terraces, steam and black rock; visible safe corridors around vents |

## Deposits
| Item | Capacity | Yield/action | Seconds | Renewal |
| --- | --- | --- | --- | --- |
| resource.wood | 80–240 item | 2 | 3 | bounded_regrowth |
| resource.stone | 120–400 item | 3 | 2 | finite |
| resource.iron_ore | 100–600 item | 2 | 3 | finite |
| resource.copper_ore | 80–400 item | 2 | 3 | finite |
| resource.coal | 150–600 item | 3 | 3 | finite |
| resource.scrap | 40–120 item | 2 | 4 | finite |
| resource.water | 1000–5000 L | 4 | 1 | bounded_replenishment |
| resource.silica | 150–600 item | 3 | 3 | finite |
| resource.limestone | 150–600 item | 3 | 3 | finite |
| resource.sulfur | 60–300 item | 2 | 4 | finite |
| resource.crude_oil | 300–1500 L | 4 | 5 | finite |
| resource.biomass | 80–240 item | 3 | 3 | bounded_regrowth |
| resource.bauxite | 80–400 item | 2 | 4 | finite |
| resource.rare_earth_ore | 60–240 item | 1 | 5 | finite |
All 14 industrial raw IDs have defined biome sources. Sulfur currently confined to geothermal biome: require at least two independent sites and alternate salvage/sample path. Finite reserves are benchmark values, not a sustainable economy; D-07 must prove replenishment/alternate sources for every essential item including scrap and rare earth. Node debit and inventory increment atomic; no negative capacity or reload reset. Water/oil use liters, with bounded sample collection before pipe technology (IC-002). No claims block all essential access; public corridors and alternative deposits mandatory.

## POIs
| ID | Scope | Reward | Brief |
| --- | --- | --- | --- |
| poi.salvage_wreck | M6 | 8–20 resource.scrap | Damaged machine shell, safe approach, finite salvage |
| poi.survey_landmark | M6 | Navigation information | Distinct tower or rock silhouette and map marker |
| poi.abandoned_mine | M7 | 12–36 resource.iron_ore | Open excavation and broken loading platform |
| poi.relay | M7 | 2–8 component.wire | Collapsed mast, terminal and route clue |
| poi.field_lab | M7 | 1–4 component.basic_circuit | Field modules with original environmental records |
| poi.substation | M7 | 4–12 material.copper_ingot | Decommissioned power yard, grid route clue |
| poi.vent_survey | M7 | 4–12 resource.sulfur | Warning signs, optional hazardous sample and safe bypass |
Use compatible terrain, accessible approach, nonoverlapping footprint and safe spawn clearance. Loot ledger keyed by instance, finite and persisted; atomic pickup, no reload respawn. Original localized environmental records optional, no required rare loot or NPC economy.

## Fauna
| Species | Role | HP | Speed m/s | Awareness m | Max pursuit s | Cap/region |
| --- | --- | --- | --- | --- | --- | --- |
| Mossback | passive grazer | 45 | 5 | 18 | 0 | 12 |
| Cinder Scavenger | scavenger | 35 | 6 | 24 | 10 | 6 |
| Ridge Burrower | territorial defender | 90 | 4 | 18 | 12 | 6 |
| Reed Stalker | cautious predator | 75 | 7 | 32 | 18 | 6 |
State: ambient → forage/patrol → alert → investigate → warn → defend/attack or flee → disengage → recover. Passive grazer cannot attack. Territorial actor escalates inside candidate 20 m den radius or when attacked; predators have bounded pursuit timers and habitat distance; candidate attack cooldown 2s, server validates damage. Persist population/habitat deficits; candidate recovery one per 10 min per habitat, never spawn in view/secured structures. Dormant regions track aggregate counts, not detailed AI; no reload farming or duplicate migration. Local noise/waste/light signals with readable mitigation, no global pollution. No mandatory animal drop. Rig/locomotion/alert/retreat/calls required per species.

## Hazards
| ID | Cue | Effect | Mitigation | HP/s |
| --- | --- | --- | --- | --- |
| hazard.wet_ground | Wet surface and puddles | Placement restrictions | Elevated support or bypass | 0 |
| hazard.storm | Cloud buildup, wind, thunder caption | Visibility/exposure | Shelter or route delay | 0 |
| hazard.exposure | Temperature meter and wind warning | Health damage | Shelter/weather gear | 2 |
| hazard.dust | Dust plume and caption | Visibility/stamina pressure | Mask or bypass | 0 |
| hazard.unstable_ground | Cracks and survey warning | Reject heavy placement | Reinforcement or alternate site | 0 |
| hazard.flood | Water marker and advance warning | Low route blocked | Elevated path | 0 |
| hazard.heat | Heat shimmer, icon and caption | Health damage | Heat gear or retreat | 3 |
| hazard.toxic_pocket | Vent plume and sign | Local health damage | Mask or safe corridor | 4 |
| hazard.industrial_fire | Flame and alarm | Bounded local damage | Isolate or suppress | 4 |
| hazard.electrical_fault | Breaker trip and warning | Local shock/network outage | Isolate and repair | 3 |
Candidate 5s warning, 120s max active incident; permanent terrain zone membership distinct from timed exposure. Fire limited to candidate four cells per incident; no recursive propagation absent D-29 proof. Log cause, severity, target, mitigation, end. Alternate route or shelter available without advanced gear. All fixtures await D-07/08/09/27/28/29 and acceptance tests.
