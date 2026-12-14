# Wild Fusion — PLAN-002 Normative Source Corpus Audit & Applicability Adoption (v1.0)

**Gate:** `PLAN-002` (`PF-02-A` / `PF-02-B`)  
**Status:** Prefreeze normative source & applicability package (independent `PF-02-B` review receipt tracked in [`planning/source-corpus-semantic-audit.v1.0.json`](../planning/source-corpus-semantic-audit.v1.0.json) and [`planning/adopted-requirements.v1.0.json`](../planning/adopted-requirements.v1.0.json))  
**Verification Tool:** [`planning/tools/audit-full-source-corpus.mjs`](../planning/tools/audit-full-source-corpus.mjs)

---

## 1. Corpus Audit Scope & Methodology

`PLAN-002` audits the complete indexed Markdown corpus tracked in [`planning/source-index/manifest.v0.1.json`](../planning/source-index/manifest.v0.1.json) (`36` documents across 6 shards, `7,765` non-blank blocks total: `5,955` active blocks in Shards `01`–`05` and `1,810` historical/navigation blocks in Shard `06`), alongside all `40` supplemental deep contracts in [`planning/deep-contract-bindings.v0.1.json`](../planning/deep-contract-bindings.v0.1.json) (`docs/74`, `76`, `78`, `80`, `82`, `84`, `86`).

1. **Byte-Pinned Integrity:** All `30` active documents in Shards `01`–`05` and all `3` historical superseded documents (`00_MASTER_PLAN_v0.4.md`, `01_PROJECT_CHARTER_v0.1.md`, `13_DESIGN_DECISIONS_AND_VALIDATION_MATRIX_v0.1.md`) match their exact `manifest.v0.1.json` Git blob SHAs and line texts. The `3` navigation index files (`README.md`, `docs/00_PACKAGE_INDEX_AND_EXECUTION_ORDER.md`, `docs/README_AND_DOCUMENT_ORDER.md`) preserve their indexed baseline references while permitting baseline index progression through `v0.53` and `PLAN-010`.
2. **Registered Target & Normative Keyword Guards:** Every block target ID and every requirement `test_families` entry is validated against registered IDs (`tests.v0.7.json`, `requirements`, `decisions.v0.1.json`, `work-packages.v0.1.json`, deep contracts, and conflict ledgers). Active blocks classified as `explanatory_or_context_non_normative` (`97` pure document metadata headers and framing labels) are mechanically guarded against containing unmapped normative modal keywords (`must`, `shall`, `never`, `cannot`, `prohibited`, `mandatory`, `may not`, `do not`, `should`, `avoid`, `untrusted`), leaving `0` unclassified blocks across `7,765` total blocks.

| Disposition Category | Block Count | Semantics |
|---|---:|---|
| `normative_requirement_covered` | 3,351 | Mapped to adopted requirement IDs (`R-001`–`R-173`) |
| `decision_contract_covered` | 639 | Mapped to autonomous decision records (`D-01`–`D-44`) |
| `verification_or_pot_covered` | 383 | Mapped to `POT-00`–`07` and registered test families `T-*` |
| `work_package_or_milestone_covered` | 465 | Mapped to milestones/work packages (`M0`–`M12`, `WP-*`, `PLAN-*`) |
| `conflict_ledger_reconciled` | 65 | Mapped to reconciled conflict items (`C-*`, `EW-*`, `GD-*`) |
| `structural_heading_or_delimiter` | 955 | Section headings, code fences, dividers |
| `explanatory_or_context_non_normative` | 97 | Document metadata headers (`95`) and framing labels (`2`) without unmapped obligations |
| `historical_superseded_or_navigation` | 1,810 | Shard `06` superseded drafts & navigation indices mapped to active successors |
| **Total Audited** | **7,765** | **0 unclassified** |

---

## 2. Candidate Requirement Extensions (`R-001`–`R-173`)

All `170` normalized requirements from [`planning/requirements.v0.9.json`](../planning/requirements.v0.9.json) are preserved unchanged (`1,754` verified source anchors). Semantic inspection of previously unanchored active specifications identified **three** requirement closures proposed for prefreeze adoption in [`planning/adopted-requirements.v1.0.json`](../planning/adopted-requirements.v1.0.json) (`42` new exact anchors -> `1,796` total verified anchors):

