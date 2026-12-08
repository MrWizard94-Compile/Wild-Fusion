# WILD FUSION
## World Generation and Environment Design

**Version:** 0.1  
**Status:** Draft for design review  
**Authority:** Project Charter v0.1, GDD v0.1, TDD v0.1.

## 1. World design purpose

The world is not a decorative backdrop for factory placement. It is a strategic system that shapes resource access, travel, construction, power choices, logistics, conflict, and discovery.

Every major region should offer a combination of:

- An industrial opportunity.
- A geographic constraint.
- A reason to travel there.
- A reason to build or trade with someone who operates there.
- More than one viable response to its hazards.

The world should invite settlement and connection rather than force every player to build one giant base at the map center.

## 2. Setting direction

Working premise: a remote frontier world with abundant but unevenly distributed natural resources and traces of a previous industrial presence. Players arrive with limited equipment and incomplete knowledge. They are not assigned a predetermined faction or story role. The industrial ruins provide clues, salvage, and research opportunities without making the player a passive tourist in a fixed narrative.

Tone: grounded industrial science fiction, environmental mystery, harsh but legible survival, and the visual contrast of human-built systems against expansive natural terrain.

This premise is provisional. It should be tested against art direction and narrative scope before extensive asset production.

## 3. World topology

### 3.1 Bounded persistent world

Use a bounded world composed of streamable regions. A finite map enables meaningful geography, server administration, resource balancing, and persistence. It also gives players recognizable places and travel routes.

Do not promise an infinite world. Large perceived scale can come from traversal time, verticality, line-of-sight management, region variety, and distant industrial landmarks.

### 3.2 Region model

A region is a logical unit for:

- Terrain and static world content.
- Resource deposits and regeneration state.
- Structure and ownership indexing.
- Simulation scheduling and dormancy.
- Persistence snapshots and change journals.
- Network relevance and client streaming.
- Administrative inspection and moderation.

Region dimensions are a proof-of-technology variable, not a design fact. Benchmark at least two granularities. Avoid coupling region IDs to visible art tiles or an unchangeable world coordinate scale.

### 3.3 Region lifecycle

| State | Meaning | Required behavior |
|---|---|---|
| Unloaded | Not resident in active server memory | Load from generation seed and persisted deltas when requested |
| Active | Has nearby players or active systems | Run relevant simulation at normal cadence |
| Warm | No nearby players, but has active logistics/production | Run bounded, reduced-rate simulation or scheduled events |
| Dormant | No player presence and no time-sensitive activity | Persist state and use catch-up rules for approved systems |
| Loading/saving | Transition in progress | Prevent duplicate initialization or conflicting writes |

A region must never be independently loaded twice by concurrent requests. Cross-region systems require ownership and transaction rules at boundaries.

## 4. Biome set

Biome set is a content proposal. The first playable should use one compact biome with enough variation for the prototype. Additional biomes are later milestones.

| Biome | Industrial opportunity | Constraint / hazard | Strategic use |
|---|---|---|---|
| Temperate forest | Timber, biomass, water, moderate terrain | Dense vegetation, limited sightlines, wet ground | Starter-friendly construction and early resource supply |
| Rocky uplands | Iron, copper, stone, defensible ridges | Steep routes, exposed weather, difficult vehicle access | Mining and fortified industrial sites |
| Coal basin | Coal seams, layered geology, broad industrial flats | Dust, poor visibility, subsidence/unstable ground in defined zones | Fuel and large-scale processing |
| Wetlands | Water, biomass, organic materials, waterways | Soft ground, flooding, restricted construction | Water access, specialized transport, environmental management |
| Ashen/geothermal basin | Heat sources, sulfur/mineral traces, geothermal energy later | Heat, toxic vents, limited safe routes | Specialized materials and alternative energy |
| Coastal shelf | Water access, salvage, flat corridors, marine routes later | Storm exposure, erosion, tidal/flood constraints | Long-distance logistics and future maritime systems |

No biome should be strictly superior. Every biome needs a meaningful upside and downside, and essential progression resources must not be exclusive to one biome.

## 5. Resource geography

### 5.1 Deposit classes

- Surface nodes: visible, accessible, lower yield; ideal for early gathering.
- Shallow deposits: require simple extraction equipment.
- Deep deposits: require advanced extractors and surveying.
- Salvage fields: finite, useful for early components and exploration.
- Renewable sources: forestry, biomass, water collection where ecologically appropriate.
- Strategic deposits: valuable but not mandatory for baseline technological progression.

### 5.2 Distribution principles

1. Every essential resource appears in multiple regions or has an alternative acquisition path.
2. Resource grade and extraction cost vary geographically, creating trade rather than hard locks.
3. A group may gain a temporary advantage from a deposit but must not permanently own the only route to a core technology.
4. Resource clusters should encourage outposts and logistics networks.
5. Deposits must communicate finite, regenerative, or effectively renewable behavior.
6. Rare resources can support specialization and high-value trade; they should not prevent new players from participating.

### 5.3 Surveying

Surveying should produce actionable information: approximate deposit location, type, depth, estimated grade, extraction difficulty, and confidence. Information can be imperfect without being useless. Survey tools should reduce uncertainty rather than reveal a full map instantly.

## 6. Terrain and construction

