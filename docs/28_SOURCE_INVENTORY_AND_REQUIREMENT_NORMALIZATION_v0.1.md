# Wild Fusion — Source inventory and requirement normalization
**Status:** Draft, v0.8; pinned baseline edb8dbfddb5008350d772189453fec7c761d4f95.

## Coverage
All 36 Markdown files at the starting baseline are represented by six immutable source-index shards, totaling 7,765 nonblank source lines. Every entry records source path/blob, one-based line, heading path, kind and literal retrieved text. IDs are revision-scoped (blob prefix and line). Blank lines are omitted, not semantic paragraphs. The navigation/history shard marks older or navigation documents separately. The current 44-decision JSON registry is a separate existing projection, not a Markdown source. These indexes are retrieval aids, not accepted requirements; code fences, headings, examples, duplicated addenda and historical language must not become requirements automatically. Git blob identity pins the revision; do not use line IDs as long-lived requirement IDs.

## Semantic normalization protocol
For every source entry classify normative, candidate, historical, explanatory, example, duplicate, structural, or unresolved. A normalized requirement gets a stable R-ID, source references, authority, milestone, scope, dependencies, test ID, acceptance condition and status. Multiple source statements may map to one R-ID; split compound statements as needed. Link all exclusions and conflicts to their resolution. Preserve every disposition in a reviewable map; no claim of full semantic coverage until each relevant source line has a disposition and independently sampled audit. Re-index changed sources and preserve old IDs as provenance. A missing requirement, unknown source authority, unresolved contradiction or unassigned mandatory test prevents freeze.

## Initial high-priority normalized requirements
- **R-001** — AI-only production; no routine human decision after freeze (21 operating contract; charter 0.2 §13; PLAN-010). Acceptance: A fresh agent completes each delegated dry-run without director guidance.
- **R-002** — Plan and scope freeze before game code (charter 0.2 §16; 25; PLAN-010). Acceptance: Gate verifies all prerequisites and no implementation authorization before freeze.
- **R-003** — No fabricated evidence or self-review represented as independent (21; 24; ALL). Acceptance: Evidence records link raw outputs, actor/reviewer and hashes; negative fixture rejected.
- **R-004** — First playable remains one biome, compact region and bounded catalog (02 §3,6; M6). Acceptance: Content manifest rejects all excluded families; 2–4 real network clients verified.
- **R-005** — Server authoritative valuable transactions (05 §5,8; 20 §3; M2). Acceptance: Invalid client request, replay and concurrent mutations cannot invent state.
- **R-006** — Unique ownership and no resource loss/duplication in normal operations (05 §5; 20 §3; M3). Acceptance: Property tests for transfer, production, retry, blockage and removal.
- **R-007** — Durable snapshot/journal or proven equivalent (05 §9; 03 POT-05; M4). Acceptance: Crash at every declared commit boundary, restore valid committed state.
- **R-008** — Core progression not dependent on rival monopoly or PvP (01 §10; 09 §5; 10 §9; M7). Acceptance: Seeded alternate source paths and solo journey through core tiers.
- **R-009** — Industrial automation central; useful payoff (01 G1; 02 §7; 04 §4; M6). Acceptance: New player automates part output and expands factory.
- **R-010** — Status feedback explains blockers and actions (11 §7–8; 19 §4; M6). Acceptance: Seed input/power/output faults; resolve through UI.
- **R-011** — Placement atomic, permissions server-side (14 §4; 02 §9; M6). Acceptance: Concurrent overlap/retry/disconnect leaves one valid build and cost.
- **R-012** — No routine total wipe/default profile indefinite lockout (10 §8; 15 §8–9; M8). Acceptance: Offline defender, new player, group-size and recovery tests.
- **R-013** — Region handoff preserves single owner (16 §12; 20 §3; M7). Acceptance: Crash and duplicate request at each handoff stage.
- **R-014** — Hazards telegraph and provide mitigation (17 §7; 19 §7; M7). Acceptance: Warning, countermeasure and recovery tested; propagation bounded.
- **R-015** — Accessibility baseline is mandatory (19 §9; 11 §13; M6+). Acceptance: Remap, scale, captions, non-color-only cues, reduced motion persist.
- **R-016** — All launch assets real, usable, original/rights-cleared (12 §9; 23; 24; M9). Acceptance: Source/export manifests, runtime capture, rights and quality review.
- **R-017** — No critical data-loss/security/progression blocker at release (06 M11; 24; 1.0). Acceptance: All mandatory fault, security and progression suites pass.
- **R-018** — Performance measured, no untested claims (03 §7; 05 §16; M5+). Acceptance: Hardware, scene, settings, workload, p95/p99, raw results.
- **R-019** — Stable IDs, versioned content and migration (12 §3,8; 05 §10; M3). Acceptance: Invalid IDs fail build; old saves migrate or fail safely.
- **R-020** — Operational backup, restore and rollback (18 §7–8; 24; M10). Acceptance: Independent restore and update/rollback drill.
- **R-021** — Separate 1.0 completion from Early Access (24; charter 0.2 §17; 1.0). Acceptance: All frozen feature/content/asset gates passed; no missing advertised content.
- **R-022** — Git history preserved and published (charter 0.2 §13; 21; ALL). Acceptance: Verified remote main/staging only; no dangling PR or destructive rewrite.
- **R-023** — No unauthorized spending/publication (21; charter 0.2 §13; ALL). Acceptance: Capability and authorization check; produce private release-ready fallback.
- **R-024** — No arbitrary executable modding without proven sandbox (12 §15; D-16; POST-1.0). Acceptance: Threat-model/security tests and explicit scope acceptance.
- **R-025** — No irreversible unlogged admin grants (18 §6; D-34; M10). Acceptance: All mutation audit records; unauthorized grant rejected.
- **R-026** — No unsupported subjective human satisfaction claims (21; 24; ALL). Acceptance: Distinguish agent task evidence from actual external playtest feedback.

## Next gate
The 26 initial cross-system requirements are deliberately not a full semantic extraction. Continue by discipline and assign exact source IDs and concrete verification IDs; audit all 7,765 entries, filter repeated historical material, and extend the conflict ledger. PLAN-002 remains in progress.
