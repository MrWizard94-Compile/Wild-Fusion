# Wild Fusion — PLAN-007 Adopted Verification Registry & Case Contracts (v1.0)

**Gate:** `PLAN-007` (`PF-07-A` / `PF-07-B`)  
**Status:** Candidate verification registry awaiting `PF-07-B` audit & reviewer binding (tracked in [`planning/adopted-verification-contracts.v1.0.json`](../planning/adopted-verification-contracts.v1.0.json); `freeze_authorized: false`)  
**Verification Tool:** [`planning/tools/build-adopted-verification-registry.mjs`](../planning/tools/build-adopted-verification-registry.mjs)

---

## 1. Consolidated Prefreeze Verification Registry

[`planning/tools/build-adopted-verification-registry.mjs`](../planning/tools/build-adopted-verification-registry.mjs) consolidates [`planning/tests.v0.7.json`](../planning/tests.v0.7.json), [`planning/prefreeze-phase-case-bindings.v0.3.json`](../planning/prefreeze-phase-case-bindings.v0.3.json), [`planning/adopted-requirements.v1.0.json`](../planning/adopted-requirements.v1.0.json), [`planning/release-scope.v0.2.json`](../planning/release-scope.v0.2.json), [`planning/decisions.v0.1.json`](../planning/decisions.v0.1.json), and [`planning/work-packages.v0.1.json`](../planning/work-packages.v0.1.json) into [`planning/adopted-verification-contracts.v1.0.json`](../planning/adopted-verification-contracts.v1.0.json) with SHA-256 source pinning, zero fabricated runtime pass statuses, and strict read-only canonical parity (`computed === on_disk`).

| Dimension | Adopted Coverage | Key Invariant |
|---|---:|---|
| Test families (`tests.v0.7.json`) | `41` | Every family binds `executed_for_game_runtime: false` and explicit requirement/feature/decision sets |
| Verification cases (`97` existing + `29` direct) | `126` | Every case binds an owning `owner_wp` or `planning_owner` and stays `not_executed_awaiting_frozen_milestone_gate` |
| Adopted requirements (`R-001`–`R-173`) | `173 / 173` | 100% covered in both test families and verification cases (`R-171` -> `T-SAVE-CRASH`/`T-ADMIN`/`T-SOAK`/`T-OPERATIONS`; `R-172` -> `T-STARTER-SCOPE`/`T-UX-ACCESS`/`T-CONTENT`/`T-RELEASE`; `R-173` -> `T-EVIDENCE`/`T-ADMIN`/`T-OPERATIONS`/`T-RELEASE`) |
| Launch features (`release-scope.v0.2.json`) | `36 / 36` | 100% launch-scoped features covered by adopted test families |
| Decisions (`D-01`–`D-44`) | `44 / 44` | 100% covered by adopted test families |
| Inspector variants (`12` `M7` pairs + `2` base/control) | `14` | `12` `M7` variants bind explicit `logical_work_id`/`logical_review_id` pairs (`6` provider candidate corrections) with zero asset-parent transfer or lease overlap; `ui.machine.manual` and `ui.machine.control` stay with original owners |
| Earlier-owner reruns (`M7-019`, `M8-009`) | `2` | `WP-F-002` retains original `M6` provider ownership while `M7`/`M8` owner-gate reruns (`verdict: null`, `actual_command: null`) verify equipment catalog & cooperative transfer partitions without forcing late systems into `M6` |
| Foundation interface fixtures (`POT-02/R-138`, `POT-FUEL-R-075`) | `2` | `WP-201` (`M2` abstract admission/replay) and `WP-303` (`M3` fuel debit/allocation ledger) bind local phase-bounded interface fixtures (`verdict: null`, `proof_command: null`) without early combat or UI implementation |
| Deferred candidate exclusion (`profile.high_risk`) | `1` (`REL-001`) | `profile.high_risk` remains `POST-1.0` (`disposition: deferred_candidate`, `owner: null`); base loader exclusion (`REL-001` at `G-1.0`) is bound without promoting `REL-002` or demanding high-risk implementation for `1.0` |

---

## 2. Read-Only Parity & Negative Controls (`12 / 12`)

[`planning/tools/build-adopted-verification-registry.mjs`](../planning/tools/build-adopted-verification-registry.mjs) enforces non-self-review (`reviewer !== PF-07-A`), verifies strict canonical equality on non-write invocations (`target === computed`), and passes `12/12` self-contained negative mutation controls:

1. `missing_test_family_rejected`
2. `missing_verification_case_rejected`
3. `duplicate_case_id_rejected`
4. `uncovered_r173_requirement_rejected`
5. `premature_runtime_pass_rejected`
6. `missing_inspector_variant_pair_rejected`
7. `missing_earlier_owner_rerun_rejected`
8. `premature_rerun_verdict_rejected`
9. `missing_foundation_fixture_rejected`
10. `premature_foundation_verdict_rejected`
11. `broken_high_risk_rel001_exclusion_rejected`
12. `false_freeze_authorized_rejected`
