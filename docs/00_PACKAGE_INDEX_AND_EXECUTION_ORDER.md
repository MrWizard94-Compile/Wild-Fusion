# WILD FUSION

**Current candidate registry selection:** [173 baseline v0.53](173_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.47.md) and [manifest](../planning/current-baseline.v0.53.json). Prior sections historical; awaiting Director `PLAN-010` freeze sign-off.


## Detailed Systems Design Package — Read Me and Execution Order

**Package version:** 0.2  
**Date:** 8 December 2026  
**Status:** Draft for design review; not production-locked  
**Parent baseline:** Master Plan v0.5, Project Charter v0.1, GDD v0.1, TDD v0.1, First Playable Specification v0.1, Production Roadmap v0.1.

## Purpose

This package translates the established game concept into detailed, testable design specifications. It extends rather than replaces the prior documents. The previous first-playable catalog remains the scope authority for the first playable; the larger catalogs below describe the intended growth path and must not be mistaken for immediate implementation scope.

## Included documents

| Document | Purpose | Primary consumers |
|---|---|---|
| `08_RESOURCE_ECONOMY_AND_RECIPE_CATALOG_v0.1.md` | Resource taxonomy, candidate catalog, production graph, recipes, machine families, balance rules | Game design, engineering, economy/content |
| `09_WORLD_GENERATION_AND_ENVIRONMENT_v0.1.md` | Setting, world structure, biomes, deposits, exploration, environmental systems | World design, engineering, art |
| `10_MULTIPLAYER_SOCIETY_AND_CONFLICT_RULES_v0.1.md` | Identity, groups, permissions, trade, territory, conflict, server profiles, abuse prevention | Game design, networking, moderation |
| `11_PLAYER_EXPERIENCE_AND_UX_SPEC_v0.1.md` | Onboarding, interaction, building, machine UI, diagnostics, maps, accessibility | UX, client, design, QA |
| `12_CONTENT_PIPELINE_AND_BALANCE_SPEC_v0.1.md` | Content schemas, art/audio pipeline, localization, balance workflow, data validation | Tools, content, engineering, QA |
| `13_DESIGN_DECISIONS_AND_VALIDATION_MATRIX_v0.2.md` | Decision states, open questions, evidence gates, prototype experiments | Project owner, leads, implementation agents |
| `14_CONSTRUCTION_AND_STRUCTURAL_SYSTEMS_v0.1.md` | Placement, structural integrity, support, blueprints, repair, permissions | Building systems, engineering, multiplayer |
| `15_COMBAT_DAMAGE_EQUIPMENT_AND_RAID_DESIGN_v0.1.md` | Damage, equipment, death/recovery, raids, counterplay | Combat design, networking, moderation |
| `16_VEHICLES_TRANSPORT_AND_INFRASTRUCTURE_v0.1.md` | Cargo, roads, vehicles, routes, rail, pipes, power distribution | Logistics, vehicles, simulation, world |
| `17_ECOLOGY_FAUNA_AND_WORLD_THREATS_v0.1.md` | Habitat, fauna, environmental hazards, industrial signatures | World design, AI, survival, simulation |
| `18_LIVE_OPERATIONS_SECURITY_AND_ADMINISTRATION_v0.1.md` | Server lifecycle, security, telemetry, backups, moderation, admin | Backend, security, operations, support |
| `19_AUDIOVISUAL_FEEDBACK_ACCESSIBILITY_AND_PRESENTATION_v0.1.md` | Visual identity, machine feedback, audio, accessibility, localization | Art, audio, UX, client, QA |
| `20_SYSTEMS_INTEGRATION_AND_IMPLEMENTATION_SEQUENCING_v0.1.md` | Cross-system dependencies, invariants, vertical slices, readiness gates | All disciplines, production, technical leadership |

## Authority and conflict resolution

