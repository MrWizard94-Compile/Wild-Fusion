# Current candidate planning baseline — v0.52

Status: proposed prefreeze planning only. All ten PLAN gates open. No freeze, production, external spending or public release authorized.

[Machine-readable manifest](../planning/current-baseline.v0.52.json), pinned to 64b4c25cc4edac0a99adbc3df4280aecfe8ad2e0. 553 references / 550 unique paths, all re-verified against that immutable tree. [Prior baseline](160_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.45.md) · [Termination audit](161_PLANNING_TERMINATION_AUDIT_AND_BOUNDED_FREEZE_CAMPAIGN_v0.1.md).

## Repair-only revision

This revision repairs one failed required check, as permitted by [doc 161](161_PLANNING_TERMINATION_AUDIT_AND_BOUNDED_FREEZE_CAMPAIGN_v0.1.md) §4 ("repair failed required checks only"). It adds no registry, tool, schema, requirement, scope, decision or gate change.

- **Defect:** [`validate-prefreeze-phase-routes.mjs`](../planning/tools/validate-prefreeze-phase-routes.mjs) line 34 contained eleven literal `\n` sequences in place of line breaks. Node rejected the module with `SyntaxError: Invalid or unexpected token`. The defect was present from its introduction in `9d346eb`; manifests v0.42–v0.51 pin that unparseable blob (`db2c025…`).
- **Impact:** every structural runner that includes the validator (v0.4 through v0.13) failed when executed standalone. The [v0.42 audit receipt](143_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.36.md) reported zero errors and 12/12 faults from connector core execution and explicitly disclaimed clean-checkout Node execution; that result could not be reproduced from the committed file.
- **Repair:** `64b4c25` replaces the escaped sequences with real line breaks; no logic changed. Repaired blob `d9e088a…` is pinned here.

## Standalone evidence (single environment)

Node v22.23.5, tree `64b4c25`:

| Check | Result |
|---|---|
| Phase route validator | zero errors, repeat identical, 12/12 injected faults detected |
| [Twenty-tool runner v0.13](../planning/tools/run-prefreeze-structural-suite.v0.13.mjs) | `candidate_structural_suite_pass`, 20/20 |
| Other planning tools | 62/62 pass |
| Planning JSON parse | 277/277 |
| Local Markdown links | 0 broken |

This is one agent's execution in one environment. It is not an independent reviewer, an immutable clean-snapshot receipt or PLAN-008 acceptance.

## Unchanged boundaries

Post-v0.51 decision procedure, evidence, snapshot and lease additions (`e51792d`–`c739cbe`) remain unpinned suspended candidates per doc 161 §6. All 86 residual barriers, all 44 decisions (zero adopted) and all ten PLAN gates remain open. Next action is unchanged: doc 161 batch T1 (PLAN-001, then PLAN-002).
