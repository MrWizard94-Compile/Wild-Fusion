# WILD FUSION
## Game Design Document (GDD)

**Document:** Game Design Document — Core Experience and Systems  
**Version:** 0.1  
**Date:** 8 December 2026  
**Status:** Draft for design review; not production-locked  
**Authority:** Project Charter v0.1 governs product scope; this document governs player-facing design intent.

---

## 1. Design goal

Create a persistent first-person industrial survival sandbox in which survival, world exploration, resource geography, manufacturing, automation, logistics, territorial relationships, and multiplayer conflict reinforce one another.

The game's primary source of satisfaction is not simply acquiring a better tool or winning a fight. It is creating a functioning system that changes what the player can do: a mine that feeds a smelter, a smelter that feeds a factory, a factory that supports a remote outpost, and an outpost that creates new strategic possibilities.

## 2. Player experience hierarchy

The game should prioritize these experiences in order:

1. **Immediate agency:** move, observe, gather, build, interact, and understand consequences.
2. **Visible progress:** turn raw resources into useful objects and functioning facilities.
3. **Automation satisfaction:** convert repeated manual effort into reliable production systems.
4. **Spatial expansion:** discover why another location is useful and connect it to existing operations.
5. **Social emergence:** cooperate, trade, specialize, negotiate, compete, and defend.
6. **Civilization-scale ambition:** establish networks and projects that outlive individual sessions.

Combat is important to the Rust-inspired component, but it must not displace the industrial fantasy as the central identity.

## 3. Session structure

### 3.1 Short session

A player chooses one practical objective: gather a missing input, fix a bottleneck, craft a tool, repair a machine, survey a deposit, or complete a trade. The session should produce a visible improvement even when the player has limited time.

### 3.2 Group session

A small group can divide work naturally. One player gathers or surveys, another expands the factory, another handles transport, and another defends or explores. The group should not need rigid classes or a mandatory leader.

### 3.3 Long-running world

Over multiple sessions, players build specialized production sites, transport links, storage hubs, settlements, and relationships with other groups. Long-term progress should come from infrastructure and shared knowledge, not only accumulated personal stats.

## 4. Core loop and system dependencies

**Explore → Gather → Process → Manufacture → Automate → Connect → Protect / Trade / Compete → Expand.**

| System | Inputs | Outputs | Creates a need for |
|---|---|---|---|
| Exploration | Player tools, map knowledge, equipment | Resource discoveries, routes, data, landmarks | Surveying, transport, survival preparation |
| Extraction | Deposits, tools, machines, power | Raw resources | Processing, storage, protection |
| Processing | Ore, fuel/power, machine capacity | Refined materials | Manufacturing, transport, energy |
| Manufacturing | Refined materials, components, recipes | Tools, machines, structures, equipment | More materials, logistics, research |
| Power | Fuel/energy sources, grid connections | Machine operation | Fuel transport, storage, grid management |
| Logistics | Items, routes, network capacity | Material delivery | Infrastructure, security, routing |
| Construction | Materials, space, permissions | Settlements and factories | Maintenance, power, defense |
| Trade | Surplus, demand, trust, route access | Value exchange | Storage, contracts, cargo security |
| Conflict | Objectives, information, resources | Territorial or economic change | Repair, diplomacy, production, defense |

A major feature should connect to at least two other systems or have a compelling standalone player purpose.

## 5. Player character

### 5.1 Core capabilities

- First-person traversal and interaction.
- Gather resources using appropriate tools.
- Craft and place construction pieces.
- Operate machines and vehicles as they are unlocked.
- Carry a limited inventory and use storage/logistics to scale.
- Communicate and cooperate with other players.
- Fight, evade, repair, or negotiate when conflict occurs.

### 5.2 Character progression

Avoid deep character-stat progression that makes newcomers irrelevant. Progression should primarily be expressed through technology, equipment, blueprints, infrastructure, and player knowledge.

Optional personal proficiencies may later reduce friction modestly (for example, a small handling improvement), but they must not make a veteran's character overwhelmingly superior in direct combat or essential production.

### 5.3 Inventory philosophy

Inventory capacity should create early logistical pressure, then become manageable through containers, carts, vehicles, and industrial transport. It should not remain a constant source of tedious item shuffling.

Inventory rules must be explicit:

- Stack limits by item category.
- Weight or volume only if it adds a meaningful decision; do not add both automatically.
- Quick access to frequently used tools.
- Clear encumbrance feedback if used.
- No silent overflow or deletion.
- Server-authoritative transfer and crafting.

## 6. Survival design

### 6.1 Survival purpose

Survival should motivate preparation and exploration. It should not repeatedly interrupt factory work with arbitrary maintenance chores.

### 6.2 Core variables

- Health: damage, recovery, and death state.
- Stamina: exertion and movement burst limits.
- Hydration: sustained environmental and travel pressure.
- Nutrition: slower pressure that influences recovery or stamina.
- Temperature/exposure: introduced only where climate and equipment create meaningful location choices.

The first playable can simplify this to health, stamina, and one slow survival pressure.

### 6.3 Survival pacing rules

- Survival depletion should be slow enough that players can work on a factory objective without checking meters constantly.
- The world should telegraph dangerous conditions.
- Every major hazard needs counterplay through shelter, equipment, route choice, or preparation.
- Industrial automation should eventually reduce survival chores (water production, food preservation, shelter heating) rather than endlessly amplify them.
- Do not introduce disease, sleep, sanitation, or complex medical systems without a clear gameplay case.

### 6.4 Death and recovery

Use a tiered loss model rather than full wipe:

- Carried unsecured goods may be dropped or exposed to recovery.
- Learned core technology and account identity persist.
- Group research and essential infrastructure knowledge should not be erased casually.
- Secure storage is protected by access permissions, not magical invulnerability.
- The exact raid/death loss rules vary by server profile and are visible to players.

The final rules require playtesting against both solo and group players.

## 7. World and setting

### 7.1 Recommended working premise

A remote industrial frontier world contains abundant but geographically uneven resources, dangerous environments, and traces of a previous industrial presence. Players begin with limited means and gradually reconstruct the capabilities needed to operate across the region.

The world should create a sense that players are not simply placing factories on an empty developer canvas. Natural constraints, old infrastructure, deposits, ruins, weather, and travel corridors should influence decisions.

### 7.2 World structure

Use a bounded world composed of streamed regions. Regions support loading, simulation scheduling, persistence, ownership, and server workload management. The world may feel very large through travel time, terrain, landmarks, and resource separation without requiring an infinite map.

### 7.3 Biomes

Each biome should differ in gameplay, not just color:

- Resource availability and deposit depth.
- Temperature, visibility, precipitation, and traversal.
- Suitable power sources.
- Natural hazards.
- Strategic travel routes.
- Construction opportunities and constraints.

A biome should offer at least one benefit and one challenge. Avoid simple linear tiers where every later region is strictly better.

### 7.4 Points of interest

Possible categories:

- Natural landmarks and survey locations.
- Abandoned extraction sites.
- Research or communications facilities.
- Wrecks and salvage fields.
- Caves or hazardous deposits.
- Neutral trade or service locations, if NPCs are later included.

Points of interest should unlock information, resources, routes, or choices rather than exist solely as collectible clutter.

### 7.5 Resource geography

Resources must be distributed to encourage networks without creating irreversible monopolies.

Design rules:

- Essential materials have multiple acquisition paths or distributed deposits.
- High-value materials may be scarce but should not be permanently locked behind one group's control.
- Deposits may be finite, renewable, or slowly regenerating; each class must be communicated.
- Resource extraction leaves readable evidence and has a defined environmental consequence, if any.
- Remote deposits should justify transport infrastructure.

## 8. Resource and item economy

### 8.1 Resource categories

Use categories rather than a massive item list at the start:

1. Basic construction materials.
2. Common ores and fuels.
3. Refined metals and industrial materials.
4. Mechanical and electrical components.
5. Specialized/rare materials.
6. Consumables and survival supplies.
7. Equipment, tools, and weapons.

### 8.2 Item utility rule

Whenever possible, an item should serve more than one meaningful purpose. For example, an industrial metal may support machine frames, transport systems, construction, and equipment. Avoid adding items that appear in exactly one recipe and have no strategic identity.

### 8.3 Scarcity and sinks

A persistent world needs sources and sinks:

- Sources: deposits, salvage, renewable extraction, exploration rewards, player production.
- Sinks: construction, fuel, maintenance, repair, consumables, research, trade fees if used, and losses through conflict.

