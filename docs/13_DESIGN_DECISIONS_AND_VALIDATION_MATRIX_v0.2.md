# WILD FUSION
## Design Decisions and Validation Matrix

**Version:** 0.2  
**Status:** Working decision register  
**Purpose:** Prevent unreviewed assumptions from becoming implementation facts.

## 1. Decision state definitions

- **Established principle:** A product-level rule already present in the charter/GDD/TDD. It may still be refined but cannot be contradicted casually.
- **Provisional recommendation:** The preferred starting choice for a prototype; not production-locked.
- **Unresolved:** Evidence or owner decision is still required.
- **Deferred:** Explicitly outside the current milestone.
- **Rejected:** Considered and excluded, with rationale recorded.

## 2. Current established principles

| ID | Principle | Source | Consequence |
|---|---|---|---|
| P-01 | Persistent first-person industrial survival sandbox | Charter/GDD | Core player experience uses first-person interaction |
| P-02 | Automation is central, not an optional side system | Charter/GDD | Factory systems must be in the first meaningful playable loop |
| P-03 | Server owns gameplay truth | TDD | Inventory, production, ownership, combat and persistence are authoritative |
| P-04 | Industrial networks use specialized data structures where needed | TDD | Do not replicate every item/belt/cable as an independent network object by default |
| P-05 | First playable is deliberately small | First Playable Spec | Future content catalogs cannot silently expand its scope |
| P-06 | Conflict must create meaningful stakes without routine total wipe | Charter/GDD | Raid rules require loss/recovery tests and clear profile differences |
| P-07 | Save integrity and recovery are release-critical | TDD/Roadmap | Crash/restart tests are required before progression is trusted |

## 3. Provisional recommendations

| ID | Recommendation | Why it is preferred initially | Validation required |
|---|---|---|---|
| R-01 | Evaluate Bevy/Rust first, retain Unreal and Godot comparison | Strong fit for Rust/ECS/custom simulation, but tooling risk exists | Engine PoT, content workflow, performance and iteration-time test |
| R-02 | Fuel-fired smelter in first playable | Keeps thermal processing independent of electrical power | Greybox chain test and player comprehension |
| R-03 | Generator powers extractor and assembler | Creates an understandable electrical system | Power model benchmark and usability test |
| R-04 | Use compact logical conveyor buffers, visual item animation on client | Limits simulation and replication cost | Throughput, topology and client-rendering benchmark |
| R-05 | Use bounded regions with active/warm/dormant states | Supports persistence and server workload control | Region size and catch-up experiments |
| R-06 | Mixed-frontier server profile uses protected settlement core plus vulnerable outposts/cargo | Balances persistence with stakes | Solo/group/offline-owner playtests |
| R-07 | Direct trade before markets/contracts | Establishes atomic transfer safely with smaller scope | Disconnect/retry/concurrency tests |
| R-08 | Stable data IDs and data-driven recipe definitions | Supports balancing and migration | Schema validator and content build test |
| R-09 | One compact biome in first playable | Focuses technical/gameplay proof | First playable acceptance test |
| R-10 | Keep combat and advanced NPC factions out of early industrial proof | Prevents combat scope from hiding weak factory fundamentals | Revisit after multiplayer baseline |

## 4. Unresolved decisions and required evidence

| ID | Decision | Options to compare | Evidence needed | Gate |
|---|---|---|---|---|
| D-01 | Engine | Bevy, Unreal, Godot | Prototype build iteration, editor/content pipeline, server and client performance, networking, maintainability | Before architecture lock |
| D-02 | Networking model | Lightyear or alternative networking stack with server authority | Latency, prediction, entity replication, interest management, reconnect, abuse testing | Multiplayer PoT |
| D-03 | First-playable camera/input | First-person only vs future optional camera modes | UX tests, combat and construction readability | First playable freeze |
| D-04 | Conveyor semantics | Passive belts vs powered belts | Power clarity, layout decisions, implementation complexity | Industrial PoT |
| D-05 | Container capacity | Slots vs volume/mass | UI clarity, logistics decisions, server data complexity | Economy freeze |
| D-06 | Wood ID | `resource.wood` vs `resource.timber` | Existing references and naming consistency | Content schema freeze |
| D-07 | Deposit model | Finite, slow-regeneration, mixed | Economic simulation and player behavior | World/economy alpha |
| D-08 | World scale/region size | Multiple candidates | Server memory, streaming, travel, persistence, cross-region tests | World PoT |
| D-09 | Terrain modification | Static terrain with placement rules vs limited deformation vs full deformation | Performance, persistence complexity, core gameplay value | Before world production |
| D-10 | Dormant production | Pause, catch-up, reduced simulation, or selected scheduled events | Fairness, persistence, resource economics, CPU budget | Persistence PoT |
| D-11 | Power shedding | Priority on/off vs proportional partial output | Comprehension, machine semantics, simulation simplicity | Power prototype |
| D-12 | Settlement attack rules | Protected core + exposed outposts, contested zones, permissive raids | Solo, group, offline, timezone, recovery tests | Multiplayer alpha |
| D-13 | Shared research | Personal, group, settlement, server | Group churn and new-player fairness tests | Progression alpha |
| D-14 | Survival pressure | Health/stamina/hydration vs simplified variant | Session interruption and onboarding tests | First playable review |
| D-15 | First public server population | Several low/medium/high targets | Load tests after simulation and interest model are stable | Closed beta planning |
| D-16 | Modding | Data-only, sandboxed script, no initial modding | Security threat model and save compatibility | Post-launch decision |

