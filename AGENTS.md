# AGENTS — Project Entry Point (Wild Fusion)

**Canonical Constitution:** https://github.com/MrWizard94-Compile/Agents-Constitution  
**Accepted source commit:** `0b9c52ee9026bee33aa4a01c5e61c6c2723455d6` (v7.18.0), pinned in [planning/constitution-pin.txt](planning/constitution-pin.txt).  
**Local project law:** [README.md](README.md), [docs/00_PACKAGE_INDEX_AND_EXECUTION_ORDER.md](docs/00_PACKAGE_INDEX_AND_EXECUTION_ORDER.md), [docs/01_PROJECT_CHARTER_v0.2.md](docs/01_PROJECT_CHARTER_v0.2.md), [docs/163_PLAN_001_GOVERNANCE_RECONCILIATION_AND_TIMING_AMENDMENTS_v1.0.md](docs/163_PLAN_001_GOVERNANCE_RECONCILIATION_AND_TIMING_AMENDMENTS_v1.0.md) (navigation index `README.md` and `docs/00` remain governed by `v0.52` until updated at `PLAN-010` baseline publication).

## Mission & Scope Boundary

**Wild Fusion** is a persistent multiplayer industrial survival sandbox combining deep factory automation, first-person 3D construction and exploration, and bounded multiplayer survival and conflict.

Read `SKILL.md`, `AGENTS.md`, `SOP.md`, `governance/EVOLUTION.md`, and the applicability-matrix law files from the verified `Agents-Constitution` commit `0b9c52ee9026bee33aa4a01c5e61c6c2723455d6` before acting. This pointer adds project facts and tighter project boundaries; it does not copy, fork, or override constitutional law.

**Hard prefreeze boundary:** Unless and until `PLAN-010` explicitly sets `freeze.accepted = true` and `production_authorized = true` under Director approval, this repository is preproduction planning only — do not author game runtime code, fabricate execution evidence, weaken hard gates, or initiate external spend/publication.

## Six-Level Authority Hierarchy (Charter v0.2 §13)

1. Explicit Director constraints, applicable law, platform permissions, and frozen resource ceilings.
2. Accepted frozen Project Charter ([v0.2](docs/01_PROJECT_CHARTER_v0.2.md)), Release Scope Manifest (`D-36`), Quality Minima, and First Playable Boundary (controlling M6), once frozen and accepted at `PLAN-010`.
3. Accepted Decision Records (ADR/DDR) within exact delegated scope (`A0`–`A2`; Class `X` requires external/Director authorization) and accepted detailed system specifications.
4. Versioned machine-readable registry projections generated from canonical accepted records (projections never override canonical authority).
5. Executed test suites, runtime measurements, and verified inspection receipts (evidence of actual behavior; discrepancies are defects, never silent requirement rewrites).
6. Historical planning drafts, prior baseline snapshots, prompts, and chat summaries (provenance only; never active authority).

`D-20` governs **in-game** multiplayer claim/group/server permissions at runtime (M2/M6/M8) and never overrides Levels 1–4 studio/repository governance.

## Reproducible Verification Commands

Verify the pinned canonical Constitution checkout and repository governance from a clean local clone:

```bash
PIN=$(head -n 1 planning/constitution-pin.txt)
git -c core.autocrlf=false clone https://github.com/MrWizard94-Compile/Agents-Constitution.git /tmp/wpai-constitution
git -C /tmp/wpai-constitution checkout --detach "$PIN"
python3 -B /tmp/wpai-constitution/tools/validate-source.py
python3 -B /tmp/wpai-constitution/tools/check-frozen-load.py --sha "$PIN"
python3 -B /tmp/wpai-constitution/tools/check-adoption.py .
python3 -B /tmp/wpai-constitution/tools/check-branch-budget.py --repo MrWizard94-Compile/Wild-Fusion
python3 -B /tmp/wpai-constitution/tools/check-branch-names.py --repo MrWizard94-Compile/Wild-Fusion --closeout
node planning/tools/run-prefreeze-structural-suite.v0.13.mjs
```

Execute `SOP-EXEC-001` on every invocation, keep `main` (and transient `staging` only if required) compliant with the active branch-budget ruleset, and hand off immutable commits with explicit evidence boundaries.
