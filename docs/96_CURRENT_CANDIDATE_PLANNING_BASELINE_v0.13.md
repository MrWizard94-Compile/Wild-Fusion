# Wild Fusion — Current candidate planning baseline (v0.28)
**Status:** Navigation manifest; no scope freeze, approval or game implementation. [Machine-readable baseline](../planning/current-baseline.v0.28.json).

Start from this selection pinned to 32cf09b553c738c03adac3f9ce1babb6c505153c; read charter, master and first-playable boundary, applicable decisions, scope, requirements, verification and supplemental contracts. Resolve conflicts through explicit authority rather than file recency. Historical tools preserve arithmetic traceability; none establishes production readiness.

| Registry | Current path | Interpretation |
|---|---|---|
| governance | [docs/01_PROJECT_CHARTER_v0.2.md](../docs/01_PROJECT_CHARTER_v0.2.md) | proposed successor charter; not approved |
| master_plan | [docs/00_MASTER_PLAN_v0.5.md](../docs/00_MASTER_PLAN_v0.5.md) | base design authority subject to reconciled charter and documented conflicts |
| first_playable | [docs/02_FIRST_PLAYABLE_SPEC_v0.1.md](../docs/02_FIRST_PLAYABLE_SPEC_v0.1.md) | preserved boundary |
| decisions | [planning/decisions.v0.1.json](../planning/decisions.v0.1.json) | 44 candidate resolution contracts; none approved by registry presence |
| requirements | [planning/requirements.v0.8.json](../planning/requirements.v0.8.json) | 170 candidates, 157 exact source anchors; partial audit |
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
| test_families | [planning/tests.v0.7.json](../planning/tests.v0.7.json) | 41 families and expanded requirement links |
| starter_cases | [planning/first-playable-test-cases.v0.1.json](../planning/first-playable-test-cases.v0.1.json) | 28 original M6 case specifications |
| extended_cases | [planning/extended-test-cases.v0.7.json](../planning/extended-test-cases.v0.7.json) | 69 additional cases plus 28 original M6 cases = 97 |
| milestone_bindings | [planning/milestone-acceptance-bindings.v0.4.json](../planning/milestone-acceptance-bindings.v0.4.json) | latest stage cases and candidate overlays |
| work_graph | [planning/work-packages.v0.1.json](../planning/work-packages.v0.1.json) | 86 draft work packages; no readiness |
| work_bindings | [planning/work-package-bindings.v0.12.json](../planning/work-package-bindings.v0.12.json) | latest requirement and case ownership |
| task_templates | [planning/task-packets.v0.3.json](../planning/task-packets.v0.3.json) | Five reference templates; M6 QA aligned to 30 cases; no assignments |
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
| economy_world_conflicts | [planning/economy-world-conflicts.v0.1.json](../planning/economy-world-conflicts.v0.1.json) | six explicit unresolved source/catalog conflicts |
| operating_cost_fixture | [planning/operating-cost-fixture.v0.1.json](../planning/operating-cost-fixture.v0.1.json) | candidate shared vs independent capital, gear and operating-input pricing |
| operating_cost_report | [planning/operating-cost-report.v0.1.json](../planning/operating-cost-report.v0.1.json) | six deterministic cost scenarios; not actual operations or session time |
| operating_cost_tool | [planning/tools/operating-cost-ledger.mjs](../planning/tools/operating-cost-ledger.mjs) | reproduce operating-cost arithmetic |
| spatial_access_fixture | [planning/spatial-access-fixture.v0.1.json](../planning/spatial-access-fixture.v0.1.json) | coarse lattice, smoothed demand, 100 seeds, two sulfur options |
| spatial_access_report | [planning/spatial-access-report.v0.1.json](../planning/spatial-access-report.v0.1.json) | 2,400 simplified release layouts, 100 starter layouts; all packing/reachability pass, not actual geography |
| spatial_access_tool | [planning/tools/spatial-access-screen.mjs](../planning/tools/spatial-access-screen.mjs) | reproduce lattice checks |
| staged_demand_fixture | [planning/staged-demand-fixture.v0.1.json](../planning/staged-demand-fixture.v0.1.json) | 60-day hypothetical stage request peaks and 30-day operation inputs |
| staged_demand_report | [planning/staged-demand-report.v0.1.json](../planning/staged-demand-report.v0.1.json) | all three smoothed shared capacities show at least one staged shortage; revised counts not spatially packed |
| staged_demand_tool | [planning/tools/staged-demand-screen.mjs](../planning/tools/staged-demand-screen.mjs) | reproduce demand-peak arithmetic |
| world_progression | [planning/world-progression-contract.v0.1.json](../planning/world-progression-contract.v0.1.json) | actual generation acceptance and five session protocols, candidate |

