# Wild Fusion — Current candidate planning baseline v0.16 (v0.31)

**Status:** Candidate navigation only. [Pinned manifest](../planning/current-baseline.v0.31.json). [Prior baseline v0.30](101_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.15.md). All previous authority rules, blockers and scope exclusions remain unless explicitly revised. No production freeze.

## M9 deep planning extension

[102 Infrastructure, automation and civilization](102_M9_INFRASTRUCTURE_AUTOMATION_CIVILIZATION_DEEP_PLANNING_v0.1.md) · [103 Abstract rail reservation and speed admission](103_M9_RAIL_RESERVATION_AND_SPEED_ADMISSION_SCREEN_v0.1.md) · [v0.31 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.31.md).

| Registry | Purpose |
|---|---|
| [m9_task_packets](../planning/m9-task-packets.v0.1.json) | 92 candidate M9 work/review slices |
| [m9_acceptance_coverage](../planning/m9-acceptance-coverage.v0.1.json) | 13 cases, 22 definitions, 39 assertions, 102 exact asset slots and two embedded variants |
| [m9_graph_overlay](../planning/m9-graph-overlay.v0.1.json) | v0.3 plus M7/M8/M9: 1656 nodes, 3722 edges, 86 residual barriers |
| [m9_graph_replay](../planning/tools/m9-graph-overlay.mjs) | planning-only deterministic reconstruction; standalone Node not run |
| [m9_rail_safety_screen](../planning/m9-rail-safety-screen.v0.1.json) | 210 abstract speed cases and 5040 serial event permutations per model; not runtime evidence |
| [m9_rail_safety_replay](../planning/tools/m9-rail-safety-screen.mjs) | synthetic rail screen replay, standalone Node not run |

Graph v0.3 plus M7/M8/M9 overlays: 932 targeted slices, 72/86 parents targeted, 466 integration controls, 86 unresolved residual barriers, 1656 nodes/3722 edges. Acyclic, no duplicate nodes/edges or orphan dependencies; deterministic double construction. Zero ready work. M9 adds 92 slices across nine parents; 13 cases, 22 definitions, 39 assertions, 18 bundles, 102 exact slots and two embedded inspector variants. Original M9-005 40m and conditional D-26/D-36 128m fixture retained without selection. Prior 34 mock checks inherited, not rerun. No M9 runtime or human evidence.

Synthetic rail screen: 210 speed-admission cases, 83 uncapped requests violate comparator, zero admitted violation. 5040 serial event permutations per model; baseline 756 entry orders, 364 tail-clear orders, zero invariant violation. Injected reservation overwrite 266, occupied release 364, restart reservation loss 254 invalid orders. This is not real concurrency, geometry, persistence, deadlock liveness or physical simulation. Standalone Node and independent review pending.

## Gates

- PLAN-001: Open.
- PLAN-002: Open.
- PLAN-003: Open.
- PLAN-004: Open.
- PLAN-005: Open.
- PLAN-006: Open.
- PLAN-007: Open.
- PLAN-008: Open.
- PLAN-009: Open.
- PLAN-010: Open.

Full blockers retained in pinned manifest. No production, spending or release authorization. Next tranche: M10 optimization and polish; release and live operations and all residual decomposition/authority/verification closure remain mandatory.