1. Project Charter controls the product identity, non-goals, and scope governance.
2. First Playable Specification controls what belongs in the first playable.
3. GDD controls player-facing design intent.
4. TDD controls technical architecture intent, subject to proof-of-technology results and approved ADRs.
5. This package provides detailed candidate specifications. It cannot silently override the above.
6. An approved Architecture Decision Record (ADR) or Design Decision Record (DDR) supersedes a draft recommendation only for the decision it explicitly covers.

Where an earlier document leaves a choice open, this package may recommend a testable default. Such defaults are marked **provisional** until validated.

## Execution order

### Gate 1 — Review product/system boundaries

Review the economy, world, society, UX, and content documents together. Resolve contradictions before content implementation. Confirm that the first-playable scope remains limited.

### Gate 2 — Approve a first-pass content schema

Choose stable IDs, fields, validation rules, and versioning. Do not hardcode recipe quantities into machine behavior.

### Gate 3 — Validate the first production chain

Simulate the starting economy in a spreadsheet or deterministic headless test. Confirm that every required item has a source, every progression bottleneck has counterplay, and no recipe creates free net resources.

### Gate 4 — Validate the world-resource relationship

Ensure all essential resources have viable alternate acquisition routes and that no single region creates an unavoidable server monopoly.

### Gate 5 — Validate multiplayer rules with scenarios

Run solo, small-group, offline-owner, new-player, raider, defender, and moderator scenarios. Do not finalize raid timers or loss quantities without testing.

### Gate 6 — Prototype UX workflows

Create wireframes or greybox UI for inventory, construction, machine inspection, power/logistics diagnostics, map, permissions, and trade.

### Gate 7 — Freeze content for the first playable

Only content explicitly listed in the First Playable Specification is authorized for that milestone. New content requires a scope change with documented reason and displaced work.

## Recommended repository structure

```text
/docs
  /product
  /design
    /economy
    /world
    /multiplayer
    /ux
    /content
  /technical
  /production
  /adr
  /ddr
/content
  /definitions
    /items
    /recipes
    /machines
    /technologies
    /biomes
    /structures
  /localization
/tools
  /content-validator
  /balance-simulator
/tests
  /content-validation
  /economy-simulation
```

This is a logical recommendation, not a required directory layout until the repository/toolchain is selected.

## Definition of done for this package

- Each new system has a stated player purpose.
- First-playable scope is separated from future scope.
- Candidate data uses stable IDs and explicit versions.
- Provisional numbers are identified as tunable, not facts.
- Major exploits, edge cases, and failure states are recorded.
- Open decisions have an owner, evidence requirement, and decision gate.

## Additional execution order — systems package v0.2

### Gate 8 — Construction and utility consistency
Review document 14 alongside the first-playable construction flow and utility definitions. Approve stable placement, ownership, permission, transaction, and structural-support models before mature building content is authored.

### Gate 9 — Conflict rules before combat implementation
Review document 15 with document 10. Select server profiles and define what can be attacked, what is protected, what is recoverable, and how offline players are treated before tuning equipment or damage.

### Gate 10 — Transport and cargo invariants
Review document 16 with resource economy and technical architecture. Prove atomic cargo transfer and region handoff before vehicles, autonomous routes, or rail are implemented.

### Gate 11 — Ecology and environmental boundaries
Review document 17 with world generation. Choose a small threat set and hazard set; prove warning, countermeasure, persistence, and dormant-region behavior before expanding fauna content.

### Gate 12 — Live operations and trust model
Review document 18 before public server work. Define server roles, backup/restore objectives, audit access, privacy, update compatibility, and moderation processes.

### Gate 13 — Presentation and accessibility
Review document 19 with UX and asset pipeline. Validate machine-state readability and diagnostic overlays before producing large quantities of final assets.

### Gate 14 — Cross-system integration review
Use document 20 as the integration checklist. No system is implementation-ready solely because its standalone happy path works; persistence, region boundaries, permissions, retry, and abuse cases must be specified.

## Package version 0.2 scope note

Documents 14–20 extend the long-term game design and production architecture. They do not expand the approved first-playable scope. The first playable remains controlled by document 02 and the Project Charter.

