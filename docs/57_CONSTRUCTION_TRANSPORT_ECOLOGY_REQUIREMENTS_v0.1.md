# Wild Fusion — Construction, transport and ecology requirement normalization
**Status:** Draft, partial semantic audit. [Requirements v0.6](../planning/requirements.v0.6.json), [tests v0.5](../planning/tests.v0.5.json), [bindings v0.6](../planning/work-package-bindings.v0.6.json).

| Document | Nonblank lines | Mapped | Structural | Unresolved |
|---|---:|---:|---:|---:|
| docs/14_CONSTRUCTION_AND_STRUCTURAL_SYSTEMS_v0.1.md | 159 | 137 | 22 | 0 |
| docs/16_VEHICLES_TRANSPORT_AND_INFRASTRUCTURE_v0.1.md | 148 | 122 | 26 | 0 |
| docs/17_ECOLOGY_FAUNA_AND_WORLD_THREATS_v0.1.md | 149 | 127 | 22 | 0 |

22 additional candidate requirements, 136 total. Source anchors include exact Git blob and line. Mapped lines are not an exhaustive atomic-obligation extraction. Unresolved lines remain visible in the registry; no source waived.

| ID | Requirement | Test families |
|---|---|---|
| R-115 | Construction serves industry and expression; use readable hybrid snap/anchor rules, authoritative placement and bounded failure; categories are eventual, not M6 scope | T-BUILD, T-STARTER-SCOPE |
| R-116 | Preview and commit use same validation vocabulary for collision, support, terrain, clearance, permission, cost, utility and region; atomically place/deduct with idempotent result and bounded escrow | T-BUILD, T-TRANSACTIONS |
| R-117 | Event-driven local support graph, abstract loads/capacities, five support states; bounded warning/debris, projected removal and restart-equivalent failure | T-BUILD, T-SAVE-CRASH |
| R-118 | Material tiers offer tradeoffs in support/resistance, cost and repair; early safe shelter remains viable | T-BUILD, T-ECONOMY |
| R-119 | Versioned reusable blueprints support authorized sharing, safe rotation/mirroring, bounded bulk commit/cancel, migration and nonfunctional ghosts; never bypass checks | T-BUILD, T-CONTENT |
| R-120 | Repair and deconstruction distinguish causes, charge/refund once, bounded salvage, separate permissions and atomic ownership transfer; no orphan owner or exploit | T-BUILD, T-SOCIETY, T-TRANSACTIONS |
| R-121 | Transport hierarchy has distinct cargo/route tradeoffs; expose throughput, energy, status and recovery; automation relieves supervision; no later transport in M6 | T-CARGO, T-RAIL, T-ROUTES, T-STARTER-SCOPE |
| R-122 | Cargo is bounded authoritative manifest with version, quantity, ownership, containment, state and transaction ID; atomic transfers and durable theft/loss/handoff | T-CARGO, T-TRANSACTIONS, T-SAVE-CRASH |
| R-123 | Road quality, slope and blockage affect traversal; bounded route graph and no required terrain deformation; validate alternate paths and handling | T-CARGO, T-ROUTES, T-SERVER-PERF |
| R-124 | Stable vehicle ownership, configuration, condition, fuel, cargo, operator and route persisted; distinct action permissions, offline recovery and predictable wear | T-CARGO, T-SOCIETY |
| R-125 | Utilities share coherent integration but distinct item/fluid/power semantics; deterministic routing, typed flow, bounded capacity, visible failures and atomic removal | T-LOGISTICS, T-FLUID, T-POWER |
| R-126 | Rail block reservations, visible junction/braking/length, bounded station buffers, safe stopping and durable single-owner cross-region train state | T-RAIL, T-CARGO |
| R-127 | Staged declarative route editing, saved ordered stops, schedule, manifest, fuel estimate, blocked path warning and last delivery; recover after restart, no arbitrary scripts | T-ROUTES, T-CONTROL |
| R-128 | Profile-dependent transport exposure and counterplay through route redundancy, locks, alarms, depots and contracts; no compulsory escorts | T-CONFLICT, T-CARGO |
| R-129 | Ecology gives habitat meaning and bounded local interaction, telegraphing and counterplay; no constant combat or mandatory rare drops; exclude advanced ecology from M6 | T-FAUNA, T-HAZARD, T-STARTER-SCOPE |
| R-130 | Hazard vocabulary includes cue/severity/exposure/mitigation/recovery; stage warnings before danger, accessible feedback and explicit small survival-variable set | T-HAZARD, T-PLAYER |
| R-131 | Versioned biome/habitat definitions combine terrain, weather, resources, species, hazards, mobility, construction and POIs; blended boundaries, stable generation/migration | T-WORLD-SEED, T-CONTENT |
| R-132 | Bounded fauna state machine, local perception, disengagement and spawn eligibility/caps; no spawn in view or protected space, no reload duplication | T-FAUNA |
| R-133 | Local bounded industry signatures modify habitat/behavior and resource choices with mitigation; no global pollution punishment | T-FAUNA, T-HAZARD |
| R-134 | Fire/spill incidents bounded by area, event rate and lifetime; provide detection, containment, repair and cleanup before important asset damage | T-HAZARD |
| R-135 | Optional wildlife rewards and explicit habitat recovery; durable server-side drop events; no passive extinction or chunk reload farming; bounded rare events | T-FAUNA, T-ECONOMY |
| R-136 | Detailed active fauna only, dormant aggregate habitat/population, bounded deterministic catch-up, single owner and durable nests/regrowth/events/signatures through crash | T-FAUNA, T-SAVE-CRASH, T-SERVER-PERF |

Priority ambiguities: D-17/18/19 structural geometry, load distribution, support limits and collapse; D-24/25/26 route and rail scheduling, fuel and recovery; D-07/27/28/29 depletion, habitat, bounded incidents and alternate sources. Preserve M6 boundary. D-20 permission precedence discrepancy: 14 places group role above explicit per-structure grants, whereas D-20 proposed explicit grants above role; deny wins under server/claim restriction and within applicable policy, reconcile before freeze rather than implement both. No decision accepted here.