## 5. Proof-of-technology test matrix

### Engine/tooling

- Build a minimal client and headless dedicated server.
- Demonstrate one-click repeatable local run.
- Load content definitions and validate them.
- Measure clean build and incremental iteration time.
- Produce a basic terrain scene and interactable structure.
- Confirm asset import and hot-reload workflow or document limitations.

### Multiplayer

- Connect the target initial small-client test set.
- Move and interact under simulated latency and packet loss.
- Replicate ownership and inventory changes correctly.
- Test reconnect and duplicate requests.
- Ensure invalid client actions cannot award items or change authoritative state.

### Industrial simulation

- Run a deterministic headless chain with multiple extractors, smelters, assemblers, conveyors, and storage buffers.
- Benchmark active and dormant networks separately.
- Confirm no item duplication/loss under topology changes, machine removal, output blockage, and server restart.
- Measure graph recomputation and event queue behavior.

### World and persistence

- Generate repeatable regions from seed/version.
- Persist a region with terrain modifications, deposits, machines, inventories, and ownership.
- Crash at controlled save/transaction points.
- Restore and compare state invariants.
- Cross region boundaries with a conveyor/power network and player action.

### Rendering/content

- Render a modest factory with repeated machine assets.
- Test LOD, instancing, effects/audio concurrency, and camera readability.
- Change a recipe definition and verify client/server compatibility.

## 6. Design validation matrix

| Question | Method | Pass evidence |
|---|---|---|
| Is the first automation payoff satisfying? | Observed new-player test | Player can explain what improved and why |
| Is a bottleneck diagnosable? | Seed a blocked-output/no-power state | Player finds cause using in-game tools without external help |
| Does exploration matter? | Place resource opportunities at different distances | Player makes a meaningful site/route decision |
| Is solo progression viable? | Solo playthrough | No mandatory trade or group dependency for core tiers |
| Is group specialization useful? | Small-group playtest | Natural task division emerges without locked classes |
| Is conflict meaningful but recoverable? | Attacker/defender/offline scenario | Both sides report stakes, counterplay, and a viable post-conflict path |
| Is the world understandable? | Navigation test | Players can orient and return to landmarks |
| Is machine UI scalable? | Large network inspection test | Players can diagnose systems without inspecting every machine individually |
| Is persistence trusted? | Crash/restart tests | No loss/duplication outside declared rollback boundaries |

## 7. Change control

Any decision that changes economy, progression, survival pressure, death/raid rules, persistence, network authority, content schema, or world generation must include:

1. The decision being changed.
2. Current behavior and source document.
3. Proposed behavior and rationale.
4. Alternatives considered.
5. Impact on player experience and systems.
6. Technical/migration implications.
7. Tests and acceptance criteria.
8. Approval and versioned decision record.

AI-assisted contributions must cite the canonical project documents and identify assumptions. They may propose changes but cannot silently change the game's mechanics or governance.

## 8. Immediate decisions recommended for project-owner review

The highest-leverage decisions to close next are:

1. Confirm the creative premise and visual direction at concept level.
2. Confirm the first-playable smelter/generator/extractor/assembler sequence.
3. Choose canonical content IDs and data-schema direction.
4. Confirm first playable uses one compact biome and passive/powered belt experiment.
5. Confirm that the mixed-frontier protected-core raid model remains a candidate, not a locked rule.
6. Approve the engine proof-of-technology comparison before architecture lock.

No decision in this document should be treated as user approval merely because it appears in a recommendation table.

---

## 8. Additional system decisions — v0.2

The following decisions are unresolved or provisional. The documents listed are design inputs, not evidence that a choice has been approved.

