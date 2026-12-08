# Wild Fusion — Evidence lifecycle and phased decision readiness (v0.27)
**Status:** Candidate planning-only correction. [Graph](../planning/deep-execution-graph.v0.2.json), [replay](../planning/tools/deep-execution-graph-v0.2.mjs), [corrected architecture packets](../planning/architecture-task-packets.v0.2.json).

## Lifecycle
v0.26 structural DAG was acyclic but reviewer eligibility required an accepted receipt for the very candidate under review. That risks circular acceptance. v0.2 separates self-tested candidate, independent review and integrated acceptance. Reviewer receives self-tested artifacts and exact hashes, not a pre-certified result. Producer integration control requires matching review hash, actual compatible integrated commit, remote verification, mandatory tests and no severe defects. Only accepted integrated result unlocks downstream. Parent entry/acceptance and integration controls are not worker assignments. Stale/revoked evidence blocks affected dependencies.

## Decisions and phase boundaries
Freeze scope, delegation, protocols, thresholds, budgets, and fallback. PLAN decisions need accepted prefreeze disposition. M-phase proofs use approved comparator, not an already selected final option. Consuming an accepted choice requires compatible value; evaluate under approved policy only. Multi-stage gates parsed explicitly, but task-specific roles still need review. M0 activates real existing PLAN-010 approval; not circular with postfreeze harness. Early logical atomicity proof may use clearly labelled non-durable adapter; M4 actual persistence and M6 integration required for durable acknowledgement. No final engine decision.

## Graph
510 nodes, 1085 edges, acyclic. 84 work/integration-protocol slices, 84 independent review slices, 84 integration acceptance controls, 86 entry and 86 acceptance nodes, 86 residual decomposition barriers. 35/86 parents have targeted slices; none fully decomposed. Explicit residual barriers for every parent; replace through reviewed complete decomposition, not by fiat. Same-parent slices serialized via accepted receipt, real leases still required.

34/34 mock controls pass, zero real ready. Two identical executions, no standalone Node, actual reviewer, real signatures, actual lease service or production scheduler. A prior script aborted before publication on undefined assertion helper; corrected run preserved here. All ten planning gates open.
