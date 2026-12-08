# WILD FUSION
## Risk Register and Verification Strategy

**Document:** Risk Register and Test Strategy  
**Version:** 0.1  
**Date:** 8 December 2026  
**Status:** Initial; ratings are qualitative planning judgments and must be updated with evidence.

---

## 1. Rating method

Probability and impact use Low / Medium / High. Priority is not a numerical claim; it indicates which uncertainties should be tested earliest. Risk owners are roles, not named people, until the team is defined.

## 2. Risk register

| ID | Risk | Probability | Impact | Priority | Mitigation / verification | Owner |
|---|---|---|---|---|---|---|
| R-01 | Engine/tooling choice makes content production too slow | Medium | High | Critical | Representative asset pipeline test; compare alternative only if needed | Technical lead |
| R-02 | Large factories exceed server CPU budget | High | High | Critical | 100/500/1,000-machine benchmarks; event-driven scheduling; profiling | Simulation lead |
| R-03 | Network replication becomes too expensive for industrial state | High | High | Critical | Replicate topology/state deltas; interest management; bandwidth tests | Networking lead |
| R-04 | Inventory or production duplication exploit | Medium | Critical | Critical | Atomic transactions, idempotency IDs, concurrency/property tests | Simulation/persistence lead |
| R-05 | Crash recovery loses or duplicates completed work | Medium | Critical | Critical | Forced termination at transaction boundaries; restore drills | Persistence lead |
| R-06 | Terrain strategy prevents desired construction freedom | Medium | High | High | Compare landscape and bounded voxel prototypes before world lock | World lead |
| R-07 | Offline raiding causes player churn | High | High | High | Test multiple raid models with solos and groups; bounded loss/counterplay | Design lead |
| R-08 | Large groups monopolize essential resources | Medium | High | High | Distributed sources, alternatives, resource regeneration, server metrics | Economy designer |
| R-09 | Survival systems become repetitive chores | Medium | Medium | Medium | Measure time spent maintaining needs; slow depletion and automation relief | Design lead |
| R-10 | Scope grows faster than validated capacity | High | High | Critical | First-playable scope lock, milestone gates, feature trade-offs | Product owner |
| R-11 | AI-assisted coding introduces undocumented architecture drift | Medium | High | High | Canonical specs, ADRs, CI, reviewable commits, agent change policy | Project owner |
| R-12 | Data-driven content becomes complex and brittle | Medium | Medium | Medium | Small schema prototype, validation diagnostics, limited extensibility | Tools/content lead |
| R-13 | Persistent world economy stagnates or inflates | Medium | High | High | Track sources/sinks, item supply, hoarding, repair/fuel demand | Economy designer |
| R-14 | Combat imbalance makes industrial play irrelevant | Medium | High | High | Separate combat/economy playtests; make production support defense without dominating | Design lead |
| R-15 | Reconnect/snapshot synchronization creates divergent client state | Medium | High | High | Authoritative baseline sync, replay/idempotency tests | Networking lead |
| R-16 | World region boundaries break transport or power systems | Medium | High | High | Cross-region test with one region dormant/unloaded | World/simulation lead |
| R-17 | Save schema or generator migration corrupts old worlds | Medium | Critical | Critical | Version fields, pre-migration backups, migration fixtures, restore test | Persistence lead |
| R-18 | Server moderation/admin tools are inadequate for public release | Medium | High | High | Threat model, report/ban/audit workflows, admin rehearsal | Operations lead |
| R-19 | Client performance degrades in dense factories | High | Medium | High | LOD, instancing, culling, visual aggregation, scene benchmarks | Client/rendering lead |
| R-20 | External dependencies or licenses create distribution problems | Low/Medium | High | Medium | Dependency inventory, license checks, version pinning, update policy | Technical lead |
| R-21 | Solo players cannot compete or progress meaningfully | Medium | High | High | Solo progression tests, alternative recipes, scalable logistics | Design lead |
| R-22 | Long-term content production becomes unaffordable | Medium | High | High | Distinct machine families, modular assets, reuse standards, tooling test | Art/content lead |
| R-23 | Cheating undermines economy or PvP trust | Medium | High | High | Server authority, rate limits, audit events, exploit test plan | Security lead |
| R-24 | Server operating costs exceed viable model | Unknown | High | High | Measure CPU/memory/bandwidth per workload; hosting cost model before public scale | Operations/product |

## 3. Top risks to retire first

1. Engine + content authoring viability.
2. Dedicated server and authoritative networking.
3. Factory simulation CPU and replication cost.
4. Inventory/production transaction integrity.
5. Persistence and crash recovery.
6. Terrain/world representation.

These are architectural risks. If they fail late, large amounts of content and multiplayer logic may need to be rewritten.

## 4. Verification strategy

### Unit tests

Test pure rules: recipe math, stack limits, item transfers, resource rates, power allocation, damage calculations, permissions, and time/state transitions.

### Property and invariant tests

Test invariants over many generated operations:

- No negative item counts.
- No duplication across containers.
- Item conservation except defined consumption/destruction.
- Replaying a request ID does not apply it twice.
- Machine completion happens once.
- Power allocation never exceeds defined supply/capacity rules.
- Permission decisions are consistent.

### Integration tests

Test complete feature boundaries: player gathers, crafts, places machine, machine produces, conveyor moves item, storage receives output, and state saves/loads.

### Multiplayer tests

Use real clients plus synthetic clients. Exercise simultaneous requests, ownership, reconnect, interest changes, packet loss, jitter, and load.

### Persistence tests

Force termination during all critical transactions. Verify snapshots, journal replay, migration, backup, restore, and compatibility failures.

### Performance tests

Test client rendering, server simulation, network replication, and persistence separately, then together. Report p50/p95/p99 and worst spikes; use repeatable workload seeds.

### Security/abuse tests

Attempt invalid range interactions, request floods, stale/replayed IDs, permission escalation, malformed messages, inventory injection, movement speed violations, and unauthorized structure manipulation.

### Playtests

Run structured sessions with solo players, small groups, industrially focused players, builders, explorers, and PvP-oriented players. Ask what they were trying to do, what blocked them, what they understood, and what they chose to do next.

## 5. Playtest measures

Do not optimize for raw session length alone. Track:

- Time to understand the first objective.
- Time to first useful crafted item.
- Time to first working machine.
- Time to first automated transfer.
- Number and type of unexplained machine stoppages.
- Number of times players use diagnostics successfully.
- Manual versus automated production share.
- Factory expansion choices.
- Death/recovery frequency and frustration reports.
- Trade/cooperation/conflict interactions.
- Return intent after loss or server restart.
- Whether players invent goals beyond the tutorial.

Collect only data needed to improve the game and explain telemetry practices clearly to players.

## 6. Risk review cadence

Review the register at every milestone gate and after any major playtest, crash, exploit, benchmark regression, or architecture change. Close risks only when mitigation is verified, not when a task is merely marked done.