# WILD FUSION
## Combat, Damage, Equipment, and Raid Design

**Version:** 0.1  
**Status:** Proposed detailed design; balance and server rules unapproved  
**Scope:** Player conflict, damage, protective equipment, death/recovery, structure damage, raids, and counterplay.

## 1. Purpose

Combat exists because industrial civilization creates contested resources, routes, facilities, and political relationships. It must create consequential decisions without making combat the only valid playstyle or turning every offline period into a risk of total loss.

Combat is a supporting system in an industrial survival game. It should be readable, responsive, server-authoritative, and subordinate to the game's larger logistics and social systems.

## 2. Design pillars

- **Meaningful stakes:** engagements can change control of a route, shipment, outpost, or objective.
- **Counterplay:** scouting, warning, fortification, retreat, diplomacy, logistics, and repair are legitimate responses.
- **Recoverability:** death and defeat create setbacks, not routine permanent exclusion from play.
- **Industrial integration:** equipment and ammunition require production choices and supply chains, but no player should be forced into PvP to access core progression.
- **Server truth:** clients never decide damage, hits, loot ownership, raid outcomes, or inventory transfer.
- **Profile clarity:** server rules are visible before players commit time to a world.

## 3. Combat roles and interaction types

Combat should support several activities:
- Personal defense against environmental or fauna threats.
- Defensive response to trespass, theft, sabotage, or assault.
- Contested transport and cargo interception.
- Outpost assaults and limited objective-based raids.
- Organized group engagements.
- Non-lethal control and utility interactions where feasible, such as alarms, barriers, searchlights, decoys, and disruption.

Industrial tools may have limited defensive utility, but they should not make dedicated equipment irrelevant.

## 4. Damage model

### 4.1 Damage categories
Use abstract game categories:
- Kinetic: ordinary direct-impact damage.
- Explosive: area or structure-directed blast damage.
- Thermal: fire, heat, and high-temperature environmental damage.
- Electrical: shocks, overloads, and utility-system hazards.
- Environmental: fall, exposure, drowning, gas, pressure, or other world hazards.
- Biological: bites, toxins, infection-like status effects, or other fauna-origin effects.

Exact names, magnitudes, armor interactions, and effects remain data-driven.

### 4.2 Resolution
1. Client sends an input/action command with timestamp and sequence information.
2. Server validates weapon/tool state, cooldown, ammunition/energy, line-of-sight or projectile simulation, range, and legal target state.
3. Server resolves hit and damage using authoritative world state.
4. Server updates health, armor condition, status effects, structure state, and combat logs atomically.
5. Clients receive result events and play predicted/confirmed feedback without becoming damage authorities.

For latency handling, compare server-side rewind, bounded lag compensation, and simple authoritative projectile simulation during multiplayer PoT. Rewind must have strict time bounds and must not permit shots against impossible historical states.

### 4.3 Damage and condition
Health, armor condition, and status effects are separate concepts. Protective equipment should mitigate defined categories rather than provide an opaque universal percentage. Critical hits, stagger, suppression, bleeding, and other effects should be conservative; avoid stacking effects that remove player control for long periods.

## 5. Equipment families

Candidate categories:
- Melee and emergency defense.
- Compact personal defense tools.
- Precision or longer-range tools.
- Area-denial and breaching equipment.
- Non-lethal control and utility devices.
- Protective clothing and armor.
- Medical and recovery supplies.
- Detection, reconnaissance, alarm, and counter-surveillance equipment.

Specific weapon names, exact performance, and recipe quantities are content decisions that must be playtested. This document intentionally defines function classes, not real-world specifications.

### 5.1 Equipment trade-offs
Each item should trade among:
- Weight and inventory space.
- Material and manufacturing cost.
- Maintenance and repair burden.
- Noise and visibility.
- Energy/ammunition dependence.
- Range and intended role.
- Handling and accessibility.
- Suitability for fauna, player combat, or structures.

No single equipment tier should dominate every scenario.

## 6. Survival, injury, and medical play

Avoid a dense collection of status bars. Health is primary; secondary conditions should appear only when they change decisions.

Potential conditions:
- Bleeding or ongoing injury.
- Burn/thermal injury.
- Electrical disruption.
- Toxin exposure.
- Fracture or movement impairment.
- Fatigue or temporary stamina limitation.

Each condition must have a clear cause, readable severity, treatment path, and duration. Medical supplies should not require a complex minigame during active combat. Injury recovery must not create an unfun chain where a defeated player is repeatedly unable to defend themselves.

## 7. Death and recovery

### 7.1 Goals
- Make dangerous trips and engagements matter.
- Give winners a clear and bounded reward.
- Give defeated players a reliable path back into play.
- Prevent spawn camping and repeated kill loops.
- Prevent item duplication during drop, pickup, death, disconnect, and server restart.

### 7.2 Candidate death flow
1. Server records death event and authoritative inventory snapshot.
2. Inventory is divided according to the selected server profile: retained, dropped, protected, or consumed.
3. A recoverable container/marker is created where allowed.
4. Respawn options are selected under spawn rules.
5. Spawn protection, where used, ends on clear conditions such as attacking or entering a contest zone.
6. Loot access and expiry are server-controlled and logged.

