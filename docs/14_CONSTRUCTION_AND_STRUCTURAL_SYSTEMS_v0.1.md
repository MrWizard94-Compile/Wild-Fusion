# WILD FUSION
## Construction, Building, and Structural Systems

**Version:** 0.1  
**Status:** Proposed detailed design; not production-locked  
**Scope:** Player construction, placement, structures, utilities, structural integrity, repair, and deconstruction.

## 1. Purpose

Construction is the physical foundation of Wild Fusion. It must support attractive player expression and large industrial layouts while remaining predictable, readable, performant, and fair under multiplayer attack.

The construction system is not a general-purpose physics sandbox. It is a rules-based building system with spatial validation, utility connectivity, ownership checks, and bounded structural simulation. It should make buildings feel substantial without requiring every wall, beam, and machine to run an expensive continuous physics simulation.

## 2. Design principles

1. **Readable before realistic.** Players must understand why a placement is valid, why a structure is unsupported, and what a repair will cost.
2. **Construction supports industry.** Foundations, floors, frames, roofs, access, and utility routing must enable factories rather than become an unrelated crafting grind.
3. **Large builds remain manageable.** Blueprints, snapping, mass placement, filters, and diagnostics are essential at scale.
4. **Ownership is explicit.** Every structure has an owner and effective permission source; no ambiguous shared ownership.
5. **Failure is bounded.** Structural failure should be local and telegraphed. Avoid catastrophic chain collapse from one small support loss.
6. **One ruleset across clients and server.** The server validates placement and structural state; client previews are advisory.

## 3. Building taxonomy

### 3.1 Structural pieces
- Foundations and footings: establish a stable build plane and load transfer to terrain.
- Floors and platforms: support players, machines, storage, and transport.
- Walls and partitions: enclose spaces, provide cover, and separate rooms.
- Columns, beams, trusses, and braces: transfer load across spans and vertical levels.
- Roofs and canopies: provide weather cover and visual mass; some variants may carry limited loads.
- Stairs, ladders, ramps, catwalks, doors, hatches, and lifts: provide access and circulation.
- Windows, shutters, gates, and reinforced barriers: balance visibility, access, and protection.

### 3.2 Industrial and utility pieces
- Machine foundations and mounting pads.
- Conveyor supports, splitters, mergers, lifts, and crossings.
- Pipe supports, manifolds, valves, pumps, and tanks.
- Electrical poles, cable trays, substations, switches, and transformers.
- Track beds, rails, signals, platforms, and loading interfaces.
- Storage foundations, loading bays, vehicle access, and service corridors.

### 3.3 Defensive and civic pieces
- Doors, gates, shutters, barricades, watch platforms, alarm devices, lighting, and controlled access points.
- Settlement markers and utility control nodes.
- Public infrastructure such as roads, bridges, shared depots, and service stations.

These categories describe the eventual catalog, not the first playable inventory.

## 4. Placement model

### 4.1 Recommended model
Use a hybrid placement system:
- Structural pieces primarily snap to a configurable construction grid and defined connection sockets.
- Machines and utility endpoints snap to compatible anchors when practical, with fine adjustment where it does not invalidate simulation or readability.
- Decorative objects may use looser placement rules.
- The world remains three-dimensional; grid snapping is a construction aid, not a claim that all terrain is voxelized.

Grid spacing, rotation increments, socket tolerances, and collision margins are technical and usability parameters to validate in a greybox.

### 4.2 Placement validation
A preview must report distinct reasons:
- Valid placement.
- Collision with existing geometry.
- Unsupported span or insufficient foundation.
- Invalid terrain slope or water depth.
- Missing access/service clearance.
- Outside build permission.
- Resource cost unavailable.
- Incompatible utility socket or machine orientation.
- World/region currently unavailable or protected.

A preview must not promise placement that the server can later reject for a reason the client could have displayed.

### 4.3 Construction transaction
1. Client requests a placement preview using a definition ID and transform.
2. Client displays local predicted validity and exact material cost.
3. On confirmation, server validates ownership, permission, geometry, resources, and placement limits.
4. Server atomically reserves/deducts materials and creates the structure entity or structure record.
5. Server acknowledges the authoritative result.
6. If the request fails, no materials are consumed; if an interrupted transaction has an uncertain result, an idempotency key prevents duplicate placement or duplicate refunds.

Materials should be escrowed only for a short, explicit build transaction. Do not leave invisible long-lived reservations after disconnects.

## 5. Structural integrity model

### 5.1 Do not use unrestricted real-time physics
Structural support should be computed from a graph of structural nodes and connections. Building pieces carry abstract load values and support capacities. The server recalculates affected local clusters when a relevant piece is added, removed, damaged, or changed.

This supports meaningful limits on unsupported spans and vertical stacking without simulating every beam continuously.

### 5.2 Candidate load classes
- Light: decoration, lighting, small conduits.
- Standard: floors, ordinary machines, player traffic.
- Heavy: large machines, storage blocks, vehicle loading equipment, dense industrial assemblies.
- Exceptional: large tanks, cranes, rail bridges, or late-game facilities; likely require specialized foundations.

These are labels for design/data clarity. Exact loads, capacities, and spans remain tunable.

