# Wild Fusion — Starter-chain throughput, shared power and finite stock (v0.23)
**Status:** REJECTED historical synthetic experiment; invalid coal availability function lookup prevented powered output. Do not use any results. See [corrected v0.2](82_STARTER_FACTORY_THROUGHPUT_AND_POWER_CONTRACT_v0.2.md). Baseline `d2470a6683f73e8cd5c1d5e633009706ecb30858`. [Fixture](../planning/starter-throughput-fixture.v0.1.json), [report](../planning/starter-throughput-report.v0.1.json), [replay](../planning/tools/starter-throughput-screen.mjs).

## Workload and constraints
Replace the prior input-only 120 iron/40 coal per player/day workload with one explicitly declared useful-output alternative: 30 mechanical parts, 30 basic circuits and 30 surplus iron ingots per player/day. This requires 120 iron and 30 copper before batch rounding, plus smelter and generator fuel. Not additive to previous operating allowance. Compare 40 and 60 coal/player/day as finite initial campaign pools; 120 iron and 32 copper/player/day equivalent initial pools, no regeneration or source imports. These are aggregate quantities, not proved accessible deposits. 30 active sessions, 900 or 1800 seconds, 1/4/8 workers, three machine layouts, 36 cases. All equipment exists at start; M6 recipes and machine values only, post-capital experiment not a 30-day M6 map requirement. No travel or maintenance.
One shared 12-slot hypothetical warehouse with actual candidate item stack limits; reservations count against capacity, inputs freed on admission, output credit at completion. No machine buffer or belt delay. One worker per player; coal/copper gathering and wire crafting share workers. Iron extractor draws 2kW, 3 seconds/item. Smelter consumes 1 coal per 4 ore; assembler 4kW; generator 10kW, 60 active seconds/coal. Generator charged once per elapsed powered interval regardless of number of jobs, no idle burn, remainder carries. Reserve coal for longest admitted overlapping powered job; no job allowed to overrun session. Serial vs parallel single machine set, and double set sharing one generator. Fixed deterministic demand-first priority, not optimized; deliver ingots only after retaining requirements for pending components, FIFO per product. Late requests retained. Each day assert typed source and stock balance, order accounting by cumulative request and delivery, nonnegative stock, capacity and power, fuel identity. Two identical executions. No actual network, offline progression, transport, installation, idle loss, construction, repair or player validation.

| Layout | On-time passes | All orders fulfilled by end | Peak kW | Peak occupied/reserved slots |
|---|---:|---:|---:|---:|
| single_serial | 0/12 | 0/12 | 0 | 12 |
| single_parallel | 0/12 | 0/12 | 0 | 12 |
| double_parallel | 0/12 | 0/12 | 0 | 12 |

1800-second sessions, 60 coal/player/day equivalent finite pool:
| Cohort | Layout | On-time | Closing parts backlog | Closing circuits backlog | Closing ingots backlog | Coal used |
|---:|---|---|---:|---:|---:|---:|
| 1 | single_serial | no | 900 | 900 | 900 | 0 |
| 1 | single_parallel | no | 900 | 900 | 900 | 0 |
| 1 | double_parallel | no | 900 | 900 | 900 | 0 |
| 4 | single_serial | no | 3600 | 3600 | 3600 | 0 |
| 4 | single_parallel | no | 3600 | 3600 | 3600 | 0 |
| 4 | double_parallel | no | 3600 | 3600 | 3600 | 0 |
| 8 | single_serial | no | 7200 | 7200 | 7200 | 0 |
| 8 | single_parallel | no | 7200 | 7200 | 7200 | 0 |
| 8 | double_parallel | no | 7200 | 7200 | 7200 | 0 |
No selected workload or machine set. Cases that fail may reflect scheduling choices rather than inherent impossibility. Capacity upper limit does not include actual routes, power wiring, maintenance or build cost. Source budget is a 30-day total, not daily supply or sustainable renewal. Output demand is a declared hypothetical order, not measured player need. Direct machine capital and bare footprint in report: no support/clearance/warehouse/energy network or derived raw capital. Do not treat additional machines as free. Shared storage slot count is provisional; catalog structures do not declare capacity. Actual manual transfer and conveyance need separate finite budgets.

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
