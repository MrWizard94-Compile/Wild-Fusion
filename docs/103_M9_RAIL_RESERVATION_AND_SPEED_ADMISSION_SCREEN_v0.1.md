# Wild Fusion — M9 abstract rail reservation and speed admission screen
**Status:** Candidate synthetic planning experiment only. [Report](../planning/m9-rail-safety-screen.v0.1.json) · [Replay](../planning/tools/m9-rail-safety-screen.mjs).

## Logical safety boundaries
Use stable track graph/revision, consist ID and front/tail occupancy, reservation owner and epoch, dispatch ordinal, route and current permission revision. All required blocks acquired atomically or no new reservation. Release only future unused blocks or occupied blocks after authoritative tail clearance. On topology change or restart reconcile occupied blocks before movement; if inconsistent, stop and quarantine the affected authority. No speed admitted without enough actual reserved clear distance. Deadlock recovery releases only unoccupied future reservations and uses bounded retry/authorized alternate route; safety does not prove eventual delivery. No teleport, free fuel, duplicate cargo or hidden scope.

## Bounded arithmetic
Candidate game comparator v×0.5 + v²/6 ≤ d, maximum 25m/s; 32m blocks. Use integer mm and mm/s, round admitted velocity down. Sweep 0–4 blocks, six front offsets and seven requested speeds. 210 cases, 83 unsafe requests without cap, 0 unsafe admissions. Comparator is an abstract game rule, not actual physics or a real-world transport claim. At full requested 25m/s the rule requires approximately 116.667m clear ahead; total corridor length does not equal clear reserved distance. Actual 23m consist, station and turn geometry remain unproven; no D-26/D-36 selection.

| Clear distance (m) | Candidate maximum speed (m/s) |
|---:|---:|
| 0 | 0 |
| 32 | 12.437 |
| 64 | 18.153 |
| 96 | 22.546 |
| 128 | 25 |

## Single-block ordering model
5040 permutations per model of reserve A/B, enter A, tail clear, release, restart and retry B. Invariant: an occupied block retains its matching reservation. Intentional negative controls overwrite reservation, release occupied block or lose reservation at restart.

| Model | Orders | Invalid orders | Orders with entry | Orders with tail clear |
|---|---:|---:|---:|---:|
| baseline | 5040 | 0 | 756 | 364 |
| overwrite_reservation | 5040 | 266 | 1260 | 476 |
| release_occupied | 5040 | 364 | 756 | 364 |
| lose_reservation | 5040 | 254 | 798 | 342 |

Positive movement/clearance controls and all three mutant detections demonstrated within this simplified model. Actual atomic multi-block acquisition, two moving consists, concurrency, durability, handoffs, route geometry, deadlock liveness and cargo/fuel accounting require M9-001/012 runtime proof. No new registered case, accepted threshold or production authorization. Deterministic double run in authoring environment; standalone Node and independent review pending.
