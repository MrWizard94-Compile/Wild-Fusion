# WILD FUSION
## Ecology, Fauna, and World Threats

**Version:** 0.1  
**Status:** Proposed detailed design; population rules and difficulty are unapproved  
**Scope:** Wildlife, hostile fauna, environmental hazards, weather, pollution signatures, ecological resources, and region-level world simulation.

## 1. Purpose

The world must feel alive and consequential without becoming a constant combat treadmill. Ecology should make exploration, site selection, resource extraction, logistics, and industrial expansion more interesting. Threats must be telegraphed and learnable; the environment must create preparation choices rather than arbitrary punishment.

The world is not intended to be a full ecological simulator. It is a game system that uses believable relationships and bounded simulation to create a coherent player experience.

## 2. Ecological pillars

1. **Habitat gives meaning to place.** Different regions support different resources, species, hazards, and opportunities.
2. **Threats are legible.** Players receive environmental cues and can learn cause-and-effect.
3. **Wildlife is not infinite loot.** Populations, nests, and resources recover according to explicit rules.
4. **Industry leaves signatures.** Noise, light, heat, traffic, waste, and extraction can change local behavior.
5. **Counterplay is systemic.** Players can route around, reduce, contain, deter, protect against, or deliberately tolerate a threat.
6. **Server cost is bounded.** Distant ecology uses aggregated region state; detailed AI runs only where player activity warrants it.

## 3. Threat taxonomy

### 3.1 Wildlife roles
- **Passive/ambient species:** provide world life, tracks, sounds, and occasional renewable materials; usually avoid players.
- **Prey and scavengers:** react to disturbance, food, waste, and habitat change. May create indirect problems by attracting predators.
- **Territorial defenders:** protect dens, nests, watering sites, or feeding grounds; usually warn before escalating.
- **Predators:** track opportunities, avoid overwhelming groups, and disengage when risk is high.
- **Pack or swarm threats:** create localized danger around a nest or environmental condition; require preparation and area awareness.
- **Rare apex encounters:** optional high-risk events with strong telegraphing and non-mandatory rewards. Do not make a rare creature's drop a mandatory progression gate.

### 3.2 Non-fauna threats
- Severe weather and visibility loss.
- Temperature extremes and exposure.
- Flooding, unstable ground, landslides, or sinkholes if terrain simulation supports them.
- Toxic or oxygen-poor pockets, particulates, chemical spills, or geothermal hazards.
- Fire and industrial accidents.
- Infrastructure hazards such as high voltage, pressure, heat, or moving machinery.

Every hazard needs a consistent vocabulary: detection cue, severity, exposure rule, mitigation, and recovery.

## 4. Habitat and region model

A biome should be more than a color palette. Each region definition can specify:
- Terrain and vegetation families.
- Temperature, precipitation, wind, and visibility ranges.
- Water availability and movement constraints.
- Resource deposit families.
- Species habitat and migration suitability.
- Environmental hazards.
- Construction and transportation modifiers.
- Sound/visibility characteristics.
- Candidate points of interest and exploration rewards.

Biome boundaries should be blended where possible. A world region should store a stable seed and generator/content version so that regeneration is reproducible and updates can migrate deliberately.

## 5. Fauna behavior model

### 5.1 State-based behavior
Use a bounded state machine or utility model. Candidate states:
- Idle/ambient.
- Feeding or resource seeking.
- Moving between habitat points.
- Alerted by sound, light, scent, heat, or sight.
- Investigating.
- Warning/threat display.
- Defending territory or attacking.
- Retreating or disengaging.
- Resting/recovering.
- Injured or incapacitated, where supported.

Do not allow creatures to remain in an unbounded pursuit state. Every engagement has a disengagement condition and a path back to normal behavior.

### 5.2 Perception channels
Species may respond differently to:
- Visual line of sight and movement.
- Noise from tools, vehicles, generators, and factories.
- Light at night.
- Heat/thermal signatures.
- Food stores, waste, or processed materials.
- Direct disturbance of a nest or habitat.

These are gameplay signals, not a mandate for expensive universal scent or fluid simulation. Use abstract local influence fields or events where appropriate.

### 5.3 Population and spawn rules
- Spawn eligibility is derived from region habitat state, not arbitrary proximity to a player.
- Use caps per region and species family.
- Avoid spawning directly in a player's view or inside secured structures.
- Population recovery is paced and bounded.
- Hunting pressure and habitat damage may affect local availability.
- Dormant regions maintain aggregate population/den state rather than running every creature AI continuously.
- A region transition must not duplicate creatures or reset a hunted population exploitably.

