# Wild Fusion — Current candidate planning baseline (v0.17)
**Status:** Navigation manifest, not approved scope, freeze or production authorization. [Machine-readable baseline](../planning/current-baseline.v0.17.json).

Start from this candidate selection, pinned to 58091e6d3e63ec73e0f6e760d687a81466859edb. Read the proposed charter, master and first-playable boundary, then the applicable requirement, decision, scope and verification contracts. Read supplemental contracts together with source definitions; do not silently prefer a later filename when behavior conflicts. Historical ledgers and tools are preserved, but do not constitute current whole-plan verification.

| Registry | Current path | Interpretation |
|---|---|---|
| governance | [docs/01_PROJECT_CHARTER_v0.2.md](../docs/01_PROJECT_CHARTER_v0.2.md) | proposed successor charter; not approved |
| master_plan | [docs/00_MASTER_PLAN_v0.5.md](../docs/00_MASTER_PLAN_v0.5.md) | base design authority subject to reconciled charter and documented conflicts |
| first_playable | [docs/02_FIRST_PLAYABLE_SPEC_v0.1.md](../docs/02_FIRST_PLAYABLE_SPEC_v0.1.md) | preserved boundary |
| decisions | [planning/decisions.v0.1.json](../planning/decisions.v0.1.json) | 44 candidate resolution contracts; none approved by registry presence |
| requirements | [planning/requirements.v0.7.json](../planning/requirements.v0.7.json) | 152 candidate requirements; partial semantic review |
| feature_families | [planning/features.v0.1.json](../planning/features.v0.1.json) | candidate feature dependencies |
| release_scope | [planning/release-scope.v0.2.json](../planning/release-scope.v0.2.json) | 292 base definitions and 14 separate UI variants; supplementary event contracts below |
| industrial_catalog | [planning/industrial-catalog.v0.1.json](../planning/industrial-catalog.v0.1.json) | base industrial definitions |
| world_catalog | [planning/world-catalog.v0.1.json](../planning/world-catalog.v0.1.json) | base biome/deposit/POI/hazard/fauna definitions |
| player_catalog | [planning/player-catalog.v0.1.json](../planning/player-catalog.v0.1.json) | equipment/profile/character |
| presentation_catalog | [planning/presentation-catalog.v0.1.json](../planning/presentation-catalog.v0.1.json) | screens/audio/VFX/assets |
| starter_balance | [planning/first-playable-balance.v0.1.json](../planning/first-playable-balance.v0.1.json) | candidate numeric starter fixture |
| integration | [planning/integration-contracts.v0.1.json](../planning/integration-contracts.v0.1.json) | candidate integration extensions/projects |
| starter_reconciliation | [planning/first-playable-reconciliation.v0.1.json](../planning/first-playable-reconciliation.v0.1.json) | five embedded surfaces and throughput distinction |
| gdd_reconciliation | [planning/gdd-reconciliation.v0.1.json](../planning/gdd-reconciliation.v0.1.json) | eight candidate scope conflicts |
| domain_reconciliation | [planning/domain-reconciliation.v0.1.json](../planning/domain-reconciliation.v0.1.json) | 14 inspector variants, research ownership, repair and refund |
| structural_transport_ecology | [planning/structural-transport-event-contracts.v0.1.json](../planning/structural-transport-event-contracts.v0.1.json) | support, route, ten event contracts; supplemental, not approved |
| resource_sustainability | [planning/resource-sustainability-contract.v0.1.json](../planning/resource-sustainability-contract.v0.1.json) | reserve mechanism candidate, rail cost delta |
| catalog_assertions | [planning/catalog-assertions.v0.2.json](../planning/catalog-assertions.v0.2.json) | 531 base assertion statements + 14 variants; supplemental domain cases required |
| test_families | [planning/tests.v0.6.json](../planning/tests.v0.6.json) | 41 families; reverse requirement mapping |
| starter_cases | [planning/first-playable-test-cases.v0.1.json](../planning/first-playable-test-cases.v0.1.json) | 28 original M6 case specifications |
| extended_cases | [planning/extended-test-cases.v0.6.json](../planning/extended-test-cases.v0.6.json) | 65 additional cases plus 28 original M6 cases = 93 |
| milestone_bindings | [planning/milestone-acceptance-bindings.v0.3.json](../planning/milestone-acceptance-bindings.v0.3.json) | latest stage bindings and conditional amendments |
| work_graph | [planning/work-packages.v0.1.json](../planning/work-packages.v0.1.json) | 86 draft work packages; no readiness |
| work_bindings | [planning/work-package-bindings.v0.10.json](../planning/work-package-bindings.v0.10.json) | latest ownership and reverse traces |
| task_templates | [planning/task-packets.v0.2.json](../planning/task-packets.v0.2.json) | five illustrative templates; full decomposition pending |
| evidence | [planning/evidence-state-contract.v0.1.json](../planning/evidence-state-contract.v0.1.json) | proposed evidence contract; trusted verifier absent |
| capabilities | [planning/capabilities.v0.1.json](../planning/capabilities.v0.1.json) | 16 classes, zero accepted production proofs |
| asset_ownership | [planning/asset-ownership.v0.1.json](../planning/asset-ownership.v0.1.json) | 241 bundles, 1292 slots; no actual files |
| creative | [planning/creative-benchmarks.v0.1.json](../planning/creative-benchmarks.v0.1.json) | three textual briefs and seven scene comparators; no accepted style |
| source_inventory | [planning/source-index/manifest.v0.1.json](../planning/source-index/manifest.v0.1.json) | historical mechanical source snapshot |
| source_increment | [planning/source-index/increment-v0.11-manifest.json](../planning/source-index/increment-v0.11-manifest.json) | incremental historical snapshot through v0.11; later revisions not indexed |
| economy_fixture | [planning/economy-fixture.v0.2.json](../planning/economy-fixture.v0.2.json) | candidate expanded freight corridor arithmetic |
| economy_report | [planning/economy-report.v0.2.json](../planning/economy-report.v0.2.json) | reproduced historical ledger, revised candidate capital comparison |
| sustainability_fixture | [planning/resource-sustainability-fixture.v0.1.json](../planning/resource-sustainability-fixture.v0.1.json) | 30-day abstract stress fixture |
| sustainability_report | [planning/resource-sustainability-report.v0.1.json](../planning/resource-sustainability-report.v0.1.json) | Historical 30-day arithmetic uses old 40m freight fixture; revised demand and map unvalidated |
| graph_check | [planning/production-graph-check.v0.1.json](../planning/production-graph-check.v0.1.json) | historical structural validation with v0.12 inputs |
| readiness_report | [planning/readiness-simulation-report.v0.1.json](../planning/readiness-simulation-report.v0.1.json) | historical synthetic simulation; fails closed |
| economy_tool | [planning/tools/economy-ledger-v0.2.mjs](../planning/tools/economy-ledger-v0.2.mjs) | reproduces revised arithmetic fixture |
| sustainability_tool | [planning/tools/resource-sustainability.mjs](../planning/tools/resource-sustainability.mjs) | reproduces candidate resource stress fixture |
| graph_tool | [planning/tools/validate-production-graph.mjs](../planning/tools/validate-production-graph.mjs) | historical structural validation, not latest whole-plan proof |
| readiness_tool | [planning/tools/simulate-readiness.mjs](../planning/tools/simulate-readiness.mjs) | synthetic readiness simulation only |
| player_conflict | [planning/player-conflict-contracts.v0.2.json](../planning/player-conflict-contracts.v0.2.json) | candidate damage, equipment repair, claims, two objective types and death disposition; overrides v0.1 candidate inconsistencies |
| historical_economy_tool | [planning/tools/economy-ledger.mjs](../planning/tools/economy-ledger.mjs) | historical v0.1 reproducibility only |

