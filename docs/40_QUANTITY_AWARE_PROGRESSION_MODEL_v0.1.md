# Wild Fusion — Quantity-aware progression planning model
**Status:** Executed planning arithmetic, no gameplay implementation. [Fixture](../planning/economy-fixture.v0.1.json), [report](../planning/economy-report.v0.1.json), [planning script](../planning/tools/economy-ledger.mjs).

## Method
From empty inventory and starter access, recursively acquire inputs, reserve each input immediately (debit from available stock), construct required station and unlock research. Exact integer quantities, batch surplus and byproducts retained, raw gathering rounds to full yield actions. Serial powered operations use 10 kW generator, one coal per 60 active seconds, carrying remaining fuel time. Includes all seven stage capital costs and three project contributions; one 2 km trip charged fuel. No optimizer. Two same-invocation runs identical; negative fixture removing iron recipes rejected (no recipe material.iron_ingot). First attempt exposed a reservation-order bug, corrected before report generation. No independent review or game execution.

| Stage | Serial activity | Generator coal | Vehicle coal |
| --- | --- | --- | --- |
| S0_arrival | 0h 0m 59s | 0 | 0 |
| S1_workshop | 0h 8m 38s | 2 | 0 |
| S2_settlement | 0h 13m 6s | 3 | 0 |
| S3_regional | 0h 55m 13s | 26 | 4 |
| S4_specialization | 1h 13m 34s | 36 | 0 |
| S5_society | 0h 7m 41s | 3 | 0 |
| S6_civilization | 4h 15m 48s | 131 | 0 |

Total modeled serial gathering + production + research 6h 54m 59s; 201 generator coal; 4 vehicle coal; 12 unlocked technology nodes; 19.9344 kWh logical demand. This is not a playtime estimate, lower bound, or benchmark. Travel, construction duration, player concurrency, actual capacity, equipment, placement, power topology and runtime project trials excluded. Endgame contribution/material readiness only; freight cargo reserved in aggregate stock, not transported. No sustainable economy proof.

## Resource budgets
| Raw item | Acquired quantity | Minimum max-capacity deposits |
| --- | --- | --- |
| resource.wood | 48 item | 1 |
| resource.stone | 120 item | 1 |
| resource.scrap | 24 item | 1 |
| resource.iron_ore | 1296 item | 3 |
| resource.coal | 819 item | 2 |
| resource.copper_ore | 292 item | 1 |
| resource.limestone | 33 item | 1 |
| resource.water | 84 L | 1 |
| resource.crude_oil | 124 L | 1 |
| resource.sulfur | 4 item | 1 |
| resource.silica | 57 item | 1 |
| resource.biomass | 6 item | 1 |
| resource.rare_earth_ore | 68 item | 1 |
| resource.bauxite | 44 item | 1 |
Deposit counts use theoretical maximum node capacity; actual seed and alternate access must be proven. No summed mixed-unit mass. Future tests: spatial availability, finite reserve depletion and sustainable replenishment, travel, manual effort versus elapsed time, container/slots, simultaneous power/production, byproducts, salvage and recovery.

## Reproduction
From repository root with Node.js: `node planning/tools/economy-ledger.mjs`. Reads pinned catalog and fixture, compares report, reruns determinism and negative case. This planning-only tool was evaluated as JS in the authoring environment; external Node invocation and independent replay still pending.