### 5.3 Support states
- **Supported:** capacity safely exceeds current calculated load.
- **Stressed:** support margin is low; warning indicators appear.
- **Overloaded:** normal use is restricted where appropriate; repair/reinforcement is required.
- **Failing:** local damage or loss of function is imminent and clearly telegraphed.
- **Collapsed:** a bounded set of affected pieces is destroyed or converted into debris/salvage.

Support checks should be local to a connected structural cluster. A change to one remote structure must not trigger a full-world recomputation.

### 5.4 Collapse safeguards
- No unbounded cascade beyond the affected cluster.
- Critical load-bearing pieces show projected impact before removal when the player has permission.
- A warning interval is used for non-combat structural overload.
- Deliberate combat damage may bypass the warning only through the tested damage/raid rules.
- Debris must be capped, time-limited, and cheap to replicate.
- Server restart must not change a structure from supported to unsupported absent a recorded world change.

## 6. Materials and building tiers

Material tiers should create distinct strategic choices, not a simple ladder where every later material is strictly superior in all dimensions.

Candidate properties:
- Structural capacity.
- Damage resistance by damage class.
- Fire and heat tolerance.
- Corrosion/weather resistance.
- Conductivity and utility compatibility.
- Construction cost and repair availability.
- Weight and transport burden.
- Acoustic/thermal signature where relevant to detection.

Candidate families include timber, stone, basic metal, reinforced metal, composites, and advanced industrial materials. Their exact names, recipes, and balance belong in the resource catalog and content definitions.

A cheaper structure may be quick to erect and easy to repair; a reinforced structure may require more advanced inputs, transport, and long maintenance chains. Do not make early players unable to build a safe home.

## 7. Blueprints and large-scale building

Blueprints are essential for factory-scale play:
- Save a selection as a reusable layout.
- Display missing materials, unavailable definitions, and blocked placements before construction.
- Support rotation/mirroring where connections remain valid.
- Separate blueprint data from live structure ownership and world state.
- Permit authorized group sharing and version labels.
- Never allow a blueprint to bypass resource cost, placement, permissions, or build limits.
- Bulk placement must submit bounded batches and provide progress/cancel feedback.

The eventual system may support ghosts that show planned structures before materials are delivered. A ghost is not an operational machine and cannot carry inventory, power, or ownership privileges beyond its explicit planning role.

## 8. Repair, salvage, and deconstruction

- Repair consumes defined materials and restores structure condition up to its current maximum.
- Deconstruction is an explicit permission-checked transaction.
- Recoverable materials are a configurable fraction based on condition, damage, and item type; do not guarantee full refunds.
- Combat destruction, voluntary deconstruction, decay, and environmental failure must have distinct event reasons.
- Salvage should be visible and time-limited; it must not create a duplication path.
- Group permissions should separately control build, repair, demolish, and blueprint use.

## 9. Permissions and ownership

Structure actions are checked against an effective permission chain:
1. Server/system restrictions.
2. Settlement or claim policy, if one applies.
3. Group role.
4. Explicit per-structure access list.
5. Owner permission.

A lower layer cannot override a higher-level deny. Ownership transfer must be explicit, audited, and atomic. Departing a group must not leave a structure with ambiguous ownership; the group policy must define whether ownership stays with the group, reverts to the placer, or enters a documented transfer workflow.

## 10. First playable boundary

The first playable uses simple foundations/platforms and a small set of structures sufficient to place the extractor, smelter, generator, assembler, storage, and basic defenses if those defenses are already in its approved scope. It does **not** require advanced structural stress simulation, multi-storey load paths, blueprint sharing, bridge engineering, full damage propagation, or mass construction.

The first playable must prove that placement is authoritative, collision/permission checks are understandable, resources are not duplicated or lost, and placed machinery persists after restart.

## 11. Failure modes and edge cases

- Two players place into the same space simultaneously.
- Player disconnects between resource deduction and structure creation.
- Region unloads during a bulk placement.
- A support is removed while another player or machine occupies the affected floor.
- A group role changes during a demolition request.
- A blueprint references content removed in a newer version.
- A machine is placed at a region boundary and its belts/pipes extend across regions.
- Server rollback restores the inventory but not the structure, or vice versa.
- An exploit attempts to use deconstruction refunds to create resources.
- High-latency client previews disagree with authoritative placement.

Each case requires automated transaction or multiplayer tests before public release.

## 12. Acceptance tests

- Placement validation returns deterministic, explainable failure reasons.
- Concurrent placement cannot overlap or double-spend materials.
- Every placed structure has a stable ID, owner, definition version, and region association.
- Structural recomputation is limited to affected clusters.
- Removing a support yields the same result after save/load.
- Bulk build can be cancelled without orphaning reservations or producing free materials.
- Permissions are enforced server-side for every build, repair, transfer, and demolition action.
- Blueprints never bypass content compatibility, material cost, or world rules.

## 13. Open decisions

- Construction grid scale and snapping behavior.
- Whether foundations are required for all machines or only heavy structures.
- Structural simulation granularity and supported span rules.
- Whether structural collapse is enabled in all server profiles.
- Material-specific resistance and repair rates.
- Blueprint sharing and version migration.
- Build limits per player, group, claim, and region.
- Whether bridges, tunnels, terrain deformation, and large cranes are launch features or later additions.
