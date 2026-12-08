# Wild Fusion — Full-release quality and autonomous verification
**Status:** Draft quality contract, 2026-12-08. Extends 02, 03, 06, 07, 18–20.

## AAA-grade target
AAA is a quality ambition, not a measurable certification, team size, budget or guarantee. Judge the shipped experience against explicit quality attributes and approved comparator scenes/flows. Technical correctness alone cannot establish polish. All disciplines advance in parallel after dependency gates.

| Dimension | Minimum release evidence |
|---|---|
| Core fun and depth | Complete progression playthroughs, meaningful bottlenecks, alternate strategies, documented evaluator limitations |
| Visual coherence | Actual runtime captures for all reference scenes; no missing/temporary assets; consistent lighting/materials/animation |
| Interaction feel | Tested movement, building, inventory, combat, vehicle and diagnostics responsiveness, readable feedback and failure states |
| Audio | Actual in-game capture for all key actions, ambience and dense-factory mix; category controls, captions |
| Performance | Measured frame-time distributions, memory, load time, server cadence, bandwidth, hardware/settings/workload and soak tests |
| Persistence | Crash injection, transaction invariants, migration and restore drills; no known unresolved critical loss/duplication |
| Multiplayer | Concurrent conflict, permissions, network impairment, reconnect, abuse testing and profile-rule comprehension |
| Accessibility | Task completion with remapping, scaling, reduced motion, non-color/audio-only cues and supported resolution/input modes |
| Release operations | Clean install/update/uninstall, server package, version compatibility, backup rollback, support/admin docs and incident rehearsal |
| Content | All mandatory ledger IDs accepted, localization complete for declared languages, rights verified, no unreachable progression |

Set numerical targets for frame time, latency, memory, server load, crash/soak duration, usability and asset quality during planning/PoT, with exact workload and measurement protocol. Existing 02/03 targets remain provisional. Record mandatory minima, stretch goals, and evaluation rules. A failed mandatory gate cannot be waived by averaging another score. Distinguish evidence from expectation.

## Verification protocol
A test record contains requirement/test IDs, baseline commit, build/content hashes, environment, scenario seed, commands, raw output, observed metrics, expected threshold, pass/fail/inconclusive, reviewer and defects. A different review invocation reruns critical checks from clean state. Capture actual failures, not just summary text. No skipped, quarantined or flaky mandatory test counts as pass.

Automated suites: unit, property, integration, replay, deterministic economy simulation, fuzz/adversarial server requests, fault injection, save migration, network impairment, synthetic-client scale, visual regression, accessibility checks, installation and rollback. Agent playthroughs exercise routes and find defects; human-player enjoyment remains unverified unless real feedback exists. If a tool cannot see or hear actual output, route to a capable evaluator and withhold subjective acceptance.

## Release gates
M6 first playable; M7/M8 alpha system expansion; M9 feature/content complete with all required ledgers; M10 closed beta with stability/security/usability and recovery evidence; M11 release candidate; explicit 1.0 gate separate from Early Access. Release candidate may be produced autonomously under delegated authority; actual publishing requires pre-authorized account access, legal/commercial and operational policies. No public release claim while a required external condition is missing. Zero known critical defects; severe defects block unless their preauthorized classification and remediation rule explicitly permits a non-release milestone.

## Regression and recovery
Preserve last known good artifacts, versioned data and rollback scripts. Reproduce defect, classify severity, fix root cause, add regression, retest dependent systems and update evidence. On failed integration roll back/quarantine only affected package; never erase unrelated accepted history. A production gate opens when mandatory evidence is current and all dependencies accepted, not when a date arrives.
