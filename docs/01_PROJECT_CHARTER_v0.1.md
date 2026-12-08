# WILD FUSION
## Project Charter

**Document:** Project Charter  
**Version:** 0.1  
**Date:** 8 December 2026  
**Status:** Proposed; approval required before production lock  
**Game title:** Wild Fusion  
**Parent reference:** Wild Fusion Master Plan v0.4

---

## 1. Charter purpose

This charter establishes what the project is, what it is not, which outcomes matter, how scope is controlled, and which decisions must be proven before production commitments are made. It is the executive-level source of truth. Detailed gameplay and technical behavior belong in the Game Design Document (GDD), Technical Design Document (TDD), First Playable Specification, content specifications, and Architecture Decision Records (ADRs).

This charter does not authorize a full production build. It authorizes preproduction and controlled prototypes only.

## 2. Product statement

**Wild Fusion is a persistent multiplayer industrial survival sandbox in which players transform a dangerous resource frontier into connected industrial settlements through exploration, extraction, manufacturing, automation, logistics, trade, cooperation, and conflict.**

The player fantasy is: *Start with almost nothing. Build something extraordinary. Protect what you have created. Decide what kind of civilization you will become.*

The inspirations are reference points, not implementation targets:

- Factorio: deep production chains, automation, throughput, and logistics.
- Satisfactory: first-person 3D construction, exploration, spatial design, and visible factories.
- Rust: persistence, survival pressure, social organization, territorial competition, and consequential conflict.

Wild Fusion must develop its own identity, progression, world, systems, visual language, and social dynamics. It must not copy proprietary assets, distinctive content, maps, UI, names, or protected expression from the reference games.

## 3. Product goals

### G1 — Make automation central

Players should progress from hand work to meaningful industrial automation. Factories must solve practical problems and create new strategic opportunities.

**Evidence:** Players build production chains because they need the output or efficiency, not merely to decorate a base. Automated output must be inspectable and dependable.

### G2 — Make factories spatial and tangible

The game should let players understand the physical layout of production: where materials enter, how they move, which machines process them, where power comes from, and where finished goods go.

**Evidence:** A player can walk through a facility and understand its operation; diagnostics expose bottlenecks without requiring external tools.

### G3 — Make the world strategically relevant

Resource geography, travel routes, environmental conditions, and points of interest should shape where players build and how they connect sites.

**Evidence:** Different locations support different industrial choices. Remote operations create real logistics trade-offs.

### G4 — Make multiplayer emergent, not mandatory griefing

Players should create stories through cooperation, specialization, trading, negotiation, competition, and conflict. PvP should be meaningful but should not be the only viable way to interact with other players.

**Evidence:** Builders, explorers, industrialists, traders, defenders, and combat-focused players can all contribute. A player who is offline is not automatically exposed to unlimited total loss.

### G5 — Make persistence trustworthy

Player progress, machine state, inventories, and world changes must survive normal shutdowns, crashes, and reconnects without duplication or silent loss of completed transactions.

**Evidence:** Automated crash-recovery tests pass; the server can recover from a forced termination into a valid state.

### G6 — Build a maintainable foundation

The project must support iterative content development, automated validation, profiling, test automation, and controlled AI-assisted development without allowing undocumented architecture drift.

**Evidence:** CI validates code and data; architecture decisions are recorded; milestones have objective exit criteria.

## 4. Product non-goals

The following are explicitly outside the initial product baseline unless separately approved:

- A full MMO with hundreds or thousands of concurrent players in one simulation instance.
- Infinite seamless world generation.
- Complete voxel destructibility across the entire world.
- Full computational fluid dynamics.
- Realistic simulation of every item as an individual physics body.
- Full political, legal, or government simulation.
- NPC civilizations with complex diplomacy at first release.
- Orbital, interplanetary, or terraforming gameplay in the first release.
- Mandatory always-on PvP or unrestricted offline base destruction.
- A universal visual scripting language before basic automation is fun.
- A full public mod marketplace before the content and security model is stable.
- A launch date or feature count that is not supported by demonstrated capacity.

These exclusions are not a rejection of future ideas. They protect the first product from unbounded scope.

## 5. Intended player experience

### Primary experience

A player begins with basic survival tools and limited materials. They find a useful location, establish a modest shelter or workshop, extract resources, process them, build an initial production chain, and gradually automate repetitive work. As their operation grows, they need power, storage, transport, access control, and protection. Other players can become collaborators, customers, rivals, or threats.

### Secondary experiences

- Exploration: survey terrain and discover valuable or strategically useful locations.
- Engineering: design efficient, legible production systems.
- Logistics: connect facilities and manage the movement of materials.
- Community: form groups, specialize, trade, and undertake shared projects.
- Competition: negotiate, contest territory, intercept cargo, sabotage exposed infrastructure, or engage in structured raids.
- Recovery: repair and rebuild after setbacks without losing all long-term progress.

