# Wild Fusion — Autonomous decision contracts
**Version:** 0.1 | **Status:** Proposed; no evidence or selections accepted. | **Date:** 2026-12-08

Companion to 13 v0.2, proposed charter 0.2 and machine-readable registry. D-01–D-34 retain identities; D-35–D-44 extend coverage. D-12 owns policy; D-23 implements it. A default is a test starting point or tie-break, not automatic proof. Conditional gates apply only to frozen release features. PLAN gates precede freeze; M gates execute afterward.

## Evaluation procedure
Freeze comparator workloads, hard thresholds and scoring anchors before experiments. Use a 0–5 scale per criterion: 0 missing/failed; 1 demonstrably poor; 2 below target; 3 target met; 4 exceeds target; 5 materially exceeds target with repeatable evidence. Each criterion needs a measured or observable rubric and artifact; qualitative judgements use separately invoked reviews with recorded disagreements. Hard-gate failure disqualifies regardless of score; unknown evidence is inconclusive, not pass. Weighted score = sum(weight × score/5). Reproduce critical results independently. Apply 21/charter tie-break order; record discarded options, actual scores, evidence, impact, accepted choice and revisit conditions. Until quantitative thresholds are pre-registered, do not execute a scored decision. A0–A2 are delegated only after freeze; X requires actual authority. If fallback changes mandatory frozen scope, quarantine rather than silently defer. No test evidence is asserted here.

## Decision contracts

### D-01 — Engine
- Class / gate: A2 / M5
- Alternatives: Bevy first; Unreal and Godot alternatives
- Experiment: Run POT-00–07 on same scene, content, networking and headless workload; record build iteration and repair throughput.
- Mandatory pass: All critical gates in 03 pass; representative game-ready asset import and headless server proven.
- Weighted evaluation: Performance headroom 30%; tool/asset throughput 30%; maintainability 25%; operating cost 15%
- Starting/default choice: Bevy if tied
- Failure handling: Test next candidate; if none passes, block architecture lock.
- Status: proposed; evidence not collected.

### D-02 — Networking
- Class / gate: A2 / M2
- Alternatives: Lightyear if Bevy; engine-native or independent compatible alternatives
- Experiment: Run actual multi-client movement, inventory, reconnect, duplicate commands and impairment matrix.
- Mandatory pass: No unauthorized mutation, duplication, or divergent authoritative state; impairment targets from 03.
- Weighted evaluation: Responsiveness 35%; server scale 30%; integration 20%; maintainability 15%
- Starting/default choice: Simplest passing stack native to selected candidate
- Failure handling: Isolate domain/protocol; test alternate transport; block dependent work if none.
- Status: proposed; evidence not collected.

### D-03 — Camera/input
- Class / gate: A1 / M6
- Alternatives: First-person vs extra modes
- Experiment: Run gathering, construction, diagnostic and controlled combat tasks, comfort checks, keyboard remap.
- Mandatory pass: First-person core tasks usable; no scope increase to M6.
- Weighted evaluation: Task success 50%; comfort 30%; cost 20%
- Starting/default choice: First-person only
- Failure handling: Tune sensitivity/FOV/interaction; defer extra modes.
- Status: proposed; evidence not collected.

### D-04 — Belts
- Class / gate: A1 / M3
- Alternatives: Passive vs powered
- Experiment: Run equal factory layouts with blocked output, power loss and topology changes.
- Mandatory pass: Conservation; clear shortage/blocked state; three-stage chain completes.
- Weighted evaluation: Readability 40%; strategic value 35%; complexity 25%
- Starting/default choice: Passive
- Failure handling: Use passive for M6 if powered fails; block if both violate invariants.
- Status: proposed; evidence not collected.

### D-05 — Capacity
- Class / gate: A1 / M3
- Alternatives: Slots vs volume or mass
- Experiment: Simulate stacking, splits, concurrent transfers, storage expansion, UI tasks.
- Mandatory pass: No negative stock or overflow; deterministic transfer; clear capacity.
- Weighted evaluation: Clarity 45%; logistical depth 30%; simplicity 25%
- Starting/default choice: Slots
- Failure handling: Use slots, defer weight/volume.
- Status: proposed; evidence not collected.

