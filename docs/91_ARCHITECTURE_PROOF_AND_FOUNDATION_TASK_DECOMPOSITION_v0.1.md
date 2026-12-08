# Wild Fusion — Architecture proofs and foundation task decomposition (v0.27)
**Status:** Candidate deep planning only; no engine or production authorization. Input `acda9f620ea9ae1b6bafa2bcc28d61b82829f297`.

[Task registry](../planning/architecture-task-packets.v0.1.json) · [Logical interfaces](../planning/architecture-interface-contracts.v0.1.json).

## 22 foundation packages
88 draft slices, 44 work/integration slices and 44 independent review slices. Two pairs per parent M0–M5. Sources pinned by blob and exact line range, original requirements, existing case ownership and decisions retained. All actual paths, commands, allocation, reviewer and execution baseline remain unresolved. No proof executed.

| Milestone | Package | Candidate deliverables |
|---|---|---|
| M0 | WP-000 | activation receipt; execution lease and integration protocol |
| M1 | WP-101 | candidate build/dependency lock; workspace and clean runner adapter |
| M1 | WP-102 | first-person engine comparator scene; headless and engine viability report |
| M1 | WP-103 | editable asset import proof; asset capability and yield measurement |
| M1 | WP-104 | scenario runner and evidence envelope; review and evidence validation adapter |
| M1 | G-M1 | toolchain gate bundle; candidate continuation record |
| M2 | WP-201 | real-client authoritative networking proof; replication, relevance and impairment sweep |
| M2 | WP-202 | identity and command envelope; authoritative mutation and receipt contract |
| M2 | G-M2 | network and identity integration gate; D-02 gated candidate selection |
| M3 | WP-301 | stable content schemas and scope validator; inventory reservation and receipt prototype |
| M3 | WP-302 | headless batch and event state machine; compact belt and bounded backpressure comparison |
| M3 | WP-303 | power allocation topology prototype; generator fuel and interruption prototype |
| M3 | G-M3 | integrated industry proof; industrial decision closure checkpoint |
| M4 | WP-401 | deterministic world and stable region identity; terrain placement and boundary probe |
| M4 | WP-402 | durable transaction and crash injection; backup, restore and migration protocol |
| M4 | WP-403 | region authority handoff and ownership epoch; bounded dormant simulation comparator |
| M4 | G-M4 | world and persistence integration gate; world architecture decision checkpoint |
| M5 | WP-501 | performance workload and instrumentation; operating envelope and regression interpretation |
| M5 | WP-502 | architecture decision and accepted compatibility set; interface, adapter and path ownership lock |
| M5 | WP-503 | reference visual workshop slice; visual quality and measured production yield |
| M5 | WP-504 | vertical-slice interaction and diagnostics; original audio, accessibility and review |
| M5 | G-M5 | architecture and reference slice integration; M6 production-entry handoff |

## Interface boundaries
| ID | Logical contract | Owner |
|---|---|---|
| IF-01 | command envelope | WP-202 |
| IF-02 | typed stock and escrow | WP-301 |
| IF-03 | machine event lifecycle | WP-302 |
| IF-04 | power allocation | WP-303 |
| IF-05 | world/region identity | WP-401 |
| IF-06 | durable mutation | WP-402 |
| IF-07 | authority handoff | WP-403 |
| IF-08 | presentation projection | WP-502 |
| IF-09 | evidence and lease | WP-104 |
| IF-10 | content import and asset manifest | WP-103 |
Interfaces declare logical fields, output receipts, consumers and adversarial fixtures. They are not accepted API signatures or code paths. M2 networking and authority sibling proofs use a shared versioned candidate fixture; integrate at G-M2. M3 batch and power likewise share a contract fixture, integrate at G-M3. No circular dependency on later persistence proof: early PoTs may use explicitly labelled non-durable test adapter, never claim durable acknowledgement. Real durability proof M4 and actual integration M6. M0 activation requires already approved prefreeze authority; WP-104 runtime harness cannot be used to justify prior PLAN-010 freeze. Pre-freeze plan validation is separate.

## Decision timing
Freeze scope, delegation, mandatory gates, comparator, thresholds, budget and fallback. Do not require final D-01 engine selection before POT-00. For M-phase decisions, candidate proofs run under approved comparator and permitted provisional interface, final compatible value must be accepted at designated gate before dependent production; if selection changes, invalidate affected evidence or reproduce. All PLAN-gated decisions require accepted prefreeze disposition. At same/later milestone, a task evaluating decision must not demand its final value first; a task consuming a final value needs explicit gate dependency. No implementation until PLAN-010 accepted. Audit each decision role and gate timing before freeze; broad parent decision references do not establish exact task-specific authority.

## Integration and remaining scope
44 work/review pairs add substantive foundational protocols. They do not replace existing five reference templates or prior 80 economic slices, or certify full decomposition. Parent gate requires all original outputs, case evidence and actual reviewer; future path map and command binding depend on selected toolchain. No new canonical case counts or approved values. All ten gates open.
