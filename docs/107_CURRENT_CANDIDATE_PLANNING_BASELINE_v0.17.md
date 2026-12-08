# Wild Fusion — Current candidate planning baseline v0.17 (v0.32)

**Status:** Candidate navigation only. [Pinned manifest](../planning/current-baseline.v0.32.json). [Prior baseline v0.31](104_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.16.md). All previous authority rules, blockers and scope exclusions remain unless explicitly revised. No production freeze.

## M10 deep planning extension

[105 Closed beta, operations, performance and polish](105_M10_CLOSED_BETA_OPERATIONS_PERFORMANCE_AND_POLISH_DEEP_PLANNING_v0.1.md) · [106 Measurement evidence and anti-shortcut protocol](106_M10_MEASUREMENT_EVIDENCE_AND_ANTI_SHORTCUT_PROTOCOL_v0.1.md) · [v0.32 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.32.md).

| Registry | Purpose |
|---|---|
| [m10_task_packets](../planning/m10-task-packets.v0.1.json) | 64 candidate M10 work/review slices |
| [m10_acceptance_coverage](../planning/m10-acceptance-coverage.v0.1.json) | 5 cases, 3 definitions, 3 assertions and 8 exact asset slots |
| [m10_graph_overlay](../planning/m10-graph-overlay.v0.1.json) | v0.3 plus M7–M10: 1752 nodes, 3940 edges, 86 residual barriers |
| [m10_graph_replay](../planning/tools/m10-graph-overlay.mjs) | planning-only deterministic reconstruction; standalone Node not run |
| [m10_evidence_evaluator_screen](../planning/m10-evidence-evaluator-screen.v0.1.json) | 23 synthetic evidence evaluator fixtures, five injected bad evaluator policies; no benchmark evidence |
| [m10_evidence_evaluator_replay](../planning/tools/m10-evidence-evaluator-screen.mjs) | synthetic evaluator replay; standalone Node not run |

Graph v0.3 plus M7–M10 overlays: 996 targeted slices, 78/86 parents targeted, 498 integration controls, 86 unresolved residual barriers, 1752 nodes/3940 edges. Acyclic, no duplicate nodes/edges or orphan dependencies; deterministic double construction. Zero ready work. M10 adds 64 slices across six parents; 5 cases, 3 definitions, 3 assertions, 2 bundles and 8 exact UI slots. M10 closed beta, not final release or new art scope. Prior 34 mock checks inherited, not rerun. No M10 runtime or human evidence.

Synthetic evaluator: 15 performance and 8 soak fixtures, 23 expected verdicts matched, five injected bad evaluator policies detected. Initial suite double-executed, then known crash + missing trace tested separately after moving counter checks before trace validation. Full revised standalone Node replay and independent review pending. No actual measured hardware, 600s run, 24h soak, installation, security or quality proof. All thresholds remain candidates. Actual instruments, headroom and steady-state policy unselected.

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

Full blockers retained in pinned manifest. No production, spending or release authorization. Next tranche M11 final release candidate and full progression, accessibility, quality and regression rehearsal; 1.0, M12 and remaining parent packages followed by residual decomposition, semantic and authority closure.
