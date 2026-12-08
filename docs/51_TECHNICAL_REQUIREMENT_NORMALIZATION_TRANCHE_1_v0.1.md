# Wild Fusion — Technical semantic requirement normalization, tranche 1
**Status:** Partial semantic review. [Requirements v0.4](../planning/requirements.v0.4.json), [tests v0.3](../planning/tests.v0.3.json).

Reviewed TDD 05 lines 125–351 (sections 5–10.3) at blob 775cf6b6b6cdbac6916acb0f96a57b3aff302677. 146 nonblank lines, 108 mapped, 38 structural, 0 unresolved. 18 additional candidate obligations, not a full-document or full-repository semantic audit.

| ID | Requirement | Test families | Explicit WP links |
| --- | --- | --- | --- |
| R-073 | Authoritative simulation cadence independent of render frame rate; choose multi-rate schedule by evidence; cancellation/replacement for scheduled events | T-POT-ENGINE, T-SERVER-PERF, T-TRANSACTIONS | WP-302, WP-501 |
| R-074 | Machine jobs validate recipe/access/inputs/output/power, identify operations and commit once, emit state and persist atomically to valid pre/post state | T-TRANSACTIONS, T-SAVE-CRASH | WP-302, WP-F-006, WP-F-007 |
| R-075 | Enforce stacks, nonnegative quantities, atomic transfers, single ownership, auditable consumption, idempotent requests and reconciled UI | T-TRANSACTIONS, T-UX-ACCESS | WP-301, WP-F-004 |
| R-076 | Use suitable hybrid graph/buffer representations instead of independently replicated every-item entities; bound queues and never silently drop critical transactions | T-SERVER-PERF, T-TRANSACTIONS, T-LOGISTICS | WP-302, WP-501, WP-F-017 |
| R-077 | Use selective reproducible arithmetic where needed without requiring global deterministic lockstep | T-TRANSACTIONS, T-POT-ENGINE | WP-301, WP-502 |
| R-078 | Conveyor graph has lane capacity/rate, junctions, connect/disconnect, block/unblock, removal, serialization and cross-region links; invalidate affected portions where practical | T-LOGISTICS, T-SAVE-CRASH | WP-F-007, WP-F-017, WP-403 |
| R-079 | Logical electrical graph generation/demand/capacity/storage/priority, event-driven topology/load updates; no waveform emulation | T-POWER | WP-303, WP-F-018 |
| R-080 | Fluid network uses typed volume/throughput not particle simulation; mixing/pressure/loss only if justified | T-FLUID | WP-F-019 |
| R-081 | Road and rail use separately justified replication/simulation strategies; presentation does not own cargo | T-CARGO, T-RAIL | WP-F-024, WP-F-030 |
| R-082 | Stable region IDs and versioned metadata; active/warm/dormant/unloaded state, stable persisted boundary endpoints, load-order independence with one side dormant | T-WORLD-SEED, T-SAVE-CRASH, T-CARGO | WP-401, WP-403 |
| R-083 | Heightfield/localized deposits, versioned terrain deltas; explicit migration or compatibility, no silent regeneration; voxel only after evidence | T-WORLD-SEED, T-CONTENT | WP-401, WP-F-020 |
| R-084 | Authoritative intent, selective prediction, reliable valuable state, relevance/privacy filtering and initial bulk sync; static definitions versioned | T-NETWORK, T-SOCIETY | WP-201, WP-202, WP-F-011 |
| R-085 | Every message contract declares direction, authority, ordering/reliability, size, rate, validation, version and audit policy | T-NETWORK, T-ADMIN | WP-202, WP-F-011 |
| R-086 | Idempotent valuable requests; authenticated reconnect reconciles stale client state; validate range, cooldown, tool, ownership, movement, rates, lengths and preconditions | T-NETWORK, T-TRANSACTIONS | WP-201, WP-202, WP-F-011 |
| R-087 | Persist world/region/player/structures/jobs/graphs/permissions/audit/events/trade; choose storage via measured recovery | T-SAVE-CRASH, T-OPERATIONS | WP-402, WP-F-011 |
| R-088 | Distinguish critical, periodic and reconstructible durability; no irreversible success acknowledgement before declared durable commit | T-SAVE-CRASH, T-TRANSACTIONS | WP-402, WP-F-011 |
| R-089 | Controlled snapshot/journal, checksums/versions, committed replay, safe compaction, repeatable backed-up migration with restore path | T-SAVE-CRASH, T-OPERATIONS | WP-402, WP-1004 |
| R-090 | Stable IDs independent of names/paths; CI validates fields, uniqueness, refs, recipe legality, quantities, cycles, assets and schema; data-driven values with stable specialized behavior | T-CONTENT | WP-301, WP-F-016 |
Prior candidate register retained, reverse test links updated. Source line anchors and exact excerpts preserved. Compound source lines can contain further obligations. Remaining TDD sections, PoT, GDD and domain specs must receive separate review. Distinguish original risk IDs such as R-15 in 07 from normalized requirement R-015; do not alias namespaces.
