# Wild Fusion — Foundation output dispositions and phased case contracts (v0.37)
**Status:** Candidate semantic mapping, not accepted closure. Input commit `7f54fef6ab93d8917dde77540245fdcf91819a89`. [Registry](../planning/foundation-output-dispositions.v0.1.json) · [v0.36 supplement](117_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.21.md).

## Objective
Map each of the 39 declared outputs of 22 M0–M5 parents to exact existing implementation and independent review slices, a positive oracle, counterexample, and evidence artifact. Preserve parent and packet IDs, legacy cases, authority and source text. Do not enlarge scope, change the graph or choose an engine. This tranche covers 39/211 outputs; 172 remain unmapped by this overlay. No output or residual is accepted merely by mapping it.

## Output dispositions
### WP-000 — Activate frozen production baseline

- **WP-000/OUT-01: Frozen charter, registries and acceptance evidence** — Work AP-000-01-A; review AP-000-01-B. Pass: Freeze record matches actual explicit authority, scope and registry hashes; all PLAN gates accepted. Reject: missing approval, mismatched hash or unresolved gate. Evidence: signed or otherwise trusted freeze receipt, gate inventory and hash manifest.
- **WP-000/OUT-02: approved resource allocations** — Work AP-000-01-A, AP-000-02-A; review AP-000-01-B, AP-000-02-B. Pass: Resource allocation has approved ceilings, owner, capability and actual lease bound to baseline. Reject: unknown ceiling, revoked lease or unauthorized spend. Evidence: allocation and lease receipts, capability inventory.
- **WP-000/OUT-03: production authorization record** — Work AP-000-01-A; review AP-000-01-B. Pass: Activation once for exact approved commit; no game work before freeze. Reject: forged or repeated authorization, stale remote. Evidence: authorization record and remote ancestry receipt.

### WP-101 — Pinned build toolchain and workspace

- **WP-101/OUT-01: Locked compiler/dependency manifest** — Work AP-101-01-A; review AP-101-01-B. Pass: Compiler, dependency and OS versions, inputs and client/server commands pinned. Reject: unlocked dependency or local-only implicit input. Evidence: toolchain lock and environment manifest.
- **WP-101/OUT-02: reproducible build probe** — Work AP-101-01-A, AP-101-02-A; review AP-101-01-B, AP-101-02-B. Pass: Two clean builds start/exit; headless independent of display and GPU; compare declared reproducibility policy. Reject: missing dependency, failed build or hidden local state. Evidence: build logs, exit receipts and artifact hashes.
- **WP-101/OUT-03: workspace conventions** — Work AP-101-02-A; review AP-101-02-B. Pass: Clean runner exposes setup, format, tests, build, server smoke and capture entrypoints. Reject: missing tool or skipped mandatory case must be nonpass. Evidence: workspace policy and actual command/exit traces.

### WP-102 — Engine world and headless runtime comparison

- **WP-102/OUT-01: Comparable candidate scene and server/client process** — Work AP-102-01-A, AP-102-02-A; review AP-102-01-B, AP-102-02-B. Pass: Same terrain, movement, machine and interaction across feasible engine alternatives; actual client and headless process. Reject: failed collision, import, or renderer initialization in server. Evidence: scene hashes, screenshots, actual process and import logs.
- **WP-102/OUT-02: actual capability and failure logs** — Work AP-102-01-A, AP-102-02-A; review AP-102-01-B, AP-102-02-B. Pass: Every evaluated option records measured hard-gate results, actual tooling limitations and rejected alternatives. Reject: concealed failing candidate or absent logs. Evidence: per-candidate capability/failure matrix.
- **WP-102/OUT-03: engine evidence, not lock** — Work AP-102-02-A; review AP-102-02-B. Pass: Continuation recommendation only; no final D-01 selection before M5. Reject: final engine lock or scoring hard-gate failure. Evidence: provisional comparator report and rejected-option list.

### WP-103 — Asset source/export/import PoT