The economy must be monitored for inflation, hoarding, resource exhaustion, and essential-material shortages. Do not solve every economy issue by adding arbitrary taxes or vendor buy/sell loops.

### 8.4 Provenance and duplication

High-value items and transactions should have server-side records sufficient to investigate duplication and theft. Provenance UI can remain limited; internal auditability cannot.

## 9. Crafting and manufacturing

### 9.1 Manual crafting

Manual crafting teaches recipes and supports emergency or starter production. It should not remain the optimal method for bulk manufacturing.

### 9.2 Workbench crafting

Workbenches provide recipes that require more ingredients, tools, or time. They can be a bridge to the first automated machines.

### 9.3 Machine manufacturing

Machines should be specialized enough to make factory layout meaningful, but not so numerous that content production becomes unmanageable.

Each machine family should introduce a distinct production problem: extraction, thermal processing, mechanical assembly, electrical assembly, chemical processing later, or logistics handling.

### 9.4 Production recipes

A recipe definition should include:

- Stable recipe ID and version.
- Inputs and quantities.
- Outputs and quantities.
- Duration or throughput.
- Power/fuel requirement.
- Machine compatibility.
- Technology unlock.
- Byproducts or waste, if used.
- Validation constraints.

A recipe should not require arbitrary item counts solely to slow progression. Production costs should reflect a desired number of meaningful steps and logistics decisions.

### 9.5 Bottlenecks

Bottlenecks are intended gameplay. Players should be able to diagnose and solve them. The UI should identify whether the issue is missing input, blocked output, insufficient power, disabled machine, invalid recipe, or permission.

## 10. Automation and logistics

### 10.1 Design contract

Automation transfers repeated work from the player to systems they design. It must be predictable, inspectable, and worth constructing.

### 10.2 Belts

Belts are visible transport paths with limited capacity and explicit routing. Items can be visually animated locally, but authoritative transfer uses compact buffers and path state. Splitters, mergers, filters, lifts, and storage interfaces should be introduced only when they create distinct decisions.

### 10.3 Storage

Storage is the bridge between manual and automated logistics. Containers should expose capacity, access policy, filters, and transfer state. Later systems may support request-based logistics, but early storage must remain simple.

### 10.4 Pipes and fluids

Introduce after solid-item logistics. Use a network abstraction with capacity, throughput, volume, fluid type, and pump requirements where gameplay warrants it. Full fluid dynamics are unnecessary unless the design demonstrates a clear benefit.

### 10.5 Roads and vehicles

Vehicles should solve long-distance movement and cargo problems, not simply provide faster personal travel. They introduce route planning, fuel, repair, storage, and exposure to interception. Build vehicle handling in isolation before adding automated fleets.

### 10.6 Rail

Rail is a mid/late-game mass-logistics system. It should reward long-range industrial planning and create strategic infrastructure. Initial rail needs track placement, stations, cargo loading/unloading, schedules, signaling/collision rules, and damage/recovery rules. It is explicitly excluded from first playable.

### 10.7 Logistics diagnostics

Players should be able to identify blocked routes, empty buffers, full storage, missing connections, and unauthorized nodes. Provide network overlays and a way to inspect an item's route or a machine's input source.

## 11. Power and energy

### 11.1 Gameplay purpose

Power creates a connection between resource supply, production capacity, and infrastructure layout. It should be a strategic network, not a requirement to place thousands of fiddly cables.

### 11.2 Progression

Possible stages:

- Hand-operated or low-power starter devices.
- Fuel-powered generators.
- Local power distribution.
- Larger plants and energy storage.
- Renewable sources whose output depends on environmental conditions.
- Remote grid connections and switching.
- Advanced energy systems later.

### 11.3 Power rules

- A connected network has supply, demand, capacity, and optional stored energy.
- Machines have explicit power requirements and operating states.
- Overload behavior is consistent and visible.
- Priority/load-shedding allows critical systems to remain powered when capacity is constrained.
- Fuel logistics create a real production need.

Do not build electrical engineering simulation beyond what players can understand and use strategically.

## 12. Construction and settlement design

### 12.1 Construction styles

Support both modular structural construction and machine placement. Players should be able to create compact workshops, large factories, vertical structures where supported, and remote outposts.