## AI autonomy planning extension (draft v0.6)

Read [the autonomy addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.6.md) and documents 21–25 before any production authorization. Execute PLAN-001–PLAN-010 in document 25. Existing scope and evidence gates remain intact; reconcile approval authority explicitly before freezing the complete plan.
- [21_AUTONOMOUS_AI_STUDIO_AND_DECISION_AUTHORITY_v0.1.md](21_AUTONOMOUS_AI_STUDIO_AND_DECISION_AUTHORITY_v0.1.md)
- [22_CREATIVE_DIRECTION_AND_FULL_GAME_SCOPE_v0.1.md](22_CREATIVE_DIRECTION_AND_FULL_GAME_SCOPE_v0.1.md)
- [23_AI_CONTENT_FACTORY_AND_ART_PRODUCTION_v0.1.md](23_AI_CONTENT_FACTORY_AND_ART_PRODUCTION_v0.1.md)
- [24_FULL_RELEASE_QUALITY_AND_AUTONOMOUS_VERIFICATION_v0.1.md](24_FULL_RELEASE_QUALITY_AND_AUTONOMOUS_VERIFICATION_v0.1.md)
- [25_PLANNING_COMPILER_AND_WORK_PACKAGE_REGISTRY_v0.1.md](25_PLANNING_COMPILER_AND_WORK_PACKAGE_REGISTRY_v0.1.md)

## AI-native planning increment v0.7

Read [v0.7 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.7.md), [proposed charter v0.2](01_PROJECT_CHARTER_v0.2.md), [26 governance and conflict ledger](26_GOVERNANCE_RECONCILIATION_AND_CONFLICT_LEDGER_v0.1.md), [27 decision contracts](27_AUTONOMOUS_DECISION_CONTRACTS_v0.1.md) and [machine-readable registry](../planning/decisions.v0.1.json). All remain draft until freeze; no gameplay implementation authorized.

## AI-native planning increment v0.8

Read [v0.8 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.8.md), [28 source inventory](28_SOURCE_INVENTORY_AND_REQUIREMENT_NORMALIZATION_v0.1.md), [29 feature scope](29_FULL_RELEASE_FEATURE_SCOPE_AND_PLAYER_JOURNEY_v0.1.md), [30 balance fixture](30_FIRST_PLAYABLE_BOOTSTRAP_AND_BALANCE_FIXTURE_v0.1.md) and [31 content identity](31_CONTENT_INVENTORY_AND_WORLD_IDENTITY_v0.1.md). The structured source index and candidates in planning/ do not supersede canonical requirements; no freeze or implementation authorization.

## AI-native planning increment v0.9

Read [v0.9 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.9.md), [32 industrial content](32_INDUSTRIAL_CONTENT_AND_RESEARCH_CATALOG_v0.1.md), [33 machine contracts](33_MACHINE_BEHAVIOR_AND_SPATIAL_CONTRACTS_v0.1.md), [34 construction, transport and assets](34_CONSTRUCTION_TRANSPORT_AND_ASSET_BRIEFS_v0.1.md) and the [structured catalog](../planning/industrial-catalog.v0.1.json). M6 fixture remains unchanged; all additions are draft, not implementation authorization.

## AI-native planning increment v0.10

Read [v0.10 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.10.md), [35 world/ecology](35_WORLD_GENERATION_AND_ECOLOGY_CONTRACTS_v0.1.md), [36 player/society](36_PLAYER_SURVIVAL_AND_SOCIETY_CONTRACTS_v0.1.md), [37 UX/presentation](37_UX_CHARACTER_AUDIO_AND_PRESENTATION_CATALOG_v0.1.md), [38 integration ledger](38_CROSS_CATALOG_INTEGRATION_LEDGER_v0.1.md). Structured catalogs under planning/. Draft only.

## AI-native planning increment v0.11

[Addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.11.md), [39 integration](39_INTEGRATION_RESOLUTIONS_AND_CIVILIZATION_PROJECTS_v0.1.md), [40 economy](40_QUANTITY_AWARE_PROGRESSION_MODEL_v0.1.md). Proposed, no runtime acceptance.