- **WP-103/OUT-01: Representative mesh/material/rig/animation/UI export and actual import capture** — Work AP-103-01-A; review AP-103-01-B. Pass: Actual editable mesh/material/rig/animation/UI sources and runtime exports/imports; audio where applicable. Reject: corrupt source, invalid socket, missing rights, concept-only output. Evidence: source/export/import hashes, rig/animation and UI runtime captures.
- **WP-103/OUT-02: tool yield record** — Work AP-103-02-A; review AP-103-02-B. Pass: Accepted output yield counts all attempts, rework, elapsed resources and blocked families. Reject: invented sample, omitted failures or unsupported throughput estimate. Evidence: timed attempt ledger and independent sample review.

### WP-104 — Common test and evidence harness PoT

- **WP-104/OUT-01: Seed runner and log/metric capture** — Work AP-104-01-A; review AP-104-01-B. Pass: Seed, case, environment, command, raw metrics and hashes bind scenario outcome. Reject: same seed with undeclared environment or missing raw output. Evidence: runner fixture, seed manifest and logs.
- **WP-104/OUT-02: negative fixture** — Work AP-104-01-A, AP-104-02-A; review AP-104-01-B, AP-104-02-B. Pass: All existing stale hash, missing log, same-reviewer, skipped-mandatory and superseded-baseline controls reject. Reject: schema-valid but stale or fabricated record accepted. Evidence: five explicit negative results and one valid schema-only result.
- **WP-104/OUT-03: evidence schema adapter** — Work AP-104-02-A; review AP-104-02-B. Pass: Evidence adapter distinguishes candidate, reviewed and integrated status, checks ancestry and matching artifacts. Reject: self-review, changed artifact or incompatible head. Evidence: schema adapter, distinct review and ancestry traces.

### G-M1 — Toolchain PoT gate

- **G-M1/OUT-01: M1 evidence and accepted next-stage candidate** — Work AP-G-M1-01-A, AP-G-M1-02-A; review AP-G-M1-01-B, AP-G-M1-02-B. Pass: Actual M1 predecessor receipts on compatible candidate; viable route only, no final engine lock. Reject: missing build, import or harness control; unknown mandatory capability. Evidence: gate matrix, predecessor receipts and provisional continuation record.

### WP-201 — Authoritative networking PoT

- **WP-201/OUT-01: Headless server, 2–4 real clients, action validation, replay and impairment evidence** — Work AP-201-01-A, AP-201-02-A; review AP-201-01-B, AP-201-02-B. Pass: Dedicated server and 2–4 independent real clients; replay, competing valuable commands, reconnect, actual impairment and measured queues. Reject: unauthorized mutation, duplicate receipt effect, stale state or unbounded queue. Evidence: process IDs, impairment setup, packet traces, ledger and latency distributions.

### WP-202 — Identity, authority and command protocol

- **WP-202/OUT-01: Stable identity/session intent and revision/transaction interfaces** — Work AP-202-01-A, AP-202-02-A; review AP-202-01-B, AP-202-02-B. Pass: Identity/session/request/revision schema and authoritative transaction interfaces with namespace and receipt dependency. Reject: client-side mutation, stale revision or revoked identity. Evidence: versioned schemas and atomic transaction traces.
- **WP-202/OUT-02: deny/replay cases** — Work AP-202-01-A, AP-202-02-A; review AP-202-01-B, AP-202-02-B. Pass: Same payload/reused ID returns same receipt; changed payload denied; competing 7+7 stock 10 conserves stock. Reject: replayed effect, invalid range or negative inventory. Evidence: positive/deny/replay table and pre/post ledger.

### G-M2 — Authoritative multiplayer PoT gate

