# Wild Fusion — Deterministic readiness and delegated decision simulation
**Status:** Synthetic planning experiment only; no actual production eligibility. [Report](../planning/readiness-simulation-report.v0.1.json), [tool](../planning/tools/simulate-readiness.mjs).

The prototype checks freeze, dependency acceptance/current artifact hash, distinct reviewer, capability validity/expiry/environment, finite allocation, zero unauthorized spend, baseline-bound path/command binding, overlapping active lease and external authorization. It deliberately fails closed for all production calls because no trusted attestation verifier is connected. Synthetic records are not actual permissions or evidence. Scope-deferred tasks remain blocked. Actual readiness needs verified identities, signatures/permissions where applicable, actual resource reservation, accepted cases, artifact inspection, lease arbitration and remote integration checks; this is not an authorization system.

## Executed fixtures
- valid hypothetical assignment: expected hypothetically ready; observed hypothetically ready.
- missing freeze: expected blocked; observed blocked (FREEZE_INVALID).
- stale dependency hash: expected blocked; observed blocked (DEPENDENCY_INVALID:WP-000).
- self-reviewed dependency: expected blocked; observed blocked (DEPENDENCY_INVALID:WP-000).
- missing capability: expected blocked; observed blocked (CAPABILITY_INVALID:CAP-02).
- expired capability: expected blocked; observed blocked (CAPABILITY_INVALID:CAP-02).
- unknown resource allocation: expected blocked; observed blocked (ALLOCATION_INVALID).
- exhausted budget: expected blocked; observed blocked (ALLOCATION_INVALID).
- unauthorized spending: expected blocked; observed blocked (ALLOCATION_INVALID).
- stale task binding: expected blocked; observed blocked (BINDING_INVALID).
- path escape: expected blocked; observed blocked (BINDING_INVALID).
- missing command binding: expected blocked; observed blocked (BINDING_INVALID).
- overlapping active lease: expected blocked; observed blocked (LEASE_CONFLICT:other).
- unrelated lease: expected hypothetically ready; observed hypothetically ready.
- external publication denied: expected blocked; observed blocked (EXTERNAL_AUTHORIZATION_MISSING).
- publication authorized hypothetically: expected hypothetically ready; observed hypothetically ready.
- Decision hard gate beats score: B, as expected.
- Decision all candidates fail: blocked, as expected.
- Decision risk before default: B, as expected.
- Decision default on equal risk/cost/score: A, as expected.
- Decision lexical tie-break: B, as expected.
- Decision missing score rejected: B, as expected.
All 22 synthetic cases matched expectations, two same-invocation runs identical; 86 production evaluations, 0 ready. Weighted score only after all hard gates pass; ties use risk, cost, default, lexical option ID. Synthetic scores do not accept D-01 or any actual decision.

Run `node planning/tools/simulate-readiness.mjs` in repository root to reproduce. Evaluated the function in the authoring JS environment; external Node and distinct reviewer pending. PLAN-009 requires actual fresh-agent exercises across five roles, not just these simulations.
