# WILD FUSION
## Detailed Systems Design Package — Read Me and Execution Order

**Package version:** 0.1  
**Date:** 8 December 2026  
**Status:** Draft for design review; not production-locked  
**Parent baseline:** Master Plan v0.3, Project Charter v0.1, GDD v0.1, TDD v0.1, First Playable Specification v0.1, Production Roadmap v0.1.

## Purpose

This package translates the established game concept into detailed, testable design specifications. It extends rather than replaces the prior documents. The previous first-playable catalog remains the scope authority for the first playable; the larger catalogs below describe the intended growth path and must not be mistaken for immediate implementation scope.

## Included documents

| Document | Purpose | Primary consumers |
|---|---|---|
| `08_RESOURCE_ECONOMY_AND_RECIPE_CATALOG_v0.1.md` | Resource taxonomy, candidate catalog, production graph, recipes, machine families, balance rules | Game design, engineering, economy/content |
| `09_WORLD_GENERATION_AND_ENVIRONMENT_v0.1.md` | Setting, world structure, biomes, deposits, exploration, environmental systems | World design, engineering, art |
| `10_MULTIPLAYER_SOCIETY_AND_CONFLICT_RULES_v0.1.md` | Identity, groups, permissions, trade, territory, conflict, server profiles, abuse prevention | Game design, networking, moderation |
| `11_PLAYER_EXPERIENCE_AND_UX_SPEC_v0.1.md` | Onboarding, interaction, building, machine UI, diagnostics, maps, accessibility | UX, client, design, QA |
| `12_CONTENT_PIPELINE_AND_BALANCE_SPEC_v0.1.md` | Content schemas, art/audio pipeline, localization, balance workflow, data validation | Tools, content, engineering, QA |
| `13_DESIGN_DECISIONS_AND_VALIDATION_MATRIX_v0.1.md` | Decision states, open questions, evidence gates, prototype experiments | Project owner, leads, implementation agents |

## Authority and conflict resolution

1. Project Charter controls the product identity, non-goals, and scope governance.
2. First Playable Specification controls what belongs in the first playable.
3. GDD controls player-facing design intent.
4. TDD controls technical architecture intent, subject to proof-of-technology results and approved ADRs.
5. This package provides detailed candidate specifications. It cannot silently override the above.
6. An approved Architecture Decision Record (ADR) or Design Decision Record (DDR) supersedes a draft recommendation only for the decision it explicitly covers.

Where an earlier document leaves a choice open, this package may recommend a testable default. Such defaults are marked **provisional** until validated.

## Execution order

### Gate 1 — Review product/system boundaries

Review the economy, world, society, UX, and content documents together. Resolve contradictions before content implementation. Confirm that the first-playable scope remains limited.

### Gate 2 — Approve a first-pass content schema

Choose stable IDs, fields, validation rules, and versioning. Do not hardcode recipe quantities into machine behavior.

### Gate 3 — Validate the first production chain

Simulate the starting economy in a spreadsheet or deterministic headless test. Confirm that every required item has a source, every progression bottleneck has counterplay, and no recipe creates free net resources.

### Gate 4 — Validate the world-resource relationship

Ensure all essential resources have viable alternate acquisition routes and that no single region creates an unavoidable server monopoly.

### Gate 5 — Validate multiplayer rules with scenarios

Run solo, small-group, offline-owner, new-player, raider, defender, and moderator scenarios. Do not finalize raid timers or loss quantities without testing.

### Gate 6 — Prototype UX workflows

Create wireframes or greybox UI for inventory, construction, machine inspection, power/logistics diagnostics, map, permissions, and trade.

### Gate 7 — Freeze content for the first playable

Only content explicitly listed in the First Playable Specification is authorized for that milestone. New content requires a scope change with documented reason and displaced work.

## Recommended repository structure

```text
/docs
  /product
  /design
    /economy
    /world
    /multiplayer
    /ux
    /content
  /technical
  /production
  /adr
  /ddr
/content
  /definitions
    /items
    /recipes
    /machines
    /technologies
    /biomes
    /structures
  /localization
/tools
  /content-validator
  /balance-simulator
/tests
  /content-validation
  /economy-simulation
```

This is a logical recommendation, not a required directory layout until the repository/toolchain is selected.

## Definition of done for this package

- Each new system has a stated player purpose.
- First-playable scope is separated from future scope.
- Candidate data uses stable IDs and explicit versions.
- Provisional numbers are identified as tunable, not facts.
- Major exploits, edge cases, and failure states are recorded.
- Open decisions have an owner, evidence requirement, and decision gate.