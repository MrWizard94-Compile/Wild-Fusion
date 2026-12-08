# Wild Fusion — Production work-package dependency graph and task contract
**Status:** Candidate PLAN-008 graph; not executable/frozen. [Structured registry](../planning/work-packages.v0.1.json). Sources 06, 20, 21, 25, 29–41.

## Precondition and architecture
No game implementation until PLAN-010 accepts the complete planning baseline and resource/decision authority. WP-000 explicitly blocks every production path. Work packages are logical task groups, not schedule estimates, agent count or actual engine paths. M1–M5 are bounded proofs and architecture decisions; M6 first playable, M7 world/industry, M8 society, M9 content complete, M10 beta, M11 private release candidate, separate 1.0 completion and optional externally authorized publication/M12. Feature dependencies from 29 preserved; F-033 additionally depends on scheduled transport F-031 for the freight project. Every phase has a milestone gate, not a calendar date.

## Task packet
On assignment resolve accepted HEAD, dependency output hashes, exact requirement and source-line refs, applicable decisions, feature/content IDs, assets, schema/interface versions, scope, allowed write paths, tests and commands, evidence format and actual resource allocation. Package output/acceptance strings in registry are candidate summaries; expand into exact executable case packets before freeze. Test families with later requirements are NOT full prerequisites for early PoT; run phase-appropriate cases and register full integrated proof at the relevant gate. An unresolved packet, missing tool, unaccepted dependency, unallocated resource limit or ambiguity is not ready. Future engine paths are symbolic; bind paths after architecture lock under accepted schema.

## Scheduling and integration
Readiness = freeze accepted AND all dependencies accepted AND capabilities verified AND allocations granted AND no conflicting leases AND all required external permissions. Stable priority: milestone gate, unblock count, severity, lexical ID; independent tasks may run concurrently only with disjoint actual write sets or serialized lease. Keep code/art/audio/UX in parallel by milestone; shared interface changes require reviewed integration lease. Before starting and merging, check accepted HEAD, dependencies and write set; if stale rehydrate, rebase or quarantine without rewriting history. Never create a third branch or leave PR pending under proposed governance. Reviewer checks actual artifacts and reruns critical cases in distinct invocation; self-review cannot substitute. Integrate and publish with compare-and-swap; verify remote HEAD, run applicable cross-system regressions; acceptance records exact commit and hashes. Reject/rollback via reviewed revert/isolated artifacts, not force push. No package opens solely because a document exists.