### D-06 — Wood identifier
- Class / gate: A1 / M3
- Alternatives: resource.wood vs resource.timber
- Experiment: Scan all canonical definitions/references; trace first-playable scope; test alias/import normalization and conflicting definitions.
- Mandatory pass: Single canonical ID, no duplicate content, preserve compatibility.
- Weighted evaluation: Authority consistency 60%; migration cost 40%
- Starting/default choice: resource.wood, display name Timber
- Failure handling: Block schema freeze until all references reconcile; alias old input only if needed.
- Status: proposed; evidence not collected.

### D-07 — Deposits
- Class / gate: A1 / M7
- Alternatives: Finite vs regeneration vs mixed
- Experiment: Simulate resource sources/sinks, monopolies, solo paths and long-lived worlds.
- Mandatory pass: No permanent essential-resource lockout; no unlimited free output.
- Weighted evaluation: Long-term viability 45%; exploration 35%; balance cost 20%
- Starting/default choice: Mixed by resource class
- Failure handling: Introduce alternate acquisition or bounded renewal; retest.
- Status: proposed; evidence not collected.

### D-08 — World/regions
- Class / gate: A2 / M4
- Alternatives: Candidate extent and region sizes
- Experiment: Sweep candidate sizes on same hardware with streaming, cross-boundary operations, save/load and traversal.
- Mandatory pass: No ownership gap/duplication; measured memory and cadence budgets.
- Weighted evaluation: Scale 35%; persistence 30%; traversal 20%; cost 15%
- Starting/default choice: Smallest passing region/extent satisfying content
- Failure handling: Reduce test extent, preserve architecture scalability; no launch scale promise.
- Status: proposed; evidence not collected.

### D-09 — Terrain
- Class / gate: A2 / M4
- Alternatives: Static heightfield, localized edits, voxel
- Experiment: Prototype excavation, placement, terrain save deltas and collision at boundaries.
- Mandatory pass: No collision holes, invalid placements or lost edits; budgets pass.
- Weighted evaluation: Gameplay value 35%; robustness 35%; cost 30%
- Starting/default choice: Heightfield plus localized edits if proven
- Failure handling: Static terrain with resource nodes; defer deformation.
- Status: proposed; evidence not collected.

### D-10 — Dormant industry
- Class / gate: A2 / M4
- Alternatives: Pause, capped catch-up, reduced simulation, scheduled events
- Experiment: Compare against active simulation on seeded chains; time skip, restart, boundary crossing.
- Mandatory pass: No invented inputs, duplicate output, excess catch-up or unauthorized mutation.
- Weighted evaluation: Fairness 35%; correctness 35%; CPU 30%
- Starting/default choice: Bounded scheduled/catch-up if proven
- Failure handling: Pause affected processes with clear UI and resume.
- Status: proposed; evidence not collected.

### D-11 — Power shedding
- Class / gate: A1 / M3
- Alternatives: Priority on/off vs proportional
- Experiment: Test brownouts, reconnection, simultaneous loads, deterministic graph changes.
- Mandatory pass: Allocation within generation; starvation observable; no lost items.
- Weighted evaluation: Clarity 45%; useful decisions 30%; complexity 25%
- Starting/default choice: Priority on/off
- Failure handling: Use simple stable priority; defer fractional load.
- Status: proposed; evidence not collected.

### D-12 — Conflict policy
- Class / gate: A2 / M8
- Alternatives: Protected core/exposed frontier, contested zones, permissive
- Experiment: Simulate offline owners, solo vs groups, repeated contest and recovery.
- Mandatory pass: Rules legible; no indefinite lockout; solo core path viable; no routine total wipes on default.
- Weighted evaluation: Recoverability 40%; stakes 35%; abuse resistance 25%
- Starting/default choice: Protected core/exposed frontier
- Failure handling: Use contested-only default if tests fail; preserve distinct explicitly risky profile.
- Status: proposed; evidence not collected.

### D-13 — Research ownership
- Class / gate: A1 / M7
- Alternatives: Personal, group, settlement, server
- Experiment: Test join/leave, group deletion, solo unlocks and ownership transfer.
- Mandatory pass: Core unlock path viable and not casually erased; no duplicated rewards.
- Weighted evaluation: Fairness 45%; specialization 35%; clarity 20%
- Starting/default choice: Personal baseline with shared settlement capability
- Failure handling: Use personal unlocks and explicit shared facility access.
- Status: proposed; evidence not collected.

