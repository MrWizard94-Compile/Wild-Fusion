# Current candidate planning baseline — v0.53

**Status:** Prefreeze planning complete (`PLAN-001`–`PLAN-009` closed; `PLAN-010` independently verified `ready_for_director_freeze_signoff`). **`freeze.accepted = false`**, **`production_authorized = false`**, **`external_spend_usd = 0`**, **`public_release_authorized = false`** pending explicit Human Director freeze authorization.

- **Machine-readable manifest:** [`planning/current-baseline.v0.53.json`](../planning/current-baseline.v0.53.json), pinned to immutable prefreeze closure commit `a8a99e0177189ed170c86b2b2a3e11e55b91bfaf` (`C1`), preserving all `553` `v0.52` references (`550` unique paths) alongside `112` newly pinned `PLAN-001`–`PLAN-010` deliverables (`665` total references / `662` unique paths).
- **Consolidated Freeze Packet:** [`172_PLAN_010_CONSOLIDATED_FREEZE_PACKET_AND_HANDOFF_v1.0.md`](172_PLAN_010_CONSOLIDATED_FREEZE_PACKET_AND_HANDOFF_v1.0.md) · [`planning/plan-010-freeze-packet.v1.0.json`](../planning/plan-010-freeze-packet.v1.0.json)
- **Prior Baseline:** [`162_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.46.md`](162_CURRENT_CANDIDATE_PLANNING_BASELINE_v0.46.md) (`v0.52`)

---

## Gate & Decision Summary at `v0.53`

| Gate | Status | Key Artifact | Reviewer(s) |
|---|---|---|---|
| `PLAN-001` | `accepted_prefreeze` | [`163_PLAN_001...`](163_PLAN_001_GOVERNANCE_RECONCILIATION_AND_TIMING_AMENDMENTS_v1.0.md) | `35f4ad13c6aa3a5f5d84f929513c6db3` |
| `PLAN-002` | `accepted_prefreeze` | [`164_PLAN_002...`](164_PLAN_002_NORMATIVE_SOURCE_AUDIT_AND_APPLICABILITY_ADOPTION_v1.0.md) | `1797cdd681dfe7872542ee4db171dc9c` |
| `PLAN-003` | `accepted_prefreeze` | [`165_PLAN_003...`](165_PLAN_003_CREATIVE_IDENTITY_AND_D35_DECISION_RECORD_v1.0.md) | `ce8331cf1cc1e1a68588ef22bb4ed47b`, `ca376442c982409f27e69431b3dedad8` |
| `PLAN-004` | `accepted_prefreeze` | [`166_PLAN_004...`](166_PLAN_004_RELEASE_SCOPE_LOCALIZATION_AND_ECONOMY_RULES_v1.0.md) | `ce81b60bc0e4b484212dcf78ba0feabf` |
| `PLAN-005` | `accepted_prefreeze` | [`168_PLAN_005...`](168_PLAN_005_DECISION_CONTRACTS_AND_D44_DECISION_RECORD_v1.0.md) | `039e98accfc094200bbb82effa44d9d2` |
| `PLAN-006` | `accepted_with_phase_bounds` | [`167_PLAN_006...`](167_PLAN_006_CAPABILITY_PROBES_AND_D42_DECISION_RECORD_v1.0.md) | `87b3ded22c334a0aa5580930be2fa100` |
| `PLAN-007` | `accepted_prefreeze` | [`169_PLAN_007...`](169_PLAN_007_VERIFICATION_REGISTRY_AND_CASE_CONTRACTS_v1.0.md) | `4f769d11608db3bc8744801eb30b03c7` |
| `PLAN-008` | `accepted_prefreeze` | [`170_PLAN_008...`](170_PLAN_008_EXECUTABLE_DAG_AND_M0_M1_ENTRY_v1.0.md) | `827c84e6acc7231c5a8f7ac1f59b78f9` |
| `PLAN-009` | `accepted_prefreeze` | [`171_PLAN_009...`](171_PLAN_009_FRESH_AGENT_AUTONOMY_TRIALS_v1.0.md) | `50012d47ab637876fe4d99e254341be7` (`5/5` fresh-agent dry-run blocks) |
| `PLAN-010` | `ready_for_director_freeze_signoff` | [`172_PLAN_010...`](172_PLAN_010_CONSOLIDATED_FREEZE_PACKET_AND_HANDOFF_v1.0.md) | `1ed52c03f071b5921230ff6d42b80f32` (`freeze.accepted: false`) |

---

## `PA-03` Workstation Disclosure & Production Entry Precondition

- Headless Linux VM verified `12/16` capabilities (`$0` spend). `CAP-04` (physical discrete GPU Vulkan before `WP-102`/`WP-103`/`G-M5`), `CAP-12` (soak/FPS at `G-M5`/`G-M10`), and `CAP-15` (native Windows installer at `G-M10`/`G-1.0`) remain `PA-03` bounded until Director workstation verification (`node planning/tools/run-workstation-probes.mjs --write` at `C:\WPAI\Software\Wild_fusion`).
- Production (`WP-000` -> `WP-101..104` -> `G-M1`) starts only after explicit Human Director `PLAN-010` freeze authorization (`freeze.accepted = true`, `production_authorized = true`).
