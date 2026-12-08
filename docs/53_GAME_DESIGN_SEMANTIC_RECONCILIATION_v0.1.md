# Wild Fusion — Game-design semantic reconciliation
**Status:** Draft, not freeze. [Requirements v0.5](../planning/requirements.v0.5.json), [test families v0.4](../planning/tests.v0.4.json), [GDD reconciliation](../planning/gdd-reconciliation.v0.1.json).

Reviewed GDD 04 at blob 85f576047a0d4ee4b0c2b50f462325e940215902: 336 nonblank lines, 240 mapped, 96 structural, 0 unresolved. 24 new candidate requirements, 114 total. Line disposition is not exhaustive atomic semantic extraction.

| ID | Obligation | Test families |
|---|---|---|
| R-091 | Industrial infrastructure changes player capability; prioritize agency, visible progress, automation, expansion and cooperation over combat | T-PLAY-JOURNEY, T-FIRST-LOOP |
| R-092 | Short sessions deliver visible improvements; groups specialize without mandatory classes/leader; long-term progress is infrastructure and shared knowledge | T-PLAY-JOURNEY, T-SOCIETY |
| R-093 | First-person movement, tools, construction, machines, vehicles, limited inventory, cooperation and conflict counterplay; avoid veteran stat dominance | T-PLAYER, T-CONFLICT, T-PLAY-JOURNEY |
| R-094 | Inventory pressure eases via logistics; explicit stack limits, quick access, no silent overflow, authoritative transfers; weight/volume only if justified | T-TRANSACTIONS, T-UX-ACCESS, T-LOGISTICS |
| R-095 | Survival motivates preparation without repetitive chores; meaningful environmental counterplay, automation should reduce chores if introduced; no complex medical/sleep systems without evidence | T-PLAYER, T-HAZARD, T-PLAY-JOURNEY |
| R-096 | Tiered profile-visible loss preserves core technology/account and shared knowledge; unsecured goods may drop; storage permission not absolute immunity; solo and group recovery tested | T-CONFLICT, T-PLAYER, T-PLAY-JOURNEY |
| R-097 | Bounded streamed frontier with meaningful terrain and resource separation; every biome benefit and challenge, not linear superiority | T-WORLD-SEED, T-PLAY-JOURNEY |
| R-098 | POIs provide information/resources/routes/choices; essential acquisition alternatives, readable depletion/renewal, remote deposits justify transport; no irreversible monopolies | T-WORLD-SEED, T-ECONOMY |
| R-099 | Items should have strategic identity/multiple uses where practical; economy monitors sources/sinks, hoarding, exhaustion and shortage; avoid arbitrary taxes | T-ECONOMY, T-CONTENT |
| R-100 | Server-side provenance for valuable items and transactions sufficient to investigate duplication and theft | T-TRANSACTIONS, T-ADMIN |
| R-101 | Manual crafting supports starter/emergency not bulk optimal; each machine family distinct purpose; recipes define stable ID/version, quantities, duration, power, compatibility, unlock, waste and validation | T-CONTENT, T-ECONOMY, T-FIRST-LOOP |
| R-102 | Automation predictable and inspectable; diagnose six machine states and route/buffer/storage/connection/permission issues in game; storage exposes capacity and access | T-DIAGNOSTICS, T-LOGISTICS, T-UX-ACCESS |
| R-103 | Fluids after solid logistics; vehicles solve cargo distance and require route/fuel/repair/storage; isolate handling before automation; rail track/stations/loading/scheduling/signals/recovery after M6 | T-FLUID, T-CARGO, T-RAIL, T-ROUTES |
| R-104 | Power is strategic, understandable, connected supply/demand/storage/priority/fuel; stage generation, renewable and remote networks, no gratuitous cable complexity | T-POWER, T-PLAY-JOURNEY |
| R-105 | Modular factories/outposts; placement communicates snap/terrain/collision/ports/owner/cost; bounded support; maintenance targeted, not universal tax | T-BUILD, T-SOCIETY |
| R-106 | Technology progression expands capability with viable alternative routes; research uses relevant goods/data/samples; shared knowledge survives member absence; endgame expands regional coordination | T-ECONOMY, T-PROJECTS, T-PLAY-JOURNEY |
| R-107 | Reusable profile policies, groups/invites/roles/logs/shared plans, marker and storage coordination; direct trade before contracts/markets; atomic confirmation; no early global reputation | T-SOCIETY, T-TRADE, T-CONFLICT |
| R-108 | Conflict targets objectives rather than erasure; protected core, exposed assets, visible prerequisites/warning, real costs and bounded loss; compare protective/permissive alternatives | T-CONFLICT, T-PLAY-JOURNEY |
| R-109 | Prevent repeated harassment, shell-group cooldown bypass, former-member access, timezone abuse; audit damage/access and visible protection | T-CONFLICT, T-SOCIETY, T-ADMIN |
| R-110 | NPCs optional; wildlife/environmental threats affect travel and extraction, readable behavior and counterplay, no filler combat | T-FAUNA, T-HAZARD |
| R-111 | Normal factory diagnosis in-game; essential panels and plain actionable state language; remaps/FOV/sensitivity/scale/captions/configurable audio/reduced motion and redundant cues | T-UX-ACCESS, T-DIAGNOSTICS |
| R-112 | Grounded industrial sci-fi; prioritize function, resources, navigation, characters, atmosphere then effects; audible machine state and distant aggregation | T-ASSET-QUALITY, T-CREATIVE, T-CLIENT-PERF |
| R-113 | Teach one complete production chain; concise authorized re-entry summary and loss recovery; events not daily attendance or exclusive permanent rewards | T-PLAY-JOURNEY, T-UX-ACCESS |
| R-114 | Playtest comprehension, automation value, bottlenecks, exploration, group specialization, solo viability, conflict, recovery and continued improvement; record design change impacts and acceptance/migration | T-PLAY-JOURNEY, T-EVIDENCE, T-PLAN-AUTONOMY |

