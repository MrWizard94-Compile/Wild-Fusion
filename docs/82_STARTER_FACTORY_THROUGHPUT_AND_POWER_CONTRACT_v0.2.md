# Wild Fusion — Starter-chain throughput, shared power and finite stock (v0.23)
**Status:** Corrected v0.2 candidate synthetic experiment, not implemented gameplay or M6 scope change. Baseline `d2470a6683f73e8cd5c1d5e633009706ecb30858`. [Fixture](../planning/starter-throughput-fixture.v0.2.json), [report](../planning/starter-throughput-report.v0.2.json), [replay](../planning/tools/starter-throughput-screen-v0.2.mjs).

## Rejected evidence and correction
The initial v0.1 experiment in commit `831e8a536f2528cde2281ef7e0fa29f09adf5a10` failed to call the coal availability function (`future[F]` instead of `future(F)`). All jobs starved and no powered output occurred. That run is rejected, not a design failure; retained in history and original files. v0.2 repeats the same 36 scenarios with corrected lookup and mandatory nonzero powered production positive control. No v0.1 results are counted.

## Workload and constraints
Replace the prior input-only 120 iron/40 coal per player/day workload with one explicitly declared useful-output alternative: 30 mechanical parts, 30 basic circuits and 30 surplus iron ingots per player/day. This requires 120 iron and 30 copper before batch rounding, plus smelter and generator fuel. Not additive to previous operating allowance. Compare 40 and 60 coal/player/day as finite initial campaign pools; 120 iron and 32 copper/player/day equivalent initial pools, no regeneration or source imports. These are aggregate quantities, not proved accessible deposits. 30 active sessions, 900 or 1800 seconds, 1/4/8 workers, three machine layouts, 36 cases. All equipment exists at start; M6 recipes and machine values only, post-capital experiment not a 30-day M6 map requirement. No travel or maintenance.
One shared 12-slot hypothetical warehouse with actual candidate item stack limits; reservations count against capacity, inputs freed on admission, output credit at completion. No machine buffer or belt delay. One worker per player; coal/copper gathering and wire crafting share workers. Iron extractor draws 2kW, 3 seconds/item. Smelter consumes 1 coal per 4 ore; assembler 4kW; generator 10kW, 60 active seconds/coal. Generator charged once per elapsed powered interval regardless of number of jobs, no idle burn, remainder carries. Reserve coal for longest admitted overlapping powered job; no job allowed to overrun session. Serial vs parallel single machine set, and double set sharing one generator. Fixed deterministic demand-first priority, not optimized; deliver ingots only after retaining requirements for pending components, FIFO per product. Late requests retained. Each day assert typed source and stock balance, order accounting by cumulative request and delivery, nonnegative stock, capacity and power, fuel identity. Two identical executions. No actual network, offline progression, transport, installation, idle loss, construction, repair or player validation.

| Layout | On-time passes | All orders fulfilled by end | Peak kW | Peak occupied/reserved slots |
|---|---:|---:|---:|---:|
| single_serial | 1/12 | 1/12 | 4 | 12 |
| single_parallel | 2/12 | 2/12 | 6 | 12 |
| double_parallel | 3/12 | 3/12 | 10 | 12 |

1800-second sessions, 60 coal/player/day equivalent finite pool:
| Cohort | Layout | On-time | Closing parts backlog | Closing circuits backlog | Closing ingots backlog | Coal used |
|---:|---|---|---:|---:|---:|---:|
| 1 | single_serial | yes | 0 | 0 | 0 | 1515 |
| 1 | single_parallel | yes | 0 | 0 | 0 | 1421 |
| 1 | double_parallel | yes | 0 | 0 | 0 | 1284 |
| 4 | single_serial | no | 3599 | 3600 | 3600 | 66 |
| 4 | single_parallel | no | 3240 | 3596 | 3600 | 329 |
| 4 | double_parallel | yes | 0 | 0 | 0 | 5109 |
| 8 | single_serial | no | 7200 | 7200 | 7200 | 30 |
| 8 | single_parallel | no | 6983 | 7200 | 7200 | 181 |
| 8 | double_parallel | no | 6955 | 7192 | 7200 | 230 |
No selected workload or machine set. Cases that fail may reflect scheduling choices rather than inherent impossibility. Capacity upper limit does not include actual routes, power wiring, maintenance or build cost. Source budget is a 30-day total, not daily supply or sustainable renewal. Output demand is a declared hypothetical order, not measured player need. Direct machine capital and bare footprint in report: no support/clearance/warehouse/energy network or derived raw capital. Do not treat additional machines as free. Shared storage slot count is provisional; catalog structures do not declare capacity. Actual manual transfer and conveyance need separate finite budgets.