| stage_inventory_fixture | [planning/stage-inventory-fixture.v0.1.json](../planning/stage-inventory-fixture.v0.1.json) | candidate bounded stock, delivery fraction and reserve-clock factorial fixture |
| stage_inventory_report | [planning/stage-inventory-report.v0.1.json](../planning/stage-inventory-report.v0.1.json) | 216 synthetic cases, 29 pass; no actual logistics or player evidence |
| stage_inventory_tool | [planning/tools/stage-inventory-screen.mjs](../planning/tools/stage-inventory-screen.mjs) | reproduce typed stock and order conservation screen |

| staged_geography_fixture | [planning/staged-geography-fixture.v0.1.json](../planning/staged-geography-fixture.v0.1.json) | candidate staged layout and shared-haul sensitivity inputs |
| staged_geography_report | [planning/staged-geography-report.v0.1.json](../planning/staged-geography-report.v0.1.json) | 4800 evaluations; 3926 resilient, 12 resilience plus candidate fairness; indexed result shards |
| staged_geography_tool | [planning/tools/staged-geography-screen.mjs](../planning/tools/staged-geography-screen.mjs) | reproduce graph, route and solid-haul workload screen |
| staged_geography_rows_1 | [planning/staged-geography-results/rows-1.json](../planning/staged-geography-results/rows-1.json) | 1200 compact scenario records; columns in report |
| staged_geography_rows_2 | [planning/staged-geography-results/rows-2.json](../planning/staged-geography-results/rows-2.json) | 1200 compact scenario records; columns in report |
| staged_geography_rows_3 | [planning/staged-geography-results/rows-3.json](../planning/staged-geography-results/rows-3.json) | 1200 compact scenario records; columns in report |
| staged_geography_rows_4 | [planning/staged-geography-results/rows-4.json](../planning/staged-geography-results/rows-4.json) | 1200 compact scenario records; columns in report |
| staged_geography_samples | [planning/staged-geography-results/sample-layouts.json](../planning/staged-geography-results/sample-layouts.json) | 48 first-seed placement records; replay all other seeds from fixture |

| fairness_fixture | [planning/fairness-fixture.v0.1.json](../planning/fairness-fixture.v0.1.json) | 40-seed bounded comparison, no accepted policy |
| fairness_report | [planning/fairness-report.v0.1.json](../planning/fairness-report.v0.1.json) | 2880 outputs; normal and fallback ratios, absolute distance and paired degradation |
| fairness_tool | [planning/tools/fairness-screen.mjs](../planning/tools/fairness-screen.mjs) | deterministic replay of bounded placement and spawn selection |
| fairness_rows_1 | [planning/fairness-results/rows-1.json](../planning/fairness-results/rows-1.json) | 1440 scenario records; columns in report |
| fairness_rows_2 | [planning/fairness-results/rows-2.json](../planning/fairness-results/rows-2.json) | 1440 scenario records; columns in report |
| fairness_spawn_attempts | [planning/fairness-results/spawn-attempts.json](../planning/fairness-results/spawn-attempts.json) | 160 groups of alternate spawn eligibility checks |
| fairness_samples | [planning/fairness-results/sample-layouts.json](../planning/fairness-results/sample-layouts.json) | first-seed layouts and resource metrics |

