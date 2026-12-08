# WILD FUSION
## Vehicles, Transportation, and Infrastructure

**Version:** 0.1  
**Status:** Proposed detailed design; transport scale and technology progression unapproved  
**Scope:** Manual hauling, roads, vehicles, cargo, rail, pipelines, power distribution, logistics routing, and infrastructure vulnerability.

## 1. Purpose

Transportation turns isolated factories into an industrial network. The player should progress from carrying materials by hand to moving bulk cargo through purpose-built infrastructure. Transportation is not merely a convenience: it creates route planning, site selection, throughput, maintenance, security, and economic specialization.

## 2. Logistics hierarchy

Candidate progression:
1. **Manual transport:** carried inventory, hand carts, wheelbarrows, and small containers.
2. **Fixed local logistics:** conveyors, lifts, chutes, pipes, storage buffers, and loading interfaces.
3. **Road transport:** utility vehicles, flatbeds, trailers, and specialized service vehicles.
4. **Automated local transport:** programmable routes, depot schedules, and repeatable loading/unloading.
5. **Rail:** bulk, long-distance freight with track networks, signals, stations, and scheduling.
6. **Advanced logistics:** drones or remote handling, high-capacity pipelines, and network monitoring.

This is a candidate order. Actual unlocks should follow validated production dependencies, not an arbitrary technology count.

## 3. Transport design principles

- A transport method has a reason to exist and a clear trade-off.
- Every transport system exposes capacity, throughput, route, energy/fuel, and status.
- Freight loss, theft, blockage, and breakdowns must be understandable and recoverable.
- Do not require players to manually supervise routine logistics once they have invested in automation.
- Infrastructure consumes space, materials, maintenance, and often energy.
- The server simulates cargo ownership and movement; clients render motion and feedback.
- All cross-region transport must have explicit persistence and recovery semantics.

## 4. Cargo and logistics abstractions

Cargo is an authoritative inventory allocation, not a collection of arbitrary client-owned visual objects. A transport unit or network segment holds a bounded cargo manifest or buffer.

Each cargo record must define:
- Item definition ID and definition version.
- Quantity and stack constraints.
- Source/destination or current owner.
- Containment (vehicle, container, belt buffer, pipeline storage).
- Reserved, in-transit, delivered, lost, or recovered state.
- Transaction/idempotency identifier for transfers.

Transfers are atomic. A load operation removes cargo from its source only when the receiving capacity and destination state are validated. An interrupted load/unload must not duplicate or delete contents.

## 5. Roads and terrain

Roads are a navigation and logistics aid:
- Surface classes influence speed, traction, wear, and access.
- Bridges, slopes, tunnels, and rough terrain have construction and maintenance costs.
- Vehicle navigation must detect blocked routes and avoid impossible terrain.
- Road building should not require full terrain deformation.
- Traffic routes should avoid excessive pathfinding recomputation; route planning can use a graph over validated road/track nodes.

Candidate road quality levels are provisional. The game should allow early improvised paths and later engineered roads without making early travel intolerable.

## 6. Vehicle families

### 6.1 Utility transport
Small, low-capacity vehicles for player movement, tools, and modest cargo. Low infrastructure burden, accessible early.

### 6.2 Freight vehicles
Flatbeds, box trucks, trailers, and bulk carriers. Higher capacity but larger turning radius, braking distance, fuel use, and route constraints.

### 6.3 Specialized vehicles
Service/repair vehicles, mobile cranes, excavators, emergency response, and construction support. Specialized work should not be mandatory for the core production chain unless clearly justified.

### 6.4 Rail
Locomotives and freight cars for high-throughput, long-distance transport. Rail should be efficient per unit of cargo but requires substantial fixed investment, right-of-way, stations, signals, and maintenance.

### 6.5 Aerial/remote options
Drones and remote cargo systems may support scouting, light cargo, surveying, or repair. They should not trivialize distance, terrain, or territorial control. Defer until the baseline transport economy is stable.

## 7. Vehicle ownership and operation

A vehicle has:
- Stable vehicle ID and owner/group policy.
- Chassis/configuration definition and installed modules.
- Condition, damage, maintenance state, and current region.
- Fuel, electrical charge, or other energy store.
- Cargo manifest and capacity limits.
- Driver/authorized operator list.
- Route/autopilot configuration if supported.
- Persistent state required for safe unload and restart.

Permissions distinguish inspect, drive, load, unload, refuel, repair, modify, transfer, and scrap.

Vehicles should not vanish or become inaccessible because the owner disconnects. Group policy must control access. Abandoned vehicles need a clear recovery, decay, or impound rule per server profile.

