# Wild Fusion — Requirements normalization pilot and exact source traceability
**Status:** Partial semantic audit, not complete. [Requirement register v0.2](../planning/requirements.v0.2.json). Prior v0.1 preserved; candidate additions do not supersede frozen authority.

Four source documents (21, 23, 24, 25) reviewed with exact Git blob and one-based line anchors. Every nonblank line in those documents has a disposition: mapped candidate, structural or unresolved semantic. 97 lines: 65 mapped, 32 structural, 0 unresolved. The 22 new normalized requirements R-027–048 extend the initial 26 to 48 candidate requirements; 35 have at least one exact source anchor. The remaining prior IDs retain section references only. A mapped line may still contain finer-grained unextracted requirements; this is not a claim of exhaustive semantic review even within these four documents.

| ID | Candidate requirement | Test families |
|---|---|---|
| R-027 | Use accepted requirement and current baseline before resolving any delegated choice | T-PLAN-AUTONOMY |
| R-028 | Discard hard-gate-failing options; score remaining on evidence and deterministic tie-break | T-PLAN-AUTONOMY |
| R-029 | Log reversible low-impact decisions with expiry/revisit trigger | T-PLAN-AUTONOMY |
| R-030 | Cross-system or irreversible decision requires isolated alternative evidence and distinct review | T-PLAN-AUTONOMY, T-EVIDENCE |
| R-031 | Quarantine infeasible packages, retain last verified baseline and continue independent work without weakening gates | T-PLAN-AUTONOMY, T-EVIDENCE |
| R-032 | Review actual diff and reproduce critical checks in distinct invocation | T-EVIDENCE |
| R-033 | Every task packet has pinned baseline, dependencies, requirements, inputs, writes, outputs, budget, tests, rollback and reviewer | T-PLAN-AUTONOMY, T-PLAN-FREEZE |
| R-034 | Disjoint writes or explicit integration lease; recheck HEAD, regressions and publication before acceptance | T-GIT, T-PLAN-AUTONOMY |
| R-035 | Rehydrate bounded authoritative task context from repository, not chat history | T-PLAN-AUTONOMY |
| R-036 | Verify tool access, route alternate capability, preserve checkpoints and apply bounded retries | T-CAPABILITY, T-PLAN-AUTONOMY |
| R-037 | Freeze only when authority, features, budgets, resolution rules, deliverables, DAG and actual tool access are complete | T-PLAN-FREEZE |
| R-038 | Asset pipeline requires editable source, technical validation, import, runtime inspection and independent review by family | T-ASSET-QUALITY |
| R-039 | Asset manifest includes canonical ownership, source/output hashes, dimensions/budget, provenance, permitted use and revision | T-ASSET-QUALITY, T-CONTENT |
| R-040 | Capture and profile all representative scenes; use accepted scenes as regression baselines | T-ASSET-QUALITY, T-CLIENT-PERF |
| R-041 | Measure representative accepted asset yield, rework and resources before mass production or forecast | T-CAPABILITY |
| R-042 | Evaluate polish across multiple quality dimensions, not only technical correctness | T-PLAY-JOURNEY, T-ASSET-QUALITY |
| R-043 | Require complete mandatory content/locale/rights and operations evidence | T-CONTENT, T-OPERATIONS, T-RELEASE |
| R-044 | Preregister workload, measured thresholds and conjunctive mandatory acceptance; no averaging failed gates | T-CLIENT-PERF, T-SERVER-PERF, T-RELEASE |
| R-045 | Evidence record includes IDs, hashes, environment, seeds, commands, raw metrics, verdict, reviewer, defects; no skipped/flaky pass | T-EVIDENCE |
| R-046 | Preserve last good artifacts, add regression and retest affected systems; open gate only on current evidence | T-EVIDENCE, T-OPERATIONS |
| R-047 | Versioned machine-readable registry rejects orphan IDs, cycles, contradictions, missing tests, scope, rights and placeholder gaps | T-PLAN-FREEZE, T-CONTENT |
| R-048 | Fresh-agent planning dry-run covers five roles, missing tools, ambiguity, integration failure, performance failure and external authorization | T-PLAN-AUTONOMY |

All 48 have forward links to existing test families; new requirements need reverse test links, specific cases and work-package bindings in future revision. Full semantic mapping of all canonical documents, conflict disposition and independent sampling remain PLAN-002 blockers. Preserve historical source indexes and re-index only changed blobs; current increment covers pinned v0.11 baseline, not documents created after it. No acceptance of production requirement implied.
