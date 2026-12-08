# Wild Fusion — Current candidate planning baseline v0.20 (v0.35)

**Status:** Candidate navigation only. [Pinned manifest](../planning/current-baseline.v0.35.json). [Prior baseline v0.34](113_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.19.md). No production freeze.

## Closure phase 1 — obligation reference audit

[114 Obligation reference audit and residual closure protocol](114_OBLIGATION_REFERENCE_AUDIT_AND_RESIDUAL_CLOSURE_PROTOCOL_v0.1.md) · [v0.35 addendum](00_AI_AUTONOMY_PLANNING_ADDENDUM_v0.35.md).

| Registry | Purpose |
|---|---|
| [obligation_packet_index](../planning/obligation-packet-index.v0.1.json) | Normalized reference view of all 1086 packets |
| [obligation_packet_replay](../planning/tools/obligation-packet-index.mjs) | Packet index replay |
| [obligation_audit_summary](../planning/obligation-audit-summary.v0.1.json) | Reference and ownership audit summary |
| [obligation_parent_inventory](../planning/obligation-parent-inventory.v0.1.json) | 86 residual inventories, 211 outputs, direct and family candidate links |
| [obligation_requirement_index](../planning/obligation-requirement-index.v0.1.json) | 170 requirement reference rows |
| [obligation_case_index](../planning/obligation-case-index.v0.1.json) | 97 registered cases, explicit vs legacy review refs |
| [obligation_asset_slot_index](../planning/obligation-asset-slot-index.v0.1.json) | 1292 exact slots and owner packet refs |
| [obligation_reference_replay](../planning/tools/obligation-reference-audit.mjs) | Reference audit replay |
| [obligation_catalog_audit](../planning/obligation-catalog-audit.v0.1.json) | Catalog audit and earlier-owner gap triage |
| [obligation_assertion_index](../planning/obligation-assertion-index.v0.1.json) | 531 assertion rows and coverage links |
| [obligation_variant_index](../planning/obligation-variant-index.v0.1.json) | 18 variant-scope pairs |
| [obligation_catalog_replay](../planning/tools/obligation-catalog-audit.mjs) | Catalog reference audit replay |
| [obligation_closure_triage](../planning/obligation-closure-triage.v0.1.json) | 17 crosscutting requirement routes; 3 planning cases, 2 later owner cases, deferred profile |

Graph unchanged: 1086 targeted slices, 86/86 parents, 543 integration controls, 1887 nodes/4247 edges, 86 residual barriers, zero ready. Audit all 1086 packets and 86 parent inventories: 548 direct requirement links, zero local work/review reference gaps; 1838 family candidate links, 1235 not work referenced (applicability unresolved); 17 global requirements unreferenced, proposed crosscutting planning/control routes; 29 requirements lack direct registered case links; 211 parent outputs require semantic dispositions. All 1292 exact asset slots referenced by owner work/review; no reference ID/owner errors. 97 cases audited, three planning-owned outside production packets, two earlier-owner local reference gaps proposed phase-aware correction, no owner change. 530/531 assertion statements covered by milestone links; sole excluded profile.high_risk deferred candidate. 129 M6 assertions and four variant-scope pairs have case-only links; all 18 variant-scope pairs covered. All 1086 packets lack actual execution baseline, lease, command, allocation, reviewer and evidence. No accepted semantic mapping, actual proof or residual closure. 13 exact source anchors still missing. Deterministic double reconstruction in authoring environment; standalone Node replay, independent review and prior mock readiness rerun pending. Initial bulk retrieval exceeded call limit; split passes completed.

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

All blockers retained. Next: semantic output and acceptance clause mapping, planning-owned execution contracts, exact source anchor and case applicability reconciliation, phase-aware decision roles, then closure proof. No production, spending or public release authorization.
