# WILD FUSION
## Production Roadmap and Delivery System

**Document:** Production Roadmap  
**Version:** 0.1  
**Date:** 8 December 2026  
**Status:** Gate-based sequence; no calendar promises until throughput is measured.

---

## 1. Production strategy

Develop the game through evidence-based milestones. The goal is to reduce the largest risk before investing in content that depends on it.

The order is:

**Approve the product → prove the technology → build one complete vertical slice → validate the first playable → expand systems/content → stabilize operations → release.**

Do not build a huge horizontal collection of unfinished features. At each stage, keep the game in a state that can be built, tested, and demonstrated.

## 2. Work streams

1. Product/design: charter, GDD, progression, balance, UX, playtests.
2. Runtime/engine: client, server, rendering, physics, input, asset pipeline.
3. Simulation: world, player, items, machines, power, logistics, combat.
4. Networking: transport, authority, replication, prediction, reconnect.
5. Persistence: transactions, snapshots, migrations, backup/recovery.
6. Content: environment, structures, machines, equipment, audio, VFX.
7. Tools/CI: content validation, tests, profiling, server control, packaging.
8. Operations/community: hosting, admin, moderation, support, release process.

These are responsibility areas, not necessarily separate teams. One person may cover several streams; ownership still must be explicit.

## 3. Milestone sequence and exit gates

### M0 — Product baseline approved

Deliverables:
- Approved project charter.
- Approved first-playable specification.
- Initial GDD and TDD reviewed.
- Risk register initialized.
- Repository and governance policy agreed.

Exit:
- No ambiguity about what the first playable is intended to prove.
- Open creative decisions are clearly marked as open.

### M1 — Toolchain and engine PoT

Deliverables:
- Reproducible client and headless server builds.
- First-person movement and small outdoor scene.
- Asset import/iteration workflow.
- Candidate engine evaluation evidence.

Exit:
- No critical blocker in build, headless operation, rendering, or content iteration.

### M2 — Authoritative multiplayer PoT

Deliverables:
- Dedicated server and at least two clients.
- Player movement/interaction replication.
- Server-authoritative inventory and structure placement test.
- Disconnect/reconnect and network impairment tests.

Exit:
- Client cannot invent valuable state.
- State reconciliation works.
- Basic network behavior remains acceptable under the selected test impairment.

### M3 — Industrial simulation PoT

Deliverables:
- Inventory and item invariants.
- Extractor/smelter/assembler chain.
- Conveyor and power network.
- Headless simulation test suite.
- 100/500/1,000-machine benchmark results.

Exit:
- Item conservation and transaction correctness pass.
- Scaling behavior is understood.
- Idle systems do not incur unjustified per-frame cost.

### M4 — Persistence/world PoT

Deliverables:
- Region/terrain test.
- World/structure/machine save and load.
- Snapshot/journal or equivalent durability mechanism.
- Crash recovery and schema migration tests.

Exit:
- No duplication or silent loss in critical tested transactions.
- Region state and world edits recover correctly.

### M5 — Architecture lock and vertical slice

Deliverables:
- Accepted ADRs for engine, networking, simulation, terrain, persistence, content pipeline.
- A playable slice combining traversal, gathering, building, industry, power, logistics, and multiplayer.
- Reproducible benchmark and build pipeline.

Exit:
- The technical foundation passes critical gates.
- The project owner approves the architecture lock.

### M6 — First playable

Deliverables:
- Complete first-playable content from the approved specification.
- Onboarding/tutorial flow.
- Basic permissions and conflict/repair test.
- Save/restart/rejoin experience.
- Playtest report and prioritized issues.

Exit:
- All first-playable acceptance criteria pass.
- Playtesters understand and want to continue the core loop.

### M7 — Alpha: world and progression expansion

Deliverables:
- Additional resource types and manufacturing families.
- More than one biome/region type.
- Surveying and exploration objectives.
- Larger construction pieces and logistics tools.
- Early vehicles only after isolated networking/physics tests.

Exit:
- Expansion creates meaningful new decisions rather than recipe padding.
- Performance remains within the updated operating envelope.

### M8 — Alpha: multiplayer society and conflict

