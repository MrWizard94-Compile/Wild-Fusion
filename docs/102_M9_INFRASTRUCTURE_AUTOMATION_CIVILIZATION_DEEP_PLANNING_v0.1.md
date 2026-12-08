# Wild Fusion — M9 infrastructure, automation and civilization deep planning (v0.31)
**Status:** Candidate only; no scope expansion. [Packets](../planning/m9-task-packets.v0.1.json) · [Coverage](../planning/m9-acceptance-coverage.v0.1.json).

## Work decomposition
92 work/review slices across all 9 M9 parents; 24 feature/gate and 22 bundle-owner pairs.

| Parent | Deliverables |
|---|---|
| WP-F-030 | Rail topology, consist and station geometry; Atomic block reservation and dynamic speed; Deadlock and restart recovery; Rail cargo and energy |
| WP-F-031 | Versioned route authoring; Dispatch clock and ordinal; Reservation and cargo handoff; Fault recovery and operator diagnostics |
| WP-F-032 | Typed declarative rule validator; Deterministic evaluation and effect boundary; Fault, starvation and recovery; Sensor and precision progression |
| WP-F-033 | Project contribution escrow and lifecycle; Regional grid trial; Freight hub trial; Research array trial; Repeatable solo and cooperative benefit |
| WP-F-034 | Complete interface state inventory; Accessibility and localization; Cross-scene presentation quality |
| G-M9 | Integrated transport and project acceptance; Control and scope gate; Full seven-stage journey and return; Full presentation and asset gate |
| WP-M9-ART | 60 exact scoped asset slots |
| WP-M9-AUDIO | 14 exact scoped asset slots |
| WP-M9-UX | 28 exact scoped asset slots |

## Cross-system ownership and failure boundaries
| Producer → consumer | Handoff |
|---|---|
| F-014/F-020/F-025 → F-030/F-031 | Real topology/clearance, current claim/permission, geometry and revisions; no invalid placement or route admission. |
| F-024/F-017 → F-030/F-031 | Manifest and owner, capacity, actual distance, fuel/wear, exact transfer receipt; no duplicate cargo. |
| F-030 ↔ F-031 | Rail reservations, stop availability and dispatch ordinal; approved fixture for sibling dependency, actual integration at G-M9; no reverse graph edges. |
| F-017/F-018/F-019 → F-032 | Typed read snapshot and allocation interval; output intent through current capability and authoritative commit; no arbitrary execution. |
| F-015/F-021/F-026 → F-033 | Paid unlock, authorized survey records, owner/escrow and contribution receipt; no duplicated sample or group knowledge. |
| F-018/F-030/F-031/F-032 → F-033 | Actual operational telemetry, scoped assets, schedule and controller revisions; no trial progress without actual qualifying operation. |
| F-033 → F-034/G-M9 | Durable project trial, verified completion receipt and useful authorized dashboard; no manufactured payout or hidden stat advantage. |
| ART/AUDIO/UX → F-034/G-M9 | Source/export/import and reuse hashes, original provenance, actual accessible captures and independent scene review. |

## Acceptance
13 original cases, 22 definitions, 39 assertions, 18 bundles, 102 unique slots, 2 embedded inspector variants. Every case mapped to owner and gate; exact slot IDs match existing bindings. M9-005 original 40m fixture preserved and conditional D-26/D-36 128m amendment recorded; no silent selection. M9-010 rejects early rail/control/civilization and sensor access. M9-013 actual prepared/return sessions separate from full fresh journey M9-009. Earlier mandatory regressions remain. No runtime tests or selected scope/balance.
