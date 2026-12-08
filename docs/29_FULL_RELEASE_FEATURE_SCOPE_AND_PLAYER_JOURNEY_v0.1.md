# Wild Fusion — Proposed full-release feature scope and player journey
**Status:** Candidate D-36 input; not a scope lock. M6 retains document 02 authority.

## Creative direction
Default treatment A from 22: a lost industrial frontier. No named planet or canonical backstory fixed yet. Environmental narrative reveals why former facilities failed through functional salvage, local records and landscape consequences; no mandatory scripted campaign. Aesthetic: rugged field-built machines evolve into precise modular industry; painted metal, exposed service interfaces, worn concrete, distinctive natural silhouettes; avoid copying reference game assets or layouts. Contrast quiet wilderness, intimate shelters, and rhythmic large factories. Produce competing A/B/C reference sets before selecting D-35; no concept art has been generated in this increment.

## Seven-stage player journey
| Stage | Player goal | Unlock condition (candidate) | New capability | Exit/recovery |
|---|---|---|---|---|
| 0 Arrival | Survive and orient | Join/spawn; locate alternate starter resources | Hand gathering, workbench, shelter | Craft starter workshop; recovery spawn after death |
| 1 Workshop | Remove repetitive work | Build smelter, generator, extractor, assembler | Ore/ingot/parts chain, belts, diagnostics | Produce parts and expand; manually bypass a blocked line |
| 2 Settlement | Make repeatable production | Demonstrate working starter chain; submit manufactured samples | Research, storage/filtering, structural kits, blueprints | Operate multiple stable lines; repair and salvage |
| 3 Regional industry | Reach better resources | Survey alternate deposit, build depot and freight link | Road freight, claims, trade, alternative power | Ship cargo to main site; alternate route/manual delivery |
| 4 Specialization | Resolve complex inputs | Operate steel/glass/concrete and at least one fluid chain | Refinery, advanced grid, circuits, controls | Deliver advanced component; isolate spills/faults |
| 5 Industrial society | Coordinate and protect | Establish group or solo settlement; demonstrate exchange or local substitute | Roles, contracts, contest profiles, recovery | Sustain operations after conflict or peaceful hazard; no PvP victory requirement |
| 6 Civilization | Build something larger than one line | Advanced manufacturing and transport capacity | Regional grid, freight/rail hub, research array, declarative controls | Repeatable goals with distinct benefits; no forced ending or daily obligation |

## Candidate feature ledger
### F-001 — Character movement and interaction
- Milestone: M6; first_playable_existing_boundary.
- Source: 02 §5; 04 §5.
- Dependencies: none in this feature ledger.
- Scope: Walk/sprint/jump, interact; server range/permission validation; configurable input.
- Acceptance: Reach and interact with legal targets; reject distant or unauthorized action.

### F-002 — Health, stamina and recovery
- Milestone: M6; first_playable_existing_boundary.
- Source: 02 §5; 15 §7.
- Dependencies: F-001.
- Scope: Health/stamina, designated spawn and profile-aware recovery; no permanent character wipe.
- Acceptance: Death/reconnect yields exactly one recovery outcome.

### F-003 — Gathering and deposits
- Milestone: M6; first_playable_existing_boundary.
- Source: 02 §6; 08 §3; 09 §5.
- Dependencies: F-001.
- Scope: Trees, rock and ore nodes, salvage, persistent source capacity; visible depletion.
- Acceptance: Gathering yields valid resources; replay and region reload cannot duplicate.

### F-004 — Inventory, crafting and storage
- Milestone: M6; first_playable_existing_boundary.
- Source: 02 §6–8; 05 §5.
- Dependencies: F-003.
- Scope: Stack, split, transfer, reserve, craft, deposit/withdraw; server authority.
- Acceptance: Concurrent transfer/craft preserves inventory invariants.

### F-005 — Starter construction
- Milestone: M6; first_playable_existing_boundary.
- Source: 02 §9; 14 §4.
- Dependencies: F-004.
- Scope: Foundation, wall, opening, workbench, storage, machine anchors.
- Acceptance: Place/rotate/reject/repair without double charge or overlapping geometry.

### F-006 — Extraction and thermal processing
- Milestone: M6; first_playable_existing_boundary.
- Source: 02 §6–8; 08 §6.
- Dependencies: F-004, F-005.
- Scope: Extractor and fuel-fired smelter, buffered input/output, fuel/blocked states.
- Acceptance: Produce ingots from ore and fuel; interrupt and restart without loss.

