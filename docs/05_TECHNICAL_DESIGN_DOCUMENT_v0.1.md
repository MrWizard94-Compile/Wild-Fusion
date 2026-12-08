# WILD FUSION
## Technical Design Document (TDD)

**Document:** Technical Design — Runtime, Simulation, Networking, Persistence, and Operations  
**Version:** 0.1  
**Date:** 8 December 2026  
**Status:** Candidate architecture; final technology choices remain gated by the PoT.

---

## 1. Technical objectives

The architecture must support:

- First-person interactive 3D client.
- Dedicated authoritative servers.
- Persistent world state.
- Large player-created industrial networks.
- Responsive movement and combat.
- Efficient factory simulation at different activity levels.
- Regional world streaming and persistence.
- Secure item, inventory, building, combat, and trade transactions.
- Reproducible builds, tests, profiling, and content validation.

The design should be a modular monolith initially. Separate executables for client and server are appropriate; a distributed service architecture is not justified until scale or operations demonstrate a need.

## 2. System context

### Client responsibilities

- Rendering and presentation.
- Input capture and local camera/movement prediction where appropriate.
- UI, audio, and accessibility settings.
- Local asset loading and visual effects.
- Local interpolation of authoritative machine/transport state.
- Submission of player intent and input.

### Server responsibilities

- Authentication/session validation at the game-server boundary.
- Authoritative player and world state.
- Resource extraction and inventory changes.
- Construction placement/removal and permissions.
- Machine production and logistics simulation.
- Power allocation.
- Combat and structure damage.
- World-region activity scheduling.
- Persistence transactions and snapshots.
- Audit events and administrative controls.

### External/operations responsibilities

Initially handled by simple deployment and administration tools:

- Server process configuration.
- Start/stop/restart.
- Health and metrics collection.
- Backup/restore.
- Server rules and moderation.
- Log collection and crash reporting.

Account services, matchmaking, global server discovery, and telemetry backends are later components, not required before the first playable.

## 3. Runtime boundaries

### 3.1 Shared domain layer

Contains engine-independent or presentation-independent types and rules where feasible:

- Stable IDs.
- Item and recipe definitions.
- Inventory and transaction contracts.
- Machine state transitions.
- Resource extraction rules.
- Power and logistics domain data.
- Permission decisions.
- Versioned content schemas.

The domain layer must be unit-testable without rendering or network initialization.

### 3.2 Simulation layer

Runs authoritative world rules:

- Player actions and movement authority.
- Resource nodes.
- Structures.
- Machine jobs.
- Conveyor and storage networks.
- Power networks.
- Combat and damage.
- World events.
- Region scheduling.

### 3.3 Presentation layer

Consumes authoritative or predicted state and produces visuals/audio/UI. Presentation may interpolate, animate, aggregate, and cull, but it cannot award items or complete gameplay transactions.

### 3.4 Infrastructure layer

Handles network transport, persistence, configuration, telemetry, logging, and process lifecycle. Domain systems should depend on interfaces, not directly on a specific database or socket implementation.

## 4. Candidate code organization

Start with a small workspace and clear modules. Split into crates only where dependency isolation, build time, or independent tests justify it.

Potential logical modules/crates:

- `ics_domain`: stable IDs, value types, rules, transaction contracts.
- `ics_content`: items, recipes, machine/building definitions, validation.
- `ics_sim`: authoritative systems and scheduling.
- `ics_world`: region generation, terrain, deposits, world edits.
- `ics_industry`: machines, inventories, conveyors, power, future fluids.
- `ics_network`: protocols, replication policy, authentication boundary.
- `ics_persistence`: snapshots, journal, schema migration, recovery.
- `ics_client`: rendering, controls, UI, audio.
- `ics_server`: headless dedicated server executable.
- `ics_tools`: asset/content inspection, world debugging, admin tools.
- `ics_testkit`: synthetic users, fixtures, benchmarks, replay scenarios.

