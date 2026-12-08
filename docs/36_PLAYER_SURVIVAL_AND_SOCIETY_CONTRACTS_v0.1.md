# Wild Fusion — Player, survival and society contracts
**Status:** Draft; numeric fixtures, not validated. Sources 02, 10, 11, 15, 19, 29. [Player catalog](../planning/player-catalog.v0.1.json).

## Player
Health/stamina 100, walk 3.5 m/s, sprint 6 m/s, drain 12/s, recover 15/s after 2s; interact within 3m. Inventory 24 slots, hotbar 8 references (not extra storage). Server owns movement envelope, health, condition, cooldown, inventory; client predicts presentation only. No obligatory hunger/hydration; D-14 evidence needed. Remap, sensitivity, FOV, reduced motion cannot grant speed or authority advantages. M6 uses minimal gathering/repair tools or equivalent actions and controlled test-only damage interaction, not expanded combat catalog. Starter grant once per character or loss recovery, nontradeable recovery version; no reconnect duplicates.

## Equipment
| Item | Scope | Unlock | Ingredients | Effect |
| --- | --- | --- | --- | --- |
| Salvage Multi-tool | M6 | technology.starter | 2 resource.wood, 2 resource.stone, 1 resource.scrap | Starter gathering tool, condition 100 |
| Field Repair Tool | M6 | technology.starter | 2 resource.wood, 3 resource.scrap | Repair interaction; separate material charge |
| Survey Scanner | M7 | technology.survey | 1 component.basic_circuit, 2 component.wire, 2 material.iron_ingot | Local resource survey 60 m candidate |
| Frontier Workwear | M7 | technology.fabrication | 4 resource.biomass, 2 material.plank | Baseline environmental comfort |
| Weather Suit | M7 | technology.fabrication | 6 resource.biomass, 1 material.iron_plate | 50% exposure mitigation |
| Heat Shield Suit | M7 | technology.metallurgy | 2 material.steel_ingot, 1 material.glass, 6 resource.biomass | 60% heat mitigation |
| Filter Mask | M7 | technology.metallurgy | 1 material.iron_plate, 4 resource.biomass, 1 material.glass | Dust/toxin mitigation, charge 100 |
| Field Armor | M8 | technology.metallurgy | 4 material.steel_ingot, 2 material.iron_plate, 4 resource.biomass | 25% abstract impact mitigation, condition 100 |
| Recovery Wrap | M7 | technology.fabrication | 2 resource.biomass | Restore 20 HP over 10s if uninterrupted |
| Stabilizer Kit | M8 | technology.metallurgy | 3 resource.biomass, 1 material.glass | Remove one eligible injury after 3s interaction |
| Emergency Baton | M8 | technology.fabrication | 2 material.iron_rod, 2 resource.wood | Abstract melee defense, 15 HP, 0.8s cooldown |
| Pulse Defender | M8 | technology.metallurgy | 3 material.steel_ingot, 1 component.basic_circuit, 2 component.mechanical_parts | Fictional close defense, 12 HP, 0.6s cooldown, 25m range |
| Range Sentinel | M8 | technology.precision | 3 material.aluminum_ingot, 1 component.advanced_circuit, 1 component.servo | Fictional precision defense, 24 HP, 1.5s cooldown, 60m range |
| Contest Disruptor | M8 | technology.metallurgy | 4 material.steel_ingot, 2 component.basic_circuit | Objective-only abstract disruption, 10 objective points, 3s cooldown |
| Energy Cell | M8 | technology.metallurgy | 1 material.copper_ingot, 2 component.wire | One fictional charge per committed ranged action |
| Recovery Beacon | M7 | technology.fabrication | 1 component.basic_circuit, 2 component.wire | Eligible recovery spawn registration |
| Signal Marker | M7 | technology.survey | 1 resource.wood, 1 component.wire | Permission-aware local waypoint |
Equipment separate from 12 industrial M6 IDs; craft records gated by milestone AND tech. M6 hand craft, later workbench. Durability decreases only on committed use, cannot go negative; broken tool disabled, repair material/cost to specify. Consumable applied once, interruption cannot double apply; protection and condition separate. Fictional abstract game combat only. Validate range, target, cooldown, profile and authority before hit/damage; no client hit authority; D-21 compare network approaches. Energy cell consumed per accepted ranged action; no free firing. No universal gear dominance.

## Death and recovery
Alive → death committed → recovery choice → respawned (incapacitation only if separately proven). Death captures exact inventory; profile splits retained/dropped/consumed, at most one recovery container, retry returns same result. Marker only authorized viewer. Candidate recovery expiry 900s active-server time, logged sink. Spawn protection 30s candidate, ends on hostile action or explicit contest entry; never protects offensive actions. Downtime cannot shortcut expiry/protection. Preserve research and emergency recovery access, no repeated-kill grants. Re-entry summary includes losses and repair path.

## Group and permissions
Server hard deny > claim restriction > explicit entity deny/grant > role grant > default deny; deny wins at applicable layer; temporary grants cannot override higher deny. Identity server-bound, not display name. Owner manages transfer/disband/roles; officer invites/manages members and bounded conflict authorization; builder scoped construction/repair; operator machine/logistics/power configuration; quartermaster designated inventory/trade; member granted use; guest narrow expiring access. Enumerate exact capabilities from 10 §4; check each action and commit; revoke invalidates cached policy. Group assets stay with group, personal assets with player. Atomic owner transfer; disband after escrow/claim disposition. Audit role changes, ownership and privileged recovery. Claim fixture 32×32m core, 16×16m outpost, max one core and three outposts per group/owner; reject overlap, protected routes and monopoly. D-20/D-12 validate.

## Profiles
| Profile | Scope | Conflict | Death | Raid |
| --- | --- | --- | --- | --- |
| profile.cooperative | M8 | No involuntary PvP or player-caused loss of another owner's protected property | Retain carried inventory except committed consumption; recovery spawn | No siege; environmental hazards and consensual arena |
| profile.mixed | M8 | Protected registered core; marked contested outposts/routes | Retain starter tool, worn protection and research; loose cargo drops with profile-aware access | Exposed asset contests; major core siege conditional D-23 |
| profile.high_risk | POST-1.0 | Broader competitive conflict candidate | Unspecified | Separate scope and recovery validation required |
| profile.custom | M10 | Only validated profile presets/configuration | Inherit selected profile | No arbitrary combinations or silent changes |
Mixed contest candidate: proposal → eligibility validation → announcement → 10min preparation → 15min active objective → resolve/cancel → 60min cooldown (active-server time). Initially exposed registered outpost/cargo, not core destruction; validate role, location, eligible participants, objective and bounds per action. Persist timer and objective; no downtime free attack window or duplicate payout. Core cannot be routinely destroyed unattended; losses bounded and visible, preserve research, emergency crafting and core assets. Major siege conditional D-23; D-36 must explicitly classify before freeze, not silently remove. High-risk deferred candidate, no launch advertising.

## Trade/contract
Direct trade proposed → editable offers with integer revision → both confirm same revision → atomic commit → receipt or cancel/reject. Changed offer invalidates both confirmations, commit validates current inventory/capacity/permission, duplicate command returns receipt. Bilateral contract posted → accepted/escrow → in progress → delivered → settled, or expired/cancelled → deterministic refund. Escrow single durable owner, not copied items; exact cargo and destination validated, payout once. No global market/currency/tax assumed. Recovery grants disabled competitive; eligible grants require role, audit and provenance D-34. Tests cover roles/transfer/leave, denied map data, contest restart, expiry, repeated death, trade/contract concurrency, inaccessible spawn. No runtime test performed.
