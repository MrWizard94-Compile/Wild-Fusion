# WILD FUSION
## End-to-End Game Development Master Plan

**Document:** Master Design & Production Blueprint  
**Version:** 0.1 — Initial planning baseline  
**Date:** 8 December 2026  
**Status:** Proposed / not yet implementation-approved  
**Working description:** Persistent industrial survival sandbox  

---

# 0. How to use this document

This is the initial end-to-end plan for a game combining the industrial automation depth of *Factorio*, the first-person 3D construction and exploration of *Satisfactory*, and the persistent survival, territorial competition, and social conflict of *Rust*.

It is not a claim that every feature listed should ship in the first release. It is a complete product direction, an initial system architecture, and a staged route from concept to a playable public build. It deliberately distinguishes:

- **Design principles:** decisions that should remain stable unless there is a strong reason to change them.
- **Provisional defaults:** sensible starting choices that must be tested.
- **Validation gates:** questions that must be answered through prototypes, measurements, or playtests before we invest further.
- **Later possibilities:** ideas that may enrich the game but must not obstruct the first playable version.

No engine, networking library, player count, map size, monetization model, or launch date is permanently locked by this document. Those decisions require evidence.

## Current planning assumptions

For planning purposes, the initial product is assumed to be:

1. A PC-first, first-person 3D game.
2. Built around persistent dedicated-server worlds rather than host-client sessions as its main multiplayer model.
3. Playable solo or with other people, with multiplayer designed in from the beginning.
4. A survival-and-industry sandbox, not a conventional linear campaign.
5. Based on medium-to-large streamed world regions, not an infinite world at launch.
6. Designed for small groups and larger communities, with a tested concurrency target established by the prototype rather than guessed now.
7. A game in which automation, exploration, survival, construction, logistics, and conflict all affect one another.

These assumptions are working defaults, not hidden requirements. They should be revisited at the decision gates below.

---

# 1. Product vision

## 1.1 The game in one sentence

A persistent multiplayer industrial survival sandbox in which players progress from vulnerable individuals to organized industrial powers by gathering resources, building infrastructure, automating production, exploring a dangerous world, trading and cooperating, and competing over strategic territory.

## 1.2 The player fantasy

**Start with almost nothing. Build something extraordinary. Protect what you have created. Decide what kind of civilization you will become.**

A player should be able to look at a working factory, a defended settlement, a rail line crossing a valley, or a remote mining outpost and know that it exists because of choices they and their group made.

The game should create stories through systems rather than requiring a scripted story to explain every event. A power failure, a stolen shipment, a resource discovery, a successful alliance, a badly defended rail depot, or a retaliatory raid should be capable of becoming a memorable player story.

## 1.3 Product identity

The game is not:

- A survival game with a few crafting benches added.
- A factory game with guns and base raiding bolted on.
- A pure PvP raid game in which production is merely a way to manufacture weapons.
- A full-scale MMO at the first milestone.
- A physics simulation in which every item, fluid, and machine must be simulated with maximum physical fidelity.

The intended identity is **industrial civilization survival**. The central system is the relationship between people, resources, infrastructure, logistics, technology, territory, and risk.

## 1.4 Intended audience

Primary audiences:

- Players who enjoy designing and optimizing production systems.
- Players who enjoy first-person exploration and physical construction.
- Players who enjoy persistent multiplayer survival and emergent social stories.
- Small groups that want a shared long-term project.
- Server communities that enjoy creating their own rules and social structures.

The game must not require every player to enjoy direct PvP. Industrialists, explorers, builders, traders, logistics specialists, defenders, and combat-focused players should all have meaningful contributions.

---

# 2. Core design pillars

Every major feature should support at least one pillar and should not undermine the others.

## Pillar A — Meaningful automation

Automation should solve real problems and unlock new possibilities. A factory should be more than decoration. It should reduce repetitive labor, increase throughput, enable advanced manufacturing, and create strategic dependencies.

**Tests:** Can players explain why a machine, belt, pipe, power line, or logistics route is useful? Does expanding production require meaningful choices? Does automation remain useful after the player advances?

## Pillar B — Physical, understandable construction

Players should be able to understand how their facilities are assembled and how their systems connect. Belts carry items; pipes connect fluid systems; power networks supply consumers; vehicles move cargo; buildings occupy space and can be defended or disrupted.