| industrial_flow_fixture | [planning/industrial-flow-fixture.v0.1.json](../planning/industrial-flow-fixture.v0.1.json) | candidate typed production and residue stress inputs |
| industrial_flow_report | [planning/industrial-flow-report.v0.1.json](../planning/industrial-flow-report.v0.1.json) | 30 recipe checks, milestone reachability, 240 historical balances and 36 synthetic chemistry cases |
| industrial_flow_tool | [planning/tools/industrial-flow-screen.mjs](../planning/tools/industrial-flow-screen.mjs) | deterministic recipe audit, historical reconstruction and daily conservation replay |
| industrial_flow_rows_1 | [planning/industrial-flow-results/rows-1.json](../planning/industrial-flow-results/rows-1.json) | 12 chemistry cases and daily ledger traces |
| industrial_flow_rows_2 | [planning/industrial-flow-results/rows-2.json](../planning/industrial-flow-results/rows-2.json) | 12 chemistry cases and daily ledger traces |
| industrial_flow_rows_3 | [planning/industrial-flow-results/rows-3.json](../planning/industrial-flow-results/rows-3.json) | 12 chemistry cases and daily ledger traces |

| starter_throughput_fixture | [planning/starter-throughput-fixture.v0.2.json](../planning/starter-throughput-fixture.v0.2.json) | corrected finite source, recipe output, shared power and worker workload |
| starter_throughput_report | [planning/starter-throughput-report.v0.2.json](../planning/starter-throughput-report.v0.2.json) | 36 corrected scenarios, six passes, direct machine capital and footprint |
| starter_throughput_tool | [planning/tools/starter-throughput-screen-v0.2.mjs](../planning/tools/starter-throughput-screen-v0.2.mjs) | deterministic corrected scheduler replay and powered positive control |
| starter_throughput_rows_1 | [planning/starter-throughput-results/v0.2-rows-1.json](../planning/starter-throughput-results/v0.2-rows-1.json) | 12 corrected scenarios with daily traces |
| starter_throughput_rows_2 | [planning/starter-throughput-results/v0.2-rows-2.json](../planning/starter-throughput-results/v0.2-rows-2.json) | 12 corrected scenarios with daily traces |
| starter_throughput_rows_3 | [planning/starter-throughput-results/v0.2-rows-3.json](../planning/starter-throughput-results/v0.2-rows-3.json) | 12 corrected scenarios with daily traces |
| starter_throughput_bounds | [planning/starter-throughput-bounds.v0.1.json](../planning/starter-throughput-bounds.v0.1.json) | necessary-condition arithmetic; 30 of 36 excluded by fuel or machine-time |
| starter_throughput_bounds_tool | [planning/tools/starter-throughput-bounds.mjs](../planning/tools/starter-throughput-bounds.mjs) | reproduce necessary condition bounds |

| freight_storage_fixture | [planning/freight-storage-fixture.v0.1.json](../planning/freight-storage-fixture.v0.1.json) | candidate typed freight, tank reserve, warehouse and canister sensitivity inputs |
| freight_storage_report | [planning/freight-storage-report.v0.1.json](../planning/freight-storage-report.v0.1.json) | 384 cases, 96 complete, zero under candidate peak workload, paired consolidation comparison |
| freight_storage_tool | [planning/tools/freight-storage-screen.mjs](../planning/tools/freight-storage-screen.mjs) | deterministic replay of freight quantities, costs and compact window traces |
| freight_storage_rows_1 | [planning/freight-storage-results/rows-1.json](../planning/freight-storage-results/rows-1.json) | 96 cases with typed per-window traces |
| freight_storage_rows_2 | [planning/freight-storage-results/rows-2.json](../planning/freight-storage-results/rows-2.json) | 96 cases with typed per-window traces |
| freight_storage_rows_3 | [planning/freight-storage-results/rows-3.json](../planning/freight-storage-results/rows-3.json) | 96 cases with typed per-window traces |
| freight_storage_rows_4 | [planning/freight-storage-results/rows-4.json](../planning/freight-storage-results/rows-4.json) | 96 cases with typed per-window traces |

