# Wild Fusion — Stage-constrained demand and session progression
**Status:** Candidate contracts and executed planning arithmetic. [World/progression contract](../planning/world-progression-contract.v0.1.json), [staged fixture](../planning/staged-demand-fixture.v0.1.json), [report](../planning/staged-demand-report.v0.1.json), [tool](../planning/tools/staged-demand-screen.mjs).

## Stage demand
Capital-stage quantities requested on hypothetical milestone days, not actual completion deadlines. Then operating inputs apportioned over 30 days; one unavailable site/resource. Shortfall recorded on demand day, no carry-forward or inventory prefetch; no simulated production. All finite slots modeled as reserves; actual 24 active-world-hour cooldown cannot be inferred from a player session. Compare the smoothed 30-day capacity counts against capital requests on synthetic days 1,1,3,7,12,18,25 and operating inputs across days 31–60. No actual player timeline, completion, stock prefetch or travel is modeled. Two runs identical. 
| Shared cohort | Prior smoothed sites | Resource types short on demand day | Minimum staged fixture sites |
|---:|---:|---|---:|
| 1 | 35 | resource.iron_ore, resource.copper_ore, resource.coal, resource.rare_earth_ore | 46 |
| 4 | 44 | resource.iron_ore, resource.copper_ore, resource.coal | 49 |
| 8 | 48 | resource.copper_ore, resource.scrap, resource.rare_earth_ore | 51 |
A larger staged count is not automatically a map requirement; test prefetch/storage and alternate sites, actual active-world cooldown and trade/production. Staged counts NOT spatially packed in 71. No reserve policy accepted.

## Player journey checkpoints
### J-01 — 15min fresh solo
- Goal: Find nearby starter resources, establish shelter/workbench or complete a measurable bootstrap step; identify next objective without external wiki.
- Measure: time to first meaningful committed action; number of rejected/unclear actions; path length and manual actions; safe resume checkpoint.
- Expected: Candidate at least one durable useful improvement, actionable next goal and recoverable exit; not mandatory full automation in 15min.

### J-02 — 30min returning solo
- Goal: Resume saved workshop, diagnose missing input/power/output, produce one improvement to chain.
- Measure: resume-to-action time; diagnostic accuracy; net useful output; manual effort before/after.
- Expected: Candidate identify true bottleneck from in-game feedback, fix or explain next action, preserve previous progress; measure timing without assuming success.

### J-03 — 60min fresh solo and cooperative group
- Goal: Using equivalent starting stock and known survey records, establish regional supply route or research/manufacturing improvement.
- Measure: active person-minutes; wall time; resource transport distance; waiting/blocked time; group contributions; permission failures.
- Expected: Both solo and cooperative paths viable at frozen scope; group specialization optional, no mandatory role or external communication; report total person-minutes separately from elapsed group time.

### J-04 — 120min advanced solo and cooperative
- Goal: Commission one endgame project from declared prepared starting state, handle one interruption and observe functional payoff.
- Measure: capital inventory and prerequisite IDs; actual throughput and fuel; recovery time; payoff use; failure reason.
- Expected: Actual project trial and reward work; no skip via admin grant or fake completion. If window insufficient retain valid checkpoint and report unmet target, never truncate trial.

### J-05 — 15min return after long offline interval
- Goal: Read authorized re-entry summary, recover from blocked cargo or damaged exposed infrastructure, choose next goal.
- Measure: downtime and active server time separately; summary correctness; recovery action; retained and lost stock; private data visibility.
- Expected: No attendance-required loss, no misleading successful delivery, no private group leak; viable emergency recovery without advanced factory.

## World-generation acceptance
1. Versioned macro region/biome allocation with stable named seed streams
2. Terrain and collision, water/grade/placement masks
3. Reserve and ordinary deposit placement with stable site IDs and declared quantities
4. Public corridor and alternate access graph, spawn pads, POIs
5. Evaluate stage-specific access/capacity, settlement footprints, protected paths, slopes and hazards
6. Persist manifest/hash and validation result; at most 8 deterministic regeneration attempts per failed candidate per existing catalog; retain every failed attempt; do not silently select successful seeds only

Pre-register 100 seeds and compare 4096/8192 extent and 128/256/512 simulation regions separately. For actual generated terrain test two independent routes to essential sources under one corridor obstruction, not merely two cell locations. Validate both start profiles: candidate nearest essential route distance ratio <=2 where distances positive, report absolute distance and p95/worst, no inaccessible required source; candidate threshold needs graybox. Safe path to sulfur without gear requiring sulfur. Test proposed coal alternative separately. Verify actual starter building pad can host all M6 footprint and clearance, local sources <=180m real path, actual remote deposit 250–450m, no M7 interactable source. Public corridors reject claims and blocking placement without requiring admin action. D-07/08/15 remain open.

Seven stage milestones express player capabilities not daily obligations. Track active labor, unattended production, queue/idle time, travel and total elapsed separately. Check point-of-need acquisition and paid prerequisites, not just final aggregate reachability. No mandatory PvP; group progression not assumed in solo; preserve recoverable saves between sessions. Do not require daily login, escalating passive upkeep or artificial wait. Optional contest budgets separate. No fabricated player preference or human engagement result.
Four new case specifications M6-030, M7-021/022, M9-013. No executed gameplay. Actual playtests, creative direction and hardware gates remain separate. External tool reproduction and independent review pending.