Names are proposals, not pre-created requirements. Avoid one-crate-per-feature fragmentation.

## 5. Simulation model

### 5.1 Authority and clock

The server owns gameplay truth. Use a fixed-step authoritative loop for time-sensitive player/world actions, with an initial 30 Hz test cadence. The cadence is a provisional starting point; movement/combat and industrial simulation may ultimately require separate schedules.

Do not bind simulation to render frame rate.

### 5.2 Multi-rate scheduling

Candidate scheduling classes:

| Class | Examples | Update approach |
|---|---|---|
| High responsiveness | Player movement, combat, interaction validation | Fixed-step, authoritative, latency-conscious |
| Medium activity | Active vehicles, nearby hazards, interactive physics | Fixed-step or bounded update schedule |
| Production events | Recipe completion, extraction cycle, buffer threshold | Scheduled/event-driven |
| Network topology | Belt connection, power graph, permission change | Recompute on change; cache derived state |
| Environment | Weather and slow ambient processes | Lower-frequency scheduled update |
| Dormant regions | Offline factories and distant areas | Bounded catch-up from persisted timestamps/state |

Every scheduled event needs cancellation/replacement semantics when a machine is disabled, removed, disconnected, or reconfigured.

### 5.3 Machine transaction lifecycle

A production operation should follow an explicit state lifecycle:

1. Validate machine operational state.
2. Validate recipe, technology, inputs, output capacity, power/fuel, and access policy.
3. Reserve or consume inputs according to a documented transaction boundary.
4. Create an operation ID and schedule completion.
5. On completion, confirm operation has not already been applied.
6. Commit outputs/byproducts and update buffers.
7. Emit relevant state-change events.
8. Persist the transaction according to durability policy.

Crash behavior must resolve to a valid pre-transaction or post-transaction state, never a partial impossible state.

### 5.4 Inventory invariants

- Quantities cannot be negative.
- Stack limits are enforced server-side.
- A transfer is atomic from the domain perspective.
- A retried operation cannot apply twice.
- One item cannot exist in two authoritative containers simultaneously.
- Item destruction/consumption is explicit and auditable.
- Client UI does not optimistically finalize a valuable transfer until accepted or safely reconciled.

### 5.5 Hybrid representation

Use ECS entities where lifecycle, interaction, and spatial relevance fit. Use specialized data structures for large graphs and buffers:

- Conveyor paths and lane buffers.
- Power connected components.
- Fluid networks later.
- Storage routing graphs.
- Region-local static data.

Avoid assuming that every belt segment, item-on-belt, cable, or fluid unit should be an independently replicated entity.

### 5.6 Event processing and backpressure

Use bounded queues and explicit overload behavior. A burst of topology changes, machine events, or player requests must not create unbounded memory growth. Low-priority visual updates may be coalesced; critical transactions may not be silently dropped.

### 5.7 Simulation determinism

Do not require global deterministic lockstep. Use fixed-point or deterministic arithmetic selectively where it helps item accounting, replay tests, or reproducibility. The server-authoritative model remains the primary correctness mechanism.

## 6. Industrial network representations

### 6.1 Conveyors

Represent belt networks as connected paths/graphs with lane capacity, movement rate, item batches/slots, and explicit junction behavior. Client rendering samples the logical movement state and animates items locally.

Required operations:

- Connect/disconnect segments.
- Add/remove splitter/merger/filter nodes.
- Move item batches.
- Block/unblock output.
- Handle machine destruction/removal.
- Serialize topology and contents.
- Cross region boundaries.

Topology changes should invalidate only affected network portions where practical, not force a full-world recomputation.

### 6.2 Power

Represent a connected electrical network as a graph or connected component with generation, demand, capacity, stored energy, and priorities. Recompute on topology or major load changes; schedule fuel and storage state changes.

Do not emulate electrical waveforms. Provide consistent gameplay semantics.

