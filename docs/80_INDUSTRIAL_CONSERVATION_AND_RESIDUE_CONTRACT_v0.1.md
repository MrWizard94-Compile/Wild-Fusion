# Wild Fusion — Industrial conservation, dependency and residue stress (v0.22)
**Status:** Candidate planning evidence, not game implementation. Baseline `7d5d75ec6503556044fbcff9ebcd4156ede332a5`. [Fixture](../planning/industrial-flow-fixture.v0.1.json), [report](../planning/industrial-flow-report.v0.1.json), [replay](../planning/tools/industrial-flow-screen.mjs).

## Full catalog structural audit
40 typed items, 30 recipes, 12 technologies, 58 distinct input→output item edges. Every recipe reference, integer positive quantity, duration, station power limit, fluid port and one-batch solid slot capacity checked. 0 candidate structural issues; details in report. Solid capacities are catalog candidate stack limits (raw solids generally 100, scrap/rare earth 50), not the 1/16 sensitivity used in earlier geography. Fluid sample capacity is separate, 10L candidate canister from integration contract; no solid stack conversion. Storage structures lack explicit slot capacities in industrial catalog, so do not infer capacity from dimensions. 40/40 items topologically ordered; 0 unresolved cycle/downstream items. This is item recipe graph only, not proof against economic arbitrage through refunds, salvage, energy, source renewal, trading, or migrations. Multiple producers retained explicitly; historical greedy ledger excluded reprocess and used selected alternatives, not globally optimal recipe selection.

Boolean reachability permits each source by catalog milestone, ignores quantities, geographic/gear access, fluids, placement and consumption; requires station, technology, materials and starter generator/fuel for powered actions. Reachable/eligible:
| Gate | Items | Recipes | Technologies | Buildables |
|---|---:|---:|---:|---:|
| M6 | 12/12 | 7/7 | 1/1 | 12/12 |
| M7 | 39/39 | 29/29 | 9/9 | 58/58 |
| M8 | 39/39 | 29/29 | 9/9 | 60/60 |
| M9 | 40/40 | 30/30 | 12/12 | 67/67 |
No scope freeze, no guarantee of payable stage acquisition, actual energy, resource access or viable recovery.

## Historical independent accounting reconstruction
Reconstruct stock from recorded raw acquisition and recipe batches, minus recipe inputs, recorded constructed entity costs, unlocked research costs, equipment, project contributions, operating inputs and generator/vehicle fuel. Uses final recorded counts, not replay of actual transaction order. Project trial cargo remains stock unless used; do not invent delivery. Check all 40 item IDs in each of six historical scenarios (240 balances); 0 mismatches. Typed units never added across items. No physical mass conservation asserted: recipe transforms abstract game units. Opening stock zero in historical fixture. This verifies aggregate bookkeeping, not per-transaction correctness or runtime.

| Players | Optional contest cost | Residue generated | Residue consumed | Closing residue | Mismatches |
|---:|---|---:|---:|---:|---:|
| 1 | no | 40 | 0 | 40 | 0 |
| 1 | yes | 40 | 0 | 40 | 0 |
| 4 | no | 46 | 0 | 46 | 0 |
| 4 | yes | 46 | 0 | 46 | 0 |
| 8 | no | 54 | 0 | 54 | 0 |
| 8 | yes | 54 | 0 | 54 | 0 |

## 30-day post-capital chemistry stress
Three shared cohorts, 1/2 dedicated residue stacks of candidate 100 items, 600/1800 shared active generator seconds per day, three recycling policies = 36 scenarios. Opening residue from historical peaceful ledger; other stock zero. Existing one refinery and one chemical plant assumed paid/unlocked; serial jobs respect single 10kW generator and time budget; 60 active seconds per coal, carried remainder. Daily demand per player: 16 plastic, 6 rubber, 4 rare-earth concentrate. Inputs supplied externally on demand and counted; no extraction or transport. Actual recipe outputs/inputs, exact integer batches and residue constraints; no free disposal. FIFO backlog per product; late counts retained even if served later. Fixed scheduling priority reprocess, plastic, rubber, concentrate; reprocess only to meet plastic orders, policy none/one batch per player/unbounded subject to inputs/time. Reserve all byproduct space before commit. Each day verify every typed resource ledger and product backlog, no negative stock or time/space overflow. Two identical executions.