[41 quality gates/test families](41_QUALITY_GATES_AND_ACCEPTANCE_TEST_REGISTRY_v0.1.md); structured registry under planning/; PLAN-007 draft only.

## AI-native planning increment v0.12

[42 AI production capability](42_AI_PRODUCTION_CAPABILITY_AND_RESOURCE_CONTRACT_v0.1.md), [43 work-package graph](43_PRODUCTION_WORK_PACKAGE_DEPENDENCY_GRAPH_v0.1.md). Graph is draft, all production blocked pending freeze.

[44 asset ownership](44_ASSET_OWNERSHIP_AND_DELIVERABLE_SLOTS_v0.1.md), [45 requirements pilot](45_REQUIREMENTS_NORMALIZATION_PILOT_v0.1.md), [v0.12 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.12.md). Draft, not a freeze.

## AI-native planning increment v0.13

[46 First-playable requirements and test cases](46_FIRST_PLAYABLE_REQUIREMENTS_AND_TEST_CASES_v0.1.md), structured registries under planning/. No runtime testing or implementation.

[47 Agent task packets and evidence](47_AGENT_TASK_PACKETS_AND_EVIDENCE_CONTRACT_v0.1.md). Five draft templates; no assigned work.

[48 readiness simulation](48_READINESS_AND_DECISION_SIMULATION_v0.1.md), [49 creative benchmarks](49_CREATIVE_TREATMENTS_AND_QUALITY_BENCHMARKS_v0.1.md), [v0.13 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.13.md). No production freeze.

## AI-native planning increment v0.14

[50 M6 reconciliation](50_FIRST_PLAYABLE_INTERFACE_AND_THROUGHPUT_RECONCILIATION_v0.1.md), [51 TDD audit tranche](51_TECHNICAL_REQUIREMENT_NORMALIZATION_TRANCHE_1_v0.1.md). No production authorization.

[52 Extended verification cases](52_EXTENDED_VERIFICATION_CASE_REGISTRY_v0.1.md), [v0.14 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.14.md). No runtime testing.

## AI-native planning increment v0.15

[53 Game-design reconciliation](53_GAME_DESIGN_SEMANTIC_RECONCILIATION_v0.1.md); draft only.

[54 Candidate release scope and catalog assertions](54_RELEASE_SCOPE_AND_CATALOG_ACCEPTANCE_v0.1.md). No scope freeze or runtime evidence.

[55 machine UI/research/repair](55_MACHINE_UI_RESEARCH_AND_REPAIR_RECONCILIATION_v0.1.md), [v0.15 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.15.md). Candidate only.

[56 Milestone acceptance bindings](56_MILESTONE_ACCEPTANCE_BINDINGS_v0.1.md); latest overlays referenced therein.

## AI-native planning increment v0.16

[57 Construction, transport and ecology requirements](57_CONSTRUCTION_TRANSPORT_ECOLOGY_REQUIREMENTS_v0.1.md). Draft.

[58 structural geometry](58_STRUCTURAL_GEOMETRY_AND_SUPPORT_CONTRACT_v0.1.md), [59 dispatch/rail](59_TRANSPORT_DISPATCH_AND_RAIL_CONTRACT_v0.1.md), [60 ecology/events](60_ENVIRONMENTAL_INCIDENT_AND_ECOLOGY_CONTRACT_v0.1.md). Candidate, no implementation.

[61 Finite reserves and resource stress fixture](61_FINITE_RESERVES_AND_RESOURCE_STRESS_FIXTURE_v0.1.md). Arithmetic only, no production authorized.

[62 current candidate baseline](62_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.1.md); [v0.16 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.16.md).

## AI-native planning increment v0.17

[63 Combat and society requirements](63_COMBAT_AND_SOCIETY_REQUIREMENT_NORMALIZATION_v0.1.md). Draft.

