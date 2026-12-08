# WILD FUSION
## First Playable Specification

**Document:** First Playable Product Specification  
**Version:** 0.1  
**Date:** 8 December 2026  
**Status:** Proposed; implementation not yet authorized  
**Purpose:** Define the smallest complete experience that proves the game's core identity.

---

## 1. What “first playable” means

The first playable is not a collection of disconnected feature demos. It is a small multiplayer game loop in which players arrive in a compact test world, gather resources, establish a workshop, construct and power a simple production chain, move materials automatically, cooperate or compete, and return after a server restart to find the world valid.

It must be possible to play from a fresh world without developer console commands or manual database edits.

The first playable is successful only if the experience itself is understandable and engaging. A technically correct machine demo is not enough.

## 2. Target experience

A new player should be able to:

1. Spawn in a compact frontier test region.
2. Understand the immediate survival and construction objectives.
3. Collect a small set of raw materials.
4. Craft basic tools and a starter workbench.
5. Establish a small protected workshop footprint.
6. Place an extractor at a resource node.
7. Process raw ore into an intermediate material.
8. Use a conveyor to move output to another machine or storage.
9. Generate and distribute enough power for the production chain.
10. Manufacture one useful component that enables the next construction step.
11. Share, restrict, or transfer access to a storage or machine with another player.
12. Test a low-scope conflict interaction in a controlled scenario.
13. Disconnect, restart the server, reconnect, and verify persistence.

The exact tutorial sequence should be taught through contextual prompts and interaction feedback, not a long mandatory text wall.

## 3. Explicit scope boundary

### Included

- PC client prototype.
- First-person movement and camera.
- One compact test region and one biome.
- Dedicated authoritative server process.
- Two to four real networked clients for functional acceptance.
- Basic character health and a light survival pressure model.
- Resource gathering and deposits.
- Inventory, stacks, crafting, and storage.
- Small modular building kit.
- Three-stage industrial chain.
- One conveyor implementation with basic routing.
- One generator and one electrical network implementation.
- Machine state and diagnostic UI.
- Player interaction and group/ownership permissions.
- Basic damage and one controlled conflict test, or a separate PvP test scene if the main loop is not ready for combat.
- Persistent world save/load and crash-recovery tests.
- Automated unit, integration, networking, and persistence tests.
- Profiling and a repeatable benchmark scenario.

### Excluded

- Large open-world content.
- Full voxel terrain.
- Rail, road networks, drones, aircraft, boats, and complex vehicles.
- Fluid networks.
- Programmable logic/circuit systems.
- Complex NPC factions or wildlife ecosystems.
- Large weapon catalogs or advanced combat progression.
- Player-run markets, auctions, taxes, or complex contracts.
- Full research tree and late-game technology eras.
- Multi-biome world generation.
- Large-scale structural physics or collapse simulation.
- Public modding API.
- Matchmaking, global account economy, or cross-server character progression.
- Universal wipe scheduling and a final raid ruleset.

## 4. Prototype world

### 4.1 World size

Use a compact benchmark region large enough to demonstrate resource travel, outpost placement, and line-of-sight/building interactions. Do not pick a shipping-world dimension yet. Record the actual dimensions in the benchmark manifest so test results are reproducible.

### 4.2 Terrain

Initial implementation should use a heightfield or authored terrain mesh with a limited number of resource deposits. Basic local excavation may be represented by deposit health/state rather than fully editable voxel terrain.

### 4.3 Resource distribution

Place starter resources within reasonable walking distance, with at least one deposit far enough away to demonstrate that location and transport matter. Resource placement should avoid a single optimal location that makes every other placement pointless.

### 4.4 World content

One biome, one spawn zone, two or more resource sites, one environmental landmark, and one optional abandoned facility prop set are sufficient. The abandoned site is visual/exploration flavor in the first playable unless it becomes essential to the loop.

## 5. Player and survival specification

### 5.1 Character

- First-person walk, sprint, jump, crouch only if required for level traversal, and interact.
- Health and stamina are required.
- Hunger and hydration may be included as slow pressures; they must not force constant maintenance.
- No permanent skill tree in the first playable.
- Character state persists between sessions where appropriate.

### 5.2 Death and recovery

For the first playable, use a deliberately simple, testable rule: death returns the player to a designated spawn/recovery point; carried test materials may be dropped in a recoverable container or handled by a clearly documented loss rule. The prototype must test duplicate prevention when the player dies, disconnects, and reconnects during inventory transfer.

Do not use a punitive permanent character wipe.

### 5.3 Interaction

Use server-validated interaction requests. The server validates distance, ownership/permission, object state, and transaction preconditions before changing inventory or world state.

## 6. First-playable content catalog

The initial catalog should remain intentionally small.

### 6.1 Suggested raw materials