The internal simulation may use abstractions for performance, but the rules presented to players must be consistent and legible.

## Pillar C — Survival with purpose

Survival should create pressure and meaningful preparation without becoming a constant chore. Food, hydration, temperature, health, equipment, and environmental hazards should matter, but players should not spend most of their time repeatedly satisfying bars.

## Pillar D — Persistent player-created consequences

Player structures, resource extraction, trade routes, alliances, conflicts, and industrial development should leave persistent marks on the world. Persistence must be paired with fair recovery rules so that one unlucky night does not erase months of play.

## Pillar E — Fair, emergent competition

Conflict should be possible, consequential, and strategically interesting. It should not be the only viable way to play, nor should offline destruction be the default means of interacting with other players.

## Pillar F — A world worth exploring

Exploration should reveal resources, geography, hazards, ruins, research opportunities, and strategic locations. New areas should offer choices, not merely higher numerical resource tiers.

---

# 3. Core gameplay loops

The game needs several interconnected loops operating at different time scales.

## 3.1 Moment-to-moment loop: survive and act

Approximate player experience:

1. Observe surroundings and current needs.
2. Choose an immediate objective: gather, craft, repair, build, explore, fight, transport, or trade.
3. Use tools, equipment, or infrastructure to complete it.
4. Manage exposure to danger and resource consumption.
5. Return with materials, information, or an outcome that advances a larger objective.

This loop should be satisfying even before automation is available.

## 3.2 Session loop: establish and improve an operation

1. Identify a useful resource or strategic location.
2. Gather enough material to establish a small operation.
3. Build extraction and processing infrastructure.
4. Connect power and logistics.
5. Improve throughput or solve bottlenecks.
6. Protect the operation and create a reliable route to it.
7. Use the output to unlock a new capability or establish another outpost.

This loop is the main bridge between survival and factory building.

## 3.3 Long-term loop: build an industrial network

1. Discover and claim, negotiate access to, or contest multiple resource areas.
2. Specialize production sites.
3. Connect sites through roads, vehicles, pipelines, power, and eventually rail.
4. Research new technologies and manufacturing methods.
5. Establish trade, diplomacy, alliances, and defensive arrangements.
6. Expand influence while managing the cost and vulnerability of infrastructure.
7. Participate in regional projects or conflicts that affect the wider server community.

## 3.4 The intended interdependence

- Exploration discovers deposits, routes, and opportunities.
- Resource gathering bootstraps early construction.
- Processing transforms raw materials into useful components.
- Manufacturing enables advanced equipment, vehicles, and defenses.
- Power enables high-throughput production and automation.
- Logistics connects specialized sites and allows large-scale industry.
- Industry provides the material basis for survival, research, trade, and conflict.
- Conflict creates demand for logistics, intelligence, production, repair, diplomacy, and defense.
- Social organization lets players operate systems larger than one person can manage.

A feature that does not participate in this network should be questioned before it is added.

---

# 4. Player experience and survival design

## 4.1 Player needs

Initial survival variables should be limited and readable:

- Health.
- Stamina or exertion.
- Hydration.
- Nutrition / hunger.
- Temperature or exposure.
- Oxygen only where an environment makes it relevant.

Avoid adding sleep, sanitation, disease, complex morale, and multiple overlapping status bars to the first playable build. Those systems can easily become maintenance chores.

## 4.2 Death and recovery

Death should create a meaningful setback, not arbitrary loss of all progress.

Provisional model:

- Carried, unprotected items may be dropped or partially recoverable.
- Character-bound progression and learned knowledge should not be casually erased.
- Important blueprints or group research should have defined persistence rules.
- A recovery marker or body container should make recovery possible when the world situation allows it.
- Secure storage and protected settlement infrastructure should matter.
- PvP loot rules should be configurable by server profile.

The precise loss model is a major balancing decision and must be playtested.

## 4.3 Equipment and tools

Tool tiers should create capability differences, not simply higher damage values. Examples include:

- Better mining tools increasing extraction rate or accessing harder deposits.
- Survey equipment identifying resource signatures.
- Repair tools reducing downtime.
- Protective equipment enabling hazardous regions.
- Industrial tools enabling machine placement, calibration, or maintenance.

Equipment should reinforce specialization without locking players into permanent classes.

