# Wild Fusion — PLAN-005 Adopted Decision Contracts & `D-44` Decision Record (v1.0)

**Gate:** `PLAN-005` (`PF-05-A` / `PF-05-B`)  
**Status:** Candidate package awaiting `PF-05-B` audit & `PF-06-B` / `PF-05-B` reviewer bindings (tracked in [`planning/adopted-decision-contracts.v1.0.json`](../planning/adopted-decision-contracts.v1.0.json); `freeze_authorized: false`)  
**Verification Tools:** [`planning/tools/validate-adopted-decision-contracts.mjs`](../planning/tools/validate-adopted-decision-contracts.mjs), [`planning/tools/evaluate-d44-plan-formats.mjs`](../planning/tools/evaluate-d44-plan-formats.mjs)

---

## 1. Unified Decision Contract Closure (`44` Decisions, `0` Compiler Drift)

[`planning/tools/validate-adopted-decision-contracts.mjs`](../planning/tools/validate-adopted-decision-contracts.mjs) programmatically consumes [`compile-unified-decision-procedures.mjs`](../planning/tools/compile-unified-decision-procedures.mjs) and [`compile-unified-decision-routes.mjs`](../planning/tools/compile-unified-decision-routes.mjs) to preserve all source invariants across `44` decisions (`D-01`–`D-44`) with zero drift while closing every contract field required before `PLAN-010`:

- **Inventory & Metric Parity:** `44` decisions, `119` option families (`concrete_inventory` closed per decision with shared workload & non-substitution rules), `115` hard-gate predicates (`clause`, `oracle`, and executable `pass_condition` closed), `139` weighted criteria (weights sum to `100` per decision; `measurement_unit`, `target`, and `0`–`5` `score_anchors` closed on `139/139`), and `1,320` work/review packet routes (`0` unbound routes).
- **Resource & Dependency Bindings:** All `44` decisions bind `D-42` resource/spend ceilings (`$0` external spend absent Class `X` authority, retry ceiling `3`, explicit `PA-03` workstation flags) and enforce the cross-decision prerequisite link `D-12 -> D-23`.

| Phase Class | Count | Contract Status | Value Disposition |
|---|---:|---|---|
| `prefreeze_value_and_contract` (`D-35`, `D-36`, `D-42`, `D-43`, `D-44`) | `5` | `contract_accepted: true` | Bound to empirical `evaluateVerifiedDecision` SHA-256 bundles (`value_accepted: true` upon independent reviewer bind) |
| `postfreeze_value_with_prefreeze_contract` (`M2`–`M10` choices) | `37` | `contract_accepted: true` | **`value_accepted: false`** (`selected_value: null`) — awaiting empirical `M2`–`M10` gate proofs |
| `deferred_value_no_base_launch_dependency` (`D-16`, `POST-1.0`) | `1` | `contract_accepted: true` | **`value_accepted: false`** — post-1.0 modding deferred |
| `external_authority_at_declared_gate` (`D-39`, Class `X`, `M11`) | `1` | `contract_accepted: true` | **`value_accepted: false`** — explicitly blocked without external Director Class `X` authorization |

---

## 2. `D-44` Plan Format Benchmark & Verification (`JSON_MD`)

[`planning/tools/evaluate-d44-plan-formats.mjs`](../planning/tools/evaluate-d44-plan-formats.mjs) benchmarks **`JSON_MD`**, **`PORTABLE_ALT`** (`node:sqlite` + NDJSON roundtrip), and **`MD_ONLY`** (Markdown prose extraction) across the live `86`-parent work-package DAG and `173` adopted requirements (`format-benchmark.v1.0.json`), evaluated against canonical `D-44` weights (`C01` Traceability `45%`, `C02` Portability `30%`, `C03` Simplicity `25%`) and stored with full `evaluateVerifiedDecision` replay objects (`--check-only` preserves the bound `reviewer` and replays without recomputation):

- **`JSON_MD` Recommended (`score: 100`, `risk: 1`, `cost: 0`, default `true`):** Passes `H01`–`H03`, maintains native Git line-diff reviewability, executes full roundtrip validation cleanly (`validateJsonMd` enforces real acyclicity via Kahn's topological sort and self-edge rejection), and detects `11/11` negative mutation fixtures (including `self_dependency_rejected` and `cyclic_dependency_graph_rejected`) without rewriting any of the `63` existing planning validators.
- **`PORTABLE_ALT` (`score: 69`, `risk: 2`, `cost: 4`):** Passes functional roundtrip via binary SQLite/NDJSON, but incurs high migration cost across `63` validators and degrades Git text-diff ergonomics.
- **`MD_ONLY` (`excluded` at `H01`/`H02`):** Fails strict typed schema roundtrip (`source_anchors` metadata/hash loss) and deterministic automated readiness resolution.

[`validate-adopted-decision-contracts.mjs`](../planning/tools/validate-adopted-decision-contracts.mjs) enforces domain-specific `measurement_unit` / `target` / `0`–`5` `score_anchors` across all `139` criteria, binds `resource_budget.workstation_pa03_bound: true` on `D-01`, `D-15`, `D-33`, `D-38`, `D-41`, and `D-42`, verifies strict canonical read-only parity (`computed === on_disk`) on non-write runs while preserving existing `reviewer` metadata, and enforces `16/16` self-contained negative mutation controls (drift in decisions/options/predicates/criteria/routes, missing units/rubrics/oracles, missing prefreeze bundles, premature postfreeze/Class-`X` value acceptance, broken `D-12 -> D-23` prerequisite, missing `D-42` budgets, missing `PA-03` bounds, stale SHA-256 digests, and `freeze_authorized: true`) without authorizing `PLAN-010` freeze.
