# Wild Fusion — PLAN-001 Governance Reconciliation & Phase Timing Amendments (v1.0)

**Gate:** `PLAN-001` (`PF-01-A` / `PF-01-B`)  
**Status:** Prefreeze governance adoption specification (gate review receipt tracked in [`planning/plan-001-governance-adoption.v1.0.json`](../planning/plan-001-governance-adoption.v1.0.json))  
**Baseline Input:** `b70f75c0bfd31cc8308c7057a0b45ccc5b3b01bc`  
**Canonical Constitution Pin:** [`MrWizard94-Compile/Agents-Constitution@0b9c52ee9026bee33aa4a01c5e61c6c2723455d6`](https://github.com/MrWizard94-Compile/Agents-Constitution/commit/0b9c52ee9026bee33aa4a01c5e61c6c2723455d6) (v7.18.0, [`planning/constitution-pin.txt`](../planning/constitution-pin.txt))

---

## 1. Purpose & Authority Reconciliation

`PLAN-001` closes all governance, constitutional adoption, repository ruleset, contradiction ledger (`C-001`–`C-012`), `D-20` precedence, and phase-timing reconciliation prerequisites before downstream semantic (`PLAN-002`) and creative (`PLAN-003`) closure gates.

### 1.1 Active Authority Hierarchy

Per [Project Charter v0.2 §13](01_PROJECT_CHARTER_v0.2.md) and root [`AGENTS.md`](../AGENTS.md):

1. **Level 1 (Director & External Boundaries):** Explicit Director directives, applicable law, platform/store terms, external credentials (`CAP-16`), and frozen resource ceilings (`$0` unapproved external spend).
2. **Level 2 (Frozen Charter & Hard Scope):** Accepted [Project Charter v0.2](01_PROJECT_CHARTER_v0.2.md), Release Scope Manifest (`D-36`), Quality Minima, and [First Playable Specification](02_FIRST_PLAYABLE_SPEC_v0.1.md) (controlling M6), once frozen and accepted at `PLAN-010`.
3. **Level 3 (Delegated Decisions & Technical Contracts):** Accepted ADR/DDR records within delegated classes (`A0` routine reversible, `A1` single-domain scoped, `A2` cross-system/irreversible with independent review; Class `X` requires explicit external/Director authorization) and accepted detailed specs.
4. **Level 4 (Compiled Registry Projections):** Versioned JSON registries generated from canonical accepted sources; never override Levels 1–3.
5. **Level 5 (Empirical Evidence):** Executed tool outputs, tests, captures, and independent review receipts; discrepancies against specifications are defects, never silent requirement mutations.
6. **Level 6 (Historical Provenance):** Prior superseded drafts (`00_MASTER_PLAN_v0.4.md`, `01_PROJECT_CHARTER_v0.1.md`, `13_DESIGN_DECISIONS_AND_VALIDATION_MATRIX_v0.1.md`, historical baseline manifests `v0.1`–`v0.51`, with `current-baseline.v0.52.json` serving as the active prefreeze navigation manifest until superseded at `PLAN-010`), prompts, and chat recaps.

### 1.2 `D-20` Precedence Resolution

- `D-20` (`Permissions`: default `Server policy > claim restrictions > explicit grant > role grant; deny wins`) governs **in-game multiplayer simulation and claim/group access control** starting at M2/M6/M8.
- `D-20` is strictly subordinate to Levels 1–4 studio and repository governance and never grants autonomous agents Git bypass authority, spending authority, release authority, or exemption from `AGENTS.md` / `Agents-Constitution` rules.

---

## 2. Canonical Constitution Adoption & Live GitHub Governance

| Audit Check | Requirement | Observed State & Evidence |
|---|---|---|
| `GOV-WF-01` | Closeout branch clean (`main` only, `0` open PRs) | Verified via `check-branch-names.py --repo MrWizard94-Compile/Wild-Fusion --closeout` (`PASS`) and `gh pr list` (`0` open PRs). |
| `GOV-WF-02` | Active creation ruleset excluding `main`/`staging` with no bypass + `delete_branch_on_merge=true` | Configured live on `MrWizard94-Compile/Wild-Fusion`: `delete_branch_on_merge: true`, active ruleset `WPAI branch budget` (id `29483313`), verified via `check-branch-budget.py` (`PASS`). |
| `GOV-WF-03` | Explicit Constitution pointer, SHA pin, and clean adoption check | Root [`AGENTS.md`](../AGENTS.md) and [`planning/constitution-pin.txt`](../planning/constitution-pin.txt) pin v7.18.0 (`0b9c52ee9026bee33aa4a01c5e61c6c2723455d6`); `validate-source.py` (`PASS`), `check-frozen-load.py` (`PASS`), and `check-adoption.py` (`PASS`). |
| `GOV-WF-04` | Section 0 gate + distinct independent reviewer invocation | Required per-gate via distinct independent `invoke_subagent` reviews (`PF-01-B` through `PF-10-B`) preserving `conversationID`s and raw outputs; `PLAN-001` `PF-01-B` receipt tracked in [`planning/plan-001-governance-adoption.v1.0.json`](../planning/plan-001-governance-adoption.v1.0.json). |

**Repository Binary Hygiene Manifest Note:** [`.gitattributes`](../.gitattributes) declares binary git attributes for planned evidence asset extensions (`*.png`, `*.wav`, `*.flac`, `*.ogg`, `*.glb`, `*.blend`, `*.zip`) so downstream binary proofs remain corruption-free across platforms; its blob SHA is tracked in [`planning/plan-001-governance-adoption.v1.0.json`](../planning/plan-001-governance-adoption.v1.0.json).

---

## 3. Contradiction Ledger Adoption (`C-001`–`C-012`)

All twelve governance conflicts documented in [doc 26](26_GOVERNANCE_RECONCILIATION_AND_CONFLICT_LEDGER_v0.1.md) are formally reconciled as follows:

| ID | Conflict | Adopted Rule | Enforcing Gate |
|---|---|---|---|
| `C-001` | Charter 0.1 recurring owner approvals vs doc 21 autonomy | Charter v0.2 single consolidated freeze (`PLAN-010`) + evidence-gated `A0`–`A2` delegation; Class `X` remains non-delegated | `PLAN-001` / `PLAN-010` |
| `C-002` | Roadmap 06 M0/M5 owner approvals vs autonomous progression | `PLAN-010` freeze supplies M0 activation; M5 locks only on passing POT-00–07 evidence, accepted ADRs, and independent review | `PLAN-001` / `PLAN-010` |
| `C-003` | Doc 13 v0.2 approval wording vs doc 27 contracts | Doc 27 + `PLAN-005` preregistered contracts + independent content-addressed evidence verification govern post-freeze selection (candidate verifier scripts remain subject to explicit audit and pinning in `PLAN-003`/`PLAN-005` per `docs/161` §6) | `PLAN-005` / `PLAN-010` |
| `C-004` | Master Plan v0.5 §24/25 owner approval references | Evaluated against frozen Charter v0.2, `PLAN-005` contracts, and independent gate receipts | `PLAN-001` / `PLAN-010` |
| `C-005` | `resource.wood` (doc 02) vs `resource.timber` (doc 08) | Canonical schema ID proposal `resource.wood`, display label `Timber`; verified before M3 schema freeze | `PLAN-005` (`D-06` @ M3) |
| `C-006` | Early Access wording vs polished 1.0 requirement | `G-M11` / EA explicitly separated from `G-1.0` full scope (`D-36`, `R-021`, `doc 24`) | `PLAN-004` / `PLAN-007` |
| `C-007` | Doc 22 conditional rail/vehicles/controls/ecology vs doc 20 Layer F | Target resolution route at `PLAN-004` (`D-36`): evaluate retaining conditional core `F-030`–`F-033` and ecology alignment together as coherent 1.0 target without silent cuts | `PLAN-004` (`D-36`) |
| `C-008` | Charter 0.1 preproduction PoT vs Director rule (no game code pre-freeze) | Strict separation: planning terminates at `PLAN-010` freeze; PoT `M1`–`M5` and `M6` execute only after `PLAN-010` | `PLAN-001` / `PLAN-010` |
| `C-009` | Human playtest phrasing vs AI-only labor | Clarified via `PA-05`: AI executes all production/QA; human playtesting is optional external evidence, never simulated as human | `PLAN-001` / `PLAN-007` |
| `C-010` | `D-12` vs `D-23` overlap | `D-12` owns server conflict policy; `D-23` implements enforcement & verifies against accepted `D-12` | `PLAN-005` (`D-12`/`D-23` @ M8) |
| `C-011` | Unresolved hardware/population vs provisional numbers in 02/03 | Provisional targets are preregistered benchmark targets; publish only measured configurations under `D-15`/`D-41` | `PLAN-005` (`D-15`/`D-41`) |
| `C-012` | Doc 21 retry limits vs heterogeneous WP cost | Default cap `3` attempts on unchanged approach / `2` distinct approaches, bounded by WP resource ceiling (`PA-02`) | `PLAN-006` / `PLAN-008` |

---

## 4. Explicit Phase Timing Amendments (`PA-01`–`PA-05`)

Pursuant to [`docs/161`](161_PLANNING_TERMINATION_AUDIT_AND_BOUNDED_FREEZE_CAMPAIGN_v0.1.md) §1/§3/§4, these five explicit phase-timing amendments prevent circular prefreeze dependencies on post-freeze runtime artifacts while keeping every hard quality and external-authority gate intact:

- **`PA-01` (Decision Timing Split):** Only the 5 prefreeze decisions (`D-35`, `D-36`, `D-42`, `D-43`, `D-44`) select values prior to `PLAN-010`. All 37 postfreeze decisions (`D-01`..`D-15`, `D-17`..`D-34`, `D-37`, `D-38`, `D-40`, `D-41`) freeze complete preregistered procedures, closed option inventories, hard predicates, weighted anchors, and fallback rules at `PLAN-005`, and bind final values solely on empirical PoT/milestone evidence at `M2`–`M10` (`M1` supplies PoT evidence inputs to `M5` `D-01`). `D-16` remains `POST-1.0`; `D-39` remains Class `X` at `M11`/`WP-PUBLISH`.
- **`PA-02` (Execution Lease & Packet Binding Timing):** `WP-000` (M0) and `WP-101`–`WP-104` (M1) entry packets are concrete and dispatch-ready upon `PLAN-010` freeze. Downstream production packets (`M2`–`M12`) retain full dependency/acceptance contracts in the `PLAN-008` DAG and bind live runtime write leases, engine-specific test commands, and resource allocations at pre-dispatch entry of their owning milestone.
- **`PA-03` (Hardware, Native Windows & External Capability Phase-Bounding):** On the headless Linux planning VM (`x86_64`, no `/dev/dri` physical GPU, no Windows OS), `PLAN-006` scopes prefreeze empirical capability probes to software, 3D modeling, rigging, audio, browser UI, networking, persistence, content validation, and isolated review domains (`CAP-01,02,03,05,06,07,08,09,10,11,13,14`), plus phase-bounded headless/software-raster `CAP-04`, CPU/memory harness `CAP-12`, and Linux dedicated-server packaging `CAP-15`, without certifying unexecuted probes in `PLAN-001`. Physical discrete-GPU frame timing (`CAP-04`/`CAP-12` hardware tiers), native Windows client OS install/update/uninstall (`CAP-15` Windows), and `CAP-16` external commercial/hosting authorizations remain **fail-closed pre-dispatch blockers** at `WP-102`/`WP-103`/`M5` (`D-01`/`D-41`), `M10`/`M11`, and `WP-PUBLISH`/`WP-M12` respectively unless satisfied earlier via verified physical GPU/Windows workstation probe receipts. Software raster (`llvmpipe`) is never mislabeled as discrete GPU proof.
- **`PA-04` (Economy & World Balance Timing):** Prefreeze (`PLAN-004`) locks rule consistency (`EW-01`–`EW-06`), positive-cycle recipe potential decrease (`EW-05`), multi-biome essential resource access rule (`EW-02`), and compliant starter/inventory parameter envelopes without lowering useful-output targets. Final map-seed generation, regional freight routing, and production rate tuning occur empirically at `M3`/`M4`/`M6`/`M7`/`M9`/`M10` (covering `EW-06` `D-15`), preserving failed historical screens as warning baselines.
- **`PA-05` (Human Audience Feedback Boundary):** Per `C-009` and `R-026`, all production verification is AI-executed; external human playtest validation is optional post-build external evidence and is never simulated by AI agents.