## 4.4 Character progression

Favor a hybrid of unlock-based progression and player-chosen specialization.

- Core technology unlocks are shared by a group or settlement where appropriate.
- Individual skill progression may improve efficiency modestly.
- Knowledge should create new options, not create insurmountable veteran-versus-new-player stat gaps.
- Players should be able to change roles without restarting their character.

---

# 5. World design

## 5.1 World structure

Start with a bounded, streamed world made of regions or chunks. A world can be large and feel expansive without being infinite.

The world should contain:

- Distinct biomes with different resource profiles and environmental conditions.
- Natural chokepoints and transport corridors.
- Resource deposits that encourage exploration and specialized outposts.
- Water sources and terrain constraints.
- Caves, ravines, cliffs, forests, plains, and other meaningful landforms.
- Abandoned industrial sites, research facilities, wreckage, and other points of interest.
- Areas that are strategically useful but difficult to maintain.

World size, chunk dimensions, view distance, and server population must be measured together. Do not set a massive map size before testing travel, persistence, and simulation costs.

## 5.2 Terrain strategy

**Recommended prototype direction:** use a generated landscape mesh or heightfield with localized resource deposits and limited terrain modification. Do not begin with a fully editable voxel world unless digging, tunneling, or block-by-block terrain deformation proves essential to the core design.

Why:

- Full voxel terrain adds costs in chunk meshing, collision, persistence, replication, lighting, and world editing.
- A landscape-based world is easier to author and stream while still supporting industrial construction.
- Localized excavatable deposits can provide mining gameplay without requiring the entire world to be destructible.

**Validation gate:** prototype both a terrain-based approach and a small voxel area if terrain deformation is considered a defining feature. Choose based on measured construction freedom, performance, and development complexity.

## 5.3 Resource geography

Resources should be distributed to create industrial decisions:

- Common materials close to starting areas.
- Specialized resources farther away or in hazardous environments.
- Some materials available in multiple regions to reduce total monopoly.
- Strategic deposits that reward transport infrastructure.
- Renewable or slowly replenishing resources for essential materials where permanent depletion would make a server unplayable.
- Finite deposits for valuable materials where scarcity creates meaningful trade and conflict.

Avoid allowing a single early claim to permanently monopolize every essential resource.

## 5.4 Environment and weather

Weather should influence play in predictable, readable ways:

- Rain may affect visibility, terrain traversal, or solar output.
- Dust or storms may affect visibility and equipment operation in certain regions.
- Cold or heat may require protective equipment.
- Wind or sunlight may support specific energy systems.
- Extreme weather may create temporary opportunities as well as hazards.

Weather must not randomly destroy large amounts of player progress. Environmental effects should be communicated and counterplay should exist.

## 5.5 World generation and persistence

Use a world seed plus persistent changes rather than saving every static generated object independently.

Persist at minimum:

- Player-built structures and their state.
- Resource depletion and regeneration state.
- Storage contents and machine inventories.
- Power, logistics, and transport network changes.
- Player and group data.
- World events that have lasting consequences.
- Market or trade state if the economy is persistent.

Generated terrain can be regenerated from a versioned seed and generator version, with an edit journal storing differences. Generator versioning is essential: changing generation rules must not silently alter an existing world.

---

# 6. Construction and industrial systems

## 6.1 Building philosophy

Construction should combine free placement with deliberate snapping:

- Foundations, walls, floors, and structural frames use consistent snap rules.
- Machines expose clear input/output connection points.
- Belts, pipes, cables, and tracks use connection rules that are visible before placement.
- Placement preview should clearly show obstruction, slope, alignment, support, and connectivity errors.
- Players should be able to dismantle or relocate early structures without punitive loss.
- Large structures should be readable from both the player view and a planning view.

Avoid complex structural-collapse physics in the first milestone. Use simple support and integrity rules first.

## 6.2 Machine model

Every machine should be described by data, not by a one-off hard-coded implementation.

A generic machine definition should include:

- Stable machine identifier and schema version.
- Required ingredients or input categories.
- Output products and quantities.
- Processing duration or throughput.
- Power demand and optional operating modes.
- Input and output ports.
- Storage capacity and buffer rules.
- Required technology unlock.
- Physical footprint and placement constraints.
- Visual, audio, and animation references.
- Failure or maintenance behavior, if applicable.

