# WILD FUSION
## Technical Proof-of-Technology Plan

**Document:** Technical Proof-of-Technology Plan  
**Version:** 0.1  
**Date:** 8 December 2026  
**Status:** Proposed; engine and foundational libraries not yet locked  
**Objective:** Retire the highest-risk technical uncertainties before production architecture is committed.

---

## 1. Purpose and rules

This plan is a sequence of controlled experiments, not an early version of the full game. Each experiment must answer a defined question, produce reproducible evidence, and end in a pass, fail, or revise decision.

Rules:

1. No engine is selected because a feature list looks attractive.
2. No concurrency or factory-scale promise is made from a small demo.
3. Benchmark workloads, hardware, build mode, versions, and settings must be recorded.
4. Prototype code may be thrown away; findings and decision records must be retained.
5. Test dedicated-server operation early.
6. Test persistence and reconnect early, not after content has accumulated.
7. Treat inventory integrity and server authority as core requirements.
8. Do not introduce microservices, distributed databases, or a complex orchestration stack during the first prototype without a measured need.

## 2. Technical hypotheses

| ID | Hypothesis | Evidence required |
|---|---|---|
| H1 | Bevy/Rust can support the visual and content needs of the first-person industrial game | Outdoor scene, character movement, interaction, asset import, profiling, authoring workflow |
| H2 | Bevy can run a dedicated headless authoritative server without requiring client rendering systems | Separate server executable/process, no GPU dependency, automated startup/shutdown |
| H3 | Lightyear can provide a reliable networking baseline for this game's server-authoritative interactions | Two or more clients, movement responsiveness, reliable state changes, disconnect/reconnect, impairment tests |
| H4 | Industrial simulation can be separated from rendering and network replication | Headless simulation tests, domain unit tests, deterministic item accounting, performance profiles |
| H5 | Event-driven or scheduled machine simulation performs acceptably at growing machine counts | 100/500/1,000-machine benchmark and active/idle comparisons |
| H6 | Conveyor topology and contents can be represented compactly without per-item physics or per-item replication | Item conservation, blockage behavior, save/load, network bandwidth measurements |
| H7 | A region-based world can stream and persist without requiring fully editable voxels | Terrain prototype, deposit interactions, construction, region load/unload, edit journal |
| H8 | Persistence can guarantee inventory and production transaction integrity through crashes | Forced termination at transaction boundaries and recovery validation |
| H9 | The content pipeline can be data-driven without making content authoring slower than implementation | Item/recipe/machine import, validation, error reporting, hot reload or fast iteration |
| H10 | The chosen toolchain can be built, tested, packaged, and debugged repeatably | Clean checkout, CI, local build, headless test, artifact packaging |

## 3. Candidate baseline

### Candidate A — Bevy + Rust + Lightyear