### F-007 — Assembly and starter automation
- Milestone: M6; first_playable_existing_boundary.
- Source: 02 §7; 08 §5.
- Dependencies: F-006, F-008.
- Scope: Assembler produces parts/circuits; belt moves items to machine/storage.
- Acceptance: Automate useful output and use it to expand workshop.

### F-008 — Starter electrical network
- Milestone: M6; first_playable_existing_boundary.
- Source: 02 §8; 05 §6.
- Dependencies: F-005.
- Scope: Fuel generator, cable/node, deterministic supply and consumers.
- Acceptance: Power loss suspends work, restoration resumes; no free energy.

### F-009 — Machine and logistics diagnostics
- Milestone: M6; first_playable_existing_boundary.
- Source: 11 §7–8; 19 §4–5.
- Dependencies: F-006, F-008.
- Scope: Machine status, starvation, blocked output, shortage, actionable explanation.
- Acceptance: Find and fix seeded fault without external instructions.

### F-010 — Starter world and exploration
- Milestone: M6; first_playable_existing_boundary.
- Source: 02 §4; 09 §3–5.
- Dependencies: F-003.
- Scope: One compact region and biome with alternate essential sources.
- Acceptance: Fresh player reaches all starter inputs and navigates back.

### F-011 — Authoritative multiplayer and persistence
- Milestone: M6; first_playable_existing_boundary.
- Source: 02 §10,13; 05 §8–9.
- Dependencies: F-004, F-005.
- Scope: Dedicated server; 2–4 real clients; transaction identity; save/restart/rejoin.
- Acceptance: Crash/reconnect and concurrent requests preserve committed state.

### F-012 — Starter ownership and controlled conflict
- Milestone: M6; first_playable_existing_boundary.
- Source: 02 §9–11; 10 §4.
- Dependencies: F-011.
- Scope: Basic ownership, shared access, one controlled damage/repair test.
- Acceptance: Reject unauthorized access; damage and repair authoritative.

### F-013 — Onboarding and accessibility baseline
- Milestone: M6; first_playable_existing_boundary.
- Source: 11 §3,13; 19 §9.
- Dependencies: F-001, F-009.
- Scope: Context guidance, remap, scaling, reduced motion, accessible feedback.
- Acceptance: Complete new-player loop with baseline settings and no developer instruction.

### F-014 — Advanced construction kit
- Milestone: M7; proposed_1.0.
- Source: 14 §3–8.
- Dependencies: F-005, F-011.
- Scope: Supports, stairs, ramps, roofs, gates, foundations, repair, blueprint planning.
- Acceptance: Build and extend representative factory; deterministic support after save/load.

### F-015 — Industrial research and specialization
- Milestone: M7; proposed_1.0.
- Source: 04 §13; 08 §8.
- Dependencies: F-007, F-010.
- Scope: Manufactured samples, survey data, lab unlocks; personal baseline plus shared facilities candidate.
- Acceptance: Unlock graph reachable solo and group; member exit preserves essential knowledge.

### F-016 — Materials and specialized manufacturing
- Milestone: M7; proposed_1.0.
- Source: 08 §3,5–6.
- Dependencies: F-007, F-015.
- Scope: Steel, glass, concrete, polymers, motors, frames, advanced circuits.
- Acceptance: No inaccessible or free-output loops; new recipes solve meaningful problems.

### F-017 — Advanced item logistics
- Milestone: M7; proposed_1.0.
- Source: 04 §10; 16 §9.
- Dependencies: F-007, F-009.
- Scope: Splitters, mergers, filters, vertical lifts, loaders, priority and storage.
- Acceptance: Reconfigure topology under load; backpressure and removal preserve contents.

### F-018 — Advanced power
- Milestone: M7; proposed_1.0.
- Source: 04 §11; 16 §9.
- Dependencies: F-008, F-016.
- Scope: Substations, battery storage, switches, priority, alternative generation.
- Acceptance: Isolate fault, recover grid and conserve energy after restart.

### F-019 — Fluid and chemical processing
- Milestone: M7; proposed_1.0.
- Source: 08 §7; 16 §9.
- Dependencies: F-016, F-018.
- Scope: Pipes, pumps, tanks, valves, refinery, bounded waste handling.
- Acceptance: Flow/transfer conservation; incompatible fluids rejected; waste backpressure visible.