[64 equipment/repair](64_DAMAGE_EQUIPMENT_AND_REPAIR_CONTRACT_v0.1.md), [65 claims/contest/recovery](65_CLAIM_CONTEST_AND_DEATH_RECOVERY_CONTRACT_v0.1.md). Proposed only.

[66 freight capital cost](66_FREIGHT_CAPITAL_COST_RECONCILIATION_v0.1.md); candidate arithmetic, not game implementation.

[67 Player and freight milestone reconciliation](67_PLAYER_AND_FREIGHT_MILESTONE_RECONCILIATION_v0.1.md).

[68 Current candidate baseline](68_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.2.md); [v0.17 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.17.md).

## AI-native planning increment v0.18

[69 Economy and world requirements](69_ECONOMY_AND_WORLD_REQUIREMENT_NORMALIZATION_v0.1.md). Draft.

[70 Integrated capital and operating cost stress](70_INTEGRATED_CAPITAL_AND_OPERATING_COST_STRESS_v0.1.md); arithmetic only.

[71 Coarse spatial resource access screen](71_COARSE_SPATIAL_RESOURCE_ACCESS_SCREEN_v0.1.md). Planning-only.

[72 Stage demand and session progression](72_STAGE_DEMAND_AND_PLAYER_SESSION_PROGRESSION_v0.1.md). Candidate, no runtime.

[73 Current candidate baseline](73_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.3.md); [v0.18 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.18.md).

## AI-native planning increment v0.19

[74 Stage inventory and delivery contract](74_STAGE_INVENTORY_AND_DELIVERY_CONTRACT_v0.1.md), [75 current candidate baseline](75_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.4.md), [v0.19 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.19.md). Synthetic arithmetic only, no production authorization.

## AI-native planning increment v0.20

[76 Staged geography and shared haul](76_STAGED_GEOGRAPHY_AND_SHARED_HAUL_v0.1.md), [77 current candidate baseline](77_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.5.md), [v0.20 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.20.md). Synthetic planning only.

## AI-native planning increment v0.21

[78 Fair resource placement and spawn contract](78_FAIR_RESOURCE_PLACEMENT_AND_SPAWN_CONTRACT_v0.1.md), [79 current candidate baseline](79_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.6.md), [v0.21 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.21.md). Synthetic planning only; no accepted fairness policy.

## AI-native planning increment v0.22

[80 Industrial conservation and residue](80_INDUSTRIAL_CONSERVATION_AND_RESIDUE_CONTRACT_v0.1.md), [81 current candidate baseline](81_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.7.md), [v0.22 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.22.md). Synthetic planning evidence only.

## AI-native planning increment v0.23

[82 Starter throughput corrected v0.2](82_STARTER_FACTORY_THROUGHPUT_AND_POWER_CONTRACT_v0.2.md), [83 current candidate baseline](83_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.8.md), [v0.23 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.23.md). Synthetic planning only; original v0.1 rejected.

## AI-native planning increment v0.24

[84 Freight, storage and fluid capacity](84_FREIGHT_STORAGE_AND_FLUID_CAPACITY_CONTRACT_v0.1.md), [85 current candidate baseline](85_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.9.md), [v0.24 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.24.md). Synthetic planning only; no accepted transport or storage policy.

## AI-native planning increment v0.25

[86 Regional infrastructure and distributed production](86_REGIONAL_INFRASTRUCTURE_AND_DISTRIBUTED_PRODUCTION_CONTRACT_v0.1.md), [87 current candidate baseline](87_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.10.md), [v0.25 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.25.md). Synthetic planning only; no accepted regional topology.

## AI-native planning increment v0.26

[88 Deep production planning](88_DEEP_PRODUCTION_PLANNING_AND_CONTRACT_BINDINGS_v0.1.md), [89 combined execution graph](89_COMBINED_EXECUTION_GRAPH_AND_FAIL_CLOSED_READINESS_v0.1.md), [90 current candidate baseline](90_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.11.md), [v0.26 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.26.md). Candidate overlay only, zero ready tasks.

