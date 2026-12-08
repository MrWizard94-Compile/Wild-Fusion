# Wild Fusion — M6 combined execution graph and cross-system handoff (v0.28)
**Status:** Candidate planning only. [Graph](../planning/deep-execution-graph.v0.3.json), [replay](../planning/tools/deep-execution-graph-v0.3.mjs).

## Combined execution graph
813 nodes, 1782 edges, acyclic. 185 work/integration slices, 185 independent review slices and 185 integration controls. 45/86 parents receive targeted slices, 86 residual barriers remain. The 34 v0.2 mock controls rerun unchanged and pass. Every review depends on a self-tested candidate; integrated acceptance requires reviewed receipt for same candidate; downstream tasks require accepted artifacts. No ready node. Same-parent serialization is conservative, including asset production; real disjoint leases may permit parallelism after reviewed graph revision. No actual tool, command, runtime or reviewer evidence.

## M6 cross-system handoff checklist (candidate, not final schema)
| Boundary | Producer | Consumer / integration owner | Contract and acceptance evidence |
|---|---|---|---|
| Player intent | F-001 / IF-01 | F-003/004/005/012, F-011 | Stable actor/request/target revision; validate at commit; no speculative valuable state. |
| Source withdrawal | F-003 / IF-02 | F-004 and F-006 | Atomic source debit and inventory credit or explicit escrow; no reload reset. Shared M5 fixture; F-003 cannot wait on F-004 acceptance to test source interface. |
| Construction payment | F-004 | F-005 | One paid transaction, placement geometry and refund identity; no free structure. |
| Machine operation | F-006 / IF-03 | F-007/F-009/F-011 | Stable recipe/job revision, reservations and output receipt; full buffer blocks, cancel releases only uncommitted escrow. |
| Electrical interval | F-008 / IF-04 | F-006/F-007/F-009 | Allocation revision, fuel remainder, power loss; F-006 and F-008 sibling paths use M5 fixture; final integration verifies actual power, not mock. |
| World geometry | F-010 / IF-05 | F-003/F-005/F-011 | Seed, region/source identity, pad/support/route, persisted delta. Earlier producer proofs use accepted M5 fixture; runtime validation at G-M6, no reverse parent dependency. |
| Durability | F-011 / IF-06 | All gameplay features, G-M6 | Actual critical commit/ack and atomic recovery; earlier feature tests may use labelled adapter, but actual runtime is mandatory at gate. |
| Permission decision | F-012 | F-004/F-005/F-006/F-011 | Accepted M5 authority adapter, commit-time access revision; integrate actual scope at G-M6, no circular gate dependency. |
| Presentation | F-009/F-013 / IF-08 | WP-M6-UX, WP-M6-ART/AUDIO, G-M6 | Read-only projection, state/reason/visibility, input intent, actual imported asset and accessible cue. Parallel production uses approved schema/fixture, no final acceptance without runtime integration. |
| Asset imports | WP-M6-ART/AUDIO/UX / IF-10 | G-M6 | Exact source/export/import hashes, original rights, applicable collision/socket/animation/mix/state, actual captures and independent review. |

The parent graph intentionally orders some consumers before full runtime provider completion. Interface fixtures from accepted M5 are required; fixture use is explicit and must not certify end-to-end behavior. G-M6 owns actual integrated verification; unresolved incompatible interface or missing actual persistence/permission tests blocks gate, never add reverse edges silently. Actual typed schemas, module paths, authority owner and command adapters require architecture lock and later reconciliation.

## Gate evidence
30/30 required cases, 22/22 exact gameplay/correctness criteria, 335/335 unique asset slots mapped; not executed. Two case owners precede M6 and must be rerun on actual M6 runtime. All eight test suites, performance criteria, earlier applicable regressions, 81 base definitions/129 assertions, 4 embedded machine variants and 5 embedded UI surfaces remain required. Fresh solo and return protocol and actual 2–4 clients separate. No inferred human enjoyment or unsupported population claim. All ten gates open. No production/spend/release.
