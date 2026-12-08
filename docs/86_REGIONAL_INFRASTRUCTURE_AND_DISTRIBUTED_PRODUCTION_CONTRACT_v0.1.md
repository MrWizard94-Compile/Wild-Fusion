# Wild Fusion — Regional infrastructure and distributed production (v0.25)
**Status:** Candidate synthetic evidence only. Input `648f3827723a65f9b69980fa64127163cd6c4ad0`. [Fixture](../planning/regional-infrastructure-fixture.v0.1.json), [report](../planning/regional-infrastructure-report.v0.1.json), [replay](../planning/tools/regional-infrastructure-screen.mjs).

## Comparison
384 cases: 24 preserved seed-1 resilient layouts, two independent hub profiles, two delivery windows, four policies. Truck with unapproved sealed-canister alternative only. Historical v0.24 adjusted demand, not v0.23 useful-output workload. Same second-nearest source by lattice distance, stable cell tie; BFS independently reconstructs all path distances. Direct coverage reproduces prior aggregate case counts. All sources and home fuel assumed available, no paid commissioning or actual terrain. No additional corridor cut.

One candidate intermediate depot selected among unoccupied reachable cells by most formerly range-ineligible resources reachable, then combined path distance, hub distance and stable ID. Direct eligible trips unchanged. Both hub/depot and depot/source round trips must fit tank with 20% reserve. One serial truck; dedicated fuel shuttles deliver whole coal from home first. Eight candidate fuel slots; fractional unused stock carried. Relay refills at depot after outbound leg and source loop; home replenishes final return and shuttle consumption. Actual travel debited; separate depot delivered/used/remaining ledger. 1s per consumed coal unit refill sensitivity. Home fuel externally supplied, no actual extraction, initial reserve, depot power or maintenance. If entire window fuel exceeds cap, reject relay orders; no retries.

| Policy | Complete | Complete + peak ≤30 min | Uses relay | Maximum road tiles |
|---|---:|---:|---:|---:|
| direct_rough | 48/96 | 0 | 0 | 0 |
| direct_engineered | 48/96 | 0 | 0 | 3968 |
| relay_rough | 88/96 | 0 | 48 | 0 |
| relay_engineered | 88/96 | 0 | 48 | 5376 |
Relay rescued 40 direct failures and lost 0 direct passes. 40 complete rough relay cases required fuel shuttles. Engineered direct reduces peak work in 48 complete direct cases. No accepted policy. Do not reward incomplete delivery.

## Capital
Engineered speed factor 1 vs rough 0.5; same distance fuel rate. Union of traversed coarse edges converted to 4m road tiles, each 4 concrete +4 stone; count distinct edges once. Bare area only, no grade/turns, junctions, bridge, claims or construction route. Depot incremental capital includes freight depot, generator, basic storage; no network, depot operation or construction time. Costs not debited, no ROI/affordability proof.

Example 8192m unprotected solo geothermal-only hub A seven-day:
| Policy | Complete | Fuel units | Peak min | Road tiles | Fuel shuttle trips |
|---|---|---:|---:|---:|---:|
| direct_rough | no | 264.192 | 78 | 0 | 0 |
| direct_engineered | no | 264.192 | 47 | 1920 | 0 |
| relay_rough | yes | 722.944 | 201 | 0 | 7 |
| relay_engineered | yes | 722.944 | 106 | 4352 | 7 |
The two complete variants deliver the same orders; the incomplete ones are not comparable on fuel efficiency. Per-case capital and 10752 window records retained in report package.

## Local processing and pipes
15 exact recipe vector comparisons (five recipes ×1/25/100 batches) compare imported inputs to exported outputs including residue. Candidate stack limits and nonstacking fluid canisters; no free source-side input. At 100 batches:
| Recipe | Input slots | Output slots | Process seconds | Energy kW-seconds |
|---|---:|---:|---:|---:|
| recipe.iron_ingot | 5 | 4 | 2000 | 0 |
| recipe.iron_ingot_electric | 4 | 4 | 1500 | 9000 |
| recipe.plastic | 60 | 5 | 2500 | 25000 |
| recipe.rubber | 33 | 4 | 2500 | 20000 |
| recipe.rare_earth_concentrate | 28 | 5 | 3000 | 24000 |
Not actual route savings. Smelting does not reduce iron ore to fewer iron ingots, but may relocate fuel, power and labor. Chemistry converts liquid freight to solids, but costs energy, additional inputs, waste storage and machine capital. No source proximity assumed. Pipe sensitivity prices 96 paths by length at 2m/segment, 1 component.pipe each; maximum 2944 segments. No flow/pump/pressure/commissioning proof.

## Candidate contracts
- REG-01: Persist and validate real centerline, grade, width, support, turning, claims and stage access. Charge unique infrastructure segments; revalidate topology changes.
- REG-02: Finite authorized depot fuel ledger; fuel supply orders pay their own fuel, travel and handling; reserve every leg/return; no free refueling or reserve duplication.
- REG-03: Matched complete throughput, workload, paid capital, recurring cost, recovery and player journeys govern topology selection. Never reward incomplete delivery.
- REG-04: Local production requires explicit source proximity, station, inputs, output/residue buffers, workers, energy, maintenance and unlock. Rederive demand, container returns, no silent raw credit.
- REG-05: Separately typed pipe network, finite flow, pump energy, tank capacity, isolation, recovery and commissioning; no fluid before accepted unlock.
- REG-06: Preserve failed candidates, same-outage tests, positive controls, independent accounting and graybox evidence before adoption.

Proposed RV-01 route uniqueness/actual grade and turn rejection; RV-02 finite depot supply and restart; RV-03 paid capital and matched throughput; RV-04 local material/residue ledger; RV-05 typed pipe isolation and failures; RV-06 stage-specific integrated regional trial. Not registered requirements/cases. Two identical executions, formula and positive controls; standalone Node/independent reviewer outstanding. All ten gates remain open. No production authorization.