### D-14 — Survival
- Class / gate: A1 / M6
- Alternatives: Health/stamina plus hydration vs simpler
- Experiment: Compare objective completion, interruption frequency, recovery and settings.
- Mandatory pass: Health/stamina; no obligatory grind or unreachable core tasks.
- Weighted evaluation: Pacing 50%; clarity 30%; depth 20%
- Starting/default choice: Health and stamina; hydration only if useful
- Failure handling: Defer additional needs.
- Status: proposed; evidence not collected.

### D-15 — Server population
- Class / gate: A2 / M10
- Alternatives: Measured low/medium/high configurations
- Experiment: Load actual and synthetic clients on representative dense factories; record p95/p99 cadence, bandwidth, memory and soak.
- Mandatory pass: All accepted budgets; no security/correctness degradation.
- Weighted evaluation: Headroom 50%; responsiveness 30%; cost 20%
- Starting/default choice: Highest passing capacity with reserved headroom
- Failure handling: Publish lower measured limit, never extrapolate.
- Status: proposed; evidence not collected.

### D-16 — Modding
- Class / gate: A2 / POST-1.0
- Alternatives: None, data only, sandboxed scripts
- Experiment: Validate threat model, content compatibility, malicious definitions and migrations.
- Mandatory pass: No authority/host escape; reproducible safe updates.
- Weighted evaluation: Safety 45%; usefulness 35%; cost 20%
- Starting/default choice: No public mod API for 1.0
- Failure handling: Retain internal data schema; defer external modding.
- Status: proposed; evidence not collected.

### D-17 — Placement
- Class / gate: A1 / M5
- Alternatives: Grid/sockets, hybrid, free anchors
- Experiment: Greybox build/rotate/snap/undo and concurrency, alignment, blueprint tests.
- Mandatory pass: No overlap or double spend; reproducible valid placement.
- Weighted evaluation: Usability 45%; alignment 35%; cost 20%
- Starting/default choice: Hybrid grid/socket
- Failure handling: Grid/socket only.
- Status: proposed; evidence not collected.

### D-18 — Support
- Class / gate: A2 / M7
- Alternatives: Local graph, bounded clusters, heavy-anchor checks
- Experiment: Stress support removal and repeated save/reload; run affected-cluster benchmark.
- Mandatory pass: Deterministic supported state; bounded cost and damage radius.
- Weighted evaluation: Clarity 35%; correctness 35%; cost 30%
- Starting/default choice: Local support graph
- Failure handling: Heavy-anchor checks; no broad collapse.
- Status: proposed; evidence not collected.

### D-19 — Collapse
- Class / gate: A2 / M8
- Alternatives: Disabled, telegraphed local, profile-specific
- Experiment: Damage supports in occupied factory; test exploit and loss/recovery.
- Mandatory pass: No runaway chain or protected-core bypass; cues clear; budgets pass.
- Weighted evaluation: Counterplay 40%; clarity 30%; stability 30%
- Starting/default choice: Telegraphed bounded failure if proven
- Failure handling: Disable collapse, preserve explicit unsupported state.
- Status: proposed; evidence not collected.

### D-20 — Permissions
- Class / gate: A2 / M8
- Alternatives: Owner, group/claim, layered access lists
- Experiment: Generate owner/member/visitor/admin and leaving-member permission matrix; fuzz conflicting actions.
- Mandatory pass: Deny by default; server enforcement; no confused deputy or unauthorized access.
- Weighted evaluation: Safety 50%; explainability 30%; flexibility 20%
- Starting/default choice: Server policy > claim restrictions > explicit grant > role grant; deny wins
- Failure handling: Simplify roles and deny by default; quarantine affected shared features.
- Status: proposed; evidence not collected.

### D-21 — Damage resolution
- Class / gate: A2 / M8
- Alternatives: Server projectile, bounded rewind, hybrid
- Experiment: Repeat hit tests at accepted RTT/loss; replay/duplicate and invalid movement scenarios.
- Mandatory pass: Server validates outcomes; no client-awarded damage, bounded rewind.
- Weighted evaluation: Fairness 40%; responsiveness 35%; cost 25%
- Starting/default choice: Hybrid by equipment only if justified
- Failure handling: Server-only damage model for limited equipment.
- Status: proposed; evidence not collected.