Deliverables:
- Groups, roles, shared assets, trade, contracts where justified.
- Settlement and outpost ownership model.
- Conflict and raid rule implementation.
- Anti-abuse, audit, moderation, and recovery tools.

Exit:
- Solo, small-group, attacker, defender, and neutral-player playtests all inform balance.
- No known trivial exploit invalidates the core economy or territorial rules.

### M9 — Content-complete beta candidate

Deliverables:
- Primary gameplay loop and progression content.
- Audio/visual polish to the defined target.
- Accessibility and onboarding.
- Server admin and update workflows.
- Regression, load, compatibility, and abuse testing.

Exit:
- Content changes are mostly tuning/polish, not missing foundational systems.
- Release-blocking issues are tracked and resolved.

### M10 — Closed beta

Deliverables:
- Limited external player cohort.
- Real network and hardware diversity.
- Server operations and moderation rehearsal.
- Backup/restore drills.
- Economy and persistence telemetry.

Exit:
- Stability, recovery, security, and player experience thresholds are met.
- Known risks are accepted and communicated.

### M11 — Early Access / release candidate

Deliverables:
- Release build and dedicated-server package.
- Documentation, server rules, privacy/support policies, known-issues list.
- Update and rollback plan.
- Monitoring and incident response.

Exit:
- Release checklist signed off.
- No critical data-loss, security, or progression blocker.

### M12 — Live development

Deliverables:
- Regular compatibility-tested updates.
- Content expansion and balance improvements.
- Community feedback loop.
- Modding or advanced server customization only after dedicated design.

Exit criteria are defined per release, not assumed permanent.

## 4. Dependency graph

- Production content depends on stable item/recipe/machine schemas.
- Large-scale industrial expansion depends on simulation benchmarks and diagnostics.
- PvP economy depends on transaction integrity, ownership, permissions, and audit logs.
- Raids depend on structure integrity, repair, persistence, notification, and moderation.
- Rail depends on transport simulation, region boundaries, persistence, and network representation.
- Public server release depends on backup/restore, admin, moderation, update compatibility, and monitoring.
- Modding depends on stable content schemas, versioning, sandbox/security policy, and server compatibility.

Do not begin a downstream feature before its critical dependencies are demonstrably stable.

## 5. Vertical slice definition

The vertical slice is the first representative experience that combines all core technology and systems in a polished, small area. It should include:

- A small, visually coherent outdoor zone.
- One player starting with limited resources.
- Gathering and crafting.
- Building a workshop.
- One multi-stage automated production chain.
- Power and conveyor logistics.
- Another player joining and participating.
- One meaningful decision/bottleneck.
- A controlled conflict/repair interaction.
- Save, restart, and return.

It is not intended to contain a full progression tree, several biomes, or endgame content.

## 6. Issue and milestone management

Every work item should specify:

- User/player outcome.
- Exact scope.
- Dependencies.
- Acceptance criteria.
- Failure cases.
- Tests required.
- Documentation affected.
- Risk level.

Use labels such as `design`, `client`, `server`, `simulation`, `networking`, `persistence`, `content`, `tools`, `security`, `performance`, and `release`. Milestone completion is based on acceptance criteria, not percentage estimates.

## 7. Definition of done for implementation tasks

- Requirements are understood and linked.
- Implementation is within scope.
- Tests cover expected and edge behavior.
- No known inventory/persistence exploit is introduced.
- Performance impact is measured for hot-path changes.
- Documentation/ADR is updated where required.
- CI passes and the exact commit is recorded.
- Known limitations are stated honestly.

## 8. Release discipline

A release candidate must have:

- Versioned client and server artifacts.
- Build provenance and hashes.
- World migration compatibility statement.
- Backup-before-upgrade behavior.
- Rollback/recovery instructions.
- Known issues and player-facing notes.
- Server admin and moderation instructions.
- Test evidence and approval record.

## 9. Scope protection

If a new feature is proposed, decide whether it is:

- Required for the current milestone.
- A dependency for a later milestone.
- A valuable post-release feature.
- A speculative idea to park.

Do not allow speculative future systems to expand the first playable or delay core loop validation.