| ID | Display name | Source | First-playable use |
|---|---|---|---|
| `resource.wood` | Timber | Trees / salvage | Foundations, handles, basic structures |
| `resource.stone` | Stone | Surface nodes | Foundations, simple tools |
| `resource.iron_ore` | Iron ore | Deposit | Ingot production |
| `resource.copper_ore` | Copper ore | Deposit | Copper ingot / conductive components |
| `resource.coal` | Coal | Deposit | Generator fuel / processing fuel |
| `resource.scrap` | Scrap | Salvage points | Starter tools and repair materials |

Water can be represented as a survival resource rather than an industrial fluid network in this milestone. If that is too much, use refill points and defer fluid simulation entirely.

### 6.2 Intermediate and manufactured items

| ID | Display name | Example role |
|---|---|---|
| `material.iron_ingot` | Iron ingot | Machine frames and tools |
| `material.copper_ingot` | Copper ingot | Conductive parts |
| `component.mechanical_parts` | Mechanical parts | Machine construction |
| `component.wire` | Wire | Power components |
| `component.basic_circuit` | Basic circuit | One advanced build unlock |
| `component.conveyor_segment` | Conveyor segment | Logistics expansion |

The exact recipe quantities and processing times are balancing placeholders. They should be data-defined and adjusted from playtest telemetry.

### 6.3 Machines

| Machine | Purpose | Inputs | Outputs | Power |
|---|---|---|---|---|
| Basic extractor | Extracts from a resource deposit | Deposit capacity / extraction time | Raw ore or coal | None or small power requirement; choose one model for simplicity |
| Smelter | Refines ore | Ore + fuel or power | Ingot | Fuel-fired for the first implementation, or electric if generator chain is ready |
| Assembler | Combines components | Ingots / parts | Mechanical parts or circuits | Electric |
| Generator | Supplies a power network | Coal or another simple fuel | Electrical supply | Fuel consumption |

**Scope guard:** do not implement both fuel-fired and electric versions of every machine. The first playable needs a readable chain demonstrating extraction, processing, assembly, and power. Select the minimum combinations that make this loop work.

### 6.4 Construction pieces

- Foundation/floor.
- Wall.
- Door or access opening.
- Storage container.
- Workbench.
- Extractor.
- Smelter.
- Assembler.
- Generator.
- Power pole or connection node.
- Conveyor segment, splitter, and merger only if the core topology requires them.
- One simple defensive/obstacle piece for the conflict test.

## 7. Core production chain

The chain must show a meaningful progression from manual work to automated output.

**Example chain:**

1. Player manually collects timber, stone, scrap, and starter ore.
2. Player crafts a workbench and initial building pieces.
3. Extractor gathers iron ore from a deposit.
4. Smelter converts ore into ingots.
5. Conveyor transports ingots to the assembler or storage.
6. Generator supplies the electrically powered assembler and/or conveyor where applicable.
7. Assembler produces mechanical parts.
8. Mechanical parts enable another machine, storage upgrade, or expanded logistics.

The first playable should have one clear bottleneck the player can diagnose and solve, such as insufficient power, blocked output, or lack of an intermediate component.

## 8. Automation behavior

### 8.1 Conveyor contract

- Conveyor segments connect using explicit input/output directions.
- Item movement is logical and authoritative; visual items are client presentation.
- A conveyor cannot create or destroy inventory.
- Full output buffers stop or backpressure upstream movement according to one documented rule.
- Removing or replacing a segment handles in-transit items deterministically.
- Network boundary behavior is tested even if the prototype uses one region.

### 8.2 Machine contract

- Machine definitions are data-driven.
- The server validates recipe unlock, input availability, output capacity, power, and machine permissions.
- Inputs are consumed and outputs created atomically.
- Each production job has a stable operation identifier or equivalent idempotency protection.
- Machine state exposes: idle, running, no input, output blocked, no power, disabled, and faulted.
- Client animation may interpolate progress, but the server owns production completion.

### 8.3 Power contract

- One generator can supply one connected network.
- Consumers have defined demand.
- If demand exceeds supply, a documented priority/shedding rule applies.
- Power state is visible in the world and UI.
- Power state changes do not duplicate or discard item inventories.

No voltage simulation, alternating-current modeling, or complex grid stability is needed.

## 9. Building and ownership

### 9.1 Placement

- Valid/invalid preview before placement.
- Placement checks terrain, collision/overlap, build range, and permissions.
- Materials are consumed only when placement commits.
- Repeated or duplicated placement requests cannot consume materials twice or create duplicate structures.
- Dismantling returns an explicitly defined amount of materials.

### 9.2 Permissions

At minimum:

- Owner.
- Group member.
- Public/authorized visitor.
- Unauthorized player.

For the first playable, simple ownership plus allowlist permissions are sufficient. Avoid designing a complete role hierarchy yet.

## 10. Multiplayer interactions

The functional milestone requires at least two clients connected to one dedicated server. The target test group is two to four clients; this is not a promise about production server capacity.

Required scenarios:

- Two players gather in the same region.
- Both see the same completed structure and machine state.
- One player places a machine while another observes it.
- Both attempt to access a container with different permissions.
- Two players attempt to take the same final item at nearly the same time; only valid transactions succeed.
- Players contribute items to one shared production chain.
- A client disconnects while a machine is running and reconnects.
- Server restart occurs while factory state is persisted.

