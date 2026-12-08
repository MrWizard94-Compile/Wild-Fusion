# WILD FUSION
## Systems Integration and Implementation Sequencing

**Version:** 0.1  
**Status:** Proposed integration plan; milestone sequencing subject to PoT evidence  
**Purpose:** Connect the product, gameplay, content, technical, and operations specifications into a dependency-aware implementation order.

## 1. Why this document exists

The preceding specifications describe individual systems. Wild Fusion will succeed or fail based on how those systems interact. A technically sound conveyor system can still be a poor feature if it has no useful production chain, unclear UI, no persistence behavior, or no meaningful world context. A raid system can be balanced in isolation but harmful if it destroys the only route a new player can use to progress.

This document is the integration map. It does not authorize the implementation of every system. The First Playable Specification remains the scope authority for the first complete playable loop.

## 2. System dependency map

### 2.1 Foundation systems
These are prerequisites for almost everything else:
- Stable item/recipe/machine/structure IDs and schema versioning.
- Authoritative player identity and session state.
- Server-owned inventory and transaction framework.
- World region identity, loading, persistence, and ownership.
- Spatial queries, collision, placement validation, and permissions.
- Event/audit identity and replay-safe command handling.
- Basic UI state/diagnostics and content localization keys.

### 2.2 Core industrial systems
- Resource nodes and gathering depend on world generation, tools, inventory, and persistence.
- Processing depends on item definitions, recipes, machine state, input/output buffers, energy or fuel, and transaction invariants.
- Conveyors depend on topology, compact buffers, ownership, region boundaries, and machine ports.
- Power depends on producers, consumers, graph connectivity, prioritization policy, and diagnostics.
- Research depends on production outputs, unlock definitions, and solo/group policy.
- Factory analytics depend on consistent production events and stable resource units.

### 2.3 World and construction systems
- Construction depends on spatial placement, material costs, permission evaluation, and persistence.
- Structural integrity depends on structure definitions, connections, loads, support graph, and damage state.
- Weather/environment depends on region state, time progression, exposure, and equipment/shelter response.
- Fauna depends on habitat definitions, region activity, spawn/population state, and threat telegraphs.
- Fire/spill depend on structure/material properties, local event propagation, containment, and bounded updates.

### 2.4 Society and conflict systems
- Groups depend on identity, roles, membership transactions, and audit history.
- Claims/settlements depend on group identity, world spatial boundaries, structure ownership, and server profile.
- Trade depends on inventory transactions, distance/permissions, price/contract policy, and dispute handling.
- Combat depends on authoritative movement, hit validation, damage, equipment, and legal conflict state.
- Raids depend on structure damage, claims, notifications, server profile, loot transactions, and moderation.
- Reputation and sanctions depend on reliable event records and a clear policy.

### 2.5 Transportation systems
- Vehicles depend on movement/physics, energy, inventory manifests, ownership, and persistence.
- Automated routes depend on navigation graphs, depot buffers, schedules, failure recovery, and diagnostics.
- Rail depends on track topology, block reservations, train state, cargo transfer, and cross-region handoff.
- Freight conflict depends on ownership, cargo transaction, combat, claims, and recovery rules.

### 2.6 Live operations
- Server operations depend on health/status, structured logs, metrics, backups, schema migration, and admin permissions.
- Moderation depends on reports, audit events, evidence access, and enforcement workflow.
- Anti-cheat depends on server authority, invariant monitoring, rate limits, and incident triage.
- Updates depend on content/schema compatibility, migrations, canary validation, rollback, and player communication.

## 3. Cross-system invariants

These invariants must hold across all systems:

1. **One authoritative owner:** An item, vehicle, structure, creature, or cargo manifest has one authoritative owner/location at a time.
2. **No free transactions:** A failed or retried operation cannot create net resources or duplicated ownership.
3. **Server validates consequences:** Clients may predict presentation, not authoritative state changes.
4. **Persistence is a gameplay system:** Every meaningful state transition has defined save/load and crash semantics.
5. **Permission checks are consistent:** Construction, containers, vehicles, trade, combat, and admin actions use explicit server-side policies.
6. **Regions hand off exactly once:** Entities/cargo crossing a boundary must not be active in two regions or in neither.
7. **Diagnostics expose causes:** A player should be able to discover why a system is not operating.
8. **Threats have counterplay:** Every persistent hazard or hostile interaction has a documented response path.
9. **Solo progression remains possible:** Group play can improve specialization and scale without making basic progression impossible alone.
10. **Future content cannot silently expand first playable:** Milestone scope changes require a written decision and displaced-work analysis.

## 4. Implementation layers and gates

### Layer A — Deterministic foundation
Deliver:
- Client/server bootstrap.
- Stable content IDs and schemas.
- Identity/session stub.
- Region and persistence skeleton.
- Authoritative inventory and transaction primitives.
- Repeatable build/run/test.
- Structured logs and basic metrics.

Exit evidence:
- Reproducible builds and local test environment.
- Save/load and crash-recovery tests pass for inventory/world state.
- Invalid client commands cannot mutate authoritative state.

### Layer B — First industrial loop
Deliver only the content in the First Playable Specification:
- One compact biome.
- Basic gathering and inventory.
- Basic construction.
- Extraction, smelting, power, assembly, storage.
- Short conveyor/logistics loop.
- Minimal survival needs.
- Small-client shared world.
- Save/restart.