## Work packages
| ID | Milestone | Role | Output focus | Dependencies |
|---|---|---|---|---|
| WP-000 | M0 | producer | Activate frozen production baseline | PLAN-010 external prerequisite |
| WP-101 | M1 | engineer | Pinned build toolchain and workspace | WP-000 |
| WP-102 | M1 | engineer | Engine world and headless runtime comparison | WP-101 |
| WP-103 | M1 | art | Asset source/export/import PoT | WP-101 |
| WP-104 | M1 | qa | Common test and evidence harness PoT | WP-101 |
| G-M1 | M1 | producer | Toolchain PoT gate | WP-102, WP-103, WP-104 |
| WP-201 | M2 | network | Authoritative networking PoT | G-M1 |
| WP-202 | M2 | engineer | Identity, authority and command protocol | G-M1 |
| G-M2 | M2 | producer | Authoritative multiplayer PoT gate | WP-201, WP-202 |
| WP-301 | M3 | engineer | Content schemas and item transaction PoT | G-M2 |
| WP-302 | M3 | engineer | Batch machine and compact belt PoT | WP-301 |
| WP-303 | M3 | engineer | Electrical allocation PoT | WP-301 |
| G-M3 | M3 | producer | Industrial PoT gate | WP-302, WP-303 |
| WP-401 | M4 | engineer | World/region and terrain PoT | G-M3 |
| WP-402 | M4 | security | Durable persistence and crash PoT | G-M3 |
| WP-403 | M4 | engineer | Dormant region and handoff PoT | WP-401, WP-402 |
| G-M4 | M4 | producer | World and persistence PoT gate | WP-403 |
| WP-501 | M5 | perf | Representative performance comparison | G-M4 |
| WP-502 | M5 | design | Architecture and interface lock | WP-501 |
| WP-503 | M5 | art | Reference visual vertical slice | WP-502, WP-103 |
| WP-504 | M5 | ux | Vertical slice interaction and audio | WP-502, WP-103 |
| G-M5 | M5 | producer | Architecture and vertical slice gate | WP-503, WP-504 |
| WP-F-001 | M6 | engineer | Character movement and interaction | G-M5 |
| WP-F-002 | M6 | engineer | Health, stamina and recovery | G-M5, WP-F-001 |
| WP-F-003 | M6 | engineer | Gathering and deposits | G-M5, WP-F-001 |
| WP-F-004 | M6 | engineer | Inventory, crafting and storage | G-M5, WP-F-003 |
| WP-F-005 | M6 | engineer | Starter construction | G-M5, WP-F-004 |
| WP-F-006 | M6 | engineer | Extraction and thermal processing | G-M5, WP-F-004, WP-F-005 |
| WP-F-007 | M6 | engineer | Assembly and starter automation | G-M5, WP-F-006, WP-F-008 |
| WP-F-008 | M6 | engineer | Starter electrical network | G-M5, WP-F-005 |
| WP-F-009 | M6 | ux | Machine and logistics diagnostics | G-M5, WP-F-006, WP-F-008 |
| WP-F-010 | M6 | engineer | Starter world and exploration | G-M5, WP-F-003 |
| WP-F-011 | M6 | network | Authoritative multiplayer and persistence | G-M5, WP-F-004, WP-F-005 |
| WP-F-012 | M6 | network | Starter ownership and controlled conflict | G-M5, WP-F-011 |
| WP-F-013 | M6 | ux | Onboarding and accessibility baseline | G-M5, WP-F-001, WP-F-009 |
| WP-F-014 | M7 | engineer | Advanced construction kit | G-M6, WP-F-005, WP-F-011 |
| WP-F-015 | M7 | engineer | Industrial research and specialization | G-M6, WP-F-007, WP-F-010 |
| WP-F-016 | M7 | engineer | Materials and specialized manufacturing | G-M6, WP-F-007, WP-F-015 |
| WP-F-017 | M7 | engineer | Advanced item logistics | G-M6, WP-F-007, WP-F-009 |
| WP-F-018 | M7 | engineer | Advanced power | G-M6, WP-F-008, WP-F-016 |
| WP-F-019 | M7 | engineer | Fluid and chemical processing | G-M6, WP-F-016, WP-F-018 |
| WP-F-020 | M7 | engineer | Multi-biome world | G-M6, WP-F-010, WP-F-011 |
| WP-F-021 | M7 | engineer | Surveying and ruins | G-M6, WP-F-015, WP-F-020 |
| WP-F-022 | M7 | engineer | Fauna and local ecology | G-M6, WP-F-020, WP-F-011 |
| WP-F-023 | M7 | engineer | Weather and industrial hazards | G-M6, WP-F-019, WP-F-020, WP-F-022 |
| WP-F-024 | M7 | network | Road freight and cargo | G-M6, WP-F-014, WP-F-016, WP-F-020 |
| WP-F-025 | M8 | network | Group organization and claims | G-M7, WP-F-011, WP-F-014 |
| WP-F-026 | M8 | network | Trade and bilateral contracts | G-M7, WP-F-025, WP-F-024 |
| WP-F-027 | M8 | network | Combat and equipment | G-M7, WP-F-012, WP-F-016, WP-F-022 |
| WP-F-028 | M8 | network | Server profiles and raids | G-M7, WP-F-025, WP-F-027 |
| WP-F-029 | M8 | security | Social recovery and moderation | G-M7, WP-F-025, WP-F-028 |
| WP-F-030 | M9 | network | Rail freight | G-M8, WP-F-024, WP-F-017, WP-F-025 |
| WP-F-031 | M9 | network | Scheduled transport routes | G-M8, WP-F-024, WP-F-017 |
| WP-F-032 | M9 | engineer | Advanced industrial controls | G-M8, WP-F-017, WP-F-018, WP-F-019 |
| WP-F-033 | M9 | engineer | Civilization projects and endgame | G-M8, WP-F-015, WP-F-018, WP-F-026, WP-F-030, WP-F-032, WP-F-031 |
| WP-F-034 | M9 | ux | Complete UX and presentation | G-M8, WP-F-013, WP-F-033 |
| WP-F-035 | M10 | release | Server lifecycle and distribution | G-M9, WP-F-011, WP-F-029, WP-F-034 |
| WP-F-036 | M11/1.0 | release | Full 1.0 quality and release readiness | G-M10, WP-F-033, WP-F-034, WP-F-035 |
| WP-M6-ART | M6 | art | M6 scoped art and animation production | G-M5 |
| WP-M6-AUDIO | M6 | audio | M6 scoped audio production | G-M5 |
| WP-M6-UX | M6 | ux | M6 scoped UX and localization | G-M5 |
| G-M6 | M6 | producer | M6 integrated milestone gate | WP-F-001, WP-F-002, WP-F-003, WP-F-004, WP-F-005, WP-F-006, WP-F-007, WP-F-008, WP-F-009, WP-F-010, WP-F-011, WP-F-012, WP-F-013, WP-M6-ART, WP-M6-AUDIO, WP-M6-UX |
| WP-M7-ART | M7 | art | M7 scoped art and animation production | G-M6 |
| WP-M7-AUDIO | M7 | audio | M7 scoped audio production | G-M6 |
| WP-M7-UX | M7 | ux | M7 scoped UX and localization | G-M6 |
| G-M7 | M7 | producer | M7 integrated milestone gate | WP-F-014, WP-F-015, WP-F-016, WP-F-017, WP-F-018, WP-F-019, WP-F-020, WP-F-021, WP-F-022, WP-F-023, WP-F-024, WP-M7-ART, WP-M7-AUDIO, WP-M7-UX |
| WP-M8-ART | M8 | art | M8 scoped art and animation production | G-M7 |
| WP-M8-AUDIO | M8 | audio | M8 scoped audio production | G-M7 |
| WP-M8-UX | M8 | ux | M8 scoped UX and localization | G-M7 |
| G-M8 | M8 | producer | M8 integrated milestone gate | WP-F-025, WP-F-026, WP-F-027, WP-F-028, WP-F-029, WP-M8-ART, WP-M8-AUDIO, WP-M8-UX |
| WP-M9-ART | M9 | art | M9 scoped art and animation production | G-M8 |
| WP-M9-AUDIO | M9 | audio | M9 scoped audio production | G-M8 |
| WP-M9-UX | M9 | ux | M9 scoped UX and localization | G-M8 |
| G-M9 | M9 | producer | M9 integrated milestone gate | WP-F-030, WP-F-031, WP-F-032, WP-F-033, WP-F-034, WP-M9-ART, WP-M9-AUDIO, WP-M9-UX |
| WP-M10-UX | M10 | ux | Server browser, setup and operations UI | G-M9 |
| WP-1002 | M10 | security | Admin, audit, privacy and abuse validation | WP-F-035 |
| WP-1003 | M10 | perf | Population, soak and hardware envelope | WP-F-035 |
| WP-1004 | M10 | release | Install, update, restore and rollback | WP-F-035 |
| G-M10 | M10 | producer | Closed beta gate | WP-1002, WP-1003, WP-1004, WP-M10-UX |
| WP-1101 | M11 | qa | Full progression, accessibility and regression rehearsal | G-M10 |
| WP-1102 | M11 | release | Private release candidate package | G-M10, WP-1101 |
| G-M11 | M11 | producer | Release candidate gate | WP-1102, WP-F-036 |
| G-1.0 | 1.0 | producer | Full 1.0 completion gate | G-M11 |
| WP-PUBLISH | 1.0 | release | Externally authorized publication | G-1.0 |
| WP-M12 | M12 | release | Live support readiness and maintenance loop | WP-PUBLISH |
| WP-POST-MODS | POST-1.0 | security | Post-launch modding decision, not launch scope | G-1.0 |

## Graph validation and remaining work
86 draft nodes, all 36 launch features represented, 38 test families assigned to production and 3 planning-only families (T-PLAN-AUTONOMY, T-CAPABILITY, T-CREATIVE), 44 decision IDs linked within production; remaining planning decisions none. Graph references checked and acyclic; no actual scheduling, game build or independent audit. PLAN-002 complete semantic source disposition, D-35 visual concept decision, PLAN-006 actual capacity, PLAN-007 exact cases/thresholds, detailed asset/task decomposition and PLAN-009 dry-run remain blocking. No post-launch feature implied accepted. WP-POST-MODS is explicit deferred placeholder; other deferred families have no implementation package until separate scope authorization.