- **G-M2/OUT-01: M2 evidence** — Work AP-G-M2-01-A; review AP-G-M2-01-B. Pass: Actual M2 real-client and identity/protocol tests on same compatible build. Reject: mock-only or incompatible proof. Evidence: combined process, transaction and reconnect logs.
- **G-M2/OUT-02: accepted networking decision** — Work AP-G-M2-02-A; review AP-G-M2-02-B. Pass: D-02 candidate selection follows hard gates and compatible options; later D-01 dependence retained. Reject: score failed authority or convergence option. Evidence: decision record, scores, rejections and compatibility matrix.

### WP-301 — Content schemas and item transaction PoT

- **WP-301/OUT-01: Versioned definition schema, stable IDs, typed units and transaction reservations** — Work AP-301-01-A, AP-301-02-A; review AP-301-01-B, AP-301-02-B. Pass: Versioned definition schemas, stable canonical IDs, typed units and atomic reservations with explicit sources/sinks. Reject: alias collision, invalid unit, missing reference or non-atomic reservation. Evidence: schema files, canonical manifests and reservation ledger.
- **WP-301/OUT-02: negative fixture** — Work AP-301-01-A, AP-301-02-A; review AP-301-01-B, AP-301-02-B. Pass: Invalid catalog and transfer fixtures reject while valid canonical input succeeds. Reject: duplicate ID, future-scope leak, overflow, cancel/retry loss. Evidence: fixture outputs, canonical hash and exact per-item ledger.

### WP-302 — Batch machine and compact belt PoT

- **WP-302/OUT-01: Deterministic extraction/smelting/assembly and transport representation** — Work AP-302-01-A, AP-302-02-A; review AP-302-01-B, AP-302-02-B. Pass: Deterministic nonzero extractor/smelter/assembler chain and compact transport state, stable operation IDs. Reject: duplicate completion, stale cancelled event, lost buffer on removal. Evidence: event, topology and item traces.
- **WP-302/OUT-02: throughput and invariants** — Work AP-302-01-A, AP-302-02-A; review AP-302-01-B, AP-302-02-B. Pass: Conservation, backpressure and throughput measured on 100/500/1000 logical workload separately from correctness. Reject: negative inventory, unbounded queue or misleading performance claim. Evidence: invariant results, counters, workload and timing data.

### WP-303 — Electrical allocation PoT

- **WP-303/OUT-01: Bounded graph allocation, generator fuel and power interruption** — Work AP-303-01-A, AP-303-02-A; review AP-303-01-B, AP-303-02-B. Pass: Bounded topology, stable priority, fuel and interruption semantics; rebuild on topology change. Reject: allocation above generation, disconnected load active or free energy. Evidence: allocation graph and per-job event traces.
- **WP-303/OUT-02: fixed-point accounting** — Work AP-303-02-A; review AP-303-02-B. Pass: Fixed-point fuel cycle remainder and active progress conserve across restart. Reject: double debit, free restart cycle or overflow. Evidence: integer fuel ledger and interval receipts.

### G-M3 — Industrial PoT gate

- **G-M3/OUT-01: M3 evidence** — Work AP-G-M3-01-A; review AP-G-M3-01-B. Pass: Rendering-free integrated chain produces nonzero output; cut, overflow, cancel, removal and replay conserve items. Reject: parallel hidden budget or duplicate completion. Evidence: integrated build, journal and benchmark evidence.
- **G-M3/OUT-02: accepted item/schema/belt/power decisions** — Work AP-G-M3-02-A; review AP-G-M3-02-B. Pass: D-04/05/06/11/40 compatible candidate outcomes based on approved decision rules. Reject: missing hard gate or scope expansion. Evidence: decision receipts, schema/interface versions.

### WP-401 — World/region and terrain PoT

- **WP-401/OUT-01: Deterministic generation, boundary samples and region activation** — Work AP-401-01-A, AP-401-02-A; review AP-401-01-B, AP-401-02-B. Pass: Same generator seed/config under alternate load orders yields stable IDs, baseline, seams and preserved deltas. Reject: rerolled failed seed, overlap or duplicated deposit. Evidence: 100 preregistered seed results, maps, boundary/placement traces.
- **WP-401/OUT-02: seed/config manifest** — Work AP-401-01-A; review AP-401-01-B. Pass: Exact seed/config/generator/content version and generation order captured. Reject: missing seed or mutable generator inputs. Evidence: seed and world configuration manifest.

