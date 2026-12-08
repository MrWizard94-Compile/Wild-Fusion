# WILD FUSION
## End-to-End Game Development Master Plan

**Document:** Master Design & Production Blueprint  
**Version:** 0.5 — Consolidated planning baseline with detailed systems expansion  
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

The intended genre identity is **industrial civilization survival**, under the game title **Wild Fusion**. The central system is the relationship between people, resources, infrastructure, logistics, technology, territory, and risk.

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
A sensible prototype can use a local embedded database plus region data files, but the final choice must be based on benchmarks. Avoid introducing a distributed database or microservice platform before the game needs one.

## 16.2 Save transaction rules

Critical actions should have clear transactional boundaries:

- Item transfer.
- Crafting completion.
- Machine input consumption and output creation.
- Structure placement and material consumption.
- Trade completion.
- Loot transfer.
- Resource depletion.

These operations must not duplicate or lose items after a crash or reconnect.

## 16.3 Crash recovery tests

Test forced shutdown during:

- Building placement.
- Machine completion.
- Container transfer.
- Trade confirmation.
- Resource extraction.
- Snapshot creation.
- Region unloading.

After recovery, the world must be in a valid state with no duplicated inventory, orphaned structures, or silently lost completed transactions.

## 16.4 Schema and content versioning

A world must record:

- Game build version.
- World generator version.
- Content definition version.
- Persistence schema version.
- Relevant configuration and ruleset version.

Every migration needs a backup and a tested rollback or restore strategy. Never assume an old world will remain compatible with new content automatically.

---

# 17. Security, anti-cheat, moderation, and trust

A persistent multiplayer game is also a public service. Operational and community safety must be planned from the beginning.

## 17.1 Security foundations

- Server-side validation for valuable actions.
- Authentication tokens with bounded lifetime and scope.
- No secrets embedded in the client.
- Rate limiting and message-size limits.
- Permission checks on every protected operation.
- Secure handling of save files and admin commands.
- Audit logs for economy and moderation actions.
- Dependency scanning and reproducible build practices where feasible.

## 17.2 Anti-cheat philosophy

Prevent high-value cheating through architecture first:

- The server owns inventory, resource, combat, and construction truth.
- Clients cannot submit arbitrary world-state changes.
- Movement and action requests are validated.
- Duplicated transactions are rejected through unique operation IDs or equivalent safeguards.
- Suspicious behavior is logged and reviewed.

Do not begin with invasive client surveillance. Use the minimum client-side anti-cheat approach that is justified by measured abuse.

## 17.3 Moderation

Provide:

- Player reports.
- Mute and block controls.
- Server rules and visible enforcement policy.
- Admin audit trail.
- Ban and appeal workflow.
- Group and territory abuse reporting.
- Tools to investigate item duplication and exploit patterns.

Private community servers should have meaningful owner controls, while public matchmaking needs consistent baseline protections.

---

# 18. Content pipeline and production tools

## 18.1 Asset pipeline

Define and automate:

- Naming conventions.
- Scale and unit conventions.
- Material standards.
- Texture resolution and compression targets.
- Collision rules.
- Level-of-detail requirements.
- Animation import settings.
- Audio import and loudness standards.
- Asset references and dependency validation.

## 18.2 World-building tools

Build editor utilities for:

- Biome authoring.
- Resource deposit placement.
- Point-of-interest placement.
- Terrain validation.
- Spawn and safe-zone configuration.
- World seed inspection.
- Navigation and transport testing.

## 18.3 Machine and recipe tools

Provide a data editor or robust text-data workflow that can:

- Create and validate item definitions.
- Define machine inputs and outputs.
- Calculate recipe dependencies.
- Detect impossible or circular production chains.
- Estimate throughput and power use.
- Generate in-game descriptions and icons.
- Validate localization and asset references.

## 18.4 Developer tools

Required tools should include:

- Server console and structured logs.
- World and region inspector.
- Player and inventory inspector for authorized developers.
- Machine/network graph visualization.
- Simulation tick profiler.
- Replication and bandwidth profiler.
- Save-file validator.
- Content validator.
- Automated synthetic players.
- Reproducible bug-report capture.

These tools will save more time than adding new content before the simulation is understandable.

---

# 19. Performance and scaling strategy

## 19.1 Performance is a design requirement

A factory game can create an enormous amount of state. A survival game can create many dynamic entities. Multiplayer adds replication, persistence, and security costs. The design must budget all of these from the beginning.

Track at minimum:

- Client frame time and frame-time spikes.
- Server simulation tick time.
- Factory simulation time by subsystem.
- Active and dormant machine counts.
- Belt and pipe network sizes.
- Network bytes and packets per client.
- Persistence write latency.
- Save and load time.
- Memory use by region.
- Entity and asset counts.

## 19.2 Scaling order

Scale in this order:

1. One player, one small factory.
2. One player, large factory.
3. Several players, one shared factory.
4. Several players, multiple operating regions.
5. Dormant and offline regions.
6. Larger server population.
7. Multiple server instances and account/session services.

Do not optimize for an unproven MMO-scale target before the core game has been measured.

## 19.3 Performance budgets

Set budgets after the first representative benchmark, not by arbitrary optimism.

The first benchmark should record:

- Client frame time in an empty world and a dense factory.
- Server tick time with a defined machine and player workload.
- Network traffic per client during movement, combat, and factory observation.
- Save/load time at increasing world sizes.
- Memory use during region streaming.

Every later feature should be measured against these baselines.

---

# 20. Testing and quality strategy

## 20.1 Test layers

**Unit tests:** item accounting, recipes, power calculations, permissions, resource extraction, and state transitions.

**Property-based tests:** inventory conservation, network graph validity, recipe invariants, and transaction idempotency.

**Integration tests:** machine-to-belt-to-storage chains, power distribution, construction, group permissions, and saving.

**Simulation tests:** long-running automated factories, blocked networks, power failures, region unload/reload, and offline catch-up.

**Multiplayer tests:** concurrent interactions, reconnects, latency, packet loss, cheating attempts, and desynchronization.

**Performance tests:** large worlds, dense bases, active transport networks, many clients, and repeated region streaming.

**Playtests:** onboarding, factory clarity, survival pressure, PvP fairness, and the value of each player role.

## 20.2 Reproducibility

Every bug involving simulation should capture enough information to reproduce it:

- World seed and generator version.
- Game build and content version.
- Server configuration.
- Relevant player actions or replay data.
- Region state or save snapshot.
- Network conditions when applicable.

Randomized tests should record their seed.

## 20.3 Release gates

A milestone is not complete because a feature appears to work once. It is complete when:

- Its acceptance criteria pass.
- Relevant automated tests pass.
- It behaves correctly under multiplayer authority.
- It persists across restart where required.
- It has been tested at expected load.
- Known failure modes are documented.
- Its user-facing behavior is understandable.

---

# 21. Production roadmap: concept to play

This roadmap is organized around evidence-based gates. Calendar estimates should be added only after team size, available hours, art capacity, and implementation tooling are known.

## Phase 0 — Concept and product definition

**Purpose:** agree on what game is being built and what it is not.

Deliverables:

- Vision and product pillars.
- Core gameplay loops.
- Initial target audience.
- Provisional server model.
- Initial scope boundaries.
- Risk register.
- Glossary and naming conventions.
- Design decision log.

Exit criteria:

- The team can describe the game in one paragraph.
- Each proposed system supports a pillar or is explicitly deferred.
- The first playable experience is defined.

## Phase 1 — Technical proof-of-technology

**Purpose:** test the riskiest assumptions before building a large codebase.

Build small isolated prototypes for:

1. First-person movement, interaction, and a representative outdoor environment.
2. Placement of foundations and machines with snapping and connectivity previews.
3. Machine production and conveyor simulation using logical items.
4. A dedicated server with multiple clients.
5. Server-authoritative player movement and a basic interaction.
6. Save, shutdown, restart, and recovery.
7. A synthetic factory stress test.
8. A representative asset import and content iteration workflow.

Exit criteria:

- The engine can support the target visual and interaction style.
- The server runs headlessly and is testable in CI.
- Two or more clients can interact with shared authoritative state.
- Factory simulation has a credible scaling path.
- Save recovery survives forced termination tests.
- The team understands the main tooling limitations.

**Decision gate:** choose the engine and networking foundation, or revise the design before proceeding.

## Phase 2 — Core simulation prototype

**Purpose:** prove the industrial loop without building the full world.

Scope:

- One small test environment.
- A minimal resource set.
- Player inventory and hand crafting.
- A few extractors and processing machines.
- Conveyors, storage, and power.
- Basic building placement and dismantling.
- Machine state and failure feedback.
- Local save/load.

Exit criteria:

- A player can gather raw materials and build an automated production chain.
- The chain behaves correctly when inputs, outputs, or power are blocked.
- Production state is inspectable and debuggable.
- The system scales beyond a hand-built demo.

## Phase 3 — First multiplayer vertical slice

**Purpose:** prove the complete promise in a small, controlled experience.

Scope:

- Dedicated server.
- Several connected players.
- One biome or compact test region.
- A small survival loop.
- Resource extraction and crafting.
- Basic factories, belts, and electricity.
- Basic construction and storage.
- Basic combat or a simple conflict test.
- Group permissions.
- Persistence and restart recovery.

Exit criteria:

- A new player can join, gather, craft, construct, and automate.
- Another player can cooperate and interact with the same systems.
- The server remains authoritative for valuable state.
- Both players see consistent machine and inventory results.
- The world survives server restart without item duplication or state corruption.
- The loop is enjoyable enough that testers voluntarily continue playing.

This is the most important early milestone. If it is not fun, do not expand the world or technology tree.

## Phase 4 — Internal playable prototype

**Purpose:** make the game loop substantial enough for repeated internal play.

Add:

- More resource types and recipe chains.
- More machine families.
- Better factory information overlays.
- A larger test map with resource geography.
- A small set of survival hazards.
- Basic vehicles or hauling improvements if the loop needs them.
- More complete building pieces.
- A first research progression path.
- Basic hostile environment or AI threat.

Exit criteria:

- Early progression has a clear purpose.
- Players can establish and improve a small industrial operation.
- Exploration changes what players can build or produce.
- The user interface exposes production problems clearly.

## Phase 5 — Multiplayer systems alpha

**Purpose:** test social and competitive systems with real groups.

Add:

