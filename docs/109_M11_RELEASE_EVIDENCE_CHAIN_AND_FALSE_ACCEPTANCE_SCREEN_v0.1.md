# Wild Fusion — M11 release evidence chain and false-acceptance screen
**Status:** Candidate protocol and synthetic experiment only. [Report](../planning/m11-release-evidence-screen.v0.1.json) · [Replay](../planning/tools/m11-release-evidence-screen.mjs).

## Release evidence identity
A release candidate record binds accepted source commit, build and content hashes, exact package digests, frozen scope and decision/policy versions, toolchain/dependency hashes, actual environment and scenario, raw artifacts, current defect ledger, original registered case owners and independently reviewed receipts. Candidate QA must identify the actual packaged build or prove equivalence with the tested build; otherwise affected cases rerun. An independent reviewer must reproduce from clean state with required capabilities, not merely a different claimed name. All mandatory current per-ID evidence, rights, conditions and prior gates are conjunctive. If a required decision or capability is absent, block rather than invent approval.

| Lifecycle stage | Required receipt | Explicit nonclaim |
|---|---|---|
| Self-tested candidate | Exact candidate artifact, actual raw tests and failures | Not independently reviewed |
| Independently reviewed | Distinct capable review, same identity, actual reproduction | Not integrated acceptance |
| Private M11 accepted | Actual package, compatible current QA, rights, defect disposition and prior acceptance | Not G-1.0 or public release |
| G-1.0 accepted | All mandatory frozen scope and prior gates, current REL-001/003 and applicable regressions, zero critical/severe | Not public distribution |
| Publication authorized | Actual external D-39 authority, approved distribution path/resources and capability | Not published |
| Published | Verified external receipt for exact accepted artifact | Not an assumed receipt or store listing |

## Invalidation and defect handling
Changes in source, content, scope, policy, dependency or toolchain identity invalidate affected evidence; default to rerun unless reviewed equivalence/impact is explicitly established. Retain original failure, severity/impact, owner, reproduction, fix candidate and independent regression. A crash, data loss, security/privacy failure or other known hard violation remains fail even if unrelated evidence is missing. Missing mandatory evidence otherwise inconclusive. A strict no-open-critical/severe private candidate rule is proposed, pending accepted milestone policy; G-1.0 zero critical/severe remains mandatory. No automatic waiver, no lowering criteria for deadlines. QA requests owner fixes under leases; no uncontrolled production changes.

## Synthetic release evidence screen
21 scenarios matched expected private/final/publication verdict tuples; all 5 deliberately bad evaluator policies detected.

| Injected policy | False acceptance scenarios |
|---|---:|
| ignore_identity | 1 |
| self_review | 1 |
| ignore_raw | 2 |
| ignore_severe | 1 |
| premature_publish | 6 |

Positive controls distinguish private package, final ready, authorized but not published, and mocked verified publication; negative controls stale evidence, self review, missing raw, planning substituted for runtime, severe defect, missing rights, changed scope, duplicate evidence, package mismatch, prior gate, missing external authority/capability and wrong receipt. Mock booleans/labels do not verify evidence, authority or actual distinct reviewer. This is a fixture evaluator only; actual evidence provenance, trust, dependency invalidation, per-ID coverage, legal/rights review and external receipts remain unproven. No actual package, release, spending, external authorization or public claim. Deterministic double execution in authoring environment; standalone Node and independent review pending.