### WP-402 — Durable persistence and crash PoT

- **WP-402/OUT-01: Versioned snapshot/journal or proven alternative, atomic saves and crash/replay evidence** — Work AP-402-01-A, AP-402-02-A; review AP-402-01-B, AP-402-02-B. Pass: Actual termination around all commit boundaries; acknowledged critical effects durable once; backup/restore/migrate preserves original on failure. Reject: partial impossible state, corrupt copy accepted, lost acknowledged transaction. Evidence: fault schedule, raw journal/snapshot, pre/post hashes and recovery trace.

### WP-403 — Dormant region and handoff PoT

- **WP-403/OUT-01: Region authority lifecycle and bounded industry** — Work AP-403-01-A, AP-403-02-A; review AP-403-01-B, AP-403-02-B. Pass: Exactly one authoritative active owner/epoch, bounded activation and dormant policy; no invented inputs. Reject: dual authority, stale epoch or uncontrolled catch-up. Evidence: handoff receipts and bounded clock/resource traces.
- **WP-403/OUT-02: recovery semantics and interface** — Work AP-403-01-A, AP-403-02-A; review AP-403-01-B, AP-403-02-B. Pass: Versioned recovery interface handles in-flight transfers, restart and invalid epoch; policy uses approved comparator. Reject: orphaned escrow or double settlement. Evidence: interface specification and state transition/recovery traces.

### G-M4 — World and persistence PoT gate

- **G-M4/OUT-01: M4 evidence and decision records** — Work AP-G-M4-01-A, AP-G-M4-02-A; review AP-G-M4-01-B, AP-G-M4-02-B. Pass: Cross-boundary integrated crash/restore/ownership proof plus compatible D-08/09/10 candidate records. Reject: invalid seam, duplicated owner, lost acknowledged state or unsupported world-size claim. Evidence: integrated crash/region traces, decision matrix and versioned contract.

### WP-501 — Representative performance comparison

- **WP-501/OUT-01: Measured 100/500/1000 machine scenes, actual clients, reference hardware and tier data** — Work AP-501-01-A, AP-501-02-A; review AP-501-01-B, AP-501-02-B. Pass: Same 100/500/1000 workloads, hardware and impairment assumptions, real clients separate from synthetic; three 600s runs after 60s warmup per declared case. Reject: discarded bad runs, unknown hardware or extrapolated player tier. Evidence: raw profile, run manifests, worst p95/p99 and rejected tiers.

### WP-502 — Architecture and interface lock

- **WP-502/OUT-01: Selected architecture ADRs, stable interfaces, content and migration baseline, dependency lock** — Work AP-502-01-A, AP-502-02-A; review AP-502-01-B, AP-502-02-B. Pass: Accepted architecture ADRs and compatibility set from actual M1–M5 proof; versioned schema/migration, interfaces and dependency lock. Reject: missing headless/import/network/durability hard gate, cyclic module or stale dependent evidence. Evidence: ADR matrix, compatibility and invalidation map, locks and actual path manifest.

### WP-503 — Reference visual vertical slice

- **WP-503/OUT-01: Original accepted style sample, representative workshop and environment, source/import/capture** — Work AP-503-01-A, AP-503-02-A; review AP-503-01-B, AP-503-02-B. Pass: Original playable reference workshop and environment meets selected treatment, runtime readability, technical asset budget, provenance and measured rework. Reject: concept-only proof, invalid collision/LOD/socket or missing rights. Evidence: editable sources, runtime imports and captures, scored review and yield ledger.

### WP-504 — Vertical slice interaction and audio

- **WP-504/OUT-01: Representative interaction, diagnostics, original audio and caption evidence** — Work AP-504-01-A, AP-504-02-A; review AP-504-01-B, AP-504-02-B. Pass: Actual representative interaction and diagnostic states, accessible cues and original audio in runtime; correct authoritative feedback. Reject: false success, missing source rights, inaudible fault or inaccessible error. Evidence: runtime UI/audio capture, source/export, interaction trace and rubric.

### G-M5 — Architecture and vertical slice gate

- **G-M5/OUT-01: Accepted architecture, production schemas and reference quality baseline** — Work AP-G-M5-01-A, AP-G-M5-02-A; review AP-G-M5-01-B, AP-G-M5-02-B. Pass: Pinned integrated architecture, reference assets, stable interfaces, scope and capability baseline accepted with actual evidence; M6 entry requires current decisions and resources. Reject: missing artifact, incompatible dependency, unbound lease or later-scope leakage. Evidence: integrated build, reference slice, review and gate handoff receipt.

## Common acceptance and artifact binding
Every parent retains its original local acceptance, test mode, evidence and forbidden changes. Before assignment, bind approved baseline, actual paths, commands, budget, capability and lease. During execution preserve original and candidate artifacts with hashes and raw logs; no output declared accepted based on a future receipt. Each output needs exact evidence references, a pass/fail/inconclusive verdict, distinct reviewer, integrated compatible remote commit and evidence freshness. Each reviewer checks the actual positive oracle and independently challenges the named negative control; one generic passing review does not certify multiple outputs. Multiple work/review pairs may contribute to one output: all required contributions must pass, not any one. A single artifact can satisfy more than one output only if every criterion has explicit disposition. When an output is externally blocked or requires a later decision, retain it open with dependency direction and authority, rather than invent an artifact or treat absence as pass.