### 12.2 Placement quality

Placement should communicate:

- Validity.
- Alignment and snapping.
- Terrain suitability.
- Collision/clearance.
- Connection points.
- Ownership boundary.
- Required materials.

### 12.3 Structural rules

Start with simple support/integrity rules. Avoid simulation-heavy collapse physics until building geometry and networked damage are stable.

### 12.4 Settlement categories

A settlement is a group-owned or player-owned collection of buildings and infrastructure. It may have a protected core, shared access rules, alarms, storage, and a map presence. An outpost is smaller and more exposed. A logistics hub may be valuable even if it is not a full base.

### 12.5 Maintenance

Maintenance should protect meaningful infrastructure from neglect, not become a universal upkeep tax. Limit maintenance requirements to assets that have a clear resource or gameplay purpose.

## 13. Progression and research

### 13.1 Technology tiers

The following tiers are a progression framework, not a locked item list:

| Tier | Theme | Capability change |
|---|---|---|
| 0 — Survival | Hand tools and shelter | Gather, craft, establish a foothold |
| 1 — Primitive industry | Basic extraction and processing | Convert raw resources into useful materials |
| 2 — Mechanization | Motors, conveyors, basic generators | Automate repetitive production |
| 3 — Industrial networks | Larger power, storage, transport | Connect specialized sites |
| 4 — Advanced industry | Robotics, advanced materials, automation controls | Operate more complex production systems |
| 5 — Civilization projects | Large-scale infrastructure | Coordinate projects that require community-scale resources |

Do not force all players through a rigid linear sequence if alternative routes are viable. The tiers express capability progression, not mandatory grind walls.

### 13.2 Research sources

Research may consume manufactured components, recovered data, samples, or successful exploration objectives. Avoid a generic research currency that disconnects technology from the rest of the factory.

### 13.3 Shared and individual research

Core industrial technology should generally be shared at group/settlement level, with clear rules when a player leaves. Individual knowledge can support tutorials or personal mastery but should not lock essential infrastructure behind one person's attendance.

### 13.4 Long-term goals

Late-game goals should include rail corridors, regional power, advanced factories, research facilities, trade hubs, remote extraction sites, and server-wide projects. Megastructures or orbital systems remain optional future expansions.

## 14. Multiplayer, groups, and society

### 14.1 Server profiles

Long-term profiles may include:

- Cooperative/PvE.
- Mixed PvPvE with structured conflict.
- High-risk open PvP.
- Private community custom rules.

Build reusable rules, not four separate game versions.

### 14.2 Group structure

Groups should support invitations, roles, permissions, shared plans, group research, shared markers, and logs. The first playable needs only owner/member/visitor permissions.

### 14.3 Cooperation

Cooperation should be supported through shared storage permissions, visible production needs, group task markers, shared blueprints later, and trade. Avoid making group chat the only coordination tool.

### 14.4 Trade

Start with direct player exchange. Add contracts, escrow, and public markets after item volume and population justify them. Use explicit confirmation and server-side atomic transfers for high-value exchanges.

### 14.5 Reputation and diplomacy

Do not introduce a complex global reputation score early. Relationships can initially emerge through trade history, group alliances, player reports, and player knowledge. Any future reputation mechanics should be resistant to easy manipulation.

## 15. PvP, raids, and territorial conflict

### 15.1 Core principle

Conflict should target objectives and infrastructure choices, not simply erase another player's time investment.

### 15.2 Conflict spectrum

- Negotiation and access disputes.
- Competition for resource sites.
- Cargo theft/interception.
- Sabotage of exposed infrastructure.
- Local skirmishes.
- Declared attacks or sieges.
- Server-wide territorial competition.

### 15.3 Recommended default raid model to test

Use a settlement-core model:

- A registered settlement core defines a defended home area and its access policy.
- The core and essential protected storage cannot be erased casually while owners are offline.
- Exposed outposts, unprotected machinery, vehicles, and cargo remain vulnerable according to server rules.
- A major settlement attack requires visible prerequisites and a defined conflict state, such as a declaration, siege objective, or server-configured conflict window.
- Defenders receive usable warning and have time to prepare, repair, relocate exposed goods, or negotiate.
- Attackers incur real resource and logistical cost.
- A breach can cause meaningful loss without automatically deleting every structure or all long-term progression.