## 8. Energy and maintenance

Vehicle energy options may include liquid fuel, batteries, grid-connected charging, or hybrid systems. Do not introduce a complex fuel chemistry tree merely to create busywork.

Energy balance should create meaningful choices:
- Fuel density and storage.
- Availability of charging infrastructure.
- Vehicle mass and cargo load.
- Terrain and route distance.
- Maintenance and repair materials.
- Exposure to theft or sabotage.

Maintenance must be predictable and preventable. Random breakdowns that strand expensive freight without warning are unacceptable.

## 9. Conveyor, pipe, power, and rail integration

Transport systems must be designed as a coherent utility layer while retaining distinct semantics.

### 9.1 Conveyors
- Move discrete item quantities through compact logical buffers.
- Expose direction, throughput, blockage, input/output state, and power requirement where relevant.
- Splitters/mergers use deterministic routing policies.
- Belt removal and rerouting must reconcile contents atomically.

### 9.2 Pipes
- Carry defined fluid types with bounded flow and storage.
- Use pumps, valves, tanks, filters, and pressure/flow abstractions where justified.
- Avoid full fluid-particle simulation.
- Contamination and mixing rules must be explicit.

### 9.3 Power distribution
- Power networks connect producers, consumers, storage, transformers, and switches.
- Expose demand, supply, reserve, losses (if modeled), and priority.
- A disconnected or overloaded network must fail visibly and predictably.
- Cable destruction, repair, and region boundary connections must preserve inventory and state invariants.

### 9.4 Rail
- Track topology forms a graph of nodes/segments.
- Signals reserve blocks and prevent deadlocks/collisions.
- Junction behavior, path selection, train length, braking, and stopping distance must be visible to players.
- Loading stations use bounded buffers and explicit cargo transactions.
- A train crossing a region boundary must persist its position, route, cargo, and reservations.

## 10. Automated routes and scheduling

Route automation should be staged:
1. Player-driven operation.
2. Saved route with explicit stops.
3. Scheduled dispatch and loading/unloading.
4. Priority, conditional dispatch, and network optimization.

Avoid arbitrary general-purpose scripting in the first implementation. A declarative route editor is easier to secure, debug, and explain.

Route UI should show:
- Stops and expected order.
- Cargo manifest and capacity.
- Schedule/dispatch policy.
- Fuel/charge estimate.
- Path warnings and blocked segments.
- Last completed delivery and current status.

## 11. Risk and conflict

Transport creates strategic vulnerability:
- Road convoys may be intercepted.
- Rail depots and switches may be sabotaged.
- Pipelines and power routes may be cut.
- Cargo may be stolen or recovered.
- Infrastructure may be exposed to weather or fauna.

But avoid making every trip a mandatory escort mission. Server profiles should determine exposure. Use alarms, locks, route redundancy, secure depots, decoys, and contracts as counterplay.

Cargo loss must be an atomic ownership transition with a durable event record. An attacker cannot create free loot by forcing a source/destination race.

## 12. Performance architecture requirements

- Do not simulate each item on a belt as a networked rigid body.
- Use logical buffers and client-side visual interpolation.
- Use route graphs and bounded pathfinding.
- Update distant/inactive vehicles at reduced fidelity only when their behavior can be safely approximated.
- Cross-region transfers use authoritative handoff records.
- Never allow a vehicle, cargo manifest, or train to exist in two active regions simultaneously.
- Reconcile route automation after restart from durable state rather than trusting client memory.

## 13. First playable boundary

The first playable should use manual carrying, short conveyors, storage buffers, and only the transport required by its approved factory loop. It does not need drivable vehicles, automated road convoys, rail, complex fluid networks, drones, or a full route scheduler. Cross-region industrial transport is deferred.

## 14. Acceptance tests

- Cargo cannot duplicate or vanish across load/unload, disconnect, restart, or region handoff.
- Vehicle permissions are enforced for every operation.
- Route automation recovers to a safe state after blocked path or restart.
- Rail signals prevent conflicting reservations and deadlock scenarios in defined test layouts.
- Cross-region transfers are single-owner and crash-safe.
- Players can diagnose a blocked network using in-game status tools.
- Inactive logistics remains within the performance budget without silently advancing outcomes incorrectly.

## 15. Open decisions

- Which vehicle appears first and what job it solves.
- Fuel versus battery versus hybrid progression.
- How terrain affects vehicle handling.
- Road graph and rail graph representation.
- Whether pipelines can cross claims or require access agreements.
- Freight insurance, contracts, and cargo ownership rules.
- Autonomous route scope and permitted conditional logic.
- Vehicle persistence and recovery when owners are offline.