| ID | Decision | Candidate options | Required evidence | Gate |
|---|---|---|---|---|
| D-17 | Construction placement model | Grid/sockets; hybrid grid with fine placement; free placement with anchors | Greybox usability, collision determinism, machine alignment, blueprint integrity | Construction PoT |
| D-18 | Structural support simulation | Local support graph; bounded cell/cluster analysis; no dynamic structural load beyond heavy anchors | Stress benchmark, collapse abuse tests, save/load invariants | Structural alpha |
| D-19 | Structural collapse | Disabled; local telegraphed failure; profile-specific bounded collapse | Player comprehension, griefing tests, server cost | Before destructive PvP |
| D-20 | Claim and permission precedence | Owner-only; group/claim layers; explicit access lists combined with server policy | Solo/group/departing-member scenarios and permission fuzzing | Society alpha |
| D-21 | Damage resolution | Server projectile; server hit validation with bounded rewind; hybrid by equipment class | Latency simulations, fairness review, exploit testing | Combat PoT |
| D-22 | Death inventory policy | Full drop; partial drop; profile-specific retained/dropped/protected inventory | New-player, solo, group, repeated-kill and recovery playtests | Combat alpha |
| D-23 | Raid protection model | Protected settlement core plus exposed frontier; declared siege windows; open-conflict profiles | Offline/online defender tests, group-size tests, contest-lock tests | Conflict alpha |
| D-24 | Vehicle energy | Fuel; battery; hybrid; category-specific | Progression economy, refueling/charging UX, world logistics simulation | Vehicle PoT |
| D-25 | Cargo/region transfer | Atomic handoff with durable transfer record; centralized world authority | Crash injection, duplicate request, reconnect, boundary-crossing tests | Transport PoT |
| D-26 | Rail control | Block reservation; moving block; hybrid scheduling | Deadlock detection, train braking/spacing validation, route recovery | Rail alpha |
| D-27 | Dormant ecology | Aggregate population state; scheduled event catch-up; reduced-fidelity simulation | Repeated load/unload, time skip, population conservation tests | Ecology alpha |
| D-28 | Industrial signatures | Noise/light/heat/waste local influence fields; event-driven attraction/avoidance | Player comprehension, performance, counterplay and balance tests | World alpha |
| D-29 | Hazard propagation | Bounded local fire/spill; no persistent propagation; profile-controlled incidents | Incident size/frequency budget, save/load, containment tests | Environment alpha |
| D-30 | Admin/audit permissions | Owner/admin/moderator/support roles with scoped actions and immutable-style audit trail | Permission tests, recovery drills, audit review, abuse case tests | Public server readiness |
| D-31 | Telemetry/privacy | Minimal pseudonymous gameplay/operational telemetry; configurable retention | Privacy review, access control, deletion/export obligations, operational usefulness | Closed beta |
| D-32 | Accessibility baseline | Early input/UI/readability requirements plus staged external accessibility testing | Task-based usability tests, assistive settings verification | First playable and each release |
| D-33 | Asset performance budgets | Per-class budgets derived from representative scenes and target hardware | Dense factory, weather/night, vehicle, and multiplayer profiles | Content production lock |
| D-34 | Admin recovery grants | Disabled by default in competitive profiles; audited support workflow in eligible profiles | Economy integrity, moderator abuse tests, event provenance | Public server readiness |

## 9. Cross-system invariants — required for all new systems

- One authoritative owner/location exists for every item, cargo manifest, vehicle, structure, and creature.
- A retry cannot create duplicate resources, ownership, damage, or transfer outcomes.
- All permissions are checked on the authoritative server.
- Region handoff is single-owner and crash-safe.
- Persistent state changes have save/load, rollback, and migration semantics.
- Player-facing diagnostics explain blocked, damaged, unpowered, unsafe, or contested systems.
- Persistent hazards and hostile interactions have documented counterplay.
- New content does not silently expand the first playable.

## 10. Validation scenarios to add

1. Two players place structures into the same location while both have high latency.
2. A support is damaged while players and machines occupy the affected structure.
3. A player disconnects at each stage of a structure repair, cargo load, trade, and loot pickup.
4. A vehicle crosses a region boundary while carrying cargo and then the server crashes.
5. A train is rerouted while another train reserves the next segment.
6. A creature migrates while its region unloads and reloads.
7. A raid begins shortly before scheduled maintenance and the server drains.
8. A moderator grants recovery items, then an audit review reconstructs exactly what happened.
9. Dense factory audio and VFX are active during an accessibility and performance test.
10. A content update changes a recipe or structure definition referenced by an existing blueprint and save.

## 11. Status rule

D-17 through D-34 are unresolved until the required evidence is recorded and an explicit decision is approved. The existence of a candidate recommendation in documents 14–20 does not change its status.
