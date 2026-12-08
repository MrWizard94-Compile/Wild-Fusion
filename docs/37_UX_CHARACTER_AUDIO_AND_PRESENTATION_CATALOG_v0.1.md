# Wild Fusion — UX, character, audio and presentation catalog
**Status:** Draft. Sources 11, 19, 23, 24, 29. [Presentation catalog](../planning/presentation-catalog.v0.1.json).

## Interaction architecture
Focus shows object, available action and bound key; detailed panels open deliberately. Mutations show pending with request/revision ID, reconcile server result; restore context on rejection/disconnect. Preview is not committed inventory, ownership, research, damage or trade. Shared shell: title/back, object/owner/profile context, task controls, actionable feedback and help, confirm/cancel. Preserve keyboard focus; Escape backs out without commit. Destructive changes preview exact impact. Localized stable reason codes, no raw stack or hidden IDs. All applicable screens implement loading/empty/ready/pending/confirmed/rejected/disconnected/permission states.

| Screen | Scope | Actions | Error states |
| --- | --- | --- | --- |
| ui.title | M6 | Local/join/settings/credits/quit | Incompatible build, exit confirmation |
| ui.server_browser | M10 | Filter profile, latency, population, version | Stale, full, denied, password |
| ui.server_setup | M10 | Seed, profile, backup, start/stop | Port, disk, config, shutdown |
| ui.join | M6 | Handshake, progress, cancel/retry | Timeout, mismatch, lost connection |
| ui.spawn | M6 | Eligible spawn, recovery/protection | Unavailable spawn, danger |
| ui.settings | M6 | Video/audio/input/accessibility, reset/revert | Unsupported mode, key conflict |
| ui.hud | M6 | HP/stamina, hotbar, target, objective | No target, range, denial |
| ui.inventory | M6 | Transfer, split, sort, equip, capacity | Full, locked, stale, reserved |
| ui.crafting | M6 | Recipe, cost, station, queue, cancel | Missing input, output full, busy |
| ui.build | M6 | Ghost, snap, rotate, cost, confirm | Collision, slope, support, denied |
| ui.blueprints | M7 | Save/select versioned layout, preview, staged build | Missing ID, incompatible, partial |
| ui.machine_inspector | M6 | Recipe, buffers, reservations, progress, power, controls | Starved, blocked, disabled, fault |
| ui.power_overlay | M6 | Supply, demand, topology, priority | No network, overload, isolated |
| ui.logistics_overlay | M7 | Flow, filters, capacity, blocked routes | Disconnected, congestion, stale |
| ui.map | M7 | Terrain, markers, survey, route, layers | Undiscovered, private, unavailable |
| ui.research | M7 | Prereqs, costs, owner, station, progress | Locked, lacking inputs, denied |
| ui.groups | M8 | Invite, leave, transfer, roles, impact | Expired, last owner, revoked |
| ui.claims | M8 | Core/outpost, rights, audit | Overlap, corridor, contest lock |
| ui.trade | M8 | Both offers, confirm/cancel, receipt | Revision, capacity, expiry, disconnect |
| ui.contracts | M8 | Offer, escrow, accept, deliver, expiry | Wrong cargo, denial, dispute |
| ui.cargo | M7 | Slots, fuel, condition, load/unload | Full, no fuel, handoff |
| ui.routes | M9 | Stops, schedule, load policy, forecast | Unreachable, invalid route, fuel |
| ui.rail | M9 | Blocks, occupancy, signals, stop/reset | Deadlock, coupling, reservation |
| ui.controls | M9 | Typed sensor/rule/output/diagnostics | Invalid type, cycle, limit |
| ui.conflict | M8 | Eligibility, objective, window, recovery | Protected, expired, downtime |
| ui.death | M6 | Cause, item disposition, spawn, marker | No spawn, expired, collected |
| ui.return_summary | M7 | Prioritized events and action links | No events, stale, inaccessible |
| ui.report | M8 | Category, context, mute/block, status | Rate limited, denied |
| ui.projects | M9 | Inputs, phases, contribution, payoff | Insufficient network, paused, duplicate |
| ui.help | M6 | Context tips, replay/skip, glossary | No eligible objective |

## Critical flows
New player: join → profile summary → spawn → gather → craft → build → smelter/generator/extractor/assembler → diagnose → automated output → optional expansion. Context hints, skip/replay, no forced PvP. Machine: focus → inspector → valid recipe → confirmed inputs/output → status and fault → action → recovered. Build: ghost → cost/constraints → commit → specific rejection retains preview. Trade: revised offers → both confirm → pending → receipt. Group removal previews access/owned assets/contracts. Return summary coalesces repeated events, prioritizes critical/important/info, links to current permitted object; no external push assumed.

## Accessibility and visual identity
Candidate industrial graphite/off-white, amber attention, muted teal operating state; symbols/text redundant with color. Test 1280×720 to 4K, 75/100/125/150/200% scale, high contrast, focus order, remaps/key conflicts, captions with direction/source, adjustable category levels, FOV 70–110 candidate, reduced motion/shake and hold/toggle. No unnecessary timed factory UI. English baseline candidate; parameterized localization and 30% pseudo expansion/glyph test, no unverified language/controller claims. Unsupported video modes revert; settings persist. Actual tasks required, not settings checklist.