- Group membership and permissions.
- Trade and item transfer safeguards.
- Territory or access-control experiments.
- Basic PvP and structure damage.
- Defenses and repair.
- Raid rules prototype.
- Server administration and moderation tools.
- Region interest management.
- Offline region behavior.

Exit criteria:

- Small groups can cooperate without permission confusion.
- Conflict is legible and has counterplay.
- Offline loss is within the intended fairness envelope.
- Item duplication and economy exploits are actively tested.
- Server owners can administer a world safely.

## Phase 6 — Content and systems alpha

**Purpose:** broaden the game while stabilizing the foundation.

Potential additions:

- More biomes and resource families.
- Pipes and fluid networks.
- Expanded power systems.
- More transportation options.
- Rail logistics.
- Advanced research.
- Trade contracts and player markets.
- Additional server profiles.
- More points of interest and world events.

Exit criteria:

- Content is data-driven and validated.
- New content does not require fragile one-off code.
- Existing worlds can migrate safely.
- Performance remains within measured budgets.

## Phase 7 — Closed beta and hardening

**Purpose:** test the complete experience under realistic conditions.

Focus:

- Onboarding and tutorial clarity.
- Large factory performance.
- Server load and recovery.
- Anti-cheat and exploit testing.
- Save migrations.
- Moderation workflows.
- Network instability.
- PvP balance and offline protection.
- Crash reporting and telemetry.
- Accessibility and usability.

Feature additions should become increasingly rare during this phase.

## Phase 8 — Early Access / public release decision

A public release should happen only when:

- The core loop is repeatably enjoyable.
- Dedicated servers are stable.
- World persistence and migration are dependable.
- Known exploits are controlled or clearly disclosed.
- Server administration is usable.
- Performance is acceptable at the advertised scale.
- Content is sufficient for meaningful progression.
- Support, moderation, update, and rollback procedures exist.

Do not advertise concurrency, world size, or server performance beyond what has been demonstrated in load tests.

## Phase 9 — Post-release development

Possible priorities:

- More biomes and regions.
- New industrial branches.
- Expanded logistics and automation.
- More vehicles.
- Better blueprint sharing.
- Additional server profiles.
- Regional megaprojects.
- Modding support after security and compatibility design.
- Carefully measured server scale improvements.

Post-release development should be guided by telemetry and player feedback, not by feature volume alone.

---

# 22. First playable: exact scope proposal

The first playable should be deliberately small but demonstrate the complete identity.

## 22.1 Player journey

1. Join a persistent dedicated server and spawn in a safe starting area.
2. Gather basic natural resources.
3. Craft a basic tool and starter equipment.
4. Locate a useful resource deposit.
5. Establish a small shelter or workshop.
6. Build a basic extractor or manually load a processing machine.
7. Produce a refined material.
8. Build a second machine and connect production with a conveyor.
9. Generate and distribute power.
10. Store the output and use it to build a more advanced component.
11. Meet another player, cooperate, trade, or contest access to a resource.
12. Log out; the server saves the world.
13. Rejoin later and find the operation in a valid, persistent state.

## 22.2 First playable content limits

Recommended initial limits:

- One biome.
- One compact test map.
- A small, deliberately selected resource catalog.
- A few machine families.
- One basic conveyor system.
- One basic power network.
- A limited set of building parts.
- Basic inventory, crafting, and storage.
- One or two survival pressures.
- A minimal combat or contested-resource test.
- Basic group permissions.
- Dedicated server persistence.

Do not include at this stage:

- Full rail systems.
- Complex fluids.
- Large-scale programmable logic.
- Dozens of weapons.
- Multiple continents or planets.
- Full economy simulation.
- NPC civilizations.
- Advanced aircraft or orbital systems.
- Universal modding framework.

## 22.3 First playable acceptance checklist

- [ ] A new player can join without manual database editing.
- [ ] Player movement and interaction are responsive.
- [ ] Gathering and crafting work on the server.
- [ ] Inventory transactions cannot duplicate items through repeated requests.
- [ ] Structures are placed and removed authoritatively.
- [ ] Machines consume inputs and create outputs correctly.
- [ ] Conveyors transfer items without loss or duplication.
- [ ] Power shortage produces understandable behavior.
- [ ] A second player can use the same factory.
- [ ] Permissions prevent unauthorized access to protected storage.
- [ ] The world saves and reloads correctly.
- [ ] A forced server shutdown does not corrupt completed transactions.
- [ ] Network loss and reconnect do not create divergent inventory state.
- [ ] The experience is fun enough to justify expanding it.

---

# 23. Major risks and mitigation