Machines should use a shared simulation contract while retaining specialized behavior when needed.

## 6.3 Conveyor belts

Belts are a signature system and should feel physical without requiring the server to simulate every item as a rigid-body object.

Recommended model:

- Belts are connected segments or paths with defined lanes and capacity.
- Items are logical stacks or batches moving along a path.
- Splitters, mergers, lifts, filters, and buffers are explicit network nodes.
- The server calculates authoritative flow and inventory transfers.
- Clients render items moving smoothly along the known belt path.
- The server replicates topology changes and relevant buffer/flow state, not every visual item position every frame.

Edge cases to plan for:

- Belt loops and cycles.
- Blocked outputs.
- Full input and output buffers.
- Multiple sources competing for a shared line.
- Priority routing and filters.
- Machine removal while items are in transit.
- Power loss while a belt or connected machine is active.
- Chunk or region boundaries.
- Player disconnection while interacting with the network.

## 6.4 Fluids and pipes

Do not begin with full computational fluid dynamics.

Use a network model with:

- Connected pipe segments and junctions.
- Stored volume and capacity.
- Throughput limits.
- Pressure or flow priority only if it creates useful decisions.
- Pumps and elevation constraints where appropriate.
- Fluid type compatibility.
- Leaks or damage only where the gameplay justifies them.

First prove that fluid networks are understandable and performant. Add detailed fluid behavior only if it improves gameplay enough to justify the cost.

## 6.5 Electricity

Electricity should be a real logistical system, not just a decorative power cable.

Initial features:

- Generators.
- Power connections and network discovery.
- Consumers with defined demand.
- Storage buffers.
- Network capacity and brownouts.
- Priority groups or load shedding.
- Clear visual feedback for connected, unpowered, overloaded, and unstable systems.

Later features may include renewable generation, fuel logistics, grid switching, remote substations, and programmable control.

Avoid forcing players to manually maintain hundreds of tiny cables. Support poles, junctions, and clear network tools.

## 6.6 Manufacturing and recipes

Production chains should create interesting intermediate goods. A material should ideally have several uses across construction, machinery, vehicles, tools, and defense.

Recipe design rules:

- Early recipes are short and teach the system.
- Midgame recipes introduce specialization and bottlenecks.
- Advanced recipes use multiple production stages and logistics.
- Rare components should not become mandatory blockers for every playstyle.
- A small number of understandable machine families is better than dozens of visually different machines with identical behavior.

## 6.7 Storage and logistics

Storage should support:

- Personal inventory.
- Containers and machine buffers.
- Input/output limits.
- Sorting and filters.
- Stack limits and item compatibility.
- Access permissions.
- Transfer between containers and logistics networks.

Automation should eventually support requests, priorities, and routing rules. Do not build a universal programmable logistics language before simple logistics have been proven fun.

## 6.8 Vehicles and long-distance logistics

Add transportation in stages:

1. Hand-carrying and basic carts.
2. Small powered vehicles for exploration and hauling.
3. Road and route infrastructure.
4. Rail transport for bulk cargo.
5. Automated transport scheduling.
6. Advanced logistics such as drones or remote cargo systems.

Vehicles introduce difficult networking and physics concerns. They should be prototyped independently before the world depends on them.

## 6.9 Automation programming

Later-game systems may include:

- Condition-based machine controls.
- Priority and threshold rules.
- Circuit-like signals.
- Train schedules.
- Automated storage requests.
- Remote monitoring and alerts.

Make basic automation accessible through simple controls. Advanced programming should be optional depth, not a barrier to starting a factory.

---

# 7. Research, technology, and progression

## 7.1 Technology structure

Organize research into capability families rather than one enormous linear list:

- Extraction and surveying.
- Materials and refining.
- Power and energy storage.
- Manufacturing and automation.
- Logistics and transportation.
- Construction and fortification.
- Survival and environmental protection.
- Communications and control systems.
- Defense and security.

## 7.2 Research inputs

Research should consume manufactured components or discoveries that naturally exercise the production system. Avoid research that requires repetitive manual clicking or arbitrary item dumping.

Possible inputs:

- Manufactured samples.
- Refined materials.
- Recovered data from world locations.
- Power or facility capacity.
- Group projects requiring coordinated contributions.

## 7.3 Unlocks and specialization