This is a recommended experiment, not a final rule. Compare it against a more permissive system and a more protective system in controlled playtests.

### 15.4 Anti-abuse requirements

- Prevent repeated low-cost harassment of the same target.
- Prevent shell groups from bypassing ownership and raid cooldown rules.
- Prevent permission abuse when a member leaves a group.
- Log damage and access events for moderation.
- Make protected status visible and consistent.
- Avoid rules that reward timezone abuse or require defenders to be online at arbitrary hours.

## 16. NPCs and environmental threats

NPCs are optional supporting systems, not the core product. If included, start with wildlife or environmental threats that influence travel and extraction. Intelligent factions, diplomacy, and settlements should wait until player-driven systems are engaging.

Threats need readable behavior and counterplay. They should not be added merely to populate the world or increase combat frequency.

## 17. User interface and information design

### 17.1 Core UI philosophy

The player should not need external spreadsheets to understand normal factory operation. Complex optimization may remain optional, but routine diagnosis must be in-game.

### 17.2 Essential panels

- Inventory/equipment.
- Crafting and recipe detail.
- Construction catalog and preview.
- Machine operation/status.
- Storage and permissions.
- Power network overview.
- Logistics route/flow overview.
- Map, survey data, and group markers.
- Trade and transaction confirmation.
- Server connection and persistence status where relevant.

### 17.3 Diagnostic language

Use plain states such as “No input,” “Output full,” “Not connected to power,” “Power demand exceeds supply,” “Blocked route,” and “Access denied.” Avoid cryptic internal error codes as the only player feedback.

### 17.4 Accessibility

Include remappable controls, FOV/sensitivity options, scalable text, color-independent system states, subtitles, configurable audio, and reduced-motion options where feasible. Do not rely on color alone to communicate power, ownership, or machine condition.

## 18. Audio and visual direction

### 18.1 Visual direction

Working target: grounded industrial science fiction with readable silhouettes, believable materials, strong natural/industrial contrast, and manageable asset production. The game's visual signature should come from the scale and movement of player-created infrastructure against the world.

### 18.2 Visual hierarchy

1. Machine function and connection readability.
2. Resource/material differentiation.
3. Navigation and landmarks.
4. Character and combat readability.
5. Environmental atmosphere.
6. High-end effects.

### 18.3 Audio

Machines should communicate start, idle, load, fault, and shutdown states. Large factories need sound aggregation and distance behavior to prevent repetitive noise overload. Audio is part of system diagnostics, not just ambience.

## 19. Onboarding and retention

### 19.1 First-time experience

Teach one complete production chain. Do not introduce every system at once. The player should learn gathering, crafting, machine placement, inputs/outputs, power, and logistics through a short guided objective with optional details.

### 19.2 Re-entry

On joining a persistent world, show a concise summary of important events since the player's last session: group activity, machine alerts, trade status, structure damage, and relevant world changes. Avoid overwhelming players with a full event log.

### 19.3 Returning after loss

Players need understandable recovery paths, clear evidence of what happened, and tools to rebuild. Loss should create a new decision, not a feeling that the world is no longer worth returning to.

## 20. Live-world events and endgame

Events should arise from the world and player activity: rare resource discoveries, environmental shifts, abandoned facility activations, transport disruptions, community projects, or territorial contests. Events should not require daily attendance to avoid missing permanent rewards.

Endgame should expand system scale and coordination rather than merely inflate recipe costs.

## 21. Design validation questions

Track these in playtests:

- Do players understand why they need the next machine?
- Do they build automation because it solves a real problem?
- Can they identify a bottleneck without developer help?
- Does exploration change where or how they build?
- Does the group create useful specialization without hard classes?
- Does the solo player feel viable?
- Does conflict create stories or just frustration?
- Can players recover from loss and continue?
- Do players choose to keep improving their operation after the guided objective?

## 22. GDD change policy

Any change to resource scarcity, death, raid rules, progression gates, machine behavior, economy, or server profiles must include:

- Player problem addressed.
- Expected behavior change.
- Impact on connected systems.
- Abuse/exploit considerations.
- Solo and group impact.
- Test scenario and acceptance criteria.
- Migration/content implications where relevant.