## Deep planning v0.27

[91 Foundation decomposition](91_ARCHITECTURE_PROOF_AND_FOUNDATION_TASK_DECOMPOSITION_v0.1.md) · [92 Evidence lifecycle](92_EVIDENCE_LIFECYCLE_AND_PHASED_DECISION_READINESS_v0.1.md) · [93 Candidate baseline](93_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.12.md). Graph v0.2 replaces v0.1 readiness; no freeze.

## Deep planning v0.28

[94 M6 decomposition](94_FIRST_PLAYABLE_DEEP_DECOMPOSITION_AND_ACCEPTANCE_MATRIX_v0.1.md) · [95 M6 graph and handoff](95_M6_EXECUTION_GRAPH_AND_CROSS_SYSTEM_HANDOFF_v0.1.md) · [96 Candidate baseline](96_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.13.md). Graph v0.3 supersedes v0.2 inventory; no freeze.


## v0.29 candidate extension

[v0.29 baseline](98_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.14.md) · [M7 industrial expansion](97_M7_INDUSTRIAL_EXPANSION_DEEP_PLANNING_v0.1.md). Candidate only; prior authority and gate blockers remain.


## v0.30 candidate extension

[v0.30 baseline](101_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.15.md) · [M8 deep planning](99_M8_SOCIETY_TRADE_CONFLICT_DEEP_PLANNING_v0.1.md) · [Transaction ordering](100_M8_TRANSACTION_ORDER_AND_FAILURE_BOUNDARIES_v0.1.md). No freeze.


## v0.31 candidate extension

[v0.31 baseline](104_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.16.md) · [M9 deep planning](102_M9_INFRASTRUCTURE_AUTOMATION_CIVILIZATION_DEEP_PLANNING_v0.1.md) · [Rail screen](103_M9_RAIL_RESERVATION_AND_SPEED_ADMISSION_SCREEN_v0.1.md). No freeze.


## v0.32 candidate extension

[v0.32 baseline](107_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.17.md) · [M10 deep planning](105_M10_CLOSED_BETA_OPERATIONS_PERFORMANCE_AND_POLISH_DEEP_PLANNING_v0.1.md) · [Measurement protocol](106_M10_MEASUREMENT_EVIDENCE_AND_ANTI_SHORTCUT_PROTOCOL_v0.1.md). No freeze.


## v0.33 candidate extension

[v0.33 baseline](110_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.18.md) · [M11 deep planning](108_M11_PRIVATE_RELEASE_CANDIDATE_AND_QUALITY_REHEARSAL_v0.1.md) · [Release evidence chain](109_M11_RELEASE_EVIDENCE_CHAIN_AND_FALSE_ACCEPTANCE_SCREEN_v0.1.md). No freeze.


## v0.34 candidate extension

[v0.34 baseline](113_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.19.md) · [Final acceptance and operations](111_FINAL_ACCEPTANCE_PUBLICATION_LIVE_OPERATIONS_AND_DEFERRED_EXTENSIBILITY_v0.1.md) · [Full graph structural audit](112_FULL_GRAPH_STRUCTURAL_COVERAGE_AND_CLOSURE_BOUNDARY_v0.1.md). No freeze.


## v0.35 candidate extension

[Current baseline](115_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.20.md) · [Obligation reference audit](114_OBLIGATION_REFERENCE_AUDIT_AND_RESIDUAL_CLOSURE_PROTOCOL_v0.1.md). No freeze.

## v0.36 refreshed candidate manifest / v0.45 planning increment

[Current baseline](134_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.30.md) · [v0.45 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.45.md). Candidate only; no freeze.

## v0.46 — M6 bounded applicability

[Current candidate baseline v0.37](136_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.31.md). 349 candidate classifications; 508 links remain unclassified. No freeze.

## v0.47 — M7 bounded applicability

[Current candidate baseline v0.38](138_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.32.md). 127 M7 candidate classifications; 381 remaining unclassified, twelve M7 inspector ownership/lease gaps remain open. No freeze.

