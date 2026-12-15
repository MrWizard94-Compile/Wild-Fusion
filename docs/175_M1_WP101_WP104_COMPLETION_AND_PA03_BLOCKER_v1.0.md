# Wild Fusion — Milestone `M1`: `WP-101` & `WP-104` Completion and `PA-03` Blocker Quarantine (v1.0)

**Milestone:** `M1` (**Partial Progress:** `ACCEPT:WP-101` ✅ · `ACCEPT:WP-104` ✅ · `WP-102` ⛔ · `WP-103` ⛔ · `G-M1` ⛔)  
**Director Authorization:** `"Director approved, please proceed to M1"` (`2026-12-14T21:24:44-08:00`)  
**Upstream Baseline:** [`docs/174_M0_WP000_FREEZE_ACTIVATION_AND_PRODUCTION_AUTHORIZATION_v1.0.md`](174_M0_WP000_FREEZE_ACTIVATION_AND_PRODUCTION_AUTHORIZATION_v1.0.md) (`ACCEPT:WP-000` at `9e33782c9be5c084549587d2ec0e8c44b49658c3`) · [`planning/current-baseline.v0.53.json`](../planning/current-baseline.v0.53.json) (`88ec528c8776f057179592dc3f0bfd8b24ee6852`). Zero `v0.52`, `v0.53`, or `M0` files were modified.

---

## 1. Accepted `M1` Work Packages (`WP-101` & `WP-104`)

| Work Package / Slice | Write Set | Deliverables | Verification & Case | Independent Reviewer & Commit |
|---|---|---|---|---|
| `WP-101` / `AP-101-01` | `toolchain/`, `build/`, `evidence/architecture-planning/AP-101-01/` | [`toolchain-manifest.v1.0.json`](../toolchain/toolchain-manifest.v1.0.json) (`OUT-01`), [`headless-server-probe`](../toolchain/probes/headless-server-probe/Cargo.toml) (`OUT-02`), [`verify-ap-101-01-toolchain-lock.mjs`](../build/verify-ap-101-01-toolchain-lock.mjs), [`ap-101-01-lock-receipt.v1.0.json`](../build/ap-101-01-lock-receipt.v1.0.json) | Dual clean offline Rust builds (`3` unit tests, zero display/GPU, matching binary SHA-256 `f1f656e0...acb8a6`), `godot3-server` `3.5.2` read-only probe (no `D-01` lock), `8/8` negative controls (incl. real offline `wf-missing-dep` failure) | `AP-101-01-B`: `a4950c22b2000cb3cd44848665703ff9` · Commit `9b48091469f08a524cf956acb3a330f744b03a51` |
| `WP-101` / `AP-101-02` & `ACCEPT:WP-101` | `toolchain/`, `build/`, `evidence/architecture-planning/AP-101-02/` | [`workspace-conventions.v1.0.json`](../toolchain/workspace-conventions.v1.0.json) (`OUT-03`), [`run-workspace-pipeline.mjs`](../build/run-workspace-pipeline.mjs), [`verify-ap-101-02-runner.mjs`](../build/verify-ap-101-02-runner.mjs), [`ap-101-02-runner-receipt.v1.0.json`](../build/ap-101-02-runner-receipt.v1.0.json), [`wp-101-completion-acceptance.v1.0.json`](../build/wp-101-completion-acceptance.v1.0.json) | **`POT-00` `PASS`** across dual clean `all` pipeline runs, `8/8` negative controls (incl. 3 real subprocess failures: missing cargo bin, broken Rust syntax build, failing unit test) | `AP-101-02-B`: `f45b9ac321bee34bec7622a1f2235e68` · Commit `cf0b9e72c60f19c2fd2f038f018dd69897d10c82` |
| `WP-104` / `AP-104-01` | `prototypes/test-harness/`, `evidence/architecture-planning/AP-104-01/` | [`scenario-runner.mjs`](../prototypes/test-harness/scenario-runner.mjs) (`OUT-01`), [`negative-fixtures.v1.0.json`](../prototypes/test-harness/negative-fixtures.v1.0.json) (`OUT-02`), [`verify-ap-104-01-envelope.mjs`](../prototypes/test-harness/verify-ap-104-01-envelope.mjs), [`ap-104-01-envelope-receipt.v1.0.json`](../prototypes/test-harness/ap-104-01-envelope-receipt.v1.0.json) | Dual deterministic `seed=10401, ticks=120` capture (`envelope_sha256: 5230e1cd...`, `schema_valid_fixture_only`), `8/8` negative controls | `AP-104-01-B`: `aa13f39e0df1e1542ecc2f3b06386f25` · Commit `8a1c8340bcdb08f5da9745a73497794a1949c197` |
| `WP-104` / `AP-104-02` & `ACCEPT:WP-104` | `prototypes/test-harness/`, `evidence/architecture-planning/AP-104-02/` | [`evidence-schema-adapter.mjs`](../prototypes/test-harness/evidence-schema-adapter.mjs) (`OUT-03`), [`verify-ap-104-02-adapter.mjs`](../prototypes/test-harness/verify-ap-104-02-adapter.mjs), [`ap-104-02-adapter-receipt.v1.0.json`](../prototypes/test-harness/ap-104-02-adapter-receipt.v1.0.json), [`wp-104-completion-acceptance.v1.0.json`](../prototypes/test-harness/wp-104-completion-acceptance.v1.0.json) | **`PLAN-CASE-03` `PASS`** (`5/5` persisted `M0`/`M1` receipts + live envelope schema-validated without runtime promotion, `8/8` negative controls) | `AP-104-02-B`: `b3b551b43cf96a23ddf9ad4c255641d3` · Integrated in `AP-104-02-C` |