### Experience contract

The game promises:

1. Systems that behave consistently and are explainable.
2. Progress that comes from player decisions and work.
3. Automation that remains useful as the game grows.
4. Clear information about machine, power, inventory, and network state.
5. Consequences that can be understood and reasonably countered.
6. Persistence that is reliable enough to trust with long-term projects.

The game does not promise safety from all player conflict, permanent ownership of every resource, or protection from every strategic mistake.

## 6. Provisional product defaults

These defaults are working decisions for preproduction. They are not immutable commitments.

| Decision | Provisional default | Why | Validation required |
|---|---|---|---|
| Platform | PC-first; Windows client as the first development target | Matches the initial first-person 3D scope and current development environment | Input, performance, distribution, and build pipeline |
| Camera | First-person as the primary play view | Strong spatial connection to building, exploration, and survival | Building readability; combat comfort; accessibility |
| Multiplayer | Dedicated-server architecture, designed for solo and multiplayer play | Persistence and server authority are fundamental | Headless operation, costs, reconnect, and load tests |
| World | Bounded, streamed world made of regions | Controllable persistence and simulation cost | Region size, travel, streaming, save performance |
| Terrain | Landscape/heightfield with localized resource excavation initially | Avoids committing to fully editable voxels before proving need | Prototype excavation and construction limitations |
| Core ruleset | Cooperative-first mixed PvP/PvE with configurable server rules | Allows social conflict without making unrestricted offline raiding the default | Playtests with solo, small-group, and larger-group players |
| World resets | Server-owner-configurable; no universal wipe cadence assumed | Supports long-term industrial projects and community preferences | Economy, world congestion, and progression tests |
| Group design | Solo viable; small groups naturally advantageous for scale, not mandatory for basic progression | Avoids a hard class or group-size gate | Progression and production pacing tests |
| Economy | Direct player trade and basic contracts before global markets | Keeps economic complexity proportional to population | Test supply, demand, and abuse before adding markets |
| Art direction | Grounded industrial frontier with a distinct science-fiction identity | Allows readable machines and strong contrast between natural and built spaces | Concept art and production-cost validation |
| Content architecture | Data-driven item, recipe, building, and machine definitions | Supports content expansion and validation | Schema tooling and hot-reload/import tests |
| Simulation | Server-authoritative hybrid: fixed-step for responsive actions, scheduled/event-driven for production | Avoids simulating all industrial content every render frame | Benchmarks, correctness tests, and network consistency |

## 7. Setting and creative direction recommendation

**Recommended working setting:** a remote industrial frontier world containing valuable natural resources and remnants of an earlier, partially understood industrial presence.

This setting is recommended because it naturally supports:

- A reason for players to arrive with limited equipment.
- A wide range of biomes and resource geographies.
- Abandoned facilities as exploration and research opportunities.
- A progression from primitive survival to advanced industry.
- A world identity that is not simply modern Earth with factories.

This is a creative recommendation, not locked lore. Before production art, create three competing one-page setting treatments and evaluate distinctiveness, asset cost, gameplay opportunities, and scope. Do not write a large lore bible until the setting is selected.

## 8. Audience and play styles

The product should support these overlapping play styles:

| Play style | Main motivation | Required support |
|---|---|---|
| Industrial engineer | Design and optimize systems | Belts, machines, recipes, power, diagnostics, blueprints |
| Builder | Create recognizable settlements | Flexible construction, snapping, materials, lighting, defensive layout |
| Explorer | Discover resources and world secrets | Surveying, navigation, traversal, points of interest |
| Logistics operator | Move goods efficiently | Storage, routing, vehicles, scheduling, cargo security |
| Trader | Create value through exchange | Listings or contracts later, direct trade first, item provenance |
| Defender | Protect people and infrastructure | Permissions, alarms, repair, fortification, structured defense |
| Combatant | Win tactical engagements | Responsive movement, readable combat, counterplay, fair rules |
| Solo generalist | Progress independently | Self-sufficient early chain, recoverability, scalable recipes |
| Community organizer | Coordinate a settlement | Group roles, shared plans, permissions, records, community goals |

No role should be a mandatory character class. A player should be able to change focus without starting over.

## 9. Core product loop

**Explore → Gather → Process → Manufacture → Automate → Connect → Protect / Trade / Compete → Expand.**

Every major new system must strengthen this loop or provide a clearly justified supporting experience. Features should not be approved solely because they are technically interesting.

## 10. Progression principles

- Technology unlocks capabilities and new options, not only percentage increases.
- Early recipes teach the production model.
- Midgame recipes create meaningful throughput and logistics decisions.
- Advanced production should encourage specialization and remote operations.
- Research should consume useful manufactured outputs or discoveries, not arbitrary piles of unrelated items.
- Core progression should not become permanently inaccessible because another group captured one indispensable deposit.
- Player skill progression should be modest and reversible; technology and infrastructure should be the primary source of industrial power.

## 11. Fairness and conflict policy

The initial design target is **consequential but bounded conflict**.

Provisional policy:

- No unrestricted total destruction of an unattended player's entire settlement as the default rule.
- Small, exposed assets may be vulnerable; critical settlement infrastructure receives stronger protection or attack requirements.
- Large-scale raids must have cost, information, preparation, and counterplay.
- Defenders need repair and recovery options.
- Group size must not automatically determine every outcome.
- The ruleset must clearly tell players what can be attacked, when, and what is at risk.
- Server operators may configure more permissive or more protective profiles, within supported settings.

The exact raid model is unresolved and requires a dedicated design experiment. Candidate approaches include protected cores, declared conflict windows, siege prerequisites, limited offline damage, and high-value exposed logistics. Do not combine every protection mechanic by default; test simple alternatives.

## 12. Scope-control rules

1. Every feature must name the player problem it solves.
2. Every feature must name its dependencies and failure cases.
3. Every feature must have a measurable acceptance condition.
4. A feature cannot enter the first playable scope without displacing another feature or receiving explicit scope approval.
5. No system may create permanent progress loss without a documented recovery and exploit analysis.
6. No engine, networking, persistence, or world-format decision is permanent until its decision gate passes.
7. Prototype code may be discarded; prototype findings must be preserved.
8. A successful CI run is required but is not sufficient evidence of good gameplay or architecture.
9. Performance claims must include workload, hardware, build mode, and measurement method.
10. Documentation must identify the authoritative source when multiple documents describe the same system.

## 13. Project governance

### Source-of-truth hierarchy

1. Approved project charter for scope and product intent.
2. Approved system specification for detailed behavior.
3. Accepted ADR for architecture choices.
4. Implementation and automated tests for current code behavior.
5. Playtest findings for observed player experience.
6. Issues and discussion for proposed changes, not authoritative decisions.

If documents conflict, record the discrepancy and resolve it. Do not silently choose whichever version is easiest to implement.

### Change control

- Minor implementation changes that preserve a specification may proceed under normal development review.
- Changes to player-facing rules require GDD/specification updates and regression tests.
- Changes to simulation authority, save schemas, networking protocol, world format, security, or foundational architecture require an ADR and migration/recovery analysis.
- A scope increase must include cost, risk, dependency, and scope trade-off.

### AI-assisted development

AI tools may research, draft, implement, test, and audit, but they do not become the source of truth. All changes must be reproducible, reviewable, and validated by repository CI and relevant tests. Agents must not silently weaken requirements, bypass approvals, fabricate test outcomes, or change foundational mechanics without authorization.

If the project is formally adopted as a WPAI project, the current applicable WPAI Constitution and repository governance rules should be bound into the project. That is a project-owner decision and is not assumed by this charter.

## 14. Definition of project success

### Preproduction success

- Product identity and first-playable scope approved.
- Engine/networking/persistence/world-format risks tested.
- Technical decision records completed.
- A small vertical slice demonstrates the core loop with at least two networked clients.
- Save/recovery and inventory integrity tests pass.
- A reproducible build and test process exists.

### First playable success

- A new player can join and understand the first objective.
- Players can create a working multi-stage production chain.
- Automation materially reduces manual work.
- Players can cooperate in a shared factory.
- Players can create a bounded conflict or competition scenario.
- The world persists correctly across shutdown and restart.
- Playtesters voluntarily continue improving their operation after completing the initial objective.

### Early Access readiness

- The primary gameplay loop is complete and repeatable.
- Server stability, persistence, security, moderation, and recovery meet published criteria.
- Content volume supports meaningful ongoing play without artificial grind.
- There are supported server administration tools and clear rules.
- Known limitations and roadmap are documented honestly.

## 15. Unresolved decisions

The following must be resolved before production lock:

- Final title, setting, lore premise, and art direction.
- Client minimum/recommended hardware and graphics target.
- Server population target and world dimensions.
- Terrain deformation model.
- Primary raid and offline protection rules.
- Character death and inventory-loss model.
- Exact resource depletion/regeneration rules.
- Whether NPC wildlife or hostile entities are required for the first public release.
- Player economy beyond direct trade.
- Modding and server customization policy.
- Store/distribution and monetization model.
- Target server operating systems and hosting requirements.
- Whether the Composable Game Platform (CGP) is a useful base or simply a separate research/reference project.

## 16. Charter approval gate

This charter is ready for approval when the project owner accepts the product statement, goals, non-goals, provisional defaults, and scope-control rules. Approval does not select the engine or authorize full production; it authorizes the First Playable and Proof-of-Technology work described in their specifications.