### 6.3 Fluids, later

Use network volumes and throughput rather than particle/fluid-body simulation. Define mixing, contamination, pressure, and loss only if required by gameplay.

### 6.4 Transport, later

Vehicles and rail need distinct simulation/replication strategies. A train may be one authoritative route-bound system with cargo state; rendering and wheel/bogie animation are client-side presentation. Road vehicles may need more frequent physics updates. Do not force both into one abstraction if the benchmark says otherwise.

## 7. World representation

### 7.1 Region model

The world is divided into stable region IDs. Region metadata includes bounds, generator version, content version, persistence revision, activity state, and links to neighboring regions.

### 7.2 Region states

- Active: nearby players or critical interactions; full required simulation and replication.
- Warm: no players nearby, but scheduled work remains.
- Dormant: summarized state and bounded elapsed-time catch-up.
- Unloaded: serialized state; not resident in simulation memory.

### 7.3 Cross-region networks

Transport/power/logistics connections crossing region boundaries must have stable endpoint IDs and persisted boundary state. Loading order must not affect item count or power state. Cross-region links must be testable with one side loaded and the other dormant.

### 7.4 Terrain strategy

Start with heightfield/landscape terrain and localized resource deposits. Store edits as region-local deltas/journal entries against a versioned generator seed. If digging/tunneling is proven essential, compare a bounded voxel implementation before expanding the terrain scope.

### 7.5 World generation versions

A world records seed and generator version. A generator update must not silently re-roll an existing world. Migration or compatibility must be explicit.

## 8. Networking design

### 8.1 Model

Authoritative client-server. Clients submit inputs/intent; server validates and applies; clients receive relevant state. Prediction is used selectively for responsive player movement and interactions where reconciliation is understood.

### 8.2 Replication categories

- High-frequency: player movement, active combat entities, near-field physics where needed.
- Reliable state changes: construction, inventory, machine configuration, ownership, permissions, trade, damage events.
- Low-frequency/summary: distant factory status, inactive region summaries, map intelligence where permitted.
- Bulk/initial synchronization: region snapshots, structure lists, factory graph sections.

### 8.3 Relevance filtering

Replicate by region, distance, ownership, visibility, team/permission, and gameplay importance. Static structure definitions are sent once or versioned; only changing state is updated. Factory visual details should be reconstructed locally where possible.

### 8.4 Protocol contracts

Each message type must define:

- Direction.
- Authority (client request, server event, or state snapshot).
- Reliability and ordering needs.
- Maximum size.
- Rate limit.
- Validation rules.
- Version compatibility behavior.
- Logging/audit policy.

### 8.5 Transaction identity

Valuable requests should carry an operation/request ID or equivalent idempotency key. The server records or recognizes completed requests so retries cannot duplicate a transfer, placement, production completion, or trade.

### 8.6 Reconnect

On reconnect, the server authenticates the session and sends an authoritative state baseline for relevant entities/regions. Client state is reconciled; stale client inventory or machine state is discarded. Reconnect must not replay valuable requests unless they are idempotently identified.

### 8.7 Network abuse

Validate range, cooldown, resource/tool requirements, ownership, permissions, movement, request rate, message length, and transaction preconditions. The client is not trusted to report successful hits, inventory changes, or recipe completion.

## 9. Persistence architecture

### 9.1 Logical data groups

- World metadata and generator state.
- Region terrain edits and resource deposits.
- Player identity, inventory, equipment, position, and progression.
- Structures and ownership.
- Machine recipes, buffers, jobs, and status.
- Conveyor/power topology and contents/state.
- Groups, permissions, and audit records.
- World events and trade records.

### 9.2 Snapshot and journal strategy

Evaluate a transactional embedded store, append-only event/change journal, and/or region files. The final layout must be chosen through measured save/load and recovery tests. Avoid selecting storage from familiarity alone.

### 9.3 Durability classes

Not every state change needs the same disk frequency, but critical transactions do:

- Critical: inventory transfer, trade, item consumption/creation, structure placement/removal, resource extraction, machine completion.
- Periodic: position, non-critical machine telemetry, environmental state.
- Reconstructible: client visual interpolation, cosmetic effects, cached graph results.

The server's acknowledgement policy must match the durability class. Do not tell a client an irreversible transaction succeeded before it is durably committed under the chosen policy.

### 9.4 Snapshots and journals

- Snapshot at controlled intervals or size thresholds.
- Journal changes between snapshots.
- Verify checksums and schema versions.
- Retain backups before migration.
- Recover by replaying only validated committed operations.
- Compact journals safely.

### 9.5 Migration policy

Every world stores build/content/schema/generator/ruleset versions. Migrations must be repeatable, backed up, validated, and observable. If migration fails, preserve the original world and provide a restore path.

## 10. Content data architecture

### 10.1 Stable IDs

Items, machines, recipes, buildings, technologies, and resource deposits use stable IDs independent of display names or file paths.

### 10.2 Definition validation

CI validates:

- Required fields.
- Unique IDs.
- Valid item and machine references.
- Recipe input/output legality.
- No negative or impossible quantities.
- Valid unlock dependencies and no unintended cycles.
- Asset reference existence.
- Schema version compatibility.

### 10.3 Data versus code

Values and simple recipe relationships should be data-driven. Complex behavior requiring specialized logic can use code behind a stable machine/system interface. Do not try to encode all game logic in a generic scripting format before needs are known.

### 10.4 Modding boundary

Keep internal IDs and content schemas stable enough to support a future mod interface, but do not expose unrestricted server code execution. Public modding requires a permissions, sandboxing, versioning, and multiplayer compatibility design.

## 11. Client rendering and presentation

- Client loads visual assets based on authoritative entities/content IDs.
- Interpolate moving entities and item visuals.
- Use LOD, occlusion, instancing, culling, and distance-based effects to control large factories.
- Machine animation should be derived from logical state, not determine it.
- Client cosmetic effects may be dropped/coalesced under load; critical UI state may not.
- Provide developer overlays for entity counts, network relevancy, simulation state, machine buffers, power networks, and replication volume.

## 12. Security and moderation

### 12.1 Trust boundaries

Treat client input, client-reported time, client inventory, uploaded content, admin actions, and third-party packages as untrusted until validated.

### 12.2 Required controls

- Server authority for valuable state.
- Rate and size limits.
- Authentication/session validation.
- Permission checks at each protected action.
- Audit logs for economy, access, damage, and moderation events.
- Safe configuration and secret handling.
- Dependency/license inventory.
- Save file backup and integrity validation.
- Admin authentication and least privilege.

### 12.3 Anti-cheat

Prioritize architecture-based prevention and server-side anomaly detection. Do not begin with invasive kernel-level client anti-cheat. Escalate only if observed threats justify the privacy, compatibility, and support cost.

### 12.4 Moderation tools

Plan player report, mute/block, server rule visibility, admin audit, ban/appeal, and restore/investigation tools before public operations. Private servers need owner controls without disabling baseline player safety.

## 13. Observability and diagnostics

### Server metrics

- Simulation step duration and missed deadlines.
- Active/warm/dormant/unloaded region counts.
- Player count and connection state.
- Machine count by state.
- Network topology sizes.
- Event queue depth and backlog.
- CPU, memory, disk I/O.
- Network bytes/packets per client.
- Save/journal/snapshot duration and errors.
- Reconnect and desync/reconciliation counts.
- Transaction rejection/duplication detection.

### Diagnostic tools

- World inspector.
- Inventory/transaction inspector.
- Machine and network graph inspector.
- Region state inspector.
- Save validation and backup/restore tool.
- Synthetic load client.
- Deterministic test scenario seeds.
- Structured logs with correlation IDs.

Logs must not expose secrets or unnecessary personal data.

