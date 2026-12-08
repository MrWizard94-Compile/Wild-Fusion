# Wild Fusion — Asset ownership and deliverable-slot registry
**Status:** Draft. [Structured asset ownership](../planning/asset-ownership.v0.1.json). Source 23, 32–39, 42–43.

All 241 existing candidate asset bundles (237 prior + 4 integration extensions) decomposed into 1292 deliverable slots, each with stable ID, exactly one owning work package, scope, description, role and evidence obligation. ART 987, AUDIO 173, UX 132. These slots are requirements for outputs, not individual file counts, and none is produced. Assign machine/vehicle explicitly named sound-set outputs to audio; UI/project bundles to UX; asset source, geometry, icons, animation and technical metadata to art. Generic hooks are integration metadata, not duplicated sound files. Shared asset interface changes require integration lease. Actual file paths, source/export formats, reuse mappings, content hashes, rights, exact quality budgets and art revision still pending D-35/D-33/PLAN-006.

## File-level contract
Canonical file ID, owner WP, purpose, dependency slots, source/export path and hash, version, generator/tool version and inputs/provenance, license/use terms, format/units/dimensions, LOD/collision/rig/material/texture/audio settings as applicable, runtime budget, runtime capture and independent review verdict. A reused file is referenced by canonical ID/version/hash; never duplicated as new accepted output. A conflicting owner or path claim blocks integration. Source and runtime exports may differ; verify mapping and importer. A bundle is accepted only when every mandatory slot resolves to validated file(s) or explicit permitted reuse and all applicable tests pass. No placeholder, missing rights or prose-only evidence. IC-011 remains open until actual file-level inventory and references exist.

## Scope and assignment
- M6: 68 bundles.
- M7: 135 bundles.
- M9: 18 bundles.
- M8: 18 bundles.
- M10: 2 bundles.
Use producer to expand bundle slots into atomic work packages after style/tool probe and before volume production; ensure exact write set, output IDs and budget. M6–M9 separate art/audio/UX streams; M10 UI owner exists for server screens. For reused/cross-discipline asset acceptance, integrate actual source, export, hooks and runtime evidence together at milestone gate. No claimed final file count.