### F-020 — Multi-biome world
- Milestone: M7; proposed_1.0.
- Source: 09 §4–10.
- Dependencies: F-010, F-011.
- Scope: Forest, uplands, coal basin, wetlands, geothermal basin; alternate essential paths.
- Acceptance: Distinct benefits/constraints; streaming and generation stable.

### F-021 — Surveying and ruins
- Milestone: M7; proposed_1.0.
- Source: 09 §5,8–9; 04 §7.
- Dependencies: F-015, F-020.
- Scope: Survey equipment, extraction ruins, relays, salvage, research sites and landmarks.
- Acceptance: Discovery provides usable data/route/technology without obligatory rare drop.

### F-022 — Fauna and local ecology
- Milestone: M7; proposed_1.0.
- Source: 17 §3–6.
- Dependencies: F-020, F-011.
- Scope: Passive, scavenger, territorial and predator roles; bounded habitat state.
- Acceptance: Threat cues, disengagement, capped populations, no reload harvest exploit.

### F-023 — Weather and industrial hazards
- Milestone: M7; proposed_1.0.
- Source: 17 §7–8; 09 §7.
- Dependencies: F-019, F-020, F-022.
- Scope: Weather, exposure, heat, toxic pockets, bounded local incidents.
- Acceptance: Warning, mitigation, recovery; no runaway destructive propagation.

### F-024 — Road freight and cargo
- Milestone: M7; proposed_1.0.
- Source: 16 §4–8.
- Dependencies: F-014, F-016, F-020.
- Scope: Utility transport, freight truck, cargo loading, roads and depots.
- Acceptance: Cargo ownership remains unique through transfer/restart/boundary.

### F-025 — Group organization and claims
- Milestone: M8; proposed_1.0.
- Source: 10 §2–5; 14 §9.
- Dependencies: F-011, F-014.
- Scope: Roles, settlement core, outposts, group exit, claim rules.
- Acceptance: Permission matrix rejects privilege escalation and unauthorized mutation.

### F-026 — Trade and bilateral contracts
- Milestone: M8; proposed_1.0.
- Source: 10 §10; 04 §14.
- Dependencies: F-025, F-024.
- Scope: Atomic direct trade and simple delivery contracts; no global auction.
- Acceptance: Disconnect/concurrent acceptance/retry cannot double-spend.

### F-027 — Combat and equipment
- Milestone: M8; proposed_1.0.
- Source: 15 §3–7.
- Dependencies: F-012, F-016, F-022.
- Scope: Abstract melee, ranged, armor, medical and utility equipment, server damage.
- Acceptance: Authoritative validated outcomes, latency fairness, readable injury/counterplay.

### F-028 — Server profiles and raids
- Milestone: M8; proposed_1.0.
- Source: 10 §6–9,12; 15 §8–11.
- Dependencies: F-025, F-027.
- Scope: Peaceful and mixed-frontier candidate; protected cores and bounded contest.
- Acceptance: Offline, solo and defender recovery; no endless contest or core-protection bypass.

### F-029 — Social recovery and moderation
- Milestone: M8; proposed_1.0.
- Source: 10 §13; 18 §6,10.
- Dependencies: F-025, F-028.
- Scope: Reports, evidence review, role-scoped admin, group exit and recovery.
- Acceptance: Moderator reconstructs incident; all privileged writes audited.

### F-030 — Rail freight
- Milestone: M9; proposed_1.0.
- Source: 16 §6,9; 20 layer F.
- Dependencies: F-024, F-017, F-025.
- Scope: Locomotive, freight wagon, rail, station, loading, block signals.
- Acceptance: No conflicting reservations; safe deadlock resolution; cross-region cargo intact.

### F-031 — Scheduled transport routes
- Milestone: M9; proposed_1.0.
- Source: 16 §10.
- Dependencies: F-024, F-017.
- Scope: Saved stops, load policy, schedule, fuel estimate, blocked route recovery.
- Acceptance: Unattended delivery completes and resumes safely after restart.

### F-032 — Advanced industrial controls
- Milestone: M9; proposed_1.0.
- Source: 04 §10,13; 08 §8.
- Dependencies: F-017, F-018, F-019.
- Scope: Sensors, filters, bounded declarative logic, precision assembly; no arbitrary scripting.
- Acceptance: A conditional production line responds correctly and exposes diagnostics.

### F-033 — Civilization projects and endgame
- Milestone: M9; proposed_1.0.
- Source: 04 §20; 00 §9.
- Dependencies: F-015, F-018, F-026, F-030, F-032.
- Scope: Regional grid, logistics hub, research array; scalable solo goals and optional collective projects.
- Acceptance: Each project creates distinct coordination/optimization challenge and durable payoff.

