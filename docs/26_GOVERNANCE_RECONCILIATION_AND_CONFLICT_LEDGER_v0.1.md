# Wild Fusion — Governance reconciliation and contradiction ledger
**Status:** Proposed baseline v0.7. No production authorization. Source baseline f9a4bec9ae923f1f2acbd8c2199bfd5402317bb7.

## Authority reconciliation
The director's explicit AI-only and post-plan-autonomy requirements are recorded in charter v0.2. Prior drafts remain historical; adoption occurs through the final integrated plan freeze. Planning can continue now. No recurring approval of delegated A0–A2 decisions once frozen; external X actions remain bounded.

| ID | Source and conflict | Proposed resolution | Gate |
|---|---|---|---|
| C-001 | Charter 0.1 §13/16 owner approvals vs 21 autonomy | Charter 0.2 single freeze, evidence-gated delegation | PLAN-010 |
| C-002 | Roadmap 06 M0/M5 product and architecture owner approvals | Freeze supplies M0 approval; M5 independent accepted ADRs and hard gates replace recurring owner signoff | PLAN-010 |
| C-003 | 13 v0.2 §7/8/11 explicit approval vs autonomous decision authority | 27 contracts define delegated acceptance; no assumption becomes fact | PLAN-005/010 |
| C-004 | Master Plan 0.5 §24/25 and appendix calls for owner approval | Evaluate against frozen charter, accepted gate records; preserve evidence | PLAN-010 |
| C-005 | First playable 02 uses resource.wood; 08 uses resource.timber | D-06 canonical proposal resource.wood, label Timber; audit all references before schema freeze | D-06/M3 |
| C-006 | Early Access/release readiness described as success but director wants polished 1.0 | 24 explicit distinct 1.0 acceptance; build complete release ledger | PLAN-004/007 |
| C-007 | 22 conditional rail/vehicles/control/ecology scope vs 20 layer F | Resolve inclusion at 1.0 scope lock; no feature assumed required or omitted based on layer alone | PLAN-004 |
| C-008 | 01 charter preproduction includes completed PoT/slice vs director requires full plan before implementation | Separate planning freeze from execution PoT and M5 proof; no game coding before PLAN-010 | PLAN-010 |
| C-009 | 01 requires human-oriented playtest findings vs AI-only production | AI runs all production QA; real human feedback optional external evidence, never simulated as human; explicit limitations | PLAN-007 |
| C-010 | D-12 and D-23 overlap | D-12 chooses server-profile policy; D-23 implements enforcement and tests policy | PLAN-005 |
| C-011 | 01 unresolved launch hardware/population vs early numeric thresholds 02/03 | Treat as provisional, pre-register test thresholds, publish measured claims only | D-15/D-41 |
| C-012 | 21 retry caps vs heterogeneous task cost | Default retry limit bounded by resource envelope, WP-specific lower ceilings allowed; never loop indefinitely | PLAN-006/008 |

## Readiness and residual risk
This is a targeted governance/decision contradiction ledger, not a comprehensive semantic audit. PLAN-002 must traverse every authoritative paragraph and table, assign stable requirement IDs and reconcile duplicates, scope conflicts, normative wording and missing tests. Preserve superseded sources; no retroactive deletion. Current priority: finish PLAN-002 and PLAN-003/004 before accepting PLAN-005. Proposed decisions have no execution evidence. Do not claim independent review merely because the producing agent re-read its own work.