Technology should unlock new verbs and systems:

- Surveying a resource field.
- Producing a new material family.
- Automating a transport route.
- Building a remote power link.
- Operating in a hazardous biome.
- Constructing a specialized defense.

Avoid progression that is only a 5% increase to an existing number.

## 7.4 Server resets and long-term progression

Server persistence and seasonal resets are a major product decision.

Recommended approach:

- Offer persistent community worlds where the server owner chooses reset policy.
- Consider seasonal or scenario worlds as separate experiences.
- Do not force a universal wipe cadence until long-term economy and world congestion are understood.
- Keep account-level unlocks cosmetic or convenience-oriented if they are introduced; do not let paid or permanent account progression undermine a server's competitive balance.

---

# 8. Multiplayer, groups, economy, and conflict

## 8.1 Multiplayer-first foundations

Multiplayer must not be deferred until after a single-player game exists. Construction, inventory, machines, resource extraction, ownership, damage, and persistence all need to be designed with authoritative multiplayer rules from the beginning.

## 8.2 Server-authoritative model

The server owns the truth for:

- Inventory and item transfers.
- Resource extraction.
- Machine production.
- Structure placement and destruction.
- Power and logistics state.
- Combat, damage, and loot.
- Permissions and group membership.
- Research and economy changes.

Clients may predict local movement and display animation, but they do not decide whether a valuable action actually happened.

## 8.3 Groups and permissions

Groups should support:

- Membership and invitations.
- Roles and configurable permissions.
- Shared storage rules.
- Building and machine access.
- Vehicle access.
- Defense-system access.
- Group research contributions.
- Shared map markers and operational notes.

A permission audit log is important. Misconfigured access should not be a mysterious source of loss.

## 8.4 Player roles without hard classes

Players should be able to specialize naturally:

- Industrial designer.
- Miner and surveyor.
- Logistics operator.
- Builder and engineer.
- Explorer.
- Trader and negotiator.
- Defender and combat specialist.
- Generalist or solo operator.

No role should be mandatory for a small group to function. The game should reward cooperation without making solo play pointless.

## 8.5 Player economy

Begin with direct player-to-player trading and simple contracts. Add a market only after there is enough supply, demand, and item diversity to justify it.

Economic systems should include:

- Clear item provenance where valuable.
- Trade confirmation and escrow for high-value exchanges.
- Anti-duplication safeguards.
- Transaction logs for server moderation.
- Configurable taxes or fees only if server owners want them.
- Multiple resource sources to reduce irreversible monopolies.

Do not add a universal NPC vendor that makes all player production irrelevant.

## 8.6 Conflict and PvP

Conflict must create strategic gameplay rather than simply deleting player progress.

Possible conflict types:

- Small-scale skirmishes.
- Ambushes and cargo interception.
- Territorial disputes.
- Outpost attacks.
- Sabotage of exposed infrastructure.
- Formal sieges or declared raid windows.
- Economic competition and access denial.

The first playable build needs only a small number of weapons, basic armor, damage, and a testable structure-damage loop. A complete arsenal is not required.

## 8.7 Anti-offline-destruction design

This is one of the most important design risks.

Provisional default:

- Avoid making complete offline base destruction the normal experience.
- Consider protected core structures, exposed outposts, limited siege windows, or defender-notification systems.
- Make large-scale attacks costly and legible.
- Give defenders meaningful preparation and repair options.
- Preserve some possibility of loss; protection must not make territory invulnerable.
- Ensure smaller groups are not permanently excluded by dominant groups.

This needs dedicated playtesting. A rule that feels fair to attackers may feel oppressive to defenders, and vice versa.

## 8.8 Server profiles

Long-term, support distinct server profiles:

- Cooperative / PvE.
- Mixed PvP with protected areas or declared conflict.
- Open PvP / high-risk.
- Private community rulesets.

Do not build every profile independently at first. Create a small number of configurable rule systems and test one primary public ruleset before expanding.

---

# 9. Endgame and emergent civilization

The endgame should not be a single final boss or a mandatory scripted victory.

Possible long-term goals:

- Build a regional power grid.
- Establish a rail network linking distant resource regions.
- Operate several specialized factories.
- Construct a large communications or research facility.
- Secure a difficult resource basin.
- Build a player-run trade hub.
- Coordinate a server-wide industrial project.
- Compete for limited strategic sites.
- Create a self-sufficient settlement.

