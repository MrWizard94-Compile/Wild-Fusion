# Wild Fusion — Coarse spatial resource access and reserve sizing
**Status:** Executed planning-only lattice experiment, not world generation or accepted geography. [Fixture](../planning/spatial-access-fixture.v0.1.json), [report](../planning/spatial-access-report.v0.1.json), [tool](../planning/tools/spatial-access-screen.mjs).

## Method
- One extraction-site slot per 256m cell, one blocked site per resource in sizing (not simultaneous route blockade). All placed sites must be reachable from both start cells along cardinal passable cells. Distinct cells imply distinct 256m logical regions in this fixture only.
- Entire priced capital + 30-day operating demand evenly apportioned over 30 abstract days to compare capacity; deliberately smooths capital timing, NOT a valid progression schedule or actual active-world time model.
- All finite sites in this screen are hypothetical public rotating reserve slots; ordinary private finite deposits not represented. Renewables use capped daily regrowth. No placement on obstructed cell or spawn cell. No actual heightfield, travel speeds, claims, terrain masks, station geometry, inventory or player count promise.
- Compare existing geothermal-only sulfur against proposed secondary coal-basin site. At least two compatible biomes among actual selected sites where feasible; sulfur must have two biomes for alternate-biome option. No change to base catalog.
- Spatial selection deterministic greedy by scarcity and shortest max distance to both starts, then stable cell index; a failed packing may reflect algorithm, not impossibility. No re-roll accepted failed seeds. No guarantee of independent paths, public corridor width or usable gameplay terrain.
100 fixed seeds for each of 24 combinations: two extents, three cohorts, shared versus independent capital, two sulfur options. One slot per cell is a deliberately restrictive screening assumption. No failed seed discarded. All results repeated identically. Zero-source and blocked-spawn negative fixtures detect failure.
## Results
| Extent | Cohort | Capital | Sulfur alternative | Required sites | Passing seeds | Worst reachable site path (m, passing only) |
|---:|---:|---|---|---:|---:|---:|
| 4096 | 1 | shared | geothermal only | 35 | 100/100 | 4096 |
| 4096 | 1 | shared | coal + geothermal | 35 | 100/100 | 3840 |
| 4096 | 1 | independent | geothermal only | 35 | 100/100 | 4096 |
| 4096 | 1 | independent | coal + geothermal | 35 | 100/100 | 3840 |
| 4096 | 4 | shared | geothermal only | 44 | 100/100 | 4096 |
| 4096 | 4 | shared | coal + geothermal | 44 | 100/100 | 3840 |
| 4096 | 4 | independent | geothermal only | 48 | 100/100 | 4096 |
| 4096 | 4 | independent | coal + geothermal | 48 | 100/100 | 3840 |
| 4096 | 8 | shared | geothermal only | 48 | 100/100 | 4096 |
| 4096 | 8 | shared | coal + geothermal | 48 | 100/100 | 3840 |
| 4096 | 8 | independent | geothermal only | 60 | 100/100 | 4096 |
| 4096 | 8 | independent | coal + geothermal | 60 | 100/100 | 3840 |
| 8192 | 1 | shared | geothermal only | 35 | 100/100 | 7680 |
| 8192 | 1 | shared | coal + geothermal | 35 | 100/100 | 7424 |
| 8192 | 1 | independent | geothermal only | 35 | 100/100 | 7680 |
| 8192 | 1 | independent | coal + geothermal | 35 | 100/100 | 7424 |
| 8192 | 4 | shared | geothermal only | 44 | 100/100 | 7680 |
| 8192 | 4 | shared | coal + geothermal | 44 | 100/100 | 7424 |
| 8192 | 4 | independent | geothermal only | 48 | 100/100 | 7680 |
| 8192 | 4 | independent | coal + geothermal | 48 | 100/100 | 7424 |
| 8192 | 8 | shared | geothermal only | 48 | 100/100 | 7680 |
| 8192 | 8 | shared | coal + geothermal | 48 | 100/100 | 7424 |
| 8192 | 8 | independent | geothermal only | 60 | 100/100 | 7680 |
| 8192 | 8 | independent | coal + geothermal | 60 | 100/100 | 7424 |
A pass means only simplified access/packing and smoothed reserve demand, not feasibility of terrain or a shipping map. Existing sulfur-only alternative does not resolve EW-02 even when packing passes. Alternative coal-basin sulfur remains proposed. Worst path is cardinal lattice length, not actual player travel. No exact disjoint routes, actual public corridors, seed fairness or real site capacity proven.
## M6 starter screen
100/100 seeds met the candidate local-cell capacity screen: all six starter resources within 180m lattice path, enough min-capacity nodes for S0/S1 acquisition (including starter tool purchase) with one site unavailable, and reachable remote-distance cell 250–450m. Remote cell is not an actual deposit placement. No reserve renewal in M6. No buildability, time-to-payoff, or actual M6 procedural layout proven. 
## Next actual test
Use versioned world generator, real heightfield and travel graph, independent public corridor masks, placement and claim rejection, finite capacities, stage-specific acquisition and accessibility. Compare both extents and 128/256/512m simulation regions independently of lattice spacing. Preserve failures and rerun exact seeds after changes; D-07/08/15 remain open. External Node reproduction and independent review pending.