| regional_infrastructure_fixture | [planning/regional-infrastructure-fixture.v0.1.json](../planning/regional-infrastructure-fixture.v0.1.json) | candidate regional topology, fuel relay and road/recipe sensitivity inputs |
| regional_infrastructure_report | [planning/regional-infrastructure-report.v0.1.json](../planning/regional-infrastructure-report.v0.1.json) | 384 regional cases, 15 recipe vectors, 96 pipe path screens; no accepted topology |
| regional_infrastructure_tool | [planning/tools/regional-infrastructure-screen.mjs](../planning/tools/regional-infrastructure-screen.mjs) | deterministic replay of routes, capital, finite depot stock and window traces |
| regional_infrastructure_cases | [planning/regional-infrastructure-results/cases.json](../planning/regional-infrastructure-results/cases.json) | 384 cases with workload, blocked quantities, depot and infrastructure ledger |
| regional_infrastructure_traces_1 | [planning/regional-infrastructure-results/traces-1.json](../planning/regional-infrastructure-results/traces-1.json) | 96 case-aligned trace groups; columns in report |
| regional_infrastructure_traces_2 | [planning/regional-infrastructure-results/traces-2.json](../planning/regional-infrastructure-results/traces-2.json) | 96 case-aligned trace groups; columns in report |
| regional_infrastructure_traces_3 | [planning/regional-infrastructure-results/traces-3.json](../planning/regional-infrastructure-results/traces-3.json) | 96 case-aligned trace groups; columns in report |
| regional_infrastructure_traces_4 | [planning/regional-infrastructure-results/traces-4.json](../planning/regional-infrastructure-results/traces-4.json) | 96 case-aligned trace groups; columns in report |

## Authority and outstanding gates

v0.25: 384 single-seed regional cases, 272 complete, none within candidate peak workload, 10,752 window traces. Rough relay rescues 40 direct failures with explicit finite depot fuel shuttles. 15 local recipe-vector and 96 fluid path-length screens. No actual terrain, paid installation, finite home fuel, actual pipe flow or integrated stage workload. Six REG and RV proposals not registered. All ten gates remain open.

v0.24: 384 single-seed freight/storage evaluations, 96 complete, none within candidate 1800s peak workload; 10,752 window traces. 48 matched complete seven-day comparisons all reduce driving fuel; 32 increase storage and 29 peak work. Existing solid-only contract preserved; sealed canisters and warehouse capacity options unapproved. Six LSC and six LSV proposals not registered. No actual terrain, paid installation, finite fuel source or integrated v0.23 operating output model. All ten gates remain open.

v0.23: corrected starter throughput screen 36 cases, 6 on-time passes, 1080 daily traces; 30 violate fuel or machine-time necessary bounds. v0.1 rejected and preserved as audit-only due to coal lookup bug. No actual transport, installed capital or player validation. Six THR and six TV proposals are not registered. No selected workload or factory configuration.

v0.22 candidate industrial audit: 30 recipes, 58 item dependency edges, no recipe graph cycles; all eligible catalog entities reachable in Boolean milestone closure. All 240 historical aggregate item balances reconcile. 36 chemistry cases, 8 on-time passes; demand-driven recycling prevents residue blockage but not all time shortages. No full economic cycle proof or runtime tests. Six FLOW and six FLV proposals are not registered requirements/cases. Actual storage, finite supplies, integrated haul/fuel, scheduling and stage access remain open.