## Character
Original modular workwear, inclusive appearance variants; first-person hands and third-person body; no appearance-based gameplay advantage. Height candidate 1.75 m; camera and capsule distinct, animation does not drive authority. Rig, weights, tool sockets, first/third-person variants and runtime captures. Clips: idle, walk, run, sprint, jump, fall, land, interact, gather, repair, carry, use_tool, equip, hurt, death, respawn, sit_driver, exit_vehicle. M6 movement/interact/gather/repair/recovery subset; advanced combat/vehicle clips later. No animation-cancel cooldown bypass.

## Audio
| Bundle | Bus | Scope | Brief | Candidate voice cap |
| --- | --- | --- | --- | --- |
| audio.forest | ambience | M6 | Wind, foliage and distant calls | 4 |
| audio.uplands | ambience | M7 | Wind gust and rock echoes | 4 |
| audio.coal_basin | ambience | M7 | Dry wind and dust | 4 |
| audio.wetlands | ambience | M7 | Water and reeds | 4 |
| audio.geothermal | ambience | M7 | Steam and vent texture | 4 |
| audio.rain | weather | M7 | Rain/wind and sheltered variant | 3 |
| audio.storm_warning | warning | M7 | Storm cue and caption | 3 |
| audio.footsteps | player | M6 | Timber, soil, stone, metal, water variants | 6 |
| audio.gather | player | M6 | Resource hit and collect | 4 |
| audio.build | ui | M6 | Place, reject, repair distinct cues | 4 |
| audio.inventory | ui | M6 | Move, confirm, reject, no capacity | 4 |
| audio.machine_start | industrial | M6 | Start transient by family | 3 |
| audio.machine_run | industrial | M6 | Cycle loop by family | 8 |
| audio.machine_stop | industrial | M6 | Normal stop and loss of power | 3 |
| audio.machine_fault | warning | M6 | Blocked, unsafe, unpowered | 4 |
| audio.belt | industrial | M6 | Movement, loading, aggregate loop | 4 |
| audio.grid | industrial | M7 | Generator hum and breaker trip | 4 |
| audio.fluid | industrial | M7 | Pump, valve and flow | 4 |
| audio.vehicle | transport | M7 | Engine, loading, braking, idle | 6 |
| audio.rail | transport | M9 | Approach, wheel loop, signal, brake | 6 |
| audio.fauna | wildlife | M7 | Idle, alert, warning, retreat | 6 |
| audio.hazard | warning | M7 | Heat, toxin, fire and flood warning | 6 |
| audio.combat | combat | M8 | Fictional tool action, impact and injury cue | 6 |
| audio.notification | ui | M6 | Important and critical cues | 3 |
| audio.music_arrival | music | M6 | Original sparse exploration motif | 1 |
| audio.music_industry | music | M7 | Original rhythmic industrial suite | 1 |
| audio.music_frontier | music | M8 | Original tension suite | 1 |
| audio.music_civilization | music | M9 | Original expansive resolution theme | 1 |
Master and category controls, distance attenuation, pooled voices, aggregate distant machines by region/activity; no one loop per distant machine. Critical audio always has caption/icon even muted. Candidate duplicate alert coalescing 10s; critical new state exempt. Original music/stems only, no unauthorized purchase/samples; 48kHz WAV masters, runtime exports, loop/variation metadata, rights and runtime mix captures. Four adaptive suites, no danger knowledge depends on music.

## VFX
| ID | Scope | Brief |
| --- | --- | --- |
| vfx.placement | M6 | Ghost valid/invalid with symbol and text |
| vfx.resource_hit | M6 | Small debris, gather feedback |
| vfx.smelter | M6 | Bounded glow and heat plume |
| vfx.extractor | M6 | Dust and drill motion |
| vfx.assembler | M6 | Cycle and confirmed product |
| vfx.power | M6 | Connection and fault; nonflashing option |
| vfx.conveyor | M6 | Visual item flow |
| vfx.weather | M7 | Rain, mist, dust and reduced option |
| vfx.fluid | M7 | Flow and bounded spill |
| vfx.vehicle | M7 | Dust, exhaust, lamps |
| vfx.rail | M9 | Signal and cargo feedback |
| vfx.combat | M8 | Abstract impact with reduced flash |
| vfx.repair | M6 | Progress and restored state |
| vfx.research | M7 | Completion cue |
Pooled instances, distance/quality culling, reduced-motion alternatives, no hidden gameplay signals. Animation/particles/audio never determine authoritative outcomes. D-33 sets actual per-class budgets using dense factory, weather/night, wilderness, transport and combat scenes.

## Production and verification
Every screen, audio family, VFX and character has asset/test ID. Screen tests cover all applicable states, keyboard, localized layout, authority rejection and recovery with captures. Audio tests event, mix, mute, caption, loop, bounded voices; VFX tests state sync, culling, reduced motion; character tests rig, attachments, view and replication. Bundle briefs are not produced assets. D-35 art alternatives, actual budgets, detailed asset files and tests remain open.