- **`R-171` (Dedicated Server Lifecycle, 7-Step Graceful Drain, Off-Host Backups/RPO/RTO, Entitlement Separation & Anti-Dark-Pattern Hygiene):** Anchored to [doc 18](18_LIVE_OPERATIONS_SECURITY_AND_ADMINISTRATION_v0.1.md) (`lines 25, 38, 41–47, 49, 76–78, 80, 179, 190`) and [doc 05](05_TECHNICAL_DESIGN_DOCUMENT_v0.1.md) (`lines 448–450`). Enforces explicit server lifecycle states, 7-step graceful `Draining` shutdown, off-host backups with restore drills and explicit RPO/RTO targets, clear separation of paid/account entitlements from world saves, privacy-minimized pseudonymous telemetry, and zero artificial login-pressure dark patterns. Gate: `M10`; owner: `WP-F-035` (`WP-1002`, `WP-1004`); cases: `M10-001`, `M10-002`, `M10-003`; families: `T-ADMIN`, `T-OPERATIONS`, `T-SAVE-CRASH`, `T-SOAK`.
- **`R-172` (Content Schema Unit Safety, Alias Migration, Scope-Tag Gating & Localization Keys):** Anchored to [doc 12](12_CONTENT_PIPELINE_AND_BALANCE_SPEC_v0.1.md) (`lines 43, 45, 62, 103, 120, 135, 189`) and [doc 19](19_AUDIOVISUAL_FEEDBACK_ACCESSIBILITY_AND_PRESENTATION_v0.1.md) (`lines 116–118, 122`). Enforces explicit engineering units without silent unit mixing, stable localization keys without hardcoded display-name IDs or grammar-breaking concatenation, deprecated-ID alias/migration mappings, milestone scope-tag gating, and client/server content-manifest compatibility checks. Gate: `M3`; owner: `WP-301` (`WP-M6-UX`, `WP-M9-UX`, `WP-F-036`); cases: `M6-001`, `M9-007`, `M9-010`, `REL-001`; families: `T-CONTENT`, `T-UX-ACCESS`, `T-STARTER-SCOPE`, `T-RELEASE`.
- **`R-173` (Secret/Log Redaction, Config Schema Validation, Dependency/License Inventory, Non-Invasive Anti-Cheat & Critical UI Preservation):** Anchored to [doc 05](05_TECHNICAL_DESIGN_DOCUMENT_v0.1.md) (`lines 363, 379, 380, 386, 419, 454, 495–497`), [doc 07](07_RISK_REGISTER_AND_TEST_STRATEGY_v0.1.md) (`line 38`), and [doc 18](18_LIVE_OPERATIONS_SECURITY_AND_ADMINISTRATION_v0.1.md) (`lines 115, 128`). Enforces secret redaction in logs/telemetry, schema-validated server configuration without untested toggles, third-party dependency/license inventory and transitive version auditing, architecture-based server anti-cheat avoiding invasive kernel-level client drivers, and non-dropping of critical UI state under cosmetic load shedding. Gate: `M10`; owner: `WP-1002` (`WP-000`, `WP-F-035`, `WP-1004`); cases: `M10-001`, `M10-002`, `REL-001`; families: `T-ADMIN`, `T-OPERATIONS`, `T-RELEASE`, `T-EVIDENCE`.

All `40` supplemental deep contracts (`INV-01`..`REG-06`) in [`planning/deep-contract-bindings.v0.1.json`](../planning/deep-contract-bindings.v0.1.json) are verified byte-exact against [doc 74](74_STAGE_INVENTORY_AND_DELIVERY_CONTRACT_v0.1.md)–[doc 86](86_REGIONAL_INFRASTRUCTURE_AND_DISTRIBUTED_PRODUCTION_CONTRACT_v0.1.md).

---

## 3. Applicability Registry & Interface Fixture Dispositions (`1,235` Links & `17` Routes)

All `1,235` parent-to-requirement applicability links across the five milestone registries (`foundation`: `378`, `M6`: `349`, `M7`: `127`, `M8-M9`: `189`, `M10-final`: `192`) and all `17` crosscutting routes in [`planning/preflight-closure-contracts.v0.1.json`](../planning/preflight-closure-contracts.v0.1.json) are proposed for adoption with zero unresolved candidates:

- **`WP-201/R-138` -> `POT-02/R-138` (`integration_or_interface_obligation`):** At M2 (`WP-201`), verified strictly as a generic authoritative action-admission/replay/atomic-log interface fixture using an abstract damage-shaped payload, without introducing M8 combat mechanics (`WP-202` and `WP-F-027` retain full combat domain ownership; `M8-007` remains the actual combat proof).
- **`WP-303/R-075` -> `POT-FUEL-R-075` (`integration_or_interface_obligation`):** At M3 (`WP-303`), verified strictly via a bounded generator fuel-reservation/debit and fixed-point allocation fixture with negative duplicate/stale/interrupted-debit controls (`WP-301` and `WP-F-004` retain full inventory/stack/UI ownership; `M9-007` remains presentation UI regression).

---

## 4. Verification & Negative Controls

[`planning/tools/audit-full-source-corpus.mjs`](../planning/tools/audit-full-source-corpus.mjs) verifies all on-disk digests and runs `14/14` self-contained negative mutation controls (unclassified block, missing block count, normative empty targets, unregistered block target, stale doc blob, duplicate requirement ID, unregistered test family, orphan requirement, invalid line anchor, stale anchor blob, broken applicability requirement, unresolved applicability candidate, missing crosscutting route, orphan crosscutting route). Acceptance status (`accepted_prefreeze` vs `candidate_pending_PF_02_B_review`) is bound in the JSON artifacts by `PF-02-B` without authorizing `PLAN-010` freeze.