## Authority and outstanding gates
1. Explicit director constraints, legal/permission/resource restrictions.
2. Accepted frozen charter/scope/quality/first-playable boundary once they exist.
3. Accepted decisions and resolved interface specifications.
4. Versioned candidate registries and explicit overlays, subject to conflict reconciliation; latest selection is navigation, not automatic approval.
5. Actual evidence is evidence, not authority; historical records preserve traceability.

Never resolve conflict by filename recency. Record affected IDs, source versions, decision authority, candidate alternatives, evidence and downstream migration; block dependent production until accepted. Current docs 58–61 supplement base scope without counting new event IDs as approved base content; existing historical ledger retains old freight cost. Current player-conflict v0.2 corrects starter repair and protected-intent transition; freight economy v0.2 is candidate 128m capital only, M9-005 amendment contingent. No base catalog mutation; old 40m and sustainability fixtures remain historical. Candidate proposals never imply accepted decision.

| Gate | Open blocker |
|---|---|
| PLAN-001 | Charter and governance reconciliation remains proposed; freeze and D-20 precedence unresolved. |
| PLAN-002 | Partial semantic audit: 12 documents reviewed including partial TDD; 139 exact anchored of 152, 13 original unanchored; remaining sources and compound obligations open, source index through v0.11 only. |
| PLAN-003 | Actual comparable original concept art/audio, D-35 evidence and selected visual identity absent. |
| PLAN-004 | Candidate combat/claim/death/equipment contracts and revised freight capital ledger exist. Actual balance, injury/stabilizer scope, resource recovery geography, full maintenance/contest/operational demand, physical rail geometry and event scope remain unresolved. |
| PLAN-005 | 44 decision contracts remain unaccepted; actual validation and scope selection outstanding. |
| PLAN-006 | 16 capability contracts, no accepted production evidence or resource inventory/allocation; no external spending/publication. |
| PLAN-007 | 93 specified cases, 531 base assertion statements, 14 variants and supplemental domain contracts; exact executable adapters, quantitative gates and actual independent evidence pending. |
| PLAN-008 | 86 draft work packages; only five representative task templates; full atomic task decomposition, exact dependency/asset file ownership and actual command binding pending. |
| PLAN-009 | Planning arithmetic and synthetic exercises exist; independent five-role fresh-agent review and standalone reproduction not established. |
| PLAN-010 | No approval, no freeze, all game production blocked. |

No game implementation, external expenditure or public release authorized. Candidate 128m freight infrastructure, contest eligibility, condition rules and resource reserves require decision evidence. M6 remains limited to starter industrial loop and controlled test-only damage interaction. 
