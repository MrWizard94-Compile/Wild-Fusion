# Wild Fusion — Staged geography, corridor resilience and shared haul sensitivity
**Status:** v0.20 candidate planning evidence only. Baseline `1c1b02b6979e7bc80f6b3a611e0e7defa09cdbcc`. [Fixture](../planning/staged-geography-fixture.v0.1.json), [report and row shard index](../planning/staged-geography-report.v0.1.json), [reproduction tool](../planning/tools/staged-geography-screen.mjs).

## Method
Carry forward staged shared site counts (46/49/51). 100 predeclared seeds, two extents (4096/8192m), two sulfur options, two masks, three cohorts, two policies = 4800 evaluations. Historical mask protects both start rows and one column; unprotected mask exempts only two start cells. Greedy nearest minimizes max lattice distance to both starts; resilient greedy restricts candidates to sites with two internally vertex-disjoint paths from each start. Distinct cells, no reroll, fixed seed stream, same scarcity and biome preferences. Vertex-biconnected components of at least three cells reject bridges. All selected sites must have resilient access from both starts: sufficient for one nonendpoint corridor-cell loss plus one site unavailable per resource, preserving start cells and treating unavailable sites as extraction-only, not physical obstruction. No correlated hazards or physical road geometry proven. 1566 small-grid pair classifications checked against exhaustive vertex deletion and adjacent-edge alternate path oracle. Two executions identical.

| Mask | Placement | Packed | Resilient | Resilient + candidate ratio ≤2 |
|---|---|---:|---:|---:|
| historical_protected | nearest | 1200/1200 | 908/1200 | 0/1200 |
| historical_protected | resilient | 1200/1200 | 1200/1200 | 0/1200 |
| unprotected | nearest | 1194/1200 | 654/1200 | 4/1200 |
| unprotected | resilient | 1164/1200 | 1164/1200 | 8/1200 |

Only 12/4800 meet both resilience and the candidate ratio comparing nearest normal path distances from each start per resource. Ratio uses exact lattice distance before rounding for report purposes (integer step ratios at these extents cannot round from >2 to 2). This indicates a placement objective gap, not observed player unfairness. Greedy failure is not infeasibility proof. No accepted world size, geography or population. Geothermal-only sulfur still leaves EW-02 unresolved; alternate coal-basin sulfur remains a proposal, not catalog change.

## Shared haul sensitivity
For each packed layout, one hypothetical common hub at each start evaluated separately. For each solid resource/day, dedicated round trips to second-nearest selected site (nearest extraction unavailable), one cart or truck serializes all orders; no independent parallel delivery budgets. Site throughput assumed unlimited for this haul calculation. Normal unobstructed paths after initial mask, no additional corridor detour. Catalog vehicle candidates: cart 16 slots/12m/s, truck 48 slots/20m/s, rough speed factor 0.5, load/unload 4 items/s each, fuel 1/2 units/km. 1 and 16 items per slot are hypothetical packing sensitivities, not catalog stack rules. No stage unlock, actual extraction, queues, warehousing, refuel, fuel production, road or vehicle construction, maintenance, multi-stop pooling or actual player session. Fuel is fractional distance-implied consumption, not committed debit. Fluids excluded from haul, reported separately in liters. Not a global routing lower bound or integrated inventory simulation.

Unprotected mask, resilient placement, geothermal-only sulfur; p95 peak-day minutes among passing resilient seeds with 16 items/slot:
| Extent (m) | Cohort | Resilient seeds | Cart min | Truck min | Truck worst day fuel units |
|---:|---:|---:|---:|---:|---:|
| 4096 | 1 | 95/100 | 128 | 70 | 73.728 |
| 4096 | 4 | 95/100 | 121 | 69 | 67.584 |
| 4096 | 8 | 95/100 | 125 | 71 | 71.68 |
| 8192 | 1 | 99/100 | 234 | 120 | 159.744 |
| 8192 | 4 | 99/100 | 212 | 113 | 154.624 |
| 8192 | 8 | 99/100 | 222 | 117 | 154.624 |
Larger world can improve packing while increasing haul burden. Fuel per day can exceed one tank; model no replenishment, therefore not feasibility proof. Do not add this fuel to prior operating-cost allowance without replacing overlapping travel assumptions. No policy selected.

## Provisional implementation contracts
- GEO-01: Persist seed, generator version, all attempts and failure reasons. Separate placement, terrain, navigation, ownership and evidence. Never silently discard failed predeclared seeds.
- GEO-02: Actual terrain must prove independently usable public routes to essential extraction sites from each authorized start, graph based on real clearance/grade. Reject claims or building that sever mandatory access; revalidate after changes. Separate corridor cut, extraction outage and correlated hazard scenarios.
- GEO-03: Track quantity, discovery/unlock, capacity and route distance by stage/profile. Verify M6 pad footprint and remote boundary separately; no M7 reserve renewal or truck/rail in M6.
- GEO-04: Scheduler shares finite carrier and worker budgets across orders, typed payload, handling time, fuel escrow, refill path, return journeys and recovery. Compare stockpiling and just-in-time with integrated source and warehouse ledgers. Reject premature vehicle use; charge infrastructure, canister, maintenance and fuel production.
- GEO-05: Fairness report normal and outage path distance, travel time, stock/throughput and earliest legal recovery per start/profile, p50/p95/worst and failures; compare independent and shared settlements, no human satisfaction inference.

## Provisional verification proposals
GV-01 bridge/cycle/isolated spawn and actual claim-blocker; GV-02 remove one corridor and extraction site with protected endpoints, assert accessible quantity; GV-03 start fairness and stage unlock plus safe sulfur access; GV-04 shared carrier, typed slots/canisters, fuel and unlock constraints; GV-05 deterministic seed replay, topology edits and reduced-graph independent oracle. These IDs are not normalized requirements, registered cases or runtime evidence.

## Remaining
Actual terrain, road widths, hazard regions, post-cut detour costs, independent staged settlement sizing, stage discovery, joint source-to-stock-to-carrier ledger, warehouse capital, fluid delivery, fuel feedback, full recipe output/residue conservation and actual active-world clocks remain open. Five contracts/five cases proposed, registry counts unchanged. All ten PLAN gates open. No production authorization. Standalone Node replay and independent review not yet established.