Do not finalize drop percentages, recovery timers, or protection durations until solo, group, and high-population tests are complete.

## 8. Raid and structure-conflict model

### 8.1 Raid objective
A raid should be a costly attempt to achieve a concrete objective: seize a depot, disable an outpost, capture cargo, interrupt production, or force a negotiation. It should not be optimized around deleting a player's entire history.

### 8.2 Candidate protection model
Retain the provisional mixed-frontier idea:
- Core settlement assets receive stronger protection and more predictable recovery.
- Outposts, depots, remote extractors, cargo, and exposed logistics links carry greater risk.
- Some zones or server profiles may permit more direct conflict, but rules must be stated at entry.
- No protection mechanic should be bypassable by changing ownership, disconnecting, or moving a container through a boundary.

This is a candidate model, not a final balance decision.

### 8.3 Warning and escalation
Where a raid profile uses declared siege windows:
- An initiating action creates a server-recorded contested state.
- Defender notifications are sent through in-game channels.
- The UI displays objective, attacker/defender eligibility, and the rules in force.
- Escalation phases are predictable and logged.
- A raid does not become legal merely because a defender is offline.
- Rules must prevent attackers from keeping a location permanently locked in a contested state.

Alternative profiles may use open conflict. Profile rules must be explicit and consistent.

### 8.4 Raid economy
Raid capability should require meaningful logistical preparation: equipment, energy/ammunition, transport, scouting, and recovery. Costs must scale with target value and should not create a trivial economic snowball for the largest group.

Defenders should be able to invest in alarms, access control, layered barriers, redundant power, decoys, repair stores, patrol routes, and agreements with other groups.

### 8.5 Loss limits and recovery
Test caps or safeguards on:
- Core production loss.
- Stored progression-critical items.
- Repeated raids against the same group.
- Loot concentration and transfer.
- Offline vulnerability.
- Group disbanding or owner absence.

Avoid guaranteed full recovery; also avoid unbounded loss. The chosen model must create credible stakes for attackers and defenders.

## 9. Anti-grief and fairness rules

- Spawn protection prevents immediate repeated kills but cannot be used to attack with immunity.
- Safe areas must not permit combat exploits or item laundering.
- New-player protection must not create permanent invulnerability.
- Group size and equipment advantage should be visible in balance telemetry.
- Repeated targeting, harassment, and collusion require reporting and moderator tools.
- Structures cannot be made invulnerable through placement exploits.
- Combat event logs must support moderation and dispute review without exposing private player data unnecessarily.

## 10. Industrial integration

The economy should support multiple routes:
- Players can craft basic survival and defensive equipment with modest inputs.
- Advanced gear depends on higher-tier materials and specialized manufacturing.
- Ammunition/energy costs create logistics demand.
- Repair consumes materials and machine time.
- Defensive infrastructure uses the same power, storage, and maintenance rules as industry.
- A combat-focused group still needs explorers, miners, manufacturers, traders, and logistics.

Do not create an exclusive PvP resource needed for mandatory research.

## 11. Server profiles

Candidate profiles:
- Cooperative/PvE: player-versus-player damage and raiding disabled or explicitly opt-in.
- Mixed frontier: protected core plus vulnerable frontier assets.
- Competitive conflict: wider contest rules and shorter recovery protections.
- Private/custom: server operator chooses from bounded, testable presets; unrestricted arbitrary rule scripts are deferred.

A server browser must display the active profile, loot rules, raid rules, team limits, wipe policy, and moderation standard.

## 12. First playable boundary

The first industrial multiplayer playable should not require player combat, advanced weapons, armor tiers, raid systems, or a fully balanced death economy. The first playable may include only the simplest environmental damage needed to prove the survival loop. Combat is a later vertical slice after authoritative multiplayer inventory, damage events, and persistence are proven.

## 13. Exploit and failure cases

- Duplicate loot after disconnect during pickup.
- Client replays an attack command.
- Historical rewind allows damage after a player has moved behind cover.
- Two groups claim the same contested object.
- A raid timer is paused by server restart or attacker disconnect.
- Player leaves a group while a raid or trade is unresolved.
- Storage is destroyed while contents are being moved.
- Respawn protection is abused to scout or attack.
- A group repeatedly raids a solo player with no meaningful counterplay.
- Cross-region combat or projectile events arrive out of order.

## 14. Acceptance tests

- All damage and inventory outcomes are server-authoritative.
- Replayed or duplicated requests cannot consume or create resources more than once.
- Death/recovery outcomes remain consistent after restart.
- Every server profile exposes understandable rules.
- New-player and solo scenarios retain viable progression.
- Attackers must make meaningful investment; defenders have meaningful counterplay.
- Combat cannot indefinitely prevent another player from accessing the game.
- Moderation tools can reconstruct a contested incident from authoritative event records.

## 15. Open decisions

- Hit validation and lag compensation model.
- Damage categories and armor interaction.
- Death inventory policy per server profile.
- Whether siege windows are used and how they are scheduled.
- What assets are protected, contestable, or destructible.
- Spawn protection and recovery rules.
- Equipment noise/signature and detection relationship.
- Whether player injury systems are included in first public release.
