# Wild Fusion — current candidate baseline v0.37

Pinned parent: `44a2848dbdad40d23aa1576150c99c9ed21a0fa3`. [Manifest](../planning/current-baseline.v0.37.json). [Previous baseline](134_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.30.md). No freeze.

## Increment v0.46

[135 M6 bounded applicability](135_M6_REQUIREMENT_APPLICABILITY_AND_BOUNDED_CLAUSE_EVIDENCE_v0.1.md) · [registry](../planning/m6-requirement-applicability.v0.1.json) · [validation](../planning/m6-applicability-validation.v0.1.json).

- 349/349 M6 family gaps classified across 17 packages and 56 groups: 111 local, 161 interface, 54 later-phase and 23 crosscutting evidence controls.
- 508 M7–M12+ links remain unclassified. Two unresolved foundation proposals and 29 proposed direct cases remain unaccepted/unregistered. No change to registered ownership, graph edges or scope.
- Connector-data structural validation: zero errors, identical repeat, 11/11 injected faults detected. Standalone clean checkout not run: local Git shell could not resolve github.com. Run `node planning/tools/validate-m6-applicability.mjs` and `node planning/tools/compile-prefreeze-overlays.mjs` from an authorized clean checkout.
- 437 pin references across 434 distinct files; three inherited identical dual-role pins retained. No conflicting hash.
- All ten PLAN gates remain open. No production, spending or publication authority. Independent semantic acceptance and actual evidence execution still pending.