Terrain should influence player movement, vehicle routes, sightlines, and building costs. The first implementation should avoid expensive fully destructible terrain unless a prototype demonstrates that it is essential.

Candidate terrain rules:

- Slope affects placement and vehicle traversal.
- Soft/wet ground may require reinforced foundations for heavy machines.
- Flood-prone areas have visible elevation and drainage cues.
- Rock formations can block routes and create tunnels/bridges as later construction options.
- Forestry can be selectively harvested and regrow only if that system is performant and meaningful.
- Static terrain modifications must be persisted as bounded deltas.

Do not introduce detailed structural collapse simulation in the first production stages. Start with support checks, placement restrictions, and explicit damage states.

## 7. Environmental simulation

Introduce environment only when it creates understandable choices.

| System | First production use | Later expansion | Avoid |
|---|---|---|---|
| Weather | Visual/audio variation and limited visibility | Wind/solar output, flooding, temperature | Frequent arbitrary penalties |
| Temperature | Exposure in selected extreme zones | Equipment, heating/cooling industry | Constant meter management everywhere |
| Water | Survival refill and geographic value | Pumps, treatment, cooling and fluids | Full fluid physics |
| Pollution/noise | Optional local feedback for large industry | Wildlife response, concealment, environmental trade-offs | Making all industry constantly self-punishing |
| Geological hazard | Clearly marked dangerous sites | Timed events, extraction risk | Random unavoidable destruction |
| Day/night | Visibility, navigation and ambience | Power demand, security, scheduling if useful | Forcing sleep or offline-only windows |

Hazards require telegraphing and counterplay: protective equipment, shelter, route planning, shutdown procedures, or alternative sites.

## 8. Points of interest

POI categories should serve several functions:

- Abandoned extraction site: salvage, equipment clues, and a potential outpost.
- Research facility: recoverable data and technology context.
- Communications relay: mapping, survey, or world-event information.
- Wreck/salvage field: finite materials and environmental storytelling.
- Natural landmark: navigation and survey reference.
- Hazard zone: high-risk shortcut or specialized resource access.
- Neutral trade/service location: defer until player trade proves insufficient or NPCs have a clear role.

POIs should be authored as reusable content templates with placement constraints, loot/economy budgets, interaction rules, and localization. Avoid random clutter without a gameplay outcome.

## 9. Exploration progression

Exploration capability should improve through tools, equipment, vehicles, maps, survey devices, and group knowledge rather than arbitrary character levels.

Possible sequence:

1. Landmark-based orientation and local map.
2. Basic compass/map markers.
3. Resource survey equipment.
4. Improved regional mapping and terrain overlays.
5. Long-range communication and remote outpost markers.
6. Vehicle navigation and route planning.
7. Shared group survey data and industrial network maps.

Map information may be shared by group policy. Players should be able to keep private notes or discoveries if the server profile supports competitive exploration.

## 10. Starting locations and fairness

Starting areas need enough common resources for a viable first settlement, several potential expansion routes, and more than one nearby location worth surveying. Avoid spawning every group beside the same optimal deposit.

Starting-location generation must consider:

- Distance to essential resources.
- Terrain buildability.
- Access to water/survival supplies.
- Number of viable outward routes.
- Distance from established groups on persistent servers.
- Spawn camping and repeat-kill risks.
- Server population and land availability.

Respawn selection should not reveal protected group locations to hostile players.

## 11. World generation and persistence

Generation must be seed-based and versioned. A saved world records:

- World seed and generator version.
- Content manifest version.
- Region IDs and generated-state metadata.
- Terrain modifications.
- Resource deposit state and regeneration timestamps.
- POI state and loot/interaction state.
- Placed structure and infrastructure changes.
- Ownership and permissions references.
- Environmental state that materially affects gameplay.

Updating the generator must not silently regenerate already persisted regions. New regions after a world-generation update require a documented compatibility policy; existing regions remain reproducible from their recorded version.

## 12. World streaming and performance requirements

- Client presentation streaming and server simulation activation are separate decisions.
- Visual detail may decrease with distance; gameplay state cannot be silently discarded.
- Interest management is based on relevance, not only Euclidean distance. Group members, active projectiles, remote alerts, and shared logistics can be relevant beyond local view.
- Distant factories use bounded simulation or scheduled catch-up, never unbounded per-frame simulation.
- Region boundaries must be tested for conveyors, power, vehicles, ownership, persistence, and combat.
- Streaming must not cause collision gaps, duplicate entities, invisible access to unloaded structures, or stale ownership.

## 13. World validation scenarios

1. Two groups start in different regions with comparably viable resource access.
2. An essential material is absent locally but reachable by at least one alternate path.
3. A group creates an outpost far from its main settlement and maintains logistics.
4. A player crosses a region boundary while carrying inventory and interacting with a machine.
5. A factory continues through an approved dormant interval and catches up consistently.
6. A server restart during region save produces a valid recoverable state.
7. Resource surveying is useful without giving perfect information.
8. Terrain and weather create route choices without soft-locking essential progression.

## 14. Open world-design decisions

- Final setting and narrative premise.
- World dimensions and region dimensions.
- Number and type of biomes at first public release.
- Whether terrain deformation is a core feature.
- Deposit depletion/regeneration rules by resource class.
- Whether weather materially affects production or remains primarily environmental initially.
- Whether waterways and coastal transport belong in the base game.
- How much map/survey information is shared between group members.