Endgame systems should create new organizational and logistical problems, not merely multiply recipe costs.

**Important scope rule:** megastructures, orbital systems, terraforming, interplanetary travel, and full political simulation are later possibilities, not first-release requirements.

---

# 10. User interface and player information

## 10.1 Essential interfaces

- Character inventory and equipment.
- Crafting and recipe information.
- Building placement and connection previews.
- Machine status and configuration.
- Power network overview.
- Logistics network overview.
- Map, markers, and resource survey information.
- Group membership and permissions.
- Trade interface.
- Server and connection status.
- Contextual warnings and alerts.

## 10.2 Factory readability

Players need to identify problems without inspecting every machine manually.

Provide overlays for:

- Missing inputs.
- Full outputs.
- Power shortage.
- Blocked belts or pipes.
- Invalid connections.
- Damaged structures.
- Unauthorized access.
- Transport interruptions.

## 10.3 Planning and blueprint tools

Blueprints should eventually allow players to save and place groups of structures. The first implementation can be local templates; later versions can support shared group blueprints and versioning.

Blueprint rules must handle:

- Missing technology.
- Missing materials.
- Invalid terrain.
- Conflicting structures.
- Permission boundaries.
- Cross-version content changes.

## 10.4 Accessibility and usability

Plan for:

- Remappable controls.
- Adjustable field of view and camera sensitivity.
- Scalable interface text.
- Color-independent system indicators.
- Subtitle and audio cue settings.
- Reduced-motion options where practical.
- Clear tutorialization without forcing long unskippable instruction sequences.

---

# 11. Audio, visuals, and world presentation

## 11.1 Visual direction

The visual identity should be coherent and achievable by a small team. A useful target is grounded industrial science fiction: believable machines, readable materials, strong environmental silhouettes, and a world that contrasts natural spaces with player-built infrastructure.

Visual quality should prioritize:

1. Readability of machines and connections.
2. Clear resource and material differentiation.
3. Strong world scale and navigational landmarks.
4. Consistent lighting and environmental atmosphere.
5. Performance under large factory scenes.

Do not begin by targeting photorealism. Readability and performance matter more than expensive visual effects.

## 11.2 Audio identity

Audio should communicate system state:

- Machine startup, idle, load, and fault states.
- Conveyor and transport activity.
- Power instability or failure.
- Environmental danger.
- Nearby combat and threats.
- Vehicle condition and movement.

Large factories should sound alive but not become an exhausting wall of repeated noise. Use distance attenuation, aggregation, variation, and sensible audio budgets.

---

# 12. Technical direction

## 12.1 Engineering principle

Separate the authoritative game simulation from presentation wherever practical. Rendering, UI, audio, and visual interpolation should not own the rules that determine whether resources are consumed, machines produce, structures exist, or damage is applied.

The simulation should be testable without launching the full graphical client.

## 12.2 Engine decision — leading candidate: Bevy

**Provisional recommendation:** prototype with Bevy and Rust, then make the final engine decision after a short technical validation phase.

Reasons Bevy is a credible candidate:

- The game has substantial custom simulation and data-oriented systems.
- Rust provides memory-safety and strong type-system benefits.
- Bevy is an ECS-oriented engine that can host custom simulation systems.
- Bevy 0.20 is a current release as of this planning document.
- Lightyear 0.31 documents compatibility with Bevy 0.20 and provides server-authoritative multiplayer capabilities, including client prediction, interpolation, interest management, and bandwidth prioritization.
- This direction is compatible with the Rust/Bevy ecosystem already being investigated in the wider game-platform work.

Risks and costs:

- More engineering responsibility for content tools, editor workflows, and production pipelines.
- Asset and scene authoring may require external tools or custom editors.
- The team must validate rendering, physics, animation, world streaming, and networking in a realistic scene.
- A networking library's feature list does not prove that the complete game will scale to the desired player count or factory size.

## 12.3 Engine alternatives

### Unreal Engine

Best reason to choose it: mature 3D content workflows, high-end rendering, established animation and physics pipelines, and integrated dedicated-server / authoritative networking concepts.