## 11. Conflict test

The first playable must demonstrate that industry and player conflict can interact, but it does not need a complete PvP game.

Minimum controlled test:

- One basic damage source (one simple weapon or a test-only interaction).
- One destructible non-core structure or exposed outpost asset.
- One repair action with a material cost.
- Server-validated damage, range, cooldown, and permissions.
- Clear feedback for damage and repair.
- A simple scenario in which one player can disrupt an exposed operation while another can defend or repair it.

Do not include unrestricted destruction of a main settlement or unattended inventory. The first playable is testing the relationship between industry, vulnerability, and repair—not final raid balance.

If real combat delays the industrial loop, implement the conflict test in a separate test arena while keeping the same server/structure-damage contracts.

## 12. UI required for the first playable

- Character HUD: health and stamina; hunger/hydration only if included.
- Interaction prompt and error feedback.
- Inventory and hotbar.
- Basic crafting/workbench interface.
- Building placement preview.
- Machine configuration/status panel.
- Storage panel.
- Power connected/unpowered/insufficient supply indicator.
- Conveyor blocked/active indicator.
- Group/permissions panel in minimal form.
- Connection indicator and reconnect feedback.
- Server save/restart state available to developers/admins.

## 13. Persistence requirements

Persist:

- Player identity and position/spawn state.
- Inventory and equipment.
- Placed structures and ownership.
- Machine configuration, progress, and inventories.
- Conveyor topology and buffered items.
- Power network topology and generator/consumer state.
- Resource deposit state.
- Group/permission assignments.
- World seed and generator/content/schema versions.

The implementation may use a simple persistence backend during the prototype, but all domain transactions must go through an interface that can later support a more durable backend.

## 14. First-playable acceptance criteria

### Gameplay criteria

- [ ] A fresh player can join and understand the first objective without developer assistance.
- [ ] Player can gather and craft the required starter materials.
- [ ] Player can place a workshop and the required machines.
- [ ] The extractor produces the correct resource at the correct rate.
- [ ] The smelter transforms inputs into outputs without duplication or loss.
- [ ] The conveyor transfers items correctly and handles blockage.
- [ ] The generator/power network supplies consumers and exposes shortage state.
- [ ] The assembler produces a useful component.
- [ ] The player uses that component to expand or improve the operation.
- [ ] A second player can participate in the same factory.
- [ ] Permissions reject unauthorized access.
- [ ] A controlled conflict/repair interaction behaves authoritatively.
- [ ] The game loop produces a clear next objective after the first chain works.

### Correctness criteria

- [ ] No negative inventories.
- [ ] No item duplication through repeated requests.
- [ ] No item loss through normal conveyor movement, machine completion, or storage transfer.
- [ ] No duplicate structures through repeated placement requests.
- [ ] No unauthorized inventory, machine, or building access.
- [ ] Reconnect restores authoritative player and world state.
- [ ] Server restart restores the saved world.
- [ ] Forced termination tests recover to a valid state.
- [ ] Save migration/version mismatch fails safely with a backup path; it never silently overwrites an incompatible world.

### Performance criteria — provisional test thresholds

These are starting engineering gates, not production promises. Update them only with measured evidence and an ADR.

- The benchmark scenario is documented and reproducible.
- The dedicated server sustains its configured simulation cadence under the agreed first-playable workload.
- At 30 authoritative simulation steps per second, p95 simulation-step time should remain below roughly half the 33.3 ms step budget in the reference workload; p99 must not regularly exceed the step budget.
- At least 100, 500, and 1,000 logical machine instances are tested in synthetic workloads, with idle and active recipe mixes reported separately.
- The network test uses at least two actual clients, then adds synthetic clients to identify the scaling curve.
- The client remains within the chosen frame-time target on the documented reference machine and settings.
- CPU, memory, bandwidth, save time, load time, and replication size are recorded; FPS alone is not an adequate performance measure.

## 15. Required automated test suites

1. Domain unit tests: recipe math, inventory, item stacks, resource extraction, power allocation.
2. Simulation tests: machine lifecycle, conveyor transfers, blocked outputs, network topology changes.
3. Property/invariant tests: total item conservation, no negative stock, idempotent transactions.
4. Multiplayer integration tests: two players interacting with shared state and conflicting requests.
5. Persistence tests: snapshot/load, forced termination, transaction recovery, migration failure.
6. Network impairment tests: latency, jitter, packet loss, reconnect, and resynchronization.
7. Performance tests: increasing machine counts and network clients.
8. Client smoke tests: launch, join, movement, interaction, build, disconnect.

## 16. Definition of done

The first playable is done when all required acceptance criteria pass, CI is green, a clean build can be reproduced from a fresh checkout, a new player can complete the intended loop, the server can restart without damaging the world, and a recorded playtest confirms that players understand and want to continue the factory-building loop.

A green CI run alone does not establish first-playable completion.