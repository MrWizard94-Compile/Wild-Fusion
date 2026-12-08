# Wild Fusion — M10 closed beta, operations, performance and polish deep planning (v0.32)
**Status:** Candidate only; no scope expansion. [Packets](../planning/m10-task-packets.v0.1.json) · [Coverage](../planning/m10-acceptance-coverage.v0.1.json).

## Work decomposition
64 work/review slices across all 6 M10 parents; 30 feature/gate and 2 bundle-owner pairs.

| Parent | Deliverables |
|---|---|
| WP-F-035 | Versioned lifecycle and readiness; Discovery and join contract; Self-host package interface; Save, migration and recovery service; Drain, reconnect and authoritative handoff; Operational telemetry and support contract; Profile configuration and destructive action controls |
| WP-M10-UX | Server browser state and freshness; Server setup and configuration; Accessibility, localization and support diagnostics |
| WP-1002 | Role and capability audit; Recovery grant and economy integrity; Audit tampering and incident reconstruction; Privacy inventory and export/deletion drill; Abuse and escalation rehearsal |
| WP-1003 | Measurement harness and reference hardware; Population and workload sweep; Client and network regression; Subsystem profiling and optimization loop; 24h soak and leak analysis; Capacity and hardware publication boundary |
| WP-1004 | Clean install and uninstall matrix; Compatibility and migration preflight; Backup and isolated restoration; Rollback and fault injection; Operator instructions and independent rehearsal |
| G-M10 | Integrated lifecycle and installation gate; Security and privacy gate; Measured closed beta envelope; Closed beta evidence and disposition |

## Cross-system ownership and failure boundaries
| Producer → consumer | Handoff |
|---|---|
| F-011 / persistence foundation → F-035 | Session and authoritative world epochs, durable cut and receipt, schema/content compatibility; no readiness on partial load. |
| F-029 / F-025 → F-035 / WP-1002 | Current capability, moderation and claim revisions, scoped query/commit, privileged outcome linked to audit; no ordinary-role recovery grant. |
| F-035 → WP-1003 / WP-1004 | Versioned lifecycle, health, actual workload counters, save/restore interface and immutable artifact hashes; no false health or missing metrics disguised as zero. |
| F-035 → WP-M10-UX | Filtered status/rules, freshness, typed failure, authorization; join and config confirmed only by actual server receipt. Sibling/earlier interfaces via approved fixtures, real integration at G-M10. |
| WP-1003 → G-M10 | Raw run and soak evidence with device, scene, content, actual client count and logical/synthetic workload separated; measured supported envelope only. |
| WP-1004 → G-M10 | Actual clean environment logs, original backup and isolated restore evidence, compatibility and rollback receipt; no destructive external execution. |
| WP-1002 → G-M10 | Actual role, tamper, recovery and privacy drill results, policy/incident correlation; unresolved legal or moderation authority remains blocker. |

## Acceptance and quality boundaries
5 original cases, 3 definitions, 3 assertions, 2 bundles and 8 exact UI slots; zero M10-specific embedded variants. Every case mapped to registered owner and gate. M10 is the closed beta operations and stability gate, not a new art/content milestone: M9 owns complete scoped presentation and M11 owns final release rehearsal. Preserve earlier scene, client, network, save, progression and accessibility regressions when affected, never transfer their registered ownership. M10 performance optimization cannot silently weaken simulation fidelity, reduce accepted content, disable critical effects or lower accepted thresholds. QSC-01–07 reference captures, actual audio/caption and accessibility remain required where applicable. No user enjoyment, actual hardware tier, external hosting, legal readiness or AAA certification inferred. All numeric targets provisional.