| Risk | Consequence | Mitigation |
|---|---|---|
| Scope explosion | The project never reaches a playable state | Protect the first playable scope and use milestone gates |
| Factory simulation cost | Server stalls as factories expand | Event-driven simulation, compact data structures, stress tests |
| Replication overload | Lag and bandwidth saturation | Interest management, batching, local visual interpolation |
| Offline raiding | Players abandon persistent worlds | Protected cores, limited siege windows, defender counterplay |
| Resource monopolies | New players cannot compete | Resource distribution, alternative sources, server rules |
| Content authoring burden | Every new machine requires engineering work | Data-driven definitions and validation tools |
| Save corruption | Loss of trust and player progress | Transaction rules, snapshots, journals, crash tests, backups |
| Engine tooling gaps | Slow asset and world production | Technical spike and engine decision gate |
| Cheating and duplication | Economy and PvP become untrustworthy | Server authority, transaction IDs, validation, audit logs |
| Solo-player disadvantage | Only large groups can progress | Multiple viable playstyles and group-size-aware systems |
| Excessive survival chores | Automation is delayed by repetitive maintenance | Keep survival pressure light and purposeful |
| Long-term world stagnation | Mature servers become static or monopolized | Events, resource cycles, infrastructure goals, optional seasonal rules |
| Poor onboarding | New players leave before reaching automation | Guided first factory, contextual help, low-friction recovery |

---

# 24. Decisions that must be made before production lock

These are not reasons to stop planning; they are explicit decision points.

1. **Setting:** grounded industrial frontier, alien world, post-collapse Earth, or another identity?
2. **Visual target:** stylized, grounded semi-realistic, or realistic?
3. **World format:** heightfield/landscape with localized excavation, or full editable voxel terrain?
4. **Primary multiplayer ruleset:** cooperative, mixed PvP, or open PvP?
5. **Server population target:** what concurrency can be supported at acceptable factory density?
6. **World persistence:** permanent community worlds, seasonal worlds, or both?
7. **Death and loot rules:** what is lost, recoverable, protected, or insured?
8. **Raid rules:** what can be attacked, when, at what cost, and with what warning?
9. **Solo balance:** what content and production scale should remain practical for one player?
10. **Economy:** direct barter first, contracts, player markets, or a combination?
11. **NPCs:** environmental creatures only at first, or intelligent factions later?
12. **Modding:** official mod support, server-only content configuration, or no public modding initially?
13. **Distribution and monetization:** paid game, other model, and server-hosting policy?
14. **Target hardware:** minimum and recommended client/server specifications?
15. **Production capacity:** solo development, small team, or larger team?

The initial prototype can proceed without final answers to every question, but decisions affecting the engine, world format, persistence, and PvP model must be validated early.

---

# 25. Immediate next steps

The correct next step is not to start building a huge game. It is to create a controlled preproduction baseline and prove the highest-risk technology.

## Step 1 — Create the project foundation

- Create a canonical project repository.
- Establish the project charter and this master plan as version-controlled documents.
- Establish architecture decision records (ADRs).
- Define source-of-truth ownership for design, code, content, and build configuration.
- Set up CI for formatting, linting, unit tests, headless build, and smoke tests.
- Define contribution and agent execution rules if AI development tools are used.

## Step 2 — Write the first supporting specifications

Create separate, focused documents for:

1. Game Design Document (GDD): player experience, rules, loops, content, and progression.
2. Technical Design Document (TDD): architecture, runtime, simulation, persistence, and networking.
3. First Playable Specification: exact features and acceptance criteria.
4. Risk Register: risks, probability, impact, owner, mitigation, and validation status.
5. Engine Evaluation Matrix: Bevy, Unreal, and Godot against representative tests.
6. Content Schema Specification: item, recipe, machine, building, and resource definitions.
7. Multiplayer Rules Specification: authority, permissions, combat, raids, and server profiles.

## Step 3 — Run the proof-of-technology

Build the smallest representative test that combines:

- First-person character movement.
- A small outdoor environment.
- Placeable foundations and machines.
- A working extractor, processor, and belt.
- A basic power network.
- Two or more networked clients.
- One dedicated headless server.
- Save, restart, and recovery.

Profile it, break it deliberately, and document what fails.

## Step 4 — Decide, then build the vertical slice

Only after the proof-of-technology passes should the project lock its initial engine/networking foundation and proceed to the first multiplayer vertical slice.

---

# 26. Definition of success

The project is succeeding when players naturally create stories such as:

- A solo player establishes a remote mine and builds an efficient supply chain back to a small workshop.
- A group specializes into extraction, manufacturing, logistics, and defense roles.
- A trading settlement becomes valuable because it connects several resource regions.
- A rival group disrupts a transport route, creating a reason for diplomacy, escorts, repairs, or retaliation.
- A power failure reveals an overlooked bottleneck in a sprawling factory.
- A server community builds a shared rail network that no single player could reasonably construct alone.
- A player returns after several days and finds a changed but fair world with their important progress intact.

The strongest measure is not the number of machines, weapons, biomes, or players advertised. It is whether the game's systems consistently produce meaningful decisions, satisfying construction, memorable cooperation, and fair consequences.

---

# 27. Research references for the initial technical baseline

These are references for the engine and multiplayer evaluation, not endorsements or proof that the project will scale without testing.

