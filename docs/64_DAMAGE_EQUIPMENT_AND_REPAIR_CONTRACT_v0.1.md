# Wild Fusion — Damage, equipment, treatment and condition contract
**Status:** Proposed D-21/22/24/36; [structured player and conflict contracts](../planning/player-conflict-contracts.v0.1.json). All combat mechanics are abstract fictional game rules. M6 boundary unchanged.

## Damage and treatment
- **units:** Integer milli-HP and milli-condition, clamp 0..100000; effect calculation rounds down once at commit; presentation rounds independently.
- **categories:** ["kinetic","explosive","thermal","electrical","environmental","biological"]
- **scope:** M6 only controlled test interaction and limited environmental loss; no advanced PvP or M7 fauna/hazard simulation. M7 exposure/fauna, M8 fictional equipment and eligible conflict. Explosive category reserved, no explosive equipment required.
- **resolution:** Stable action ID bound to actor/session sequence, current equipped item and target/scene revision. Validate current scope/profile/permission, actor alive, not spawn-protected, eligible target, resources, cooldown, distance and authoritative visibility; reject stale or impossible movement. Server-only current-state model is initial fallback. Compare bounded historical evaluation under D-21; never rewind permissions, ownership, protection, health, cargo or durable transaction history. Reject requests exceeding accepted age; candidate maximum 150ms history for comparison, not network guarantee. Deduplicate committed results; accepted legal misses still consume declared action charge and wear, rejected intent consumes neither. A legal hostile action ends own spawn protection before any damage eligibility check; protected attacker cannot deal damage in same action. No critical-hit multipliers, stacking stun or compulsory injuries in baseline. Health and item condition separate; blocked/denied action provides filtered reason. Recovery and damage updates serialized per character; death committed once.
- **equipment use:** [{"id":"equipment.emergency_baton","category":"kinetic","target":"eligible actor/fauna only","range_m":2,"base_hp":15,"cooldown_s":0.8,"charge":0},{"id":"equipment.pulse_tool","category":"kinetic","target":"eligible actor/fauna only","range_m":25,"base_hp":12,"cooldown_s":0.6,"charge":1},{"id":"equipment.range_tool","category":"kinetic","target":"eligible actor/fauna only","range_m":60,"base_hp":24,"cooldown_s":1.5,"charge":1},{"id":"equipment.contest_tool","category":"objective","target":"declared exposed objective only","range_m":3,"objective_points":10,"cooldown_s":3,"charge":0}]
- **protection:** {"rule":"Only one worn body item and one mask; choose largest applicable mitigation, never sum. Condition zero or charge zero disables that protection. Damage-category match required, no gear protects everything.","field_armor":{"kinetic_fraction":0.25},"weather_gear":{"exposure_fraction":0.5},"heat_gear":{"heat_fraction":0.6},"filter_mask":{"toxin_fraction":0.5,"dust_stamina_fraction":0.5},"workwear":"Visual baseline comfort; no implicit damage mitigation."}
- **injury:** {"status":"conditional_D-36","candidate":"One temporary injury flag, movement multiplier 0.9, duration 60 active-player seconds, only after surviving eligible damage >=25 HP; no reapplication extends duration during existing injury; no stacking. Stabilizer removes one flag after 3s uninterrupted; if injury rejected, classify stabilizer conditional/deferred rather than sell useless gear."}
- **medical:** Recovery wrap reserves one on start, consumes at first committed healing tick; 2HP per second up to 20HP/10s, no overheal, no ticks after interruption/death/logout; before first tick cancellation returns reservation, afterward no refund. Stabilizer consumes only on successful completion; interrupt before commit releases reservation. One active treatment at a time; candidate interruption by damage, explicit cancel, movement beyond action envelope or disconnect. All timers and applied ticks persisted; no healing offline.

## Equipment restoration
All 17 original equipment definitions plus sample canister classified. Equipment repair overrides generic repair above emergency range, only for its listed material; no repair of consumed items. For gather/repair tool use scrap at hand, 1 per 10 condition up to 25 as existing emergency fixture, then 1 per 25 for normal restoration is a conflicting cheaper rule: use 1 per 10 for ALL starter tool restoration to avoid arbitrage; per-25 rule only nonstarter items. Tool cannot require itself for emergency repair. For nonstarter wear items, hand emergency restoration to 25 via prior scrap rule except filter charge uses biomass, not scrap. Full workshop repair consumes listed material and time, with per-item prereq and current rights. All costs candidate; prevent repair of destroyed object or duplication via split/merge. Distinct instance IDs for nonstackable durable gear; charge and fractional wear persisted, no client authority.
| Equipment | Kind | Wear / consumption | Normal restoration material |
|---|---|---|---|
| equipment.gather_tool | condition | 1 per successful gather | resource.scrap ×1 per 10 |
| equipment.repair_tool | condition | 1 per committed repair | resource.scrap ×1 per 10 |
| equipment.survey_tool | condition | 1 per completed new scan | component.wire ×1 per 25 |
| equipment.workwear | condition | 1 per 20s eligible hazardous exposure | resource.biomass ×1 per 25 |
| equipment.weather_gear | condition | 1 per 10s mitigating exposure | resource.biomass ×1 per 25 |
| equipment.heat_gear | condition | 1 per 10s mitigating heat | material.glass ×1 per 25 |
| equipment.filter_mask | charge | 1 per active protected second | resource.biomass ×1 per 25 |
| equipment.field_armor | condition | 1 per 5HP prevented, accumulated | material.iron_plate ×1 per 25 |
| equipment.recovery_wrap | consumable | one on first healing tick | none |
| equipment.stabilizer_kit | consumable | one on successful removal | none |
| equipment.emergency_baton | condition | 1 per committed action | material.iron_rod ×1 per 25 |
| equipment.pulse_tool | condition | 1 per committed action | component.mechanical_parts ×1 per 25 |
| equipment.range_tool | condition | 1 per committed action | component.servo ×1 per 25 |
| equipment.contest_tool | condition | 1 per committed action | component.basic_circuit ×1 per 25 |
| equipment.energy_cell | consumable | one per accepted ranged action | none |
| equipment.beacon | condition | only committed eligible damage; not passive use | component.wire ×1 per 25 |
| equipment.signal_marker | reusable | no wear, remove/recover same instance | none |

Sample canister reusable typed container, no wear in baseline. Normal starter tool repair uses 1 scrap per 10 restored condition at hand; the per-25 table increment is explicitly overridden by this rule and must be canonicalized before freeze. 
## Constructed asset repair
For each constructed machine/structure/vehicle, candidate normal restore cost at workbench/authorized service interaction = for each original paid ingredient ceil(original_paid_quantity * restored_condition / 400), minimum one per present paid ingredient, maximum restored condition 100; 1s per 5 restored points rounded up. Preserve original cost/version. Emergency scrap route to 25 remains separate; vehicle can tow or manually restore without functioning advanced factory. Test no arbitrage versus rebuilding or deconstruction; formula may be too expensive for cheap pieces and remains open D-36. No new repair recipe IDs assumed; actual repair action data required.
Verify M7-019/020, M8-007 and regression of all applicable equipment IDs. Values are balance candidates, not validated. Injury remains conditional and no useless stabilizer shipped.
