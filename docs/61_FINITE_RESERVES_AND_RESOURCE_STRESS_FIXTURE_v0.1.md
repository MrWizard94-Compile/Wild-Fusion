# Wild Fusion — Finite reserves and long-term resource stress fixture
**Status:** Candidate reserve policy and executed arithmetic, not actual game sustainability. [Contract](../planning/resource-sustainability-contract.v0.1.json), [fixture](../planning/resource-sustainability-fixture.v0.1.json), [report](../planning/resource-sustainability-report.v0.1.json), [tool](../planning/tools/resource-sustainability.mjs).

## Persistent-world design problem
The existing finite map and finite deposits are not by themselves sufficient for indefinite persistent play. Preserve ordinary finite deposits; compare a fixed, explicitly communicated public reserve mechanism that introduces distinct finite seam instances after a depletion cooldown. Regrowth is a separate bounded scheduled source, not a load/reset exploit. The proposal is subject to D-07/08/10/36; it must never erase buildings, bypass claims or spawn materials directly into inventory. No M6 scope expansion. M7+ public reserve sectors with prevalidated compatible terrain, independent access routes and fixed extraction slots. A fully depleted reserve slot may generate one new finite instance after 24 active-world hours candidate, with versioned ordinal, stable ID, scheduled server authority and maximum quantity from original deposit definition. Old node tombstone retained; no regeneration inside a player build, no displacement of claim or cargo, no unbounded new world extent. Expose clearly as a rotating public reserve mechanism distinct from finite private nodes. If eligibility/geometry fails, block and report capacity problem; never spawn resources to silently satisfy demand. Reserve slots count against map and performance envelope.

## Executed planning experiment
Prior seven-stage raw acquisition budget per player evenly apportioned across 30 active days, plus an independent 10-minute-per-day full starter iron chain (120 ore, 40 coal) and 2 scrap repair allowance per player. This intentionally stacks workloads; not predicted gameplay, population promise or actual economic demand. No M6 renewal mechanism.
Use minimum catalog capacity at each site, two sites per resource initially, compare no renewal, reserve policy and loss of one site. Find smallest fixed site count (2–128) in this arithmetic fixture that serves all demand with one site unavailable. Repeated run identical; zero-source negative fixture reports all demand unserved. No mixed-unit sum.

| Hypothetical cohort | Resources short, finite-only | Resources short, two reserve sites | Resources short, one site unavailable | Sized fixture all served |
|---:|---:|---:|---:|---|
| 1 | 4 | 2 | 5 | yes |
| 4 | 8 | 3 | 9 | yes |
| 8 | 10 | 5 | 11 | yes |

| Raw resource | 1-player minimum sites | 4-player minimum sites | 8-player minimum sites |
|---|---:|---:|---:|
| resource.wood | 2 | 2 | 3 |
| resource.stone | 2 | 3 | 3 |
| resource.iron_ore | 5 | 9 | 15 |
| resource.copper_ore | 3 | 5 | 6 |
| resource.coal | 4 | 6 | 7 |
| resource.scrap | 3 | 3 | 4 |
| resource.water | 2 | 2 | 2 |
| resource.silica | 2 | 3 | 3 |
| resource.limestone | 2 | 2 | 3 |
| resource.sulfur | 2 | 2 | 2 |
| resource.crude_oil | 2 | 3 | 3 |
| resource.biomass | 2 | 2 | 2 |
| resource.bauxite | 2 | 3 | 3 |
| resource.rare_earth_ore | 3 | 3 | 4 |

This is evidence that fixed site counts must be sized to declared demand, not a promise of supported population or even a map that can contain these sites. Actual generation, public accessibility, transport, replenishment rate, fairness, labor, sustained demand, resource scarcity and runtime performance remain untested. Prior quantity ledger excludes equipment and new rail corridor. New candidate 32 segments rather than 10 adds 88 material.steel_ingot and 44 material.concrete directly, before upstream production, fuel, transport and station changes. No full economy re-run claimed.

## Reproduce
`node planning/tools/resource-sustainability.mjs` from repository root. The function was executed in current JS authoring environment twice; standalone Node invocation and independent review pending. M7-018 describes real later test and does not pass from this arithmetic result. 