## 6. Industry and ecology interactions

Industrial activity can create local signatures:
- Noise from extraction, generators, vehicles, and production.
- Light from facilities and transport.
- Heat from furnaces, power systems, and industrial output.
- Waste or spilled materials.
- Traffic and repeated routes.
- Habitat removal and water/soil disturbance.

These signatures can:
- Attract scavengers or opportunistic fauna.
- Drive some species away.
- Increase the chance of investigation or territorial response near specific habitats.
- Change resource replenishment or discovery.
- Create a need for waste handling, barriers, lighting strategy, or quieter technology.

Do not use one global pollution meter that punishes all industry equally. Effects should be local, interpretable, and controllable. Environmental impact should create strategic choices, not make factory expansion inherently miserable.

## 7. Environmental survival

Potential environment variables:
- Temperature and wind chill/heat stress.
- Wetness and exposure duration.
- Visibility and navigation quality.
- Air quality or localized hazard concentration.
- Water availability.
- Terrain condition and footing.
- Shelter and equipment protection.

The first version should include only a small set that supports clear gameplay. Avoid simultaneous hunger, thirst, temperature, fatigue, sanitation, sleep, infection, and environmental chemistry unless each demonstrably improves play.

### 7.1 Warning ladder
1. Environmental clue or instrument reading.
2. Caution state with a clear effect beginning.
3. Dangerous state with visible/audio feedback and an available response.
4. Critical state if the player ignores the warning.
5. Recovery through shelter, equipment, treatment, or leaving the area.

Warnings must be accessible through more than color alone. Avoid hidden damage that begins before the player could reasonably know the hazard exists.

## 8. Fire, spills, and industrial accidents

Potential systems include:
- Local fire spread between compatible materials.
- Heat damage to nearby structures or stored goods.
- Fluid spill and contamination zones.
- Electrical hazards around damaged systems.
- Machine overheating or failure due to blocked cooling/venting, only if the rules remain understandable.

Start with bounded incidents, not unbounded simulation. Fire and spill propagation must have a maximum area, event rate, and lifetime. Players need detection, containment, repair, and cleanup tools before these hazards can destroy important assets.

## 9. Rewards and harvesting

- Wildlife materials should support useful but non-mandatory recipes.
- Habitat resources should replenish according to clear cycles.
- Rare encounters should reward preparation or discovery, not gate essential technology.
- Waste processing and byproduct use can become an industrial loop.
- Creature drops must be generated and transferred server-side with stable event IDs.
- Do not reward farming of passive wildlife in a way that makes extinction or spawn camping optimal.

## 10. First playable boundary

The first playable uses one compact biome and limited environmental pressure as defined in the First Playable Specification. Advanced fauna ecology, hunting populations, pack AI, industrial signature fields, pollution, fire spread, and complex weather are deferred until survival and industrial fundamentals are validated.

## 11. Performance and persistence requirements

- Detailed creature AI is active only in relevant loaded regions.
- Dormant regions store population and habitat summaries.
- Catch-up is deterministic or bounded by explicit scheduled events; never simulate unbounded missed ticks.
- Species and region definitions are data-driven and versioned.
- Creatures crossing region boundaries have single authoritative ownership.
- World saves preserve nest state, local population, resource regeneration state, hazard events, and industrial signatures.
- A server crash cannot multiply harvested resources or reset a rare encounter.

## 12. Acceptance tests

- Every threat provides a detectable cue and countermeasure.
- Creature pursuit and combat end under defined conditions.
- Region unload/reload does not duplicate or reset populations.
- Players cannot create infinite harvest loops through repeated chunk loading.
- Industrial signatures cause local, explainable effects.
- Fire/spill simulations remain inside defined resource and propagation budgets.
- Hazard warnings are readable without relying only on color.
- Ecology remains dormant/aggregated outside active regions while preserving intended outcomes.

## 13. Open decisions

- Which fauna exist in the initial content set.
- Whether any hostile fauna can damage player structures.
- Population migration versus simple replenishment.
- Whether resource extraction visibly changes habitat.
- Which environmental survival variables remain in first release.
- Whether industrial signatures attract specific threats.
- How fire, spill, and weather effects are bounded.
- Whether rare encounters are solo, group, or optional world events.
