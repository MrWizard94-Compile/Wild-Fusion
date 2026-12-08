# Wild Fusion — AI content factory and art production
**Status:** Proposed, 2026-12-08. Extends 12 and 19; no production art authorization.

## Pipeline
Brief → controlled generation → editable source → technical validation → import → runtime capture → independent art/audio review → revision → accepted manifest. Generate assets in coherent batches using approved style bible and shared materials/scale conventions. A concept image is not a usable mesh. A synthetic image is not proof of runtime rendering. Never inflate asset counts with empty placeholders or near-identical variants.

| Asset family | Required source and delivery | Validation |
|---|---|---|
| Environment kits | Editable mesh/material source, terrain/vegetation sets, runtime LODs/collision | Seams, scale, density, streaming, representative biome scenes |
| Industrial machinery | Meshes, materials, sockets, state animations, collision and interaction markers | Readable operating/starved/blocked/fault states, valid anchors, performance |
| Structures | Modular kit, supports, damage/repair variants, thumbnails | Snap compatibility, gaps, structural readability, construction ghost |
| Characters/fauna | Rigged source, mesh, materials, animation clips | Skin weights, contacts, silhouette, transitions, first-person/third-person consistency |
| Equipment/vehicles | Rigged/animated model, attachment points, audio/VFX hooks | Handling feedback, clipping, cargo visibility, LOD and network relevance |
| UI/branding | Editable vectors/layout tokens, icons, font rights, launcher/store art | Contrast, scaling, localization, consistent state semantics, runtime capture |
| Audio/music | Editable project/stems where feasible, lossless masters, runtime imports/metadata | Loop seams, clipping, spatial priority, loudness consistency, dense factory mix |
| VFX | Editable source, runtime variants, reduced-effects mode | Readability, effect budgets, accessibility, safe flashing |

Every asset manifest records ID, owner WP, generator/tool/version when available, input/reference rights, source and output hashes, dimensions, unit scale, LOD/collision/rig/material specs, runtime budget, screenshot/audio evidence, revisions, allowed use, license/attribution and dependencies. Uncertain rights block release; do not copy existing game content or imply exclusivity unsupported by applicable terms.

## Reference quality scenes
Starter camp at day/night; operating workshop close and distant; dense mature factory under load; wet or hazardous biome; regional freight movement; multiplayer construction/conflict and recovery. Produce captured scene, frame-time profile, UI readability review, lighting/material check, animation/audio review and accessibility variants. Establish representative hardware and measured budgets before mass generation; use accepted scenes as regression baselines.

## Tool limitations and batching
Test end-to-end toolchain on one representative asset per family before committing volume. Track acceptance yield, failed generations, repair time, source editability, export/import failures, and integration rework. If generation cannot produce production-ready geometry, rigging or audio, use an approved alternative procedural/agent-driven toolchain; do not downgrade final assets to temporary stand-ins. Batch size expands only after consistent passing results. Preserve rejected work and reasons. Final subjective quality judgments need explicit evidence and limitations; no model-generated praise substitutes for runtime inspection.