Exit evidence:
- A new player can progress from entry to a working automated production chain.
- Machine bottlenecks are discoverable.
- No resource duplication or silent loss under disconnect/restart.
- Target small-client PoT meets agreed performance thresholds.

### Layer C — Construction and infrastructure depth
Deliver:
- Mature placement and blueprint workflow.
- Structural support and damage.
- Utility networks and diagnostics.
- Roads and manual freight.
- Limited vehicle prototype.
- Material durability/repair.

Exit evidence:
- Players can create, maintain, inspect, and extend a medium-scale factory.
- Structure damage and repair are bounded, readable, and persistent.
- Logistics can cross representative region boundaries safely.

### Layer D — World ecology and environmental depth
Deliver:
- Expanded biome set.
- Fauna population and behavior.
- Environmental hazards.
- Weather/visibility.
- Bounded fire/spill incidents.
- Industry signature interaction.

Exit evidence:
- Exploration and site selection change player decisions.
- Threat cues and countermeasures are understood.
- Dormant-region simulation stays within budget.

### Layer E — Society and contest
Deliver:
- Group roles and permissions.
- Claims and settlement rules.
- Direct trade.
- Combat vertical slice.
- Death/recovery.
- Protected-core/frontier or alternative conflict profile.
- Basic moderation and event review.

Exit evidence:
- Solo, small group, defender, attacker, offline player, moderator scenarios all pass.
- Conflict produces stakes and counterplay without routine total wipes.
- Every loot and ownership transition survives retry and restart tests.

### Layer F — Advanced transportation and live world
Deliver:
- Freight vehicles and saved routes.
- Rail and signals.
- Advanced production/utility networks.
- Server browser/profile discovery.
- Operational dashboards and backup drills.
- Staged updates and migration pipeline.

Exit evidence:
- Cross-region cargo and vehicle state is reliable.
- Operators can safely update, drain, restore, and moderate servers.
- Performance and availability objectives are measured in realistic workloads.

## 5. Vertical slice strategy

Build vertical slices that prove a player-visible result, not disconnected technology demonstrations.

### Slice 1 — Make and power
Player gathers material, places a generator and machine, powers it, produces an output, and saves/reloads.

### Slice 2 — Move and diagnose
Player connects two machines with a conveyor, sees input starvation or output blockage, and resolves it through the UI.

### Slice 3 — Share and persist
Two or more clients interact with the same factory, transfer items, alter a configuration, disconnect/reconnect, and observe consistent state.

### Slice 4 — Build and protect
Players establish a small settlement, use permissions, repair a damaged structure, and understand what is vulnerable under the selected server profile.

### Slice 5 — Explore and expand
Players discover a remote resource, transport equipment/materials, create an outpost, and connect it to the main production network.

### Slice 6 — Contest and recover
Two groups contest a declared objective, damage infrastructure, recover cargo, repair the outcome, and resolve a moderation/report workflow.

Do not attempt Slice 6 before Slices 1–5 are stable.

## 6. Feature readiness contract

A system is not implementation-ready until it has:
- Player purpose and non-goals.
- Scope classification (first playable, alpha, beta, post-launch).
- Data definitions and stable IDs.
- State machine and authoritative owner.
- Inputs, outputs, permissions, and failure behavior.
- Persistence and migration behavior.
- Multiplayer/region-boundary behavior.
- UI/audio/visual feedback.
- Telemetry/diagnostic needs.
- Unit, integration, stress, exploit, and recovery tests.
- Acceptance criteria and a named decision owner.

## 7. Required design and technical artifacts

- Product charter and GDD.
- TDD and approved architecture decision records.
- First playable spec.
- Content schema and validator.
- Economy simulation/balance workbook or script.
- System specifications for construction, combat, transport, ecology, presentation, and operations.
- Risk register and test strategy.
- Versioned build/release checklist.
- Server operator and moderation handbook before public servers.

## 8. Release readiness gates

### Internal playable
- First-playable loop complete.
- Local and dedicated server modes usable.
- Save/load/restart reliable.
- No critical duplication or ownership bugs.
- Performance profile recorded.

### Closed alpha
- Core progression and industrial systems complete enough for repeated sessions.
- Multiplayer reconnect and permissions tested.
- Basic moderation and recovery tools.
- Known exploits documented and prioritized.

### Closed beta
- Server profiles, conflict, logistics, and economy validated with varied player groups.
- Backup/restore and migration drills pass.
- Accessibility and localization reviews conducted.
- Crash/performance telemetry stable.

### Early Access/public release
- No unresolved critical data-loss/security exploit.
- Operational runbooks and support channels active.
- Public server rules, privacy policy, moderation policy, and wipe policy published.
- Rollback and incident response rehearsed.
- Scope, known limitations, and roadmap communicated honestly.

## 9. Immediate next decisions

1. Confirm the first-playable item naming convention and resolve `resource.wood` versus `resource.timber`.
2. Approve stable ID and schema conventions before content data proliferates.
3. Decide whether claims are required before construction or only for protected/shared structures.
4. Validate hybrid snap placement with a small greybox.
5. Choose the first post-playable construction and transport vertical slice.
6. Define the server-profile matrix before balancing combat and raids.
7. Set proof-of-technology performance targets only after capturing baseline hardware and workload.

## 10. Change control

Any change affecting player loss, resource creation, ownership, region handoff, server authority, persistence, or first-playable scope requires a documented decision. A system cannot be declared complete because its happy path works; its failure, retry, reconnect, restart, and abuse paths must also pass.
