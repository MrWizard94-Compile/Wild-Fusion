# Wild Fusion — Deep production planning: traceability and executable decomposition (v0.26)
**Status:** Candidate planning overlay, not accepted or assigned. Input `a116975f315d4c9230495a1e7d343cd3fd0edb08`.

## Purpose
Move from isolated arithmetic to actionable production context. The prior 40 supplemental economy, geography and infrastructure contracts (v0.19–0.25) are now bound to exact source line/blob, accountable parent package, earliest scope, existing requirements, existing regression IDs, decision dependencies and proposed verification IDs. No canonical requirement, case or milestone registry overwritten. Numerical choices, sealed canisters, reserve/road/depot alternatives and release scope remain provisional. Source quotation is preserved in machine-readable registry; a link is not proof of semantic equivalence or implementation.

| Domain | Contracts | Proposed verification IDs |
|---|---:|---:|
| INV | 6 | 6 |
| GEO | 5 | 5 |
| FAIR | 5 | 5 |
| FLOW | 6 | 6 |
| THR | 6 | 6 |
| LSC | 6 | 6 |
| REG | 6 | 6 |

## Evidence and task decomposition
[Contract bindings](../planning/deep-contract-bindings.v0.1.json), [task packets](../planning/deep-task-packets.v0.1.json), [package audit](../planning/deep-package-audit.v0.1.json). 40 candidate contract bindings link 45 existing requirements and 24 existing regression IDs. 80 draft slices across 13 existing parent packages: one implementation/integration-protocol slice and distinct verification slice per contract. Each has a concrete deliverable, scenario, acceptance condition, evidence, prerequisites and forbidden actions. Gates own integration protocols rather than feature code. The original five reference packets remain separate. No task is ready. Runtime commands, actual file lease, allocations, execution commit and reviewer must be assigned after accepted architecture and capability proof. A candidate acceptance scenario is not an executed test. Preserve M6 boundary; later applicable regression IDs do not authorize M7/M8 features in M6. Conditional depot/canister behavior remains default-denied unless accepted.

## Whole-project dependency audit
All 86 parent packages and their binding records checked by ID; existing parent DAG and candidate slice DAG separately topologically sortable. 0 unordered logical prefix overlaps found (not actual file-level safety). 0 candidate cross-package edges are not guaranteed by parent transitive dependencies, including 0 reverse-parent edges. They are explicit blockers, not automatically added edges. Resolve by separating interface from implementation, introducing reviewed integration checkpoint, or revising parent DAG with authority; never hide a cycle or skip dependent work. Validate combined graph before freeze.
| Slice | Owner | Required interface slice | Other owner | Classification |
|---|---|---|---|---|
| None | — | — | — | — |

## Execution discipline
1. Retrieve exact accepted requirement, source blob, decision record and parent/slice dependencies from pinned repo; distinguish draft/accepted/rejected.
2. Resolve actual command, artifact paths, capability and budget before assignment; unknown blocks only affected work. Leases include generated code, migrations, tests and assets; no overlapping writes without explicit integration lease.
3. Produce smallest compatible artifact, record data schema and state transitions. No silent assumptions about capacities, unlocks, transport or scope.
4. Execute self-check with positive, negative and conservation/continuity cases as applicable; report failures. Independent review invocation reproduces critical evidence against actual diff. Preserve candidate and rejected evidence.
5. Integrate accepted slice only against current compatible HEAD; compare hashes, run dependent regressions, publish commit and verify remote. Gate owner reviews all scoped assertions and prior regressions; never treat task output as automatic milestone pass.
6. On conflict, revert/quarantine and reroute unrelated work; no weakened tests or hidden scope. Escalate consolidated external permission/capability/budget or irreconcilable hard constraints only.

## Remaining deep planning
- PLAN-002: extend exact semantic audit to remaining sources and unanchored original statements; reconcile coverage, then promote candidate overlay with unique accepted requirement/case IDs or explicit aliases.
- PLAN-008: close cross-package dependencies and decompose all remaining features, asset slots, architecture, QA, release and support into bounded artifacts, actual interface and file ownership. 86 parent packages still draft; no claim of complete atomization.
- PLAN-004: integrate actual paid stage model, resource availability, return fuel, stock, operating outputs, recoveries and closed-cycle exploit audit; experiments do not approve numerical policies.
- PLAN-003/006: actual original concept art and audio variants, capability and measured production throughput; no invented evidence.
- PLAN-007/009: executable adapters, negative controls, fresh-agent dry run, independent review; PLAN-010 freeze only after all required gates close.

All ten gates remain open; no production/spend/public release authorization.
