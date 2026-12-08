# Wild Fusion — Environmental incident and ecology contract
**Status:** Candidate D-27/28/29; [structured contracts](../planning/structural-transport-event-contracts.v0.1.json).
## Bounded incidents
| Event | Hazard | Trigger | Extent | Mitigation |
|---|---|---|---|---|
| event.weather_storm | hazard.storm | eligible active region, weather substream | region-local weather zone | shelter or delay |
| event.flood_route | hazard.flood | eligible marked wetland corridor, weather transition | validated low route, alternate must exist | elevated detour |
| event.exposure | hazard.exposure | player exposed in marked eligible zone | per-player exposure; no global timer | shelter/weather gear |
| event.dust | hazard.dust | eligible disturbed coal-basin site | local marked volume | mask or detour |
| event.ground_warning | hazard.unstable_ground | surveyed unstable terrain or wet-ground condition | placement exclusion; no unbounded terrain changes | reinforce or alternate pad |
| event.heat | hazard.heat | eligible geothermal zone | per-player local exposure | heat gear/retreat |
| event.toxic | hazard.toxic_pocket | marked vent or contained industrial hazard | local volume; no hidden damage | mask or safe corridor |
| event.fire | hazard.industrial_fire | explicit eligible damage/fault event, not random passive offline destruction | max 4 connected 2m cells, no recursion | isolate/suppress, repair |
| event.electrical_fault | hazard.electrical_fault | committed network fault/damage | affected isolated node or edge only | isolate and repair |
| event.wet_ground | hazard.wet_ground | eligible rain/terrain state | marked placement zone | elevated support/bypass |
Stable event ID from world/region/trigger ordinal; one active damaging incident per region candidate, plus per-player exposure memberships separately bounded. No damage before warning; active clock persists. Resolve on mitigation, eligibility end or max duration. Restart cannot replay damage/rewards. Permanent terrain zones remain present after incident, but an entering player gets warning; exposure timers persist per player/zone and reconnect cannot reset damage eligibility. Only declared damaging exposure applies; overlapping damage capped at max eligible rate candidate, not summed. No advancing player HP offline; dormant industrial damage paused by default unless tested D-10 policy. Use existing hazard assets and captions; no new event loot or required attendance. Optional rare discovery/relay activation events deferred until individually specified; no extra material source from events.
All candidate warnings 5s and max active interval 120s from existing catalog; cooldown 300s candidate. No recursive spread. Permanent zones separate from event life. No new reward inventory or new asset bundle.
## Fauna
- recovery_per_habitat: 1
- recovery_interval_active_s: 600
- attack_cooldown_s: 2
- territory_radius_m: 20
- spawn_min_distance_m: 30
- active_cap: Use catalog per-species caps, max 30 combined per active region or sum of eligible caps whichever smaller; actual CPU gate D-27.
- signal: Candidate 2m logical cell, normalized 0..100 noise/light/heat/waste signals, radius <=32m, update 2Hz, decay 10 units/s after source removed; local max not global sum. No new pollution tax. State transitions use species thresholds; choose thresholds by graybox, never impose mandatory combat. Passive no attack, all hostile pursuit capped by catalog; retreat outside den/leash or after timer. No structural fauna damage baseline.
- population: Persist aggregate count and next recovery ordinal per habitat, no catch-up unbounded; dormant increment capped at remaining habitat capacity per 600 active-world seconds only if D-10 verifies, otherwise paused. Materialize stable IDs only in eligible habitat outside view/secured structure and min distance. Single owner migration, no repeat kill rewards. No mandatory wildlife loot.
M7-015/017 and existing M7-009/010 specify test evidence. No fauna simulation or hazard incidents in M6. Actual signal thresholds and mitigation geometry, spawn routing and benchmark evidence remain unresolved. Rare encounters, facility activation and world-wide events not silently promised.