## Independent arithmetic necessary-condition screen
[Bounds report](../planning/starter-throughput-bounds.v0.1.json), [replay](../planning/tools/starter-throughput-bounds.mjs). Across the 36 corrected cases, 18 violate the minimum coal bound, 24 violate the pooled minimum machine-time bound, and 30 violate at least one. 0 failed cases are not excluded by either bound; they remain scheduler/stock/other feasibility questions, not proven impossible. 24 failed cases had at least one output admission rejected for storage. These counts may overlap. All six observed passes satisfy both necessary bounds. Lower bounds assume no setup, transfer, labor gathering time, session fragmentation, idle fuel, or losses, and fixed recipe set/one generator. Minimum coal = smelter batches + ceil(minimum powered seconds/60). Parallel powered lower bound = max(extractor work/count, assembler work/count, total kW-seconds/10); serial = sum. Total session time lower bound also includes smelting and wire crafting. No alternative recipe, manual iron or extra energy source allowed in this fixture. No proof of real-game balance.

The initial rejected run demonstrates why deterministic replay and conservation alone are insufficient: a scheduler can repeatedly conserve inventory while doing nothing. Positive-control throughput and independent necessary bounds are required before accepting numerical evidence.

## Candidate execution contracts
- THR-01: Distinguish worker time, machine time, active-world time, and elapsed session time. A machine job only progresses while authorized and supplied; reserve worker/station, inputs, output, energy and access. Parallel jobs share finite power and labor.
- THR-02: Generator fuel is a persisted source/cycle ledger; overlapping jobs draw summed kW but only one elapsed fuel cycle per generator. Reject overload, no fuel, no power, or invalid network. Account idle burn only if approved; never assume unmetered energy.
- THR-03: Finite source extraction debits stable source identity exactly once; preserve depleted states. Pre-admission output capacity includes every concurrent reservation and stack type. No automatic material grant or discarded stock.
- THR-04: Order scheduler retains original due time, partial delivery and age; distinguish produced, reserved, consumed and delivered. Prioritize declared objective and stable tie, avoid starvation, expose resource/worker/power/slot blockers. No success on mere dispatch or partial order.
- THR-05: Compare additional machines by complete paid capital, support/clearance, power, maintenance, transport and realized throughput, not rated output alone. Re-run on catalog or scope changes; no M7 technology leakage into M6.
- THR-06: Integrate actual transport, worker movement, buffer transfers, stage unlock and recovery. No double-counting the prior input-only operating allowance. Preserve independent versus shared cases and record all failed attempts.

## Proposed verification cases (not registered)
TV-01 concurrent 2+4+4 kW admission and >10 kW rejection; TV-02 generator cycle crossing with overlapping jobs, save/restart and zero idle debit per selected policy; TV-03 source exhaustion and output reservation contention; TV-04 partial/late FIFO order recovery and no extra output; TV-05 paid duplicate machine comparison under same labor and power; TV-06 actual stage-specific factory with finite conveyors, travel, fuel and warehouse. No formal requirement/case count changes.
All ten PLAN gates open. Independent review and standalone Node reproduction pending. Next: explicitly price warehouse slots and capacity, transport with catalog stack and fluid canister accounting, actual input supply path and build/recovery costs; audit positive closed cycles and expand task decomposition.