v0.21 bounded fairness screen compares 40 original seeds across three policies (2880 outputs). Control/pair/shift both-ratio passes 2/6/12 of 960 each. No acceptable policy; absolute travel caps, full seed coverage, same-outage accessibility and actual terrain remain open. Five FAIR and five FV proposals are not registered requirements or cases. Initial larger run timed out; no partial data used.
1. Explicit director constraints, legal/permission/resource restrictions.
2. Accepted frozen charter/scope/quality/first-playable boundary once they exist.
3. Accepted decisions and resolved interface specifications.
4. Versioned candidate registries and explicit overlays, subject to conflict reconciliation; latest selection is navigation, not automatic approval.
5. Actual evidence is evidence, not authority; historical records preserve traceability.

Never resolve conflict by filename recency. Record affected IDs, source versions, decision authority, candidate alternatives, evidence and downstream migration; block dependent production until accepted. Current docs 58–61 supplement base scope without counting new event IDs as approved base content; existing historical ledger retains old freight cost. Current player-conflict v0.2 corrects starter repair and protected-intent transition; freight economy v0.2 is candidate 128m capital only, M9-005 amendment contingent. No base catalog mutation; old 40m and sustainability fixtures remain historical. Candidate proposals never imply accepted decision. Operating and spatial screens are supplementary arithmetic, not accepted balance. EW-01 through EW-06 remain open; no new sulfur source until D-07/D-08 and catalog changes accepted. Smoothed capacity sizing is not a stage schedule; new staged shared counts screened in abstract lattice v0.20. Earlier sustainability and capital fixtures remain historical/reference as applicable. v0.19 inventory/delivery sensitivity is supplemental; no new registered requirements or verification cases, reserve or warehouse selection. v0.20 geometry and shared solid-haul sensitivity is supplemental; 12/4800 resilience plus candidate fairness, no terrain, fuel, unlock or balance approval.

| Gate | Open blocker |
|---|---|
| PLAN-001 | Charter and governance reconciliation remains proposed; freeze and D-20 precedence unresolved. |
| PLAN-002 | Partial semantic audit: 14 documents reviewed including partial TDD; 157 exact anchored of 170, 13 original unanchored; remaining sources and compound obligations open, source index through v0.11 only. |
| PLAN-003 | Actual comparable original concept art/audio, D-35 evidence and selected visual identity absent. |
| PLAN-004 | Cost and coarse spatial arithmetic plus stage-demand screen and five session protocols exist. Stage peaks exceed smoothed counts; staged shared counts screened in abstract lattice. Actual geography, public path independence, reserve clocks, full maintenance/transport/output/stock flow, residue handling and positive cycles, sulfur alternative, progression pacing and balance remain open. v0.19: 29/216 synthetic stock/delivery scenarios pass; independent per-resource delivery and free storage optimistic; shared transport, stage unlock, actual reserve clock, storage footprint/cost and actual terrain open. v0.20: 3926/4800 resilient, 12/4800 also candidate fairness; full integrated transport, fuel, fluids, terrain and stage access open. |
| PLAN-005 | 44 decision contracts remain unaccepted; actual validation and scope selection outstanding. |
| PLAN-006 | 16 capability contracts, no accepted production evidence or resource inventory/allocation; no external spending/publication. |
| PLAN-007 | 97 specified cases, 531 base assertion statements, 14 variants and supplemental contracts; actual adapters, quantitative gates and independent evidence pending. |
| PLAN-008 | 86 draft work packages; only five representative task templates; full atomic task decomposition, exact dependency/asset file ownership and actual command binding pending. |
| PLAN-009 | Deterministic planning arithmetic and synthetic checks exist; independent five-role fresh-agent review and standalone reproduction not established. |
| PLAN-010 | No approval, no freeze, all game production blocked. |

No external expenditure or publication authorized. No production code. Candidate layouts and demand do not prove supported population, enjoyable gameplay, final world size or validated capacity.

## Deep production planning v0.26

40 supplemental source contracts and 40 verification proposals now bound to 45 existing requirements and 24 existing regression cases. 80 draft slices across 13/86 parent packages. Combined graph 325 nodes, 653 edges, 73 unresolved decomposition barriers. 14/14 mock readiness controls; zero ready tasks. Canonical counts unchanged; no approved scope, actual capability, independent reviewer, runtime command binding or allocation. All ten gates open.