### D-22 — Death inventory
- Class / gate: A1 / M8
- Alternatives: Full drop, partial, profile-specific
- Experiment: Repeated death, spawn recovery, offline and contested loot tests.
- Mandatory pass: One outcome per death; recoverable solo baseline; clear policy.
- Weighted evaluation: Recovery 45%; stakes 35%; clarity 20%
- Starting/default choice: Profile-specific partial default
- Failure handling: Retain essential starter equipment; simplify loot.
- Status: proposed; evidence not collected.

### D-23 — Raid implementation
- Class / gate: A2 / M8
- Alternatives: Protected core, declared windows, open profiles
- Experiment: Use D-12 accepted policy; verify warning, eligibility, objective, end, crash and repair.
- Mandatory pass: No offline loophole/indefinite contest; authorized damage only.
- Weighted evaluation: Counterplay 40%; abuse resistance 40%; complexity 20%
- Starting/default choice: Protected core + exposed assets with bounded declared escalation
- Failure handling: Restrict to contested sites; no major core siege until proven.
- Status: proposed; evidence not collected.

### D-24 — Vehicle energy
- Class / gate: A1 / M7
- Alternatives: Fuel, battery, hybrid/category
- Experiment: Run freight route with refuel, charging, breakdown and restart.
- Mandatory pass: Energy conservation; viable route and understandable recovery.
- Weighted evaluation: Logistics 40%; clarity 35%; cost 25%
- Starting/default choice: Fuel for first freight vehicle
- Failure handling: One energy type only.
- Status: proposed; evidence not collected.

### D-25 — Cargo handoff
- Class / gate: A2 / M7
- Alternatives: Atomic durable transfer vs central authority
- Experiment: Crash before/after each transfer stage; replay and concurrent boundary crossing.
- Mandatory pass: Exactly one authoritative owner; zero silent loss/duplication in declared durability.
- Weighted evaluation: Correctness 50%; recovery 30%; performance 20%
- Starting/default choice: Single world authority initially; durable handoff if needed
- Failure handling: Keep cargo transfer within authority domain until proven.
- Status: proposed; evidence not collected.

### D-26 — Rail control
- Class / gate: A2 / M9 conditional
- Alternatives: Block, moving block, hybrid
- Experiment: Run junctions, braking, reservations, route changes and restart; detect deadlocks.
- Mandatory pass: No conflicting reservations; safe stop and recovery.
- Weighted evaluation: Safety 45%; scalability 30%; clarity 25%
- Starting/default choice: Block reservation
- Failure handling: Simpler route layouts; defer rail if not frozen 1.0.
- Status: proposed; evidence not collected.

### D-27 — Dormant ecology
- Class / gate: A2 / M7
- Alternatives: Population aggregate, scheduled catch-up, reduced fidelity
- Experiment: Load/unload repeatedly, hunt, migrate, skip time and restart.
- Mandatory pass: No reset/duplicate harvest; bounded population and costs.
- Weighted evaluation: Integrity 40%; performance 35%; world credibility 25%
- Starting/default choice: Aggregate habitat populations
- Failure handling: Pause detailed behavior; bounded replenishment.
- Status: proposed; evidence not collected.

### D-28 — Industrial signatures
- Class / gate: A1 / M7
- Alternatives: Local fields vs event influence
- Experiment: Compare visible warnings and wildlife behavior in dense factory, active/dormant transitions.
- Mandatory pass: Detectable cue and mitigation; no unbounded simulation.
- Weighted evaluation: Player agency 45%; performance 30%; clarity 25%
- Starting/default choice: Bounded local event-driven fields
- Failure handling: One local signature or cosmetic-only if not required.
- Status: proposed; evidence not collected.

### D-29 — Hazards
- Class / gate: A2 / M7
- Alternatives: Bounded propagation, no persistent spread, profile-controlled
- Experiment: Stress fire/spill at boundaries, save/load, mitigation and warning.
- Mandatory pass: Bounded propagation; no unavoidable mass loss; countermeasures usable.
- Weighted evaluation: Safety 40%; agency 35%; cost 25%
- Starting/default choice: Bounded local incident
- Failure handling: Disable spread; preserve local warning and containment.
- Status: proposed; evidence not collected.

### D-30 — Admin roles
- Class / gate: A2 / M10
- Alternatives: Scoped owner/admin/moderator/support
- Experiment: Permission and audit tampering tests, moderation reconstruction, restore.
- Mandatory pass: Least privilege; every privileged mutation logged; unauthorized access rejected.
- Weighted evaluation: Safety 50%; auditability 35%; usability 15%
- Starting/default choice: Scoped roles with durable append-only-style audit
- Failure handling: Disable mutation privileges not proven.
- Status: proposed; evidence not collected.

