# Wild Fusion — Stage inventory, reserve clock and delivery stress (v0.19)
**Status:** Candidate planning arithmetic, no production approval. Baseline `e248210b02ca1fe2b57a7a89199b8855dad9e025`. [Policy fixture](../planning/stage-inventory-fixture.v0.1.json), [full scenario report](../planning/stage-inventory-report.v0.1.json), [reproduction tool](../planning/tools/stage-inventory-screen.mjs).

## Question and method
v0.18 found demand-day shortages under smoothed site counts. Test whether limited inventory and prefetch can absorb bursts, and whether nominal staged site counts survive degraded delivery and reserve availability. Retain the original 60-day, 14-resource, three shared-cohort demand; do not change the base catalog, milestone dates or prior tests. Factorial design: two site sizings, four warehouse/prefetch policies, three daily delivery fractions (25/50/100%), three reserve delays (1/2/4 abstract active days), three cohorts; 216 scenarios. One site/resource unavailable throughout. All sites other than the unavailable one start full; warehouses start empty. Orders retain age and quantity, oldest first. A missed due day remains a miss even when subsequently fulfilled. Report typed quantities per resource; never add liters to items. A pass means every demand unit served on its requested day and no closing backlog. This is not a player timeline.

| Cohort | Smoothed sites | Staged sites | Passing cases / 72 | Passing smoothed cases / 36 |
|---:|---:|---:|---:|---:|
| 1 | 35 | 46 | 15 | 0 |
| 4 | 44 | 49 | 8 | 2 |
| 8 | 48 | 51 | 6 | 2 |

29 of 216 cases pass this limited arithmetic gate. The high-delivery/one-day-delay comparison below counts resource types missing at least one due day, not quantities. P2 = two-day forecast with one site-equivalent warehouse per resource; P7 = seven days/two equivalents; P7L = seven days/four equivalents. JIT has no warehouse prefetch.

| Cohort | JIT | P2 | P7 | P7L |
|---:|---:|---:|---:|---:|
| 1 | 4 | 2 | 2 | 1 |
| 4 | 3 | 1 | 0 | 0 |
| 8 | 3 | 1 | 0 | 0 |

Under staged sizing, 25% delivery and four-day reserve cooldown:

| Cohort | JIT missed types | P2 | P7 | P7L |
|---:|---:|---:|---:|---:|
| 1 | 11 | 5 | 4 | 3 |
| 4 | 11 | 5 | 4 | 3 |
| 8 | 11 | 7 | 4 | 4 |

A zero in any column is only a conditional synthetic pass. No option is selected. Perfect bounded forecast, separate per-resource delivery budgets, immediately accessible sites and free warehouse capacity are optimistic. A larger warehouse or faster reserve cycle is not a free gameplay fix. No actual clocks, paths, vehicle load, fuel, work, build costs, pollution or settlement footprint. Not a balance recommendation or supported-population claim.

## Candidate runtime logistics contract
- INV-01: Each stock ledger carries stable location/container/resource ID, typed integer quantity, capacity and revision. Source withdrawal, transport load, reservation, receipt, cancellation, consumption, destruction and refund have unique transaction IDs. A transfer must debit one location and credit exactly one destination or explicit in-transit escrow. Duplicate, concurrent, retried or reordered requests cannot mint stock. Partial transfers explicit; reject incompatible types or over-capacity; no negative quantities.
- INV-02: Player/work order states: requested, reserved, in transit, received, consumed, blocked, cancelled. A stage completes only after authorized inputs and actual output/commission evidence, never on reservation or dispatch. Record age, requested/fulfilled quantity and blocker by resource; retain original request deadline and late status, even after recovery. No automatic resource grants.
- INV-03: Warehouse and vehicle capacities are catalog volume/weight/slot or fluid constraints. Reserve stock and transit inventory separately; include actual build, land, labor, energy, maintenance and return trip costs in subsequent models. Independent per-resource delivery fractions are sensitivity inputs, not an accepted design or transport implementation. On loss, reconcile escrow and world container exactly once, including restart; no teleportation to destination.
- INV-04: Use authoritative persisted active-world time for reserve eligibility, not local clock or per-player sessions. Full depletion schedules one candidate reserve reopening after its cooldown; no reopening before due time, no reset on restart/unload, no partial-depletion reset, no duplication under concurrent extraction. Revalidate site geometry, permission, corridor and capacity at reopen; invalid sites remain blocked with explicit reason. Ordinary finite deposits do not reopen. Never change clock to satisfy a backlog. Candidate D-07 authority still unresolved.
- INV-05: Expose shortage cause separately: physical stock, inaccessible route, insufficient carrying capacity, missing fuel/power, permissions, reserved stock, warehouse full, research gate or cooldown. Provide observable quantities, estimated next actionable step when evidence permits, and accessible UI feedback. Unknown ETA remains unknown. No requirement for daily attendance; no secret offline loss or production progress.
- INV-06: Shared and independent settlement plans both need actual stage-aware input availability, prefetch authorization, real route independence and joint vehicle/worker budgets. Test earliest unlocked source path and storage build cost, compare reserve count, stock buffer and scheduled logistics as alternative choices. Report player labor and wall/active-world time separately. If no option passes mandatory recovery, affordability and access gates, quarantine D-07/D-08/D-10/D-26/D-36 affected packages; do not silently relax finite-resource identity.

## Verification additions proposed (not registered or executed)
- IV-01 conservation: concurrent withdrawal and duplicate retry across disconnect/restart; check total typed stock + explicit sinks/sources, no double credit.
- IV-02 deadline and recovery: staged burst under bounded storage/delivery; preserve age, on-time miss, backlog, actual fulfilment and no fake stage completion.
- IV-03 reserve clock: depletion just before save/unload; replay before/after boundary with altered client clock and invalid public corridor; exactly one eligible new ordinal or logged blocked state.
- IV-04 transit failure: fuel depletion, collision or delivery cancellation with partial cargo, full destination, permissions changed; stock is either retained, returned, recoverable or explicitly lost, never duplicated.
- IV-05 shared bottleneck: simultaneous iron/coal/copper orders share actual carrier/route/worker constraints; compare solo/cooperative person-minutes, actual path and storage cost; no per-resource parallelism assumption.
- IV-06 stage-aware forecasting: no prefetch before actual discovery/unlock or legal access; test equivalent known-demand and surprise-demand cases; no omniscient player UI.

Bind these provisional IDs to existing requirement/test/work-package registries only after semantic review; counts remain unchanged in this increment. Next: spatially pack the stage-demand alternatives, constrain shared transport and warehouse footprint/cost, then run actual stage unlock and recipe/output conservation. Separately continue source audit and full task decomposition. All ten PLAN gates remain open; standalone Node reproduction and independent review not yet established.