## Phase-aware legacy case disposition
- **PLAN-CASE-02** (WP-000; PLAN-010): Prefreeze acceptance owned by PLAN-010 before WP-000; activation validates existing receipt, never generates its prerequisite. PF-10 may not self-authorize. Provider work: AP-000-01-A. Review: AP-000-01-B. Planning-only route: PF-10-A / PF-10-B.
- **PLAN-CASE-03** (WP-104; PLAN-008/009 (planning subset), M1 (production adapter)): Planning-only evidence fixture must run before freeze without WP-104; production adapter reruns actual registered case under its assigned ownership, not a prefreeze dependency. Provider work: AP-104-01-A, AP-104-02-A. Review: AP-104-01-B, AP-104-02-B. Planning-only route: PF-08-A, PF-09-A / PF-08-B, PF-09-B.
- **PLAN-CASE-04** (WP-000; PLAN-001/009 (planning subset), M0 and all production gates): Use isolated compare-and-swap fixture; actual production publication receipt only after authorized activation; never rewrite accepted history. Provider work: AP-000-02-A. Review: AP-000-02-B. Planning-only route: PF-01-A, PF-09-A / PF-01-B, PF-09-B.
- **POT-00** (WP-101; M1): Actual registered case; owner pair supplies complementary evidence, aggregate reviewer checks complete setup and oracle; no earlier gate requires later proof. Provider work: AP-101-01-A, AP-101-02-A. Review: AP-101-01-B, AP-101-02-B.
- **POT-01** (WP-102; M1): Actual registered case; owner pair supplies complementary evidence, aggregate reviewer checks complete setup and oracle; no earlier gate requires later proof. Provider work: AP-102-01-A, AP-102-02-A. Review: AP-102-01-B, AP-102-02-B.
- **POT-02** (WP-201; M2): Actual registered case; owner pair supplies complementary evidence, aggregate reviewer checks complete setup and oracle; no earlier gate requires later proof. Provider work: AP-201-01-A, AP-201-02-A. Review: AP-201-01-B, AP-201-02-B.
- **POT-03** (WP-302; M3): Actual registered case; owner pair supplies complementary evidence, aggregate reviewer checks complete setup and oracle; no earlier gate requires later proof. Provider work: AP-302-01-A, AP-302-02-A. Review: AP-302-01-B, AP-302-02-B.
- **POT-04** (WP-401; M4): Actual registered case; owner pair supplies complementary evidence, aggregate reviewer checks complete setup and oracle; no earlier gate requires later proof. Provider work: AP-401-01-A, AP-401-02-A. Review: AP-401-01-B, AP-401-02-B.
- **POT-05** (WP-402; M4): Actual registered case; owner pair supplies complementary evidence, aggregate reviewer checks complete setup and oracle; no earlier gate requires later proof. Provider work: AP-402-01-A, AP-402-02-A. Review: AP-402-01-B, AP-402-02-B.
- **POT-06** (WP-501; M5): Actual registered case; owner pair supplies complementary evidence, aggregate reviewer checks complete setup and oracle; no earlier gate requires later proof. Provider work: AP-501-01-A, AP-501-02-A. Review: AP-501-01-B, AP-501-02-B.
- **POT-07** (WP-103; M1): Actual registered case; owner pair supplies complementary evidence, aggregate reviewer checks complete setup and oracle; no earlier gate requires later proof. Provider work: AP-103-01-A, AP-103-02-A. Review: AP-103-01-B, AP-103-02-B.
- **M6-020** (WP-402; M6): M4 provider delivers POT-05 durability proof; full M6-020 only at M6; use current owner review and integrated case binding, never require future M6 acceptance to unlock M4. Provider work: AP-402-01-A, AP-402-02-A. Review: AP-402-01-B, AP-402-02-B.
- **M6-026** (WP-301; M6): M3 provider delivers schema/reservation fixture; full M6-026 only at M6; content scope acceptance remains later. Provider work: AP-301-01-A, AP-301-02-A. Review: AP-301-01-B, AP-301-02-B.
- **M7-019** (WP-F-002; M7; M8 additions rerun): M6 provider delivers health/condition interface only; later equipment-specific checks at M7, repeat M8 additions. Owner retained; no M7 evidence prerequisite to M6. Provider work: M6P-F-002-01-A. Review: M6P-F-002-01-B.
- **M8-009** (WP-F-002; M8): M6 provider delivers bounded recovery contract; full profile/death inventory policy at M8 after relevant decisions. Owner retained; no M8 evidence prerequisite to M6. Provider work: M6P-F-002-02-A. Review: M6P-F-002-02-B.

A prefreeze planning validator cannot require WP-104 postfreeze toolchain/harness evidence; PF-08/PF-09 exercise planning controls separately and actual WP-104 later revalidates under production. PLAN-CASE-02 freeze receipt is input to M0, not an output to retroactively authorize it. M6/M7/M8 case providers establish an interface or early subset only; the registered complete case remains a later milestone proof. No ownership changes or new scheduling edges are authorized. Where later rerun references exist, the registry inventories them without accepting sufficiency. Add exact case-level review obligations and graph changes only through reviewed integration.

## Decision-role reconciliation candidate
59 per-parent decision references have proposed roles (consume prefreeze disposition, use approved comparator/interface constraint, consume compatible prior choice, evaluate M5 candidate, or accept candidate at its designated checkpoint). Early D-20/21/25 proof does not approve later permissions, damage or cargo gameplay policy. D-33 and D-41 have multiple stages. D-01 final engine choice M5, never M1. These roles are provisional classifications based on registered gates and package purposes; individual role/evidence and conflict checks remain necessary.

## Verification and open work
Authoring checks: 39 exact parent output IDs and statements matched inventory, all work/review IDs exist under correct parent and review depends on matching producer, all selected case owner IDs match registry, all provider IDs exist. This validates linkage and coverage, not semantic completeness, case execution or independent review. Other parent requirements (including family-derived applicability), feature/asset coverage, decision roles, remaining 172 output obligations and actual commands/leases/allocations/evidence still open. All 86 residuals and all ten planning gates remain open; zero ready production packets. No game code, spend or public release authorized.