### D-31 — Telemetry
- Class / gate: A2 / M10
- Alternatives: Minimal pseudonymous metrics, opt-in optional data, configurable retention
- Experiment: Data inventory, access/deletion/export tests, privacy review, operational drill.
- Mandatory pass: No secrets/private chat in general analytics; documented purpose/retention/access; external requirements satisfied.
- Weighted evaluation: Privacy 50%; usefulness 30%; overhead 20%
- Starting/default choice: Minimal operational telemetry, optional gameplay data
- Failure handling: Disable nonessential collection; block publication if legal obligations unresolved.
- Status: proposed; evidence not collected.

### D-32 — Accessibility
- Class / gate: A1 / M6+
- Alternatives: Baseline in 19 and iterative task testing
- Experiment: Remapping, scale, reduced motion, captions, non-color/audio-only states, supported resolutions.
- Mandatory pass: All mandatory baseline tasks usable; settings persist; real accessibility feedback not fabricated.
- Weighted evaluation: Task access 50%; clarity 30%; consistency 20%
- Starting/default choice: Apply all mandatory baseline, no tradeoff
- Failure handling: Repair failed flows; withhold release, not waive accessibility.
- Status: proposed; evidence not collected.

### D-33 — Asset budgets
- Class / gate: A2 / M5/M9
- Alternatives: Measured per-class LOD/material/audio/VFX budgets
- Experiment: Profile reference scenes on defined hardware with dense factories, vehicles and multiplayer.
- Mandatory pass: All mandatory frame, memory and simulation targets; required visual readability.
- Weighted evaluation: Headroom 40%; visual quality 35%; authoring yield 25%
- Starting/default choice: Largest quality tier passing all budgets with headroom
- Failure handling: Optimize/re-author, add settings tiers; no silent quality downgrade.
- Status: proposed; evidence not collected.

### D-34 — Recovery grants
- Class / gate: A2 / M10
- Alternatives: Disabled, audited profile-limited grants
- Experiment: Test abuse, authority, duplication, audit provenance and recovery dispute.
- Mandatory pass: No unlogged grants; no competitive economy bypass; traceable origin.
- Weighted evaluation: Integrity 50%; support usefulness 30%; auditability 20%
- Starting/default choice: Disabled competitive; audited eligible servers
- Failure handling: Disable all grants until proven.
- Status: proposed; evidence not collected.

### D-35 — Creative identity
- Class / gate: A1 / PLAN-003
- Alternatives: Treatments A/B/C in 22
- Experiment: Generate comparable style samples and assess coherence, originality, gameplay and asset reuse.
- Mandatory pass: Original assets; industrial readability; no mandatory narrative/faction gate.
- Weighted evaluation: Distinctiveness 30%; gameplay fit 30%; coherence 25%; production feasibility 15%
- Starting/default choice: A abandoned industrial frontier
- Failure handling: Use simplest coherent passing treatment, revise samples.
- Status: proposed; evidence not collected.

### D-36 — Full release scope
- Class / gate: A2 / PLAN-004
- Alternatives: Release ledger candidate baseline vs bounded variants
- Experiment: Enumerate every feature, progression dependency, content/asset/test/capability; model costs and critical path.
- Mandatory pass: Complete loop to civilization-scale endgame; solo viable; 1.0 complete and no hidden scope exclusions; approved envelope.
- Weighted evaluation: Player completeness 40%; integration risk 30%; feasible quality 30%
- Starting/default choice: Full coherent base game rather than breadth at expense of polish
- Failure handling: Before freeze revise candidate scope transparently; after freeze block incompatible reductions.
- Status: proposed; evidence not collected.

### D-37 — CGP reuse
- Class / gate: A2 / M5
- Alternatives: Standalone game, isolated CGP reuse, full integration
- Experiment: Compare actual interface, test, licensing, performance and integration/rework costs.
- Mandatory pass: No dependency on unverified future CGP capability; identical mandatory gameplay gates.
- Weighted evaluation: Risk 35%; maintainability 30%; reuse benefit 25%; cost 10%
- Starting/default choice: Standalone unless reuse measurably wins
- Failure handling: Isolate adapters; use independent domain architecture.
- Status: proposed; evidence not collected.