## 14. Build and CI architecture

Required pipelines:

- Format/lint/static checks.
- Unit tests.
- Domain invariant/property tests.
- Headless server build and smoke test.
- Client build.
- Multiplayer integration tests.
- Persistence/crash recovery tests.
- Content/schema validation.
- Performance trend tests.
- Package/artifact validation.

Mark tests as required, advisory, or platform-specific. A skipped or unavailable test is not a pass. Publish exact commit and artifact hashes for release candidates.

## 15. Deployment and operations

### 15.1 Server lifecycle

Provide safe startup, graceful shutdown, autosave, crash recovery, health endpoint or status output, log rotation, and clear world ownership/configuration.

### 15.2 Backups

- Configurable backup frequency and retention.
- Pre-migration backups.
- Off-host copies for public servers.
- Regular restore drills.
- Explicit recovery-point and recovery-time objectives before public launch.

### 15.3 Server configuration

Configurable rules should have schema validation and documented defaults. Avoid arbitrary configuration toggles that have no tests or support policy.

### 15.4 Updates

Server/client protocol compatibility must be explicit. Use version negotiation; require coordinated update where safe compatibility cannot be guaranteed. Provide backup before world migrations.

### 15.5 Hosting model

Do not decide self-hosted, community-hosted, or official hosting until operations and cost are measured. Dedicated-server binaries and admin tools should make at least private community hosting feasible if that remains a product objective.

## 16. Performance strategy

Profile by subsystem, not only aggregate FPS. Use repeatable workload seeds and separate client, server, and persistence measurements.

Important performance levers:

- Event-driven production.
- Compact industrial graphs and buffers.
- Batching and coalescing state changes.
- Relevancy filtering.
- Region activity levels.
- Client-side interpolation and visual reconstruction.
- Spatial partitioning and culling.
- Controlled save batching and snapshotting.

Do not optimize by prematurely lowering all simulation fidelity. First determine which operations dominate under realistic workloads.

## 17. Candidate technology stack

### Leading PoT candidate

- Bevy 0.20 + Rust.
- Lightyear 0.31 evaluated for networking.
- A candidate 3D physics integration evaluated independently.
- A persistence backend selected after transaction and benchmark tests.
- Data-driven content definitions with CI validation.

Bevy 0.20 and Lightyear 0.31 compatibility is documented; Lightyear 0.31 requires Rust 1.97.1 or newer for that pairing. This is a candidate baseline, not a permanent lock. Unreal and Godot remain alternatives under the PoT matrix.

### Technology selection principles

- Pin exact versions for experiments.
- Prefer maintained, documented libraries with compatible licenses.
- Audit transitive dependencies and update policy.
- Avoid adding a dependency for a feature the project can implement simply and safely.
- Record the reason for every foundational technology choice.

## 18. ADR list

Required Architecture Decision Records:

- ADR-001 Engine/runtime.
- ADR-002 Network transport and replication model.
- ADR-003 Simulation tick/event scheduling model.
- ADR-004 ECS/entity versus graph/buffer representations.
- ADR-005 Terrain and region model.
- ADR-006 Persistence and transaction strategy.
- ADR-007 Content definition and schema pipeline.
- ADR-008 Server deployment and update model.
- ADR-009 Client prediction/interpolation policy.
- ADR-010 Security, moderation, and admin boundary.

Each ADR includes context, options, evidence, decision, consequences, rejected alternatives, migration strategy, and revisit triggers.

## 19. Technical definition of done

A system is technically complete only when:

- Its source and behavior are documented at the correct level.
- Unit/integration tests cover normal, boundary, and failure cases.
- Authority and trust boundaries are explicit.
- Persistence behavior is tested if stateful.
- Network behavior is tested if replicated.
- Performance is measured if it runs in a hot path.
- Logs/diagnostics support failure investigation.
- CI passes on a clean build.
- Known limitations are recorded.