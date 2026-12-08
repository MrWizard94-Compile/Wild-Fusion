# Wild Fusion — Freight, warehouse and typed fluid capacity (v0.24)
**Status:** Candidate synthetic evidence only. [Fixture](../planning/freight-storage-fixture.v0.1.json), [report and traces](../planning/freight-storage-report.v0.1.json), [replay](../planning/tools/freight-storage-screen.mjs). Input `c06691ea29a5a33d15d80dfaf57d22c4b3556d94`.

## Workload
24 preserved seed-1 resilient layouts (two extents/masks/sulfur options, three cohorts), two independent hub profiles, two vehicles, daily or seven-day consolidated deliveries, solid-only or candidate sealed canisters: 384 outputs. No new maps or rerolls; one seed, no population inference. Historical stage raw demand days 12–60 only, assumes S3 freight already commissioned; pre-freight days separately reported. Subtract 120 coal from historical operating raw demand as approximate replacement of previous daily truck allowance; retain 3 rail units. Not a full re-ledger or v0.23 useful-output workload. Do not add fuel twice.

## Packing, fuel and dispatch
Solid stack limits 100 generally, scrap and rare earth 50. Dedicated round trips to second-nearest site; extraction-only loss of nearest, no corridor detour. One serial carrier/driver, rough speed 0.5, 4 items/s handling each end. Roundtrip plus 20% reserve must fit tank (cart 10, truck 20 coal units; 1/2 units/km); debit actual distance in milliunits, reserve not consumed. External home refill assumed available, not free; no time or recursive supply model. Unlimited source stock and throughput. No real geometry, stage discovery, mass/volume limits, maintenance, multistop pooling or concurrent carriers. Blocked quantities remain undelivered, no retries. Solid-only is existing road contract; sealed canister policy is unapproved extension. Typed nonstacking reusable 10L containers, empty outbound, filled inbound; 1L/s fill/drain and four container handling events each. No mixing or direct fluid in solid stack.

| Vehicle | Window days | Policy | Complete /48 | Complete + peak work ≤30 min | Tank-blocked | Fluid-blocked |
|---|---:|---|---:|---:|---:|---:|
| utility_cart | 1 | solid_only | 0/48 | 0 | 24 | 48 |
| utility_cart | 1 | sealed_canister_candidate | 24/48 | 0 | 24 | 0 |
| utility_cart | 7 | solid_only | 0/48 | 0 | 24 | 48 |
| utility_cart | 7 | sealed_canister_candidate | 24/48 | 0 | 24 | 0 |
| freight_truck | 1 | solid_only | 0/48 | 0 | 24 | 48 |
| freight_truck | 1 | sealed_canister_candidate | 24/48 | 0 | 24 | 0 |
| freight_truck | 7 | solid_only | 0/48 | 0 | 24 | 48 |
| freight_truck | 7 | sealed_canister_candidate | 24/48 | 0 | 24 | 0 |
Complete means all modeled post-freight quantities delivered, independently of work threshold. All 96 complete cases exceed candidate 30-min peak dispatch threshold. Seven-day consolidation stages whole window at first day with perfect forecast, no spreading. In 48 matched complete sealed-canister comparisons, all 48 reduce driving fuel, 32 increase warehouse slots, 29 increase peak work. No policy selected.

## Storage capital
Peak simultaneous received solid stock, separate slot allocation for whole-coal peak window supply, plus purchased full/empty typed canisters. Canisters separately per fluid; 2 iron plates + 1 mechanical part, 8s craft each. Compare hypothetical 8/16-slot basic and 32-slot bulk containers, direct catalog capital and bare footprint. No actual paid build, raw-derived cost, network, support/clearance, other stock or reserved jobs. Initial fuel reserve and refueling path unmodeled; no new accepted storage capacity. Maximum slots among complete daily cases 43, weekly 116.

Example: 4096m unprotected solo geothermal-only hub A truck sealed policy.
| Window days | Slots | Canisters | Total fuel units | Peak dispatch min | Basic 8-slot containers | Bulk 32-slot containers |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | 43 | 19 | 780.288 | 74 | 6 | 2 |
| 7 | 43 | 19 | 244.736 | 74 | 6 | 2 |
All window traces preserve requested, blocked, reasons, time, fuel and trips; delivered derived by subtraction. Two identical executions, formula negative controls and nonzero completed fluid positive control. First large publication request failed; same results regenerated and compacted without discarding window quantities. No standalone Node or independent review.

## Provisional implementation contracts
- LSC-01: Typed slot packing uses accepted item stack, weight/volume and container identity; reserve source, destination, transit and empty-container return separately. Reject mixed fluid and stack overflow; no hidden stock or teleport.
- LSC-02: Freight requires paid commissioning, technology, legal routes and fuel; reserve return and recovery margin, debit actual distance once, refill from authorized finite stock. No infinite depot.
- LSC-03: If sealed-canister freight approved, specify port/manifest compatibility, fill/drain, persistent typed capacity, paid crafting, wear and return. Otherwise solid-only stays enforced; separate approved fluid path required.
- LSC-04: Explicit capacity per structure; validate support, clearance, access, stack, existing stock, reservations and footprint. Pay construction/maintenance before capacity available; no free buffer expansion.
- LSC-05: Compare consolidation, prefetch, JIT on same staged orders with fuel, labor, stock, deadlines, backlog and failures. No omniscient player UI; rederive integrated ledger without double charging historical fuel.
- LSC-06: Distinguish route/fuel/cargo/permission/source/warehouse/technology blockers, persist cargo escrow and dispatch across restart, preserve failed seeds and independent-settlement evidence.

## Provisional verification proposals (not registered)
LSV-01 typed stack/cargo reservation; LSV-02 tank reserve, actual debit and interrupted refill; LSV-03 solid-only rejection vs authorized canister delivery/return; LSV-04 paid capacity, support and concurrent reservation; LSV-05 paired JIT/consolidation with finite source/carrier/worker and deadlines; LSV-06 stage unlock, same corridor outage, restart and fuel failure. No registered count change. D-24/26/40 and all ten PLAN gates remain open.
Next compare distributed depots, improved roads, local processing and fluid networks under actual costs and same-outage routes; integrate paid stage-specific construction, warehouse and fuel supply; bind supplemental cases and atomic tasks.