Risks: more engine-specific architecture, heavier project and build workflows, and the need to validate any newer replication path carefully. Current Unreal documentation describes Iris as an opt-in system and marks it experimental in the relevant 5.9 documentation. The project should not depend on Iris without a dedicated proof-of-technology.

### Godot

Best reason to choose it: open-source workflow, approachable iteration, and documented headless dedicated-server export support.

Risks: the project would still need custom high-scale industrial simulation and networking architecture. The engine should be tested against the intended world scale and visual target rather than selected solely for ease of entry.

## 12.4 Engine decision gate

Build the same small representative prototype in the leading candidate and, if needed, one alternative. Score each on:

- First-person movement and interaction.
- Large outdoor environment rendering.
- Building placement and snapping.
- 1,000+ logical machines in a stress harness.
- Dedicated headless server viability.
- Two to eight networked clients.
- Save/load reliability.
- Asset iteration speed.
- Debugging and profiling quality.
- Build and CI reliability.
- Long-term maintenance burden.

Do not select the engine based on a demo scene or visual showcase alone.

---

# 13. Runtime architecture

## 13.1 Initial architecture shape

Start as a modular application, not a collection of microservices.

Proposed runtime components:

1. **Game client:** rendering, input, UI, audio, local prediction, presentation, and local asset management.
2. **Authoritative game server:** player validation, world state, resource simulation, machines, logistics, combat, permissions, and persistence coordination.
3. **Server control layer:** configuration, process startup/shutdown, health reporting, and administrative access. Initially this can be part of the server tooling rather than a separate production service.
4. **Account / session services:** only when needed for account identity, discovery, server lists, bans, and matchmaking.
5. **Developer and operations tools:** profiling, world inspection, content validation, database inspection, and controlled test clients.

The first implementation should be a single dedicated server process with clear module boundaries. Split services only when a measured operational need justifies it.

## 13.2 Suggested code boundaries

A Rust workspace could eventually contain modules or crates for:

- `game_domain`: shared IDs, rules, item types, recipes, and domain contracts.
- `game_content`: versioned machine, item, building, and recipe definitions.
- `game_sim`: authoritative simulation systems.
- `game_world`: generation, chunk/region loading, terrain, and resource deposits.
- `game_logistics`: conveyors, storage routing, pipes, power, and transport networks.
- `game_net`: protocol definitions and replication policies.
- `game_persist`: snapshots, journals, migrations, and recovery.
- `game_client`: rendering, input, UI, and audio.
- `game_server`: dedicated server executable.
- `game_tools`: inspection, profiling, import, and validation tools.
- `game_testkit`: synthetic worlds, load tests, replay tests, and client simulators.

These are logical boundaries, not a requirement to create one crate per feature on day one. Start with a small number of modules and extract crates when independent compilation or ownership benefits are real.

## 13.3 Data-driven content

Items, recipes, machines, and structures should be defined through versioned data assets wherever practical.

Each definition needs:

- A permanent identifier.
- A schema version.
- Validation rules.
- Explicit dependencies and unlock conditions.
- Stable references to art and audio assets.
- Migration behavior when definitions change.

Content validation should run in CI. Invalid definitions should fail the build rather than being discovered after a server has loaded a world.

---

# 14. Simulation architecture

## 14.1 Do not simulate everything at the same frequency

Different systems have different responsiveness requirements.

Provisional scheduling model:

- Player input and combat: high-frequency, fixed-step authoritative simulation.
- Character presentation: client frame rate with prediction and interpolation.
- Factory production: discrete or event-driven updates at a lower frequency where valid.
- Power and logistics: update on topology changes and scheduled production events, not blindly every render frame.
- Environment and weather: slower fixed steps.
- Persistence: batched writes and periodic durable checkpoints.

Exact frequencies must be measured. The important rule is to avoid coupling the entire industrial simulation to the rendering frame rate.

## 14.2 Event-driven production

A machine should not need to recalculate its entire recipe state every frame.

Use state transitions and scheduled work:

- Machine becomes eligible to run when inputs, output capacity, power, and required conditions are satisfied.
- A production job is scheduled for completion.
- Inputs are reserved or consumed according to a clearly defined transaction rule.
- Completion creates outputs and updates connected networks.
- Relevant downstream systems are marked dirty or scheduled.

This can substantially reduce idle simulation work.

## 14.3 Hybrid data representation