### F-034 — Complete UX and presentation
- Milestone: M9; proposed_1.0.
- Source: 11; 19; 23.
- Dependencies: F-013, F-033.
- Scope: Settings, map, research, factory overlays, permissions, trade, vehicle and rail UI; final assets/audio.
- Acceptance: All mandatory UI states, localization and representative scene quality accepted.

### F-035 — Server lifecycle and distribution
- Milestone: M10; proposed_1.0.
- Source: 18; 06 M10–11.
- Dependencies: F-011, F-029, F-034.
- Scope: Server browser, self-hosted packages, backups, migrations, privacy, support, monitoring.
- Acceptance: Clean install/upgrade/restore/rejoin with verified artifact hashes.

### F-036 — Full 1.0 quality and release readiness
- Milestone: M11/1.0; proposed_1.0.
- Source: 24; 06 M9–12.
- Dependencies: F-033, F-034, F-035.
- Scope: Full progression, regression, accessibility, performance, content rights, release package.
- Acceptance: All frozen mandatory gates pass; publish only with actual permission.

### F-101 — Global auction, taxation and complex economy
- Milestone: POST-1.0; proposed_deferred.
- Source: 04 §14; 10 §10.
- Dependencies: none in this feature ledger.
- Scope: Not necessary to direct trade; requires population/economy evidence.
- Acceptance: No advertisement as launch feature.

### F-102 — Aircraft, drones, maritime freight and specialized cranes
- Milestone: POST-1.0; proposed_deferred.
- Source: 16 §6; 09 §4.
- Dependencies: none in this feature ledger.
- Scope: Defer advanced vehicle families pending transport proof.
- Acceptance: No placeholder launch menus.

### F-103 — Full voxel world, orbital/planetary megaprojects
- Milestone: POST-1.0; proposed_deferred.
- Source: 00 §9; 09 §6.
- Dependencies: none in this feature ledger.
- Scope: Outside bounded world baseline.
- Acceptance: No implicit launch requirement.

### F-104 — Executable modding and global cross-server services
- Milestone: POST-1.0; proposed_deferred.
- Source: 02 §3; 12 §15; 13 D-16.
- Dependencies: none in this feature ledger.
- Scope: Threat model and scale proof required.
- Acceptance: No unsupported APIs.

### F-105 — Complex NPC factions and voiced campaign
- Milestone: POST-1.0; proposed_deferred.
- Source: 02 §3; 22.
- Dependencies: none in this feature ledger.
- Scope: Environmental storytelling remains in 1.0.
- Acceptance: No mandatory narrative lockouts.

### F-106 — Deep ecological simulation and large-scale collapse
- Milestone: POST-1.0; proposed_deferred.
- Source: 14 §5; 17 §5; 20.
- Dependencies: none in this feature ledger.
- Scope: Bounded local systems in candidate 1.0; deeper simulation only if proven.
- Acceptance: No unbounded physics or population simulation.

### F-107 — Coastal biome and marine-specific infrastructure
- Milestone: POST-1.0; proposed_deferred.
- Source: 09 §4; 16 §6.
- Dependencies: none in this feature ledger.
- Scope: Five candidate biomes in 1.0; coastal shelf paired with later maritime depth.
- Acceptance: No claim of coastal content at launch.

## Scope rationale
Recommend rail and bounded declarative control for 1.0 because distance and automation are core fantasy, not peripheral content. Retain five candidate biomes, one road freight family and one utility family, limited fauna, peaceful and mixed profiles, direct trade and simple bilateral delivery contracts. Defer aircraft, drones, marine routes/coastal biome, complex markets, broad NPC factions, full voxel terrain, arbitrary scripts and unbounded simulations. This is a draft tradeoff, not a director-approved reduction. D-36 must assess cost, capabilities, progression and quality; after freeze no silent scope cut. If a required feature fails, quarantine and resolve within approved alternatives rather than advertise it unfinished.

## Endgame project rules
Grid: deliver stable power across separated production sites and maintain priority during a simulated shortage. Freight hub: maintain scheduled deliveries between two resource regions with recoverable route disruption. Research array: use survey data, advanced components and sustained energy to unlock optional efficiency or new production choices; no compulsory server-wide participation. All have smaller solo-scale forms and optional collective scale; neither rare loot nor victory over another group is required. Quantities, rewards, timers and completion thresholds need dedicated balance definitions. No orbital project promised.