| Registry | Path | Purpose |
|---|---|---|
| deep_contract_bindings | [planning/deep-contract-bindings.v0.1.json](../planning/deep-contract-bindings.v0.1.json) | 40 source-pinned supplemental contracts and 40 proposal IDs; candidate overlay |
| deep_task_packets | [planning/deep-task-packets.v0.1.json](../planning/deep-task-packets.v0.1.json) | 80 unassigned candidate implementation/review slices |
| deep_package_audit | [planning/deep-package-audit.v0.1.json](../planning/deep-package-audit.v0.1.json) | 86 parent packages and reference/graph/write prefix audit |
| deep_execution_graph | [planning/deep-execution-graph.v0.1.json](../planning/deep-execution-graph.v0.1.json) | 325 combined nodes, 653 edges and 14 mock readiness controls |
| deep_execution_tool | [planning/tools/deep-execution-graph.mjs](../planning/tools/deep-execution-graph.mjs) | deterministic planning-only graph and readiness replay |

## Deep foundation planning v0.27 — current graph selection

168 targeted slices across 35/86 parents; 88 new slices across 22 foundation packages M0–M5, 10 candidate logical interfaces. Graph v0.2 supersedes graph v0.1 readiness (review receipt circularity), 510 nodes/1085 edges, 86 residual decomposition barriers, 34/34 mock checks, zero ready. No complete decomposition, real lease, commands, actual reviewer, allocation, engine decision or production approval. Older graph counts above are historical.

| Registry | Path | Purpose |
|---|---|---|
| architecture_task_packets | [planning/architecture-task-packets.v0.2.json](../planning/architecture-task-packets.v0.2.json) | 88 foundation slices across 22 parents; phase-aware decision timing |
| architecture_interfaces | [planning/architecture-interface-contracts.v0.1.json](../planning/architecture-interface-contracts.v0.1.json) | 10 candidate logical interface contracts |
| deep_execution_graph_v2 | [planning/deep-execution-graph.v0.2.json](../planning/deep-execution-graph.v0.2.json) | 510 nodes,1085 edges,34 mock readiness and integration controls; correct lifecycle |
| deep_execution_tool_v2 | [planning/tools/deep-execution-graph-v0.2.mjs](../planning/tools/deep-execution-graph-v0.2.mjs) | candidate graph replay with separate self-tested, reviewed, accepted receipts |

## Deep first-playable planning v0.28 — current graph selection

370 targeted slices across 45/86 parents, 202 new across all 17 M6 parents; 73 bundle-owner pairs cover 335 slots. 30 M6 cases, 22 gameplay/correctness criteria, 81 base definitions and 129 assertions, 4 embedded variants and 5 embedded surfaces mapped. Graph v0.3 expands v0.2: 813 nodes/1782 edges, 86 residual barriers, 34/34 mock checks, zero ready. Earlier graph counts are historical. Actual commands, capacity, interfaces, path leases, asset outputs and independent evidence pending. No scope change, all ten gates open.

| Registry | Path | Purpose |
|---|---|---|
| m6_task_packets | [planning/m6-task-packets.v0.1.json](../planning/m6-task-packets.v0.1.json) | 202 draft M6 feature and asset task slices across 17 packages |
| m6_acceptance_coverage | [planning/m6-acceptance-coverage.v0.1.json](../planning/m6-acceptance-coverage.v0.1.json) | 30 cases, 22 criteria, 335 slots, 81 definitions and 129 assertions |
| deep_execution_graph_v3 | [planning/deep-execution-graph.v0.3.json](../planning/deep-execution-graph.v0.3.json) | 813 nodes, 1782 edges, 34 mock checks, no ready task |
| deep_execution_tool_v3 | [planning/tools/deep-execution-graph-v0.3.mjs](../planning/tools/deep-execution-graph-v0.3.mjs) | deterministic candidate graph replay |