Use ECS where entity lifecycle and interaction benefit from it. Use specialized dense structures or graph data for large industrial networks when that is more efficient.

Do not represent every belt item, fluid unit, or wire segment as an independently replicated game entity by default.

Potential representations:

- Players, vehicles, active creatures, and interactive machinery: ECS entities where appropriate.
- Factory connections: graph structures.
- Belt contents: compact batches or lane buffers.
- Fluids: network volumes and flow state.
- Power: connected components with demand and supply summaries.
- World edits: chunk-local data plus journal.

The right representation must be benchmarked against real factory scenes.

## 14.4 Determinism

Do not assume the entire world must use deterministic lockstep.

The game combines first-person movement, physics, combat, and high-volume industrial state. A server-authoritative model is the safer initial foundation.

Deterministic or fixed-point calculations can still be useful for selected systems such as recipe throughput, resource accounting, or reproducible simulation tests. The purpose is correctness and testability, not forcing every subsystem into a global lockstep architecture.

## 14.5 Regions and simulation activity

Divide the world into regions for streaming, persistence, and workload management.

Possible region states:

- **Active:** players are nearby; full relevant simulation and replication.
- **Warm:** no player is nearby, but important connected systems require scheduled updates.
- **Dormant:** no frequent simulation; elapsed-time catch-up or summarized state updates are sufficient.
- **Unloaded:** state is persisted and only loaded when needed.

Cross-region networks need explicit rules. A train, power line, pipe, or conveyor crossing a region boundary must not depend on both regions being fully active at all times.

## 14.6 Offline simulation and catch-up

Persistent factories create a major operational problem when nobody is online.

Do not keep every unoccupied server region ticking at full speed indefinitely. Use bounded catch-up calculations based on timestamps and saved machine state where possible.

Define behavior for:

- Production continuing while a player is offline.
- Power sources running out of fuel.
- Storage filling up.
- Resource deposits depleting.
- Perishable goods, if introduced.
- Damage or environmental effects while a region is dormant.
- Cross-region transport during inactivity.
- Long server outages and clock changes.

Catch-up must be bounded and testable. It must not allow a server to freeze while processing months of missed simulation.

---

# 15. Networking and replication

## 15.1 Core model

Use authoritative client-server networking.

Clients send intentions and inputs. The server validates them, applies authoritative rules, and sends state updates. Clients predict only where responsiveness requires it and reconcile to server truth.

## 15.2 Replicate by relevance

Use interest management based on spatial region, ownership, visibility, and gameplay relevance.

Examples:

- Nearby players and combat entities need frequent updates.
- A distant factory may only need summary state or selected events.
- Static structures need not be resent continuously.
- A machine's recipe and configuration can be sent once and then updated only when changed.
- Factory topology can be replicated as structured changes; clients can render visual motion locally.

## 15.3 Separate network traffic by purpose

Use different handling rules for:

- Player input.
- Movement and combat state.
- Reliable building and inventory operations.
- Factory topology and machine configuration.
- Bulk state snapshots.
- Chat and social messages.
- Administrative events.

Reliable ordering is important for inventory and construction transactions. Frequent movement snapshots may tolerate loss and interpolation. Never apply one delivery policy to every message type.

## 15.4 Network abuse and validation

The server must validate:

- Build range and line of sight.
- Item ownership and inventory quantities.
- Machine access and permissions.
- Resource extraction rate and tool requirements.
- Damage, ammunition, and cooldowns.
- Movement speed and physics constraints.
- Trade transactions.
- Request frequency and packet sizes.

The client is not trusted to report that it has acquired an item, completed a recipe, hit an enemy, or placed a structure.

## 15.5 Network test conditions

Automated tests should simulate:

- Latency.
- Jitter.
- Packet loss.
- Reordering where applicable.
- Temporary disconnections.
- Reconnection and resynchronization.
- High entity counts.
- Multiple players interacting with one machine or container.

A feature is not multiplayer-complete merely because two clients can see each other on a local network.

---

# 16. Persistence, data integrity, and recovery

## 16.1 Persistence model

Use a combination of:

- Versioned world snapshots.
- Append-only or transactionally recorded changes between snapshots.
- Chunk/region-local persistence.
- Durable player and group records.
- Explicit schema migrations.

The precise database and storage technology should be selected after profiling write volume, recovery behavior, and operational complexity.