## v0.48 — M8/M9 bounded applicability

[Current candidate baseline v0.39](140_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.33.md). 189 M8/M9 candidate classifications; 192 remaining unclassified. No freeze.

## Prefreeze closure candidate v0.40

[Current candidate baseline v0.40](141_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.34.md). All 192 remaining family links classified; lossless 211-output projection, candidate adjudications and bounded capability probes recorded. All ten PLAN gates remain open; no freeze.

## Prefreeze closure candidate v0.48

[Current candidate baseline](160_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.45.md) · [Remaining parent contracts](153_REMAINING_PARENT_COMPLETION_CONTRACTS_v0.1.md). 86/86 candidate parent contracts consolidated; all 86 residuals and ten PLAN gates remain open.

## Prefreeze closure candidate v0.49

[Current candidate baseline](160_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.45.md) · [Decision routing and inspector alignment](155_LEGACY_DECISION_ROUTING_AND_M9_INSPECTOR_ALIGNMENT_v0.1.md). 487 legacy pairs phase-classified; 284 same-phase references pending explicit adjudication; all ten gates open.

## Prefreeze closure candidate v0.50

[Current candidate baseline](160_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.45.md) · [Same-phase adjudication and staged readiness](157_SAME_PHASE_DECISION_ADJUDICATION_AND_STAGED_READINESS_v0.1.md). All 284 same-phase references candidate-adjudicated; 117 staging conflicts modeled, detailed graph integration pending; all ten gates open.

## Prefreeze closure candidate v0.51

[Current candidate baseline](160_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.45.md) · [Detailed staging and decision envelopes](159_DETAILED_DECISION_STAGING_AND_EXECUTION_CONTRACTS_v0.1.md). Detailed candidate graph 4,163 nodes; 44 decision envelopes normalized; all ten gates open.

## Repair revision v0.52

[Current candidate baseline](162_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.46.md) · [Termination audit](161_PLANNING_TERMINATION_AUDIT_AND_BOUNDED_FREEZE_CAMPAIGN_v0.1.md). Phase route validator syntax repaired; twenty-tool structural suite passes 20/20 standalone (single environment). All ten gates open.

## Prefreeze closure baseline v0.53 (`PLAN-001`–`PLAN-010`)

[Baseline v0.53](173_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.47.md) · [PLAN-010 freeze packet](172_PLAN_010_CONSOLIDATED_FREEZE_PACKET_AND_HANDOFF_v1.0.md) · [`163 PLAN-001`](163_PLAN_001_GOVERNANCE_RECONCILIATION_AND_TIMING_AMENDMENTS_v1.0.md) · [`164 PLAN-002`](164_PLAN_002_NORMATIVE_SOURCE_AUDIT_AND_APPLICABILITY_ADOPTION_v1.0.md) · [`165 PLAN-003`](165_PLAN_003_CREATIVE_IDENTITY_AND_D35_DECISION_RECORD_v1.0.md) · [`166 PLAN-004`](166_PLAN_004_RELEASE_SCOPE_LOCALIZATION_AND_ECONOMY_RULES_v1.0.md) · [`167 PLAN-006`](167_PLAN_006_CAPABILITY_PROBES_AND_D42_DECISION_RECORD_v1.0.md) · [`168 PLAN-005`](168_PLAN_005_DECISION_CONTRACTS_AND_D44_DECISION_RECORD_v1.0.md) · [`169 PLAN-007`](169_PLAN_007_VERIFICATION_REGISTRY_AND_CASE_CONTRACTS_v1.0.md) · [`170 PLAN-008`](170_PLAN_008_EXECUTABLE_DAG_AND_M0_M1_ENTRY_v1.0.md) · [`171 PLAN-009`](171_PLAN_009_FRESH_AGENT_AUTONOMY_TRIALS_v1.0.md). Gates `PLAN-001`–`PLAN-009` accepted (`PLAN-006` phase-bounded); `PLAN-010` ready for Director freeze sign-off (`freeze.accepted: false`).