**Why test it first:** It aligns with a data-oriented simulation, Rust implementation, custom runtime systems, and a dedicated server. Bevy 0.20 was released in October 2026. Lightyear 0.31 documents compatibility with Bevy 0.20 and server-authoritative client/server networking, with prediction, interpolation, bandwidth management, lag compensation, and multiple network topologies. Lightyear 0.31 requires Rust 1.97.1 or newer according to its package documentation. [Bevy 0.20 release](https://bevy.org/news/bevy-0-20/) · [Lightyear 0.31 package documentation](https://docs.rs/crate/lightyear/0.31.0)

**Risks to verify:** editor and content tooling, scene authoring, animation workflow, physics integration, debugging maturity, API churn, and the amount of custom infrastructure required.

### Candidate B — Unreal Engine

**Why test it:** Strong content-authoring and 3D production workflows, mature rendering and physics systems, and established dedicated-server concepts.

**Risks to verify:** project/build complexity, gameplay-system integration, and the selected networking replication path. Unreal Engine 5.9 documentation still labels Iris replication experimental and explicitly advises caution when shipping with it. The existing generic replication system remains an alternative, so Iris should not be treated as the only Unreal networking option. [Iris documentation](https://dev.epicgames.com/documentation/unreal-engine/iris-replication-system-in-unreal-engine?lang=en-US)

### Candidate C — Godot

**Why test it:** Open-source workflow and documented dedicated-server export mode.

**Risks to verify:** ability to support the desired outdoor world, industrial simulation load, content tooling, networked interaction, and server scale. Godot 4.6 documentation includes an export-as-dedicated-server option. [Godot 4.6 export documentation](https://docs.godotengine.org/en/4.6/tutorials/export/exporting_projects.html)

### Selection strategy

Do not build three complete versions. Build a comparable representative scene and server slice in Bevy first. Test Unreal or Godot only if Bevy misses a critical capability or its content/tooling cost is demonstrably too high. Use the same acceptance questions and benchmark workload for alternatives.

## 4. Reference development environment

The currently known development machine is:

- Windows 11.
- Intel Core i7-9700.
- NVIDIA GeForce GTX 1660 Ti with 6 GB VRAM.
- 48 GB RAM.

Treat this as a known development/profiling machine, not the final minimum specification. Record exact OS build, driver, Rust/engine versions, resolution, graphics settings, and disk type in benchmark output. If hardware changes, retain the old benchmark baseline for comparisons.

The dedicated server must also be tested in a headless environment. The production server OS is not decided yet; test Linux server builds as well as Windows developer builds before selecting a deployment target.

## 5. Shared benchmark workload

Create a repeatable scenario so engine comparisons are meaningful.

### Scene workload

- One compact outdoor region with terrain, foliage, resource deposits, and a few structures.
- One first-person character with movement, camera, interaction, and collision.
- A small construction kit with snapping and placement validation.
- A sample industrial chain: extractor → smelter → conveyor → assembler → storage.
- One generator/power network.
- A configurable count of logical machines: 100, 500, 1,000, and stress-only higher counts if practical.
- A mix of idle machines, active production, blocked outputs, and changing network topologies.
- Two to four real clients, plus synthetic clients for scaling exploration.

### Recorded measurements

- Client frame time: average, p95, p99.
- Server simulation-step time: average, p95, p99, worst spike.
- CPU utilization by process/thread where available.
- Resident and peak memory.
- GPU frame time, VRAM, and draw-call/scene complexity where available.
- Network bytes/sec in each direction, packets/sec, and state update size.
- Save duration, load duration, snapshot size, journal growth.
- Startup and shutdown time.
- Asset import/build duration.
- Crash recovery duration and recovery result.

Every benchmark report must include exact code commit, engine/library versions, build profile, machine, workload seed, and scenario configuration.

## 6. Experiments and gates

### POT-00 — Build and toolchain viability

**Question:** Can a clean checkout produce client and headless-server builds through a repeatable command path?

Tasks:
- Create a minimal project/workspace.
- Pin engine, Rust toolchain, and major dependencies.
- Build the client.
- Build the dedicated server without requiring display/GPU initialization.
- Run unit tests and a headless smoke test.
- Generate build artifacts and test reports in CI.

Pass conditions:
- A fresh machine/runner can build using documented steps.
- Dependency versions are locked.
- The server process can start, report healthy, and exit cleanly.
- Build failures are visible and reproducible.

Fail/revise if the candidate requires undocumented local state or cannot isolate headless server code.

### POT-01 — First-person world and asset workflow

**Question:** Can the engine support an acceptable first-person outdoor scene and a practical asset iteration loop?

Tasks:
- Import one terrain asset or generated landscape.
- Import a small modular structure kit and several machine models.
- Implement player movement, camera, collision, interaction ray/trace, and basic lighting.
- Test materials, LODs, occlusion/culling, instancing, and scene profiling as supported by the engine.
- Document the actual artist/content workflow even if the first content is placeholder.

Pass conditions:
- Interactions are readable and responsive.
- The scene can be profiled and reproduced.
- Asset reimport and iteration are repeatable.
- Known tooling gaps are documented with estimated workaround effort based on evidence, not guesses.

### POT-02 — Server authority and networking

**Question:** Can the candidate deliver responsive player interaction while the server owns valuable state?

Tasks:
- Run one authoritative server and two independent clients.
- Replicate player movement with appropriate prediction/interpolation.
- Implement server-validated interaction and structure placement.
- Add a shared container with competing item-take requests.
- Add disconnect, reconnect, and resynchronization.
- Introduce artificial latency, jitter, and packet loss.
- Record bytes/sec and state update behavior.

Pass conditions:
- Clients cannot invent inventory or structure state.
- Concurrent requests preserve transaction invariants.
- Reconnect restores authoritative state.
- The experience remains usable under the target impairment test.
- No unbounded bandwidth growth is observed from static factories.

### POT-03 — Industrial simulation core

**Question:** Can the simulation run independently of rendering and networking, with correct item conservation and acceptable performance?

Tasks:
- Implement item definitions, stack inventories, recipes, machine states, and production jobs.
- Implement extractor and smelter.
- Add the assembler and storage buffer.
- Implement a conveyor as a path/lane/graph abstraction with compact item buffers.
- Add blocked output and topology-change handling.
- Implement power network supply/demand and a simple load-shedding rule.
- Create headless tests and synthetic benchmarks.

Pass conditions:
- Total item quantities are conserved except for explicitly documented recipe/fuel consumption.
- No negative inventory or duplicate production.
- Production completion is idempotent.
- Idle machines do not consume full per-frame processing cost.
- 100/500/1,000 logical-machine tests produce a clear scaling curve.
- Simulation can run without rendering.

### POT-04 — World region and terrain

**Question:** Can the selected terrain/world strategy support construction, resource deposits, streaming, and persistence without a full voxel world?

Tasks:
- Create one compact region and a second adjacent region.
- Place and persist resource deposits.
- Place structures near terrain boundaries and on varied slopes.
- Load/unload regions.
- Persist player edits and resource extraction state.
- Test structures and logistics crossing the region boundary.
- Prototype limited excavation if required.

Pass conditions:
- Region transitions do not duplicate or lose structures/resources.
- Cross-region ownership and references remain valid.
- Save/load behavior is reproducible.
- Terrain restrictions are acceptable for the desired building experience.

If the heightfield model fails a core gameplay requirement, run a bounded voxel prototype and compare cost before deciding.

### POT-05 — Persistence, transaction integrity, and crash recovery

**Question:** Can we safely save an industrial world and recover after failure?

Tasks:
- Implement versioned snapshots and a transaction journal or equivalent durable transaction mechanism.
- Persist player inventories, structures, machine jobs, conveyor buffers, power state, and deposits.
- Force process termination during item transfer, machine completion, placement, and snapshot creation.
- Restart and validate all invariants.
- Test backup creation, restore, and incompatible schema handling.

Pass conditions:
- No completed operation is duplicated.
- No acknowledged critical transaction is silently lost within the defined durability policy.
- Incomplete transactions recover to a valid pre- or post-transaction state, never a partial impossible state.
- A failed migration preserves the previous world and provides a safe recovery path.

### POT-06 — Performance, profiling, and operating envelope

**Question:** What workload can the architecture actually sustain?

Tasks:
- Run increasing machine counts and active/idle mixtures.
- Increase player and synthetic client counts.
- Increase structure and network topology complexity.
- Test region load/unload and save spikes.
- Profile CPU, memory, bandwidth, disk I/O, and GPU.
- Identify the first limiting resource.

Pass conditions:
- A documented benchmark operating envelope exists.
- Performance degrades predictably rather than collapsing abruptly.
- The next scaling bottleneck is understood.
- The team can distinguish simulation, replication, rendering, and persistence costs.

No production player cap is approved by this gate alone; it creates evidence for a later target.

### POT-07 — Production pipeline and developer ergonomics

**Question:** Can the team build and change the game without excessive manual operations?

Tasks:
- CI for formatting, linting, unit tests, headless integration tests, and build.
- Asset/content validation.
- Versioned data schema checks.
- Reproducible benchmark command.
- Local dedicated-server launcher and two-client test launcher.
- Logs, metrics, debug overlays, and save inspection tools.

Pass conditions:
- A clean checkout can run the expected developer workflow.
- Invalid content fails CI with actionable diagnostics.
- Benchmarks are repeatable.
- A developer can reproduce a reported issue using a saved seed and scenario manifest.

## 7. Provisional numerical thresholds

Use these as initial screening values, not permanent promises.

| Area | Initial test target | Interpretation |
|---|---|---|
| Real clients | 2–4 connected clients | Proves shared state and interaction; not a launch capacity claim |
| Simulation cadence | 30 Hz initial server test | A design starting point for first-person and world interactions; profile before finalizing |
| Step budget | 33.3 ms at 30 Hz | p95 should target less than half this budget for headroom; p99 must not regularly exceed budget |
| Factory synthetic loads | 100, 500, 1,000 logical machines | Separate idle, active, blocked, and topology-change cases |
| Network impairment | 100 ms RTT baseline; 150 ms and 1% packet loss stress case | Adjust to the intended audience and observed quality |
| Reconnect | Disconnect/reconnect repeatedly while machinery is active | Must converge on authoritative server state |
| Persistence | Crash at each critical transaction boundary | Verify atomicity and recovery; no generic “save worked” assertion |
| Client performance | Documented reference-machine settings and p95 frame time | Establish target only after visual baseline and scope are known |

If a threshold is missed, first identify whether the requirement, representation, or implementation is wrong. Do not lower the threshold silently.

## 8. Architecture principles to preserve during the PoT

### 8.1 Domain logic separate from presentation

Recipes, inventory transactions, machine state transitions, extraction, power allocation, and item conservation must be testable headlessly. Rendering and animation must not own game truth.

### 8.2 Server authority

The server validates valuable operations. The client submits intent and presents confirmed or predicted state. The client is never trusted to award items, finish recipes, place structures, or apply damage.

### 8.3 Hybrid simulation

Use fixed-step simulation for responsive actions that need it. Use scheduled/event-driven updates for production systems where valid. Avoid coupling every factory machine to the client render frame.

### 8.4 Hybrid data structures

Use ECS for lifecycle and interactive entities where appropriate. Use compact graph, buffer, or array structures for high-volume industrial networks when benchmarks support them. Do not force all belts, fluid units, or power edges into individual replicated entities.

### 8.5 Modular monolith first

One client application, one dedicated server executable, clear domain modules, and one persistence boundary are enough initially. Split into microservices only after an operational requirement is measured.

### 8.6 Version everything that can invalidate a world

Track game build, content schema, persistence schema, world generator, and world ruleset versions. Save compatibility is a product feature.

## 9. Engine decision matrix

Score each candidate from 1 to 5 after the representative prototype. A score must cite an observed test, measured result, or documented limitation.

| Criterion | Weight | Bevy | Unreal | Godot |
|---|---:|---:|---:|---:|
| Headless authoritative server | 15 | TBD | TBD | TBD |
| Networked first-person responsiveness | 15 | TBD | TBD | TBD |
| Industrial simulation performance | 15 | TBD | TBD | TBD |
| 3D rendering and world streaming | 10 | TBD | TBD | TBD |
| Building/scene authoring workflow | 10 | TBD | TBD | TBD |
| Asset import and iteration | 10 | TBD | TBD | TBD |
| Profiling/debugging | 10 | TBD | TBD | TBD |
| Persistence/testability | 5 | TBD | TBD | TBD |
| CI/build/release workflow | 5 | TBD | TBD | TBD |
| Long-term maintenance and team fit | 5 | TBD | TBD | TBD |
| **Total** | **100** | **TBD** | **TBD** | **TBD** |

Weights may be changed before testing, not after seeing the scores, unless a documented reason is approved. Do not compare raw totals without noting critical pass/fail gates.

### Critical fail gates

A candidate cannot win on weighted score if it cannot:

- Build a headless authoritative server.
- Preserve critical inventory and production transactions.
- Support the first-person prototype target.
- Meet first-playable factory performance after reasonable optimization.
- Support a maintainable asset/content workflow.

## 10. Persistence backend experiment

Compare an embedded database / transactional store plus region files against a simpler serialized snapshot approach. Do not assume a particular database is final.

Measure:

- Read/write throughput for representative world changes.
- Transaction durability and crash recovery.
- Snapshot duration and file size.
- Backup and restore behavior.
- Concurrent access requirements.
- Migration difficulty.
- Operational burden.

The winning approach must support idempotent item transfer, machine completion, placement, trade, and resource extraction. A fast database that cannot recover transactions correctly is not acceptable.

## 11. Risks and failure interpretation

| Failure | Likely implication | Response |
|---|---|---|
| Engine has weak content tooling | Production iteration cost may dominate | Test external tools/custom editor cost and compare alternative engine |
| Networking works for players but not factory state | Replication model needs redesign | Replicate topology and state changes, not every visual item |
| Large active factory is CPU-bound | Simulation representation/scheduling is inadequate | Profile, event-drive, batch, partition, and repeat benchmark |
| Server requires renderer/GPU | Headless architecture is unsuitable | Separate runtime more strongly or reject candidate |
| Reconnect corrupts inventory | Transaction/authority boundary is flawed | Stop feature work until idempotency and resync are corrected |
| World edits cannot persist safely | World format is premature | Reduce terrain editing scope or prototype an alternate representation |
| Data-driven content is awkward | Schema/tooling must be improved | Prototype import/validation workflow before building content volume |
| Benchmark varies widely between runs | Harness is not controlled | Fix workload seed, warmup, hardware/OS state, build profile, and measurement window |

## 12. Required outputs

The PoT is complete only when the repository contains:

1. Runnable representative prototype or documented rejected candidate.
2. Exact dependency/toolchain lock information.
3. Benchmark harness and scenario manifest.
4. Client/server build and run scripts.
5. Automated simulation and persistence tests.
6. Network impairment test results.
7. Performance reports with raw measurements.
8. Engine decision matrix with evidence.
9. ADRs for engine, networking, terrain/world representation, simulation model, and persistence.
10. Updated risk register and revised production estimate based on observed throughput.

## 13. Final decision gate

Proceed to production architecture only when:

- The selected candidate passes all critical gates.
- The first playable can be built on the selected runtime without major unresolved foundational rewrites.
- Inventory/production integrity and crash recovery pass.
- The representative factory workload has a measured operating envelope.
- The team understands the cost of content authoring and debugging.
- Major known limitations have accepted mitigations.

If no candidate passes, revise the target or run a focused alternate-engine test. Do not force a selection to maintain momentum.