**Preserved Constraints:** `external_spend_usd = 0`, `public_release_authorized = false`, `CAP-16` blocked, `D-01` / `D-37` (`M5`) and `D-39` (`M11`) unselected (`value_accepted = false`), zero Rust `target/` directories committed.

---

## 2. Fail-Closed `PA-03` Quarantine (`WP-102`, `WP-103`, `G-M1`)

Under `R-031` and `PA-03`, physical discrete-GPU hardware verification is mandatory before entering GPU rendering, asset pipeline, or `M1` gate closure:

- **Observed VM Block:** On this headless Linux sandbox, `/dev/dri` is absent and `planning/evidence/plan-case-05/workstation-probe-receipt.json` does not exist (`NO_WORKSTATION_PROBE_RECEIPT`).
- **Quarantined Nodes (Blocked — Zero Gate Weakening or Synthetic Mocking):**
  - **`WP-102`** (*Engine/Render Slice* — `CAP-04`, `CAP-12`) -> **`blocked_pa03_workstation_gpu`**
  - **`WP-103`** (*Asset Pipeline PoT* — `CAP-04`) -> **`blocked_pa03_workstation_gpu`**
  - **`G-M1`** (*Milestone M1 Gate* — `depends_on: WP-102, WP-103, WP-104`) -> **`blocked_awaiting_wp_102_and_wp_103`**

---

## 3. Director Action Required to Unblock `WP-102`, `WP-103`, and `G-M1`

Run the local hardware capability probe interactively on the Director's GPU workstation at `C:\WPAI\Software\Wild_fusion`:

```powershell
Set-Location C:\WPAI\Software\Wild_fusion
git pull --ff-only origin main
node planning/tools/run-workstation-probes.mjs
git add planning/evidence/plan-case-05/workstation-probe-receipt.json
git commit -m "PA-03: add Director workstation GPU capability probe receipt"
git push origin main
```

Once `planning/evidence/plan-case-05/workstation-probe-receipt.json` is pushed and verified on `origin/main` (confirming discrete GPU / toolchain capabilities under `PA-03`), `WP-102`, `WP-103`, and `G-M1` can enter execution.
