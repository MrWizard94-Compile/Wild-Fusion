# Wild Fusion — Milestone acceptance binding reconciliation
**Status:** Draft overlays, no executed game tests or production authorization.
[Scope v0.2](../planning/release-scope.v0.2.json), [assertions v0.2](../planning/catalog-assertions.v0.2.json), [case registry v0.3](../planning/extended-test-cases.v0.3.json), [milestone acceptance bindings](../planning/milestone-acceptance-bindings.v0.1.json), [bindings v0.5](../planning/work-package-bindings.v0.5.json), [reference packets v0.2](../planning/task-packets.v0.2.json).

Audit found seven definitions whose only referenced case belonged to an earlier milestone than the content. Added M9-010 (late technology and sensor) and M10-005 (server browser/setup) and bound all seven; earlier cases retained as regression context, never proof of later content. All non-deferred base definitions now have at least one case at or after their content scope. This does not mean later case references alone satisfy earlier milestone acceptance; explicit milestone bindings require per-definition assertions at that stage. All 14 machine variants included as separate embedded contracts with applicable stages; 292 base definitions, 241 asset bundles, 531 base assertion statements plus 14 variant contracts. No asset file count implied.

| Milestone | Cases with explicit stage | Base definitions | Asset bundles | Machine variants active in this stage |
|---|---:|---:|---:|---:|
| M6 | 29 | 81 | 68 | 4 |
| M7 | 14 | 165 | 135 | 12 |
| M8 | 6 | 20 | 18 | 0 |
| M9 | 10 | 22 | 18 | 2 |
| M10 | 5 | 3 | 2 | 0 |

M6 packet PKT-04 now includes 29 cases. Total 81 cases; all 41 test families retain case coverage. The production graph remains draft and unchanged, acceptance overlay must be reconciled at freeze. Actual command binding, evidence, per-ID harness, conditional scope decisions, and independent review remain pending. No runtime work.