| Policy | Pass (no late orders) | Residue-blocked scenarios | Closing backlog scenarios |
|---|---:|---:|---:|
| none | 0/12 | 12 | 12 |
| one_batch_per_player | 2/12 | 7 | 10 |
| demand_driven | 6/12 | 0 | 6 |

One dedicated residue stack, 1800 seconds/day, sample outcomes:
| Players | Policy | Closing residue | Blocked days | Generator coal | On-time pass |
|---:|---|---:|---:|---:|---|
| 1 | none | 100 | 23 | 27 | no |
| 1 | one_batch_per_player | 100 | 14 | 93 | no |
| 1 | demand_driven | 8 | 0 | 131 | yes |
| 4 | none | 100 | 29 | 24 | no |
| 4 | one_batch_per_player | 100 | 27 | 285 | no |
| 4 | demand_driven | 33 | 0 | 511 | yes |
| 8 | none | 100 | 30 | 20 | no |
| 8 | one_batch_per_player | 100 | 29 | 541 | no |
| 8 | demand_driven | 54 | 0 | 894 | no |

No chosen policy. Recycling consumes biomass and power; can reduce virgin plastic but compete with other jobs. Dedicated residue storage is a sensitivity, not actual warehouse or machine slot contract. Fuel/inputs supplied externally, no real source, cost, labor, maintenance, actual time or player evidence. Do not add these workloads to earlier operating demand without an explicit non-overlap contract. No global scheduling optimum proven. No holdout/standalone Node/independent reviewer.

## Provisional implementation contracts
- FLOW-01: Each recipe revision specifies typed positive integer input/output vector, job duration, power, station, research and milestone. Reserve full input and all output capacity including byproduct before job; atomic completion moves escrow into output once. On cancellation/restart, release only unconsumed escrow, no duplicated output.
- FLOW-02: Use explicit source and sink IDs with quantity, unit, reason, owner and transaction. Assert per-ID opening+external sources+recipe outputs−recipe inputs−external sinks=closing; compare committed batch and order ledgers. Recipe units are gameplay abstractions, not mass. Reject implicit rounding grants and cross-unit addition.
- FLOW-03: Residue remains owned stock; if no legal buffer capacity, block recipe before consuming inputs, expose reason and actionable recovery. Reprocess only via declared recipe with biomass, time, power and destination reservation; no deletion, unlimited drain or free plastic. Include concurrent byproduct reservations, full warehouse, restart and blocked output tests.
- FLOW-04: Recipe selection compares feasible known recipes, acquisition, station access, actual energy/fuel, throughput, byproduct costs and stock; deterministic tie. No assumed free energy or using advanced recipe before unlock. Persist selected recipe revision for in-flight jobs. Catalog stack candidates and fluid canister limits must be validated separately.
- FLOW-05: Dependency checks include build, research, source access, power, storage, repair/recovery and scope. A DAG of item transformations alone cannot close positive-cycle gate. Audit all refund/salvage/trade/recycling/migration operations for same-state free gain, including ownership changes and retries. Quarantine cyclic or missing source dependencies, record explicit alternatives.
- FLOW-06: Integrated scheduling consumes finite shared carrier, machine, power and worker budgets; finite buffers and sources, actual fuel refill, storage costs, fluid transport and stage unlock. Preserve late/blocked orders, distinguish supplied inputs from produced outputs and avoid double charging shared fuel.

## Provisional verification proposals
FLV-01 malformed/cyclic recipe, late-scope dependency and missing port; FLV-02 concurrent reservation, cancel/restart and multioutput conservation; FLV-03 residue-full, recovery and reprocess with exact biomass/energy/output; FLV-04 alternative recipe unlock and deterministic choice, compare actual net output; FLV-05 no positive closed cycle across build/refund/repair/salvage/trade/migration; FLV-06 fuel/power and shared schedule stress with finite sources, actual storage and fluids. Not yet bound to existing case registry or executed runtime tests. EW-05/D-40 remain open.

Next: quantify actual starter-chain operating output, use catalog stack limits in revised freight/canister capacity, price real storage and vehicle fuel, integrate stage-aware supply and manufacturing schedules. Continue requirement normalization and atomic task decomposition. All ten PLAN gates open; no game production authorization.
