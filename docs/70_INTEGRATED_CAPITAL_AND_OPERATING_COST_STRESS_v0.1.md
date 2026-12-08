# Wild Fusion — Integrated capital and operating-cost stress
**Status:** Executed arithmetic only, not validated gameplay. [Fixture](../planning/operating-cost-fixture.v0.1.json), [report](../planning/operating-cost-report.v0.1.json), [reproduction tool](../planning/tools/operating-cost-ledger.mjs).

Historical v0.2 ledger reproduced exactly before extension. Six deterministic scenarios: one, four and eight hypothetical players, shared capital/research, optional separate conflict consumption budget. Independent comparison multiplies solo ledger. The original progression model is preserved; M6 starter tools purchased, M7/M8 gear priced after relevant prerequisites, optional injury excluded. Following capital acquisition, 30-day declared input workload (120 iron ore, 40 coal, 2 scrap per player/day), 30 wraps per player, 100 condition starter-tool restoration and 100 mask charge, truck 2km roundtrip/day and three rail roundtrips (128m one way) priced. No assertion that all players need all gear, or that these are actual observed usage rates.

| Cohort | Shared iron ore | Independent iron ore | Shared coal | Independent coal | Shared accounted serial work (s) |
|---:|---:|---:|---:|---:|---:|
| 1 | 5024 | 5024 | 2256 | 2256 | 35037 |
| 4 | 15932 | 20096 | 5946 | 9024 | 60035 |
| 8 | 30480 | 40192 | 10866 | 18048 | 93480 |

## Interpretation
- Shared group purchases one industrial capital set and one group research ledger; each player pays separate equipment and operating inputs. Independent comparison multiplies one solo ledger without cross-player sharing. Not all equipment mandatory for peaceful progress.
- 30-day operating-input stress is added after capital progression, not a forecast that progression fits 30 days. Iron/coal inputs represent a declared independent full starter-chain workload, not a produced output or simulated machine cycle. No invented output credit; serial work excludes those operating cycles, actual travel and construction.
- Repair and treatment quantities are hypothetical budgets; no exact actual wear or damage simulation. Industrial repair cost not yet included; scrap allowance only. Optional contests budget declaration and fictional equipment charges; no outcome or cargo credit.
- Original ledger chooses manual acquisition and serial recipes, does not enforce real map, per-stage content loading, actual station geometry, or player session constraints. Injury/stabilizer and sample canister excluded (typed sample assumed).
Shared infrastructure reduces duplicated capital, but per-player operating inputs do not disappear; do not use shared averages as a solo progression requirement. Raw acquisition measured by typed unit, no sum across litres and items. Optional conflict costs are separate, never mandatory. All equipment and repair coefficients remain candidates. Six repeated runs identical; external Node and independent reviewer pending. No actual production or playthrough.
