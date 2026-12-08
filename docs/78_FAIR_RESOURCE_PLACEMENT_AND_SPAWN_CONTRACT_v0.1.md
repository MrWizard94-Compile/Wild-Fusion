# Wild Fusion — Fair resource placement and spawn contract (v0.21)
**Status:** Candidate synthetic evidence, no production authorization. [Fixture](../planning/fairness-fixture.v0.1.json), [report](../planning/fairness-report.v0.1.json), [replay](../planning/tools/fairness-screen.mjs). Baseline `bd61453c9e79653afae93f58e9aba21ff6386296`.

## Controlled comparison
40 of original 100 seeds (1–40), two extents, two masks, three shared cohorts (46/49/51 sites), two sulfur options and three policies = 2880 outputs, 160 spawn candidate groups. Larger attempted run timed out; no data used from that run. All selected sites must have two internally vertex-disjoint lattice paths from each start. Same masks and counts, no extra clearing or rerolls. Resilient nearest repeats historical greedy ranking; balanced pair chooses first two jointly using bounded union of five nearest per start, minimax and balanced ranks plus two per biome. Preserve second-biome preference when available; minimize normal and fallback ratio violations, then absolute distance and stable IDs; later sites selected nearest minimax, recompute final ratios. Balanced shift uses same pair method but first valid common horizontal offset +1,+2,-1 (open forest cells; same start separation). It is a simple alternate spawn policy, not optimized spawn search. All offset eligibility checks retained; absent shift fails. Two executions identical. No global feasibility proof.

| Mask | Policy | Packed | Normal ratio ≤2 | Fallback ratio ≤2 | Both ratios ≤2 |
|---|---|---:|---:|---:|---:|
| historical_protected | resilient_nearest | 480/480 | 0 | 2 | 0 |
| historical_protected | balanced_pair | 480/480 | 0 | 12 | 0 |
| historical_protected | balanced_shift | 480/480 | 25 | 22 | 1 |
| unprotected | resilient_nearest | 474/480 | 2 | 8 | 2 |
| unprotected | balanced_pair | 474/480 | 25 | 80 | 6 |
| unprotected | balanced_shift | 462/480 | 34 | 58 | 11 |

Fallback compares second-nearest for each start (loss of its own nearest site); not necessarily the same physical outage and not a corridor detour. Candidate ratio only; no actual terrain, stage unlock, throughput or observed fairness.

## Absolute distance and paired degradation
Equal deprivation is not fairness. P95 conditional on packed layouts. Sum of both starts' fallback distances across resources is an index, not time or actual haul cost.
| Mask | Policy | P95 worst nearest m | P95 worst fallback m | P95 fallback sum m |
|---|---|---:|---:|---:|
| historical_protected | resilient_nearest | 6656 | 7168 | 81408 |
| historical_protected | balanced_pair | 6656 | 7168 | 84992 |
| historical_protected | balanced_shift | 6400 | 6912 | 86016 |
| unprotected | resilient_nearest | 7168 | 7680 | 94464 |
| unprotected | balanced_pair | 7168 | 7680 | 98560 |
| unprotected | balanced_shift | 6912 | 7424 | 92672 |

| Mask | Policy | Matched packed | Fallback sum increased | Decreased | Newly passes both | Lost both pass |
|---|---|---:|---:|---:|---:|---:|
| historical_protected | balanced_pair | 480 | 456 | 16 | 0 | 0 |
| historical_protected | balanced_shift | 480 | 388 | 73 | 1 | 0 |
| unprotected | balanced_pair | 474 | 439 | 26 | 6 | 2 |
| unprotected | balanced_shift | 456 | 184 | 267 | 11 | 2 |

No policy selected; no holdout or actual route travel, same-outage quantity access, actual player behavior, spawn occupancy, pads, or cost caps. The two starts are hypothetical profiles, not simultaneous cohorts. Keep sulfur options separate.

## Candidate autonomous design contract
- FAIR-01: Hard feasibility: authorized buildable starts, legal resource counts/biomes, resilient public routes, stage legality and recovery. Never add resources or silently reroll to conceal failure.
- FAIR-02: Multiobjective comparator: hard feasibility, per-resource normal and outage accessibility (quantity and real route), relative ratio, absolute travel time, total work, biome variety and deterministic tie. Approve absolute numerical ceilings before selection. Reject equal deprivation; preserve absolute and relative evidence per stage/start.
- FAIR-03: Bounded spawn search preserves original seed and every attempt/rejection; declare budget and ordering before evaluation. No silent terrain clearing or resource grants. Validate actual pads, claims and spawn security.
- FAIR-04: Test same physical site outage across starts, simultaneous corridor cut plus extraction loss, common hazards, claim denial and technology unavailable. Compare accessible quantity, actual travel, necessary equipment and fuel. If no option passes, block dependent D-07/08/15 packages.
- FAIR-05: Separate development and untouched validation seeds; report failures. Actual terrain and graybox journeys require independent verification. Re-evaluate on changes to catalog, graph, generator, spawn profiles or counts.

## Verification proposals (not registered)
FV-01 equal-but-remote versus near-and-equitable, fail absolute limit breach. FV-02 same physical outage and accessible quantities. FV-03 bounded spawn attempts and deterministic replay. FV-04 actual pad, stage access and independent seed validation. FV-05 paired travel, stock, fuel and labor thresholds. No new accepted requirements/cases.

## Next
Full original seed set and untouched seeds, independently reproduce control subset, test alternative fair placement algorithms and absolute travel caps. Integrate actual stage unlock, shared carriers, fuel refill, canister/warehouse capital and full production/output/residue ledger. Continue requirement normalization and atomic task decomposition. All ten PLAN gates open. Standalone Node and independent review pending.