- [Bevy 0.20 release notes](https://bevy.org/news/bevy-0-20/) — current Bevy release notes and engine changes, published 8 October 2026.
- [Lightyear 0.31 documentation on docs.rs](https://docs.rs/crate/lightyear/latest) — documents Bevy 0.20 compatibility and the Lightyear networking feature set, including authoritative client-server operation, prediction, interpolation, interest management, and bandwidth controls.
- [Unreal Engine — Setting Up Dedicated Servers](https://dev.epicgames.com/documentation/en-us/unreal-engine/setting-up-dedicated-servers-in-unreal-engine) — authoritative dedicated-server model.
- [Unreal Engine — Networking Overview](https://dev.epicgames.com/documentation/en-us/unreal-engine/networking-overview-for-unreal-engine) — replication, relevancy, and network architecture concepts.
- [Unreal Engine — Introduction to Iris](https://dev.epicgames.com/documentation/unreal-engine/introduction-to-iris-in-unreal-engine) — Iris replication design and current cautions.
- [Godot 4.6 release notes](https://godotengine.org/releases/4.6/) — current Godot release notes.
- [Godot dedicated-server export documentation](https://docs.godotengine.org/en/latest/tutorials/export/exporting_for_dedicated_servers.html) — headless server export workflow.
- [Factorio multiplayer architecture](https://wiki.factorio.com/Multiplayer) — reference for deterministic lockstep and the trade-offs of synchronizing inputs rather than full world state.
- [Satisfactory dedicated-server documentation](https://satisfactory.wiki.gg/wiki/Server) — reference for persistent dedicated-server operations and administration.

---

**End of Master Plan v0.1 source baseline**  
**Next formal deliverable:** Project Charter + First Playable Specification + Technical Proof-of-Technology Plan.


---

# 28. Preproduction package and authority

The initial master plan is a broad concept and system inventory. It is now supplemented by three production-facing documents:

- `01_PROJECT_CHARTER_v0.1.md`
- `02_FIRST_PLAYABLE_SPEC_v0.1.md`
- `03_TECHNICAL_PROOF_OF_TECHNOLOGY_v0.1.md`

These documents define the product boundary, the smallest complete playable loop, and the experiments required before the architecture is locked. The package README defines the recommended approval and execution order.

The charter governs product goals and scope. The first-playable specification governs that milestone's content and acceptance tests. The proof-of-technology plan governs the technical experiments and decision gates. Architecture choices are not final until recorded in accepted ADRs supported by measurements.

# 29. Clarifications to the initial technical direction

## 29.1 Bevy is the first candidate to test, not an engine lock

Bevy 0.20 was released on 8 October 2026. Lightyear 0.31 documents compatibility with Bevy 0.20 and identifies itself as a server-authoritative multiplayer library for Bevy. Its package documentation lists prediction, interpolation, bandwidth management, lag compensation, and multiple network topologies. Lightyear's documentation also states a Rust 1.97.1 minimum for the Bevy 0.20 pairing. These facts make the combination a credible first proof-of-technology candidate; they do not prove that it meets the game's performance, content-authoring, or production requirements.

Unreal remains a legitimate alternative. Unreal Engine 5.9 documentation describes Iris as experimental and advises caution when shipping with it. This does not disqualify Unreal: its existing generic replication path remains an option and must be evaluated fairly. Godot remains a possible lower-cost/open-source alternative; its 4.6 documentation includes dedicated-server export support. All engine comparisons must use the same representative workload.

References:

- [Bevy 0.20 release announcement](https://bevy.org/news/bevy-0-20/)
- [Lightyear 0.31 package documentation](https://docs.rs/crate/lightyear/0.31.0)
- [Unreal Engine 5.9 Iris documentation](https://dev.epicgames.com/documentation/unreal-engine/iris-replication-system-in-unreal-engine?lang=en-US)
- [Godot 4.6 export documentation](https://docs.godotengine.org/en/4.6/tutorials/export/exporting_projects.html)
- [Factorio multiplayer architecture reference](https://wiki.factorio.com/Multiplayer)
- [Satisfactory dedicated-server reference](https://satisfactory.wiki.gg/wiki/Server)

## 29.2 Dedicated server and factory simulation must be designed together

Do not treat networking as a later wrapper around a single-player simulation. The server must own inventory, machine, resource, construction, permissions, combat, and persistence truth from the first multiplayer prototype. Clients should receive relevant state and render machine/conveyor animation locally; they should not require every visual item position to be replicated every frame.

## 29.3 Avoid premature player-count promises

The first functional network target is two to four real clients on one dedicated server. This proves shared state and interaction, not production capacity. A later benchmark must include synthetic clients and increasing machine/structure complexity before a production server population is selected.

## 29.4 The development machine is a benchmark baseline, not a minimum spec

The presently known Windows development machine (i7-9700, GTX 1660 Ti 6 GB, 48 GB RAM) is useful as a recorded test baseline. It does not establish minimum, recommended, or server hardware requirements. Benchmark reports must include exact OS, driver, build, settings, workload seed, and measurement method.

# 30. First playable: locked scope candidates

The first playable should prove one complete loop on a compact test map:

**gather → craft → build → extract → process → transport → power → manufacture → cooperate/contest → save → restart → return.**

The candidate scope includes one biome, a compact region, six basic raw-resource categories at most, a small construction kit, extractor, smelter, assembler, generator, one basic power network, one conveyor system, storage, simple permissions, two to four real clients, and a limited conflict/repair test. It excludes full voxel terrain, fluids, rail, complex vehicles, programmable logic, broad weapon catalogs, large-scale economy, multiple biomes, and full NPC factions.

The exact catalog and acceptance criteria are defined in `02_FIRST_PLAYABLE_SPEC_v0.1.md`. This section is a summary, not a second competing specification.

# 31. Required architecture decision records

Before production lock, create and accept ADRs for:

1. Engine and runtime.
2. Client/server networking and replication policy.
3. Industrial simulation representation and scheduling.
4. World terrain, region, and generation/persistence model.
5. Persistence backend, transaction boundaries, snapshot/journal format, and recovery policy.
6. Content definition and validation pipeline.
7. Build, CI, packaging, and server deployment baseline.

Each ADR must include context, options, decision, evidence, consequences, rejected alternatives, migration impact, and revisit triggers.

# 32. Definition of technical proof completion

The proof-of-technology is complete only when the selected candidate has demonstrated:

- A reproducible client and headless server build.
- First-person movement and a representative outdoor scene.
- Two or more clients sharing authoritative world state.
- Server-validated interactions and inventory transactions.
- A small industrial chain with item-conservation invariants.
- Conveyor and power network behavior.
- Save/load and crash-recovery behavior.
- Network impairment and reconnect behavior.
- Performance results at 100, 500, and 1,000 logical machine loads, with active/idle mixtures.
- A maintainable content/asset authoring workflow.
- Accepted ADRs for foundational choices.

A failed candidate is an acceptable result if the experiment is reproducible and prevents a more expensive production mistake.

# 33. Version and status note

**Master Plan v0.2** is a consolidated planning baseline: it preserves the original vision and system inventory while adding the preproduction authority, technical clarifications, first-playable scope summary, required ADRs, and PoT exit criteria. The three companion specifications remain the detailed source of truth for their respective subjects. No implementation milestone is authorized merely by creating these documents.

**End of Master Plan v0.2 source baseline**


---

# 34. Detailed gameplay and technical specifications

The next design layer is contained in four companion documents:

- `04_GAME_DESIGN_DOCUMENT_v0.1.md` — player experience, world, survival, economy, manufacturing, logistics, progression, multiplayer society, combat, UX, and validation questions.
- `05_TECHNICAL_DESIGN_DOCUMENT_v0.1.md` — runtime boundaries, simulation model, industrial graph representations, world regions, networking, persistence, security, observability, and operations.
- `06_PRODUCTION_ROADMAP_v0.1.md` — milestone dependencies, vertical-slice definition, delivery gates, CI, and release discipline.
- `07_RISK_REGISTER_AND_TEST_STRATEGY_v0.1.md` — ranked risks, mitigations, automated verification, performance testing, security testing, and playtest measures.

The GDD and TDD are drafts. They do not override the charter or accepted ADRs. Where a technical capability is not yet demonstrated, the TDD describes a design target and a test rather than claiming it already works.

# 35. Design recommendation: protected settlement core, vulnerable industrial frontier

For the first serious PvP ruleset experiment, test a settlement-core model. The settlement's core and essential protected storage should not be casually erased while owners are offline. Exposed outposts, remote machinery, vehicles, and cargo can remain vulnerable according to clear server rules. Major settlement attacks should have visible prerequisites, a defined conflict state, meaningful cost, and defender counterplay.

This is not a final raid rule. It is the recommended test candidate because it preserves meaningful risk while reducing the chance that a player's entire long-term project is deleted during ordinary offline time. Compare it with more permissive and more protective models before selecting the default.

# 36. Design recommendation: separate first playable from full world simulation

The first playable uses one compact region, one biome, a small resource catalog, a small machine set, one conveyor system, one power network, simple group permissions, and a controlled conflict/repair interaction. It does not require rail, advanced fluids, complex vehicles, full voxel terrain, large NPC factions, or endgame megastructures.

The full GDD explains how those later systems can fit together, but they must not be pulled into the first playable by default.

# 37. Consolidated production sequence

The recommended production sequence is:

1. Approve charter and first-playable boundaries.
2. Complete engine/toolchain and first-person content workflow PoT.
3. Complete dedicated-server and multiplayer authority PoT.
4. Complete industrial simulation and benchmark PoT.
5. Complete world region and terrain PoT.
6. Complete persistence and crash-recovery PoT.
7. Accept architecture ADRs.
8. Build the vertical slice.
9. Complete and playtest the first playable.
10. Expand world, progression, logistics, economy, and conflict through gated alpha milestones.
11. Complete server operations, moderation, backup/restore, compatibility, and performance work before beta.
12. Release only after the release candidate checklist passes.

No calendar estimate is assigned until the project has a defined team/capacity and measured implementation throughput.

**End of Master Plan v0.3**

---

# MASTER PLAN ADDENDUM — VERSION 0.4

**Addendum date:** 8 December 2026  
**Status:** Detailed systems-design package drafted; decisions remain subject to validation.

## 28. Detailed systems design package

The project now has a second detailed design layer covering the systems required to turn the product vision and first playable into a coherent full-game design. The new canonical supporting documents are:

- `08_RESOURCE_ECONOMY_AND_RECIPE_CATALOG_v0.1.md`
- `09_WORLD_GENERATION_AND_ENVIRONMENT_v0.1.md`
- `10_MULTIPLAYER_SOCIETY_AND_CONFLICT_RULES_v0.1.md`
- `11_PLAYER_EXPERIENCE_AND_UX_SPEC_v0.1.md`
- `12_CONTENT_PIPELINE_AND_BALANCE_SPEC_v0.1.md`
- `13_DESIGN_DECISIONS_AND_VALIDATION_MATRIX_v0.1.md`

These documents are drafts for design review, not authorization to implement every listed item. The First Playable Specification remains the scope authority for the first playable.

## 29. Economy and industrial progression

The expanded catalog defines raw resources, refined materials, components, consumables, capital goods, and knowledge inputs. It proposes a tiered machine progression from manual extraction and basic processing through mechanization, industrial networks, chemical processing, advanced manufacturing, and civilization-scale projects.

The catalog intentionally separates first-playable content from later content. Recipe values, durations, energy use, deposit distribution, and machine throughput remain tunable until validated through a balance simulator and playtests.

A concrete unresolved ID conflict has been recorded: the First Playable Specification uses `resource.wood`; the expanded catalog proposes `resource.timber`. Canonical IDs must be reconciled before content schema freeze or persistent saves.

The first-playable production chain is clarified as a candidate experiment: fuel-fired smelting, generator-powered extraction and assembly, and conveyors whose power dependency must be tested. This is a provisional design recommendation, not a locked rule.

## 30. World and environment

The world design now treats geography as a strategic system. Biomes should offer different resources, construction conditions, travel constraints, and industrial opportunities without making essential progression permanently dependent on one location. The world remains bounded and region-streamed as a provisional product direction.

World generation must be seed/version based. Existing generated regions must not be silently regenerated after a generator update. Dormant simulation, region dimensions, resource regeneration, terrain deformation, and environmental effects require proof-of-technology or playtest evidence.

## 31. Multiplayer society and conflict

The multiplayer specification formalizes player identity, groups, roles, capability-based permissions, settlements, outposts, server profiles, trade integrity, conflict escalation, offline protection, and moderation requirements.

The mixed-frontier protected-core model remains the candidate default, not a final raid policy. Exact conflict declaration, preparation period, damage envelope, loss rules, and offline protection require attacker/defender/solo/offline playtests. All profiles must communicate their material rule differences before players invest in a world.

## 32. Player experience and UX

The UX specification now covers first-session onboarding, interaction lifecycle, inventory and crafting, construction placement, machine diagnostics, logistics/power overlays, map information, permissions, trade, notifications, re-entry summaries, accessibility, and usability telemetry.

The essential UX promise is that players can diagnose normal industrial failures in-game without relying on external spreadsheets or developer assistance.

## 33. Content production and balance

Content definitions must use stable IDs, explicit schema/content versions, known units, validated references, and a reproducible manifest. Data should express item/recipe/machine/technology values; code should preserve security and simulation invariants.

The content pipeline must validate references, technology graphs, production cycles, asset availability, localization, scope tags, and migrations before a content bundle is accepted. Modding remains deferred until a security model and compatibility strategy are proven.

## 34. Updated decision governance

The new design decision register distinguishes established principles, provisional recommendations, unresolved decisions, deferred capabilities, and rejected options. This prevents prototype preferences from becoming undocumented production facts.

No engine, world format, networking stack, region size, raid rule, or persistence strategy is considered permanently locked until its decision gate passes and the relevant ADR/DDR is accepted.

## 35. Immediate planning sequence

1. Review and approve the detailed design package at the concept/rule level.
2. Reconcile first-playable item IDs and choose the canonical content schema.
3. Simulate the first-playable recipe/economy graph and prove no free-output loops or inaccessible inputs exist.
4. Prototype the first production chain, including fuel-fired smelting and both passive/powered conveyor alternatives.
5. Produce greybox UX flows for construction, machine diagnosis, power, logistics, and group permissions.
6. Define and run world/region persistence experiments.
7. Run solo, small-group, offline-owner, attacker, defender, and moderator multiplayer scenarios.
8. Complete the engine/networking/persistence proof-of-technology and record ADRs.
9. Freeze the first-playable content list and authorize only its implementation.

## 36. What is not yet complete

This planning package does not yet contain final combat design, detailed building/structural-integrity rules, full vehicle and rail specifications, detailed NPC/ecology design, exact balance tables, complete asset production briefs, server economics/hosting budgets, distribution/monetization policy, or release operations runbooks. These are separate design workstreams and should be elaborated only when their dependencies and target milestone are clear.

The project is still in preproduction. The plan is intended to make implementation safer and more measurable, not to imply that the game has been built or that the technical assumptions have been proven.

---

# Planning Update v0.5 — Additional Production-Critical Systems

**Update date:** 8 December 2026  
**Supporting specifications:** Documents 14–20 in the documentation index.  
**Status:** Detailed design proposals; not implementation authorization.

## A. Project identity

The game title is **Wild Fusion**. “Industrial civilization survival” describes its genre and central fantasy; it is not an alternate title. All new documentation, repository metadata, interfaces, and player-facing product references should use Wild Fusion.

## B. Newly specified system areas

The v0.5 planning baseline adds seven connected specifications:

1. **Construction and structural systems:** spatial placement, structural supports, load classes, blueprints, construction transactions, repair, salvage, permissions, and bounded collapse.
2. **Combat, damage, equipment, and raids:** authoritative damage, equipment roles, injury and recovery, conflict profiles, objective-based raids, counterplay, and anti-grief safeguards.
3. **Vehicles, transportation, and infrastructure:** cargo ownership, roads, vehicles, route automation, rail, signals, pipes, power distribution, and region handoff.
4. **Ecology, fauna, and world threats:** habitat-driven populations, telegraphed threats, environmental hazards, industrial signatures, dormant-region simulation, and bounded incidents.
5. **Live operations, security, and administration:** server lifecycle, observability, trust boundaries, transaction safety, admin roles, backups, migrations, moderation, and incident response.
6. **Audio-visual feedback, accessibility, and presentation:** machine state communication, diagnostics, visual identity, audio scaling, accessibility, localization, and content metadata.
7. **Systems integration and implementation sequencing:** system dependencies, cross-system invariants, vertical slices, implementation gates, and release-readiness contracts.

## C. Architecture consequences

The new specifications reinforce several architecture requirements:

- The server is authoritative for ownership, inventory, production, construction, damage, cargo, permissions, wildlife population state, and persistent world consequences.
- Economic actions use durable, idempotent transactions. Client retries and disconnects cannot create or destroy resources.
- Regions require explicit ownership and handoff semantics for players, vehicles, cargo, structures, and creatures.
- Industrial simulation, structural support, route planning, and ecology use bounded data models rather than unbounded per-object physics or continuously active world simulation.
- All significant systems expose player-facing diagnostics and operator-facing telemetry.
- Structure, vehicle, cargo, and world migrations are versioned and recoverable.
- Admin and moderation actions are permission-scoped and auditable.

These are product/architecture requirements to validate. They do not select an engine, networking library, database, hosting provider, or telemetry vendor.

## D. Integration invariants

The following invariants apply across the project:

1. A resource, cargo manifest, vehicle, structure, or creature has one authoritative owner/location at a time.
2. A failed or retried operation cannot create net resources or duplicate ownership.
3. Clients may predict presentation but may not authoritatively mutate gameplay state.
4. Every persistent state transition has defined save, restart, migration, and recovery behavior.
5. Permission checks are server-side and consistent across structures, containers, vehicles, trade, combat, and administration.
6. Region handoffs cannot leave entities active in two regions or in neither.
7. Every persistent hazard or hostile interaction has a documented countermeasure.
8. Every machine and logistics network exposes enough diagnostics to explain its state.
9. Solo progression remains viable; group scale and specialization add value without creating mandatory social dependencies for basic progression.
10. Future content does not silently enter the first playable milestone.

## E. Revised implementation dependencies

The implementation sequence is clarified as follows:

- **Foundation:** identity/session, stable content IDs, inventory transactions, world regions, persistence, permissions, structured logging, and repeatable client/server builds.
- **First industrial loop:** only the previously approved first-playable catalog and one compact biome.
- **Construction depth:** mature placement, utility diagnostics, blueprints, structural support, repair, and bounded damage.
- **World depth:** additional biomes, fauna, environmental systems, and industrial-signature interactions.
- **Society and conflict:** group roles, claims, direct trade, combat, death/recovery, raids, moderation, and evidence review.
- **Advanced transport and operations:** freight vehicles, routes, rail, cross-region logistics, server browser, backup drills, migrations, and staged updates.

Combat, complex structural destruction, advanced ecology, vehicles, rail, and global live-operation services are not prerequisites for the first industrial playable.

## F. Additional risks requiring explicit validation

- Structural collapse may create performance spikes or destructive griefing if support recalculation is global or unbounded.
- Combat lag compensation may create disputed or impossible hit outcomes.
- Raid rules may produce offline losses, group-size snowballing, or permanent contest locks.
- Vehicle and rail handoffs may duplicate cargo or deadlock.
- Dormant ecology may reset populations or generate resource exploits when regions are loaded repeatedly.
- Admin tooling may become an attack surface or permit untraceable economic intervention.
- Presentation effects may overwhelm frame, audio, or network budgets in large factories.
- Content migrations may break blueprints, structures, recipes, or world saves.

Each risk must have a reproducible test before its system enters a public-facing milestone.

## G. First-playable scope protection

The first playable remains a deliberately small proof of the core survival-to-automation loop. This update does not expand it to include player PvP, raids, advanced structural integrity, vehicles, rail, complex fauna AI, pollution simulation, public server discovery, global moderation services, or final presentation assets.

A feature may enter the first playable only through an explicit scope change that records:
- the user problem it solves,
- its dependencies,
- the acceptance test it enables,
- its performance/security cost,
- and which existing work is displaced.

## H. Immediate design and technical decisions

The next pre-implementation review should resolve or assign evidence owners for:
- `resource.wood` versus `resource.timber` stable ID naming;
- content schema and version/migration rules;
- construction grid and machine anchor rules;
- claims and permission precedence;
- structural support granularity;
- server-profile and raid-protection matrix;
- damage validation/lag compensation;
- cargo ownership and region handoff;
- dormant-region catch-up policy;
- initial ecology and hazard scope;
- operational backup/restore objectives;
- initial accessibility and performance acceptance budgets.

No numeric target should be treated as approved merely because it appears in a draft.

## I. v0.5 completion definition

This planning increment is complete when documents 14–20 are indexed, their dependencies and decisions are recorded, the README points to the current planning baseline, and the repository contains a traceable commit. It does not mean the systems are implemented, validated, or production-ready.
