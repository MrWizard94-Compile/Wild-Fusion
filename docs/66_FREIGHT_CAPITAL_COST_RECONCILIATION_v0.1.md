# Wild Fusion — Freight corridor capital-cost reconciliation
**Status:** Executed planning arithmetic, not operational gameplay proof.
[Revised fixture](../planning/economy-fixture.v0.2.json), [report](../planning/economy-report.v0.2.json), [reproduction tool](../planning/tools/economy-ledger-v0.2.mjs).

Reproduced historical v0.1 ledger exactly before changing the candidate freight corridor from 10 to 32 rail segments (40m to 128m). All other scenario inputs unchanged. Two revised runs identical. Direct incremental capital cost: 88 steel ingots and 44 concrete. The existing recursive acquisition ledger includes upstream recipes and serial generator fuel.

| Metric | Prior | Revised | Change |
|---|---:|---:|---:|
| Manual gathering seconds | 4091 | 4346 | 255 |
| Processing seconds | 20038 | 21399 | 1361 |
| Total serial work seconds | 24899 | 26515 | 1616 |
| Generator coal | 201 | 216 | 15 |
| Abstract electric energy kWh | 19.9344 | 21.6986 | 1.7642 |

| Raw acquisition | Additional units |
|---|---:|
| resource.stone | 33 |
| resource.iron_ore | 88 |
| resource.coal | 81 |
| resource.limestone | 15 |
| resource.water | 20 |

The 128m layout is a candidate commissioning corridor with speed limited by actual clear reserved distance, not guaranteed operation at maximum train speed. Station clearances, terrain, turns, train fuel, actual cargo deliveries, construction/support, equipment, maintenance, contests and ongoing demand are excluded. No actual map or player progression validated. Original fixture/report remain historical; revised scenario is a proposed overlay for D-26 and D-36, not a silent overwrite of the catalog. Re-run sustainability with integrated demand before accepting reserves. JS authoring execution, standalone Node and independent reproduction pending.

## Equipment consistency correction
[Player conflict contracts v0.2](../planning/player-conflict-contracts.v0.2.json) removes the contradictory starter tool 25-point restoration increment (now 10), states exact emergency filter-charge cost, and distinguishes protected hostile-intent transition from a paid equipment action. Earlier v0.1 kept for history, no approval implied.