### D-38 — Hosting and server OS
- Class / gate: A2 / M10
- Alternatives: Local/self-hosted, managed, hybrid; Windows/Linux candidate
- Experiment: Prove clean installation, backup/restore, load and operating-cost model.
- Mandatory pass: No unapproved purchase; operator usability; security and recovery targets.
- Weighted evaluation: Cost 30%; reliability 35%; support 20%; performance 15%
- Starting/default choice: Self-hosted dedicated server on proven supported OS
- Failure handling: Produce local package; block managed service if authorization absent.
- Status: proposed; evidence not collected.

### D-39 — Distribution and commercialization
- Class / gate: X / M11
- Alternatives: Private artifact, free distribution, paid distribution; EA vs 1.0
- Experiment: Compare distribution terms, rights, packaging, support, cost and permissions.
- Mandatory pass: Actual external authorization and rights; no assumed payment or publication.
- Weighted evaluation: Player access 35%; sustainability 30%; support burden 20%; cost 15%
- Starting/default choice: Private release-ready artifacts pending permission
- Failure handling: Deliver validated package; no publication/charge/legal assent.
- Status: proposed; evidence not collected.

### D-40 — Content schema and migration
- Class / gate: A2 / M3
- Alternatives: Versioned JSON or equivalent typed schema; binary runtime format optional
- Experiment: Validate IDs, refs, required fields, graph, migrations, deterministic bundle hash and incompatibility handling.
- Mandatory pass: No orphan refs or silent destructive migration; content scope enforced.
- Weighted evaluation: Correctness 40%; tooling 35%; compatibility 25%
- Starting/default choice: Human-readable typed definitions, compiled runtime representation if justified
- Failure handling: Use simplest validated schema; block content production until pass.
- Status: proposed; evidence not collected.

### D-41 — Hardware and performance tiers
- Class / gate: A2 / M5/M10
- Alternatives: Reference machine plus representative available low/mid/high configurations
- Experiment: Measure all approved scenes with exact hardware/settings and workloads; record unavailable coverage.
- Mandatory pass: Accepted targets met on each claimed tier; no untested hardware claims.
- Weighted evaluation: Coverage 40%; quality 35%; performance 25%
- Starting/default choice: Declare only measured configurations
- Failure handling: Restrict supported claims; test broader tiers when tools available.
- Status: proposed; evidence not collected.

### D-42 — AI toolchain/resource envelope
- Class / gate: A2 / PLAN-006
- Alternatives: Available local and connected tools; approved alternatives
- Experiment: Execute sample output per role; measure yield, quota, cost, access, import, review and rollback.
- Mandatory pass: Each mandatory role has verified tools or authorized fallback; no spend without authority.
- Weighted evaluation: Capability 40%; reliability 30%; cost 20%; portability 10%
- Starting/default choice: Available tools with reproducible source and zero unauthorized spend
- Failure handling: Block dependent package, continue independent work, consolidate external blocker.
- Status: proposed; evidence not collected.

### D-43 — Languages and localization
- Class / gate: A1 / PLAN-004
- Alternatives: English baseline; additional languages if complete validation feasible
- Experiment: Test text keys, pseudolocalization, overflow, glyphs and translation coverage.
- Mandatory pass: All declared languages complete; no missing or truncated critical strings.
- Weighted evaluation: Quality 50%; coverage 30%; cost 20%
- Starting/default choice: English initially, localization-ready architecture
- Failure handling: Do not advertise unverified languages.
- Status: proposed; evidence not collected.

### D-44 — Plan format and validation
- Class / gate: A1 / PLAN-008
- Alternatives: Versioned JSON registry, Markdown authority, alternative portable formats
- Experiment: Validate schema, IDs, references, DAG, evidence status, stale hashes and negative fixtures.
- Mandatory pass: Fresh agent can select next ready WP and trace mandatory requirements; no invalid readiness.
- Weighted evaluation: Traceability 45%; portability 30%; simplicity 25%
- Starting/default choice: Versioned JSON + Markdown, deterministic validator
- Failure handling: Simplify schema, retain exact source traces; no freeze if validation fails.
- Status: proposed; evidence not collected.

## Remaining work
Exact performance thresholds, workloads, score anchors, numerical release content scope, cost ceilings and evidence tooling are prerequisites to freeze. Extract further unresolved questions from every canonical system document; append rather than renumber. This register covers all original D-IDs, not every question in the repository.