## Scope conflicts and proposed handling
| ID | Conflict | Decision | Proposed treatment |
|---|---|---|---|
| GD-01 | GDD 102–116 lists hydration/nutrition and survival automation; 36 proposes health/stamina only | D-14/D-36 | Health/stamina core; exposure in relevant M7 biomes; hydration/nutrition and survival-production chains conditional, not implicit required content. Test factory work without meter chores. |
| GD-02 | GDD 347 names robotics; 29 defers drones and defines bounded controls | D-36 | Bounded controller and industrial mechanization candidate core; autonomous robotics not promised; classify explicitly. |
| GD-03 | GDD 362/348 suggests community-scale and server-wide projects; 39 specifies solo-scale projects | D-13/D-36 | Solo-completable core projects, group scaling optional; global events/projects beyond defined three conditional. |
| GD-04 | GDD 387 markets after volume; 29 defers global markets | D-36 | Direct trades and bilateral escrow candidate core; public auction/tax/reputation deferred. |
| GD-05 | GDD 415–421 meaningful core siege experiment; 39 default protected core | D-23/D-36 | Core siege conditional separate alternative; exposed contests baseline candidate; test actual defender recovery, anti-harassment, shell groups. |
| GD-06 | GDD 500 world events vs no individual event catalog | D-36 | Required local hazard/transport/contest/project events already specified; rare discoveries and facility activation need explicit event definition or defer. |
| GD-07 | GDD 358 shared research and solo progress; no exact leave/transfer policy | D-13/D-20 | Personal baseline cannot be revoked; settlement unlocks scoped to owner and facility; leaving retains personal knowledge, not group assets. Need precise unlock/equipment-use rights and migration. |
| GD-08 | GDD 333 targeted maintenance; some equipment/vehicle wear costs not exact | D-24/D-36 | Specify condition sinks, repair coefficients and bounded recovery before freeze; no universal upkeep tax. |

None accepted; all require actual decision authority and evidence. Do not drop scope silently. The central player-facing contract remains industrial agency, useful automation, meaningful geography, cooperation without compulsory multiplayer, understandable recovery and expanding infrastructure. Test short-session agency and voluntary continuation separately from technical function; no claim of human enjoyment from synthetic play.
