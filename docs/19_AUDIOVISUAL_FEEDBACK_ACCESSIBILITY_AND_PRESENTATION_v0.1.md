# WILD FUSION
## Audio-Visual Feedback, Accessibility, and Presentation

**Version:** 0.1  
**Status:** Proposed presentation specification; art direction and performance budgets unapproved  
**Scope:** Visual identity, environmental readability, machine feedback, audio, effects, camera, UI presentation, accessibility, and content production.

## 1. Purpose

Wild Fusion's world must be appealing to explore and satisfying to build in, but visual fidelity cannot conceal the state of the simulation. A player must be able to distinguish a powered machine from an idle machine, a blocked belt from a slow belt, a damaged support from a healthy one, and a safe route from a dangerous one.

Presentation is a functional layer of gameplay. Audio and visuals communicate system state, danger, progression, and industrial scale.

## 2. Art-direction principles

- **Industrial readability:** machines, pipes, belts, cables, supports, and access routes remain visually distinguishable at normal play distances.
- **Believable world, designed clarity:** natural and industrial environments have coherent materials and lighting but avoid visual noise that hides interaction.
- **Scale progression:** early shelters and workbenches should feel materially different from later industrial complexes.
- **Functional beauty:** players should be proud of the factories and settlements they construct.
- **Consistent material language:** material families communicate strength, heat, corrosion, ownership, and utility role.
- **Performance-aware composition:** repeated industrial assets should support instancing, LOD, occlusion, and controlled effect counts.

## 3. Visual identity

Candidate direction:
- A grounded, rugged industrial frontier rather than glossy utopian science fiction.
- Natural biomes with strong local identity.
- Industrial equipment that appears serviceable, modular, and physically connected.
- Clear silhouettes and color/material coding for machine families.
- Player structures that can evolve from improvised to engineered without losing visual continuity.

This direction is provisional. Build a small visual target set before commissioning a large asset catalog.

## 4. Machine state language

Every operational machine should communicate a compact, consistent state set:
- Unpowered.
- Powered/ready.
- Running.
- Input-starved.
- Output-blocked.
- Disabled by configuration.
- Damaged/unsafe.
- Waiting for transport or storage capacity.
- Under maintenance or reserved.

Do not rely only on tiny text labels. Combine state lights, moving parts, audio cues, readable UI, and optional diagnostic overlays. Color must be redundant with shape, icon, text, or animation.

## 5. Industrial diagnostics presentation

The player needs layered visibility:
1. **At a glance:** local state indicator, active animation, and clear warning.
2. **Inspect:** machine input/output, recipe, power, condition, and current blocking reason.
3. **Network view:** connected power, conveyor, pipe, or logistics topology.
4. **Factory overview:** production rates, bottlenecks, utilization, and demand/supply balance.
5. **History:** recent faults, configuration changes, and maintenance events where useful.

Large factories must be diagnosable without walking to every machine. Diagnostic overlays need filters, zoom behavior, legend, and a way to trace a chain from source to destination.

## 6. Audio design

Audio roles:
- Ambient world layers establish biome, weather, time, and distance.
- Wildlife sounds signal nearby activity and threat.
- Machines communicate power, load, cycle, fault, and shutdown.
- Transportation communicates approach, movement, braking, and loading.
- Combat communicates action, impact, warning, and aftermath.
- UI sounds confirm actions but must not become repetitive or fatiguing.

### 6.1 Audio scaling
- Use distance attenuation and priority tiers.
- Limit simultaneous loops and transient effects.
- Aggregate or simplify distant industrial audio.
- Allow players to reduce or disable selected categories.
- Avoid making every production unit equally loud; machine sound can be an optimization and layout consideration, not constant punishment.
- Critical danger cues must remain distinguishable in a dense factory.

## 7. Visual effects and feedback

Potential effects include extraction dust, furnace heat, sparks, steam, fluid flow, electrical arcs, exhaust, weather particles, machine status lights, damage, and construction completion.

Effects must:
- Be bounded by per-region and per-client budgets.
- Avoid obscuring aiming, interaction, machine state, or navigation.
- Scale with quality settings and distance.
- Use deterministic authoritative events for meaningful outcomes; visual decoration may be client-side.
- Avoid excessive screen shake, camera flash, chromatic distortion, or forced camera motion.

## 8. Camera and interaction

- First-person is the baseline interaction camera for the initial product assumption.
- Camera collision and head movement must not make machine inspection or construction nauseating.
- Optional FOV, sensitivity, invert-axis, camera shake, motion blur, and view bob settings should be considered early.
- Construction previews and interaction targets must remain readable at varied resolutions.
- Future third-person or vehicle cameras are deferred until they can be supported without compromising core first-person design.

## 9. Accessibility

Minimum design commitments:
- Color is never the sole carrier of gameplay information.
- UI scale and text size are adjustable.
- Key gameplay information is available through text/icons as well as audio.
- Remappable controls and configurable input sensitivity.
- Subtitles/captions for meaningful non-speech cues, with source/direction where feasible.
- Reduced motion and screen shake options.
- Audio category controls.
- Hold/toggle alternatives where repeated input is not a meaningful skill test.
- Clear interaction affordances and error messages.
- Support for common color-vision differences.
- Avoid unnecessary time-critical UI tasks in core factory workflows.

Accessibility testing should include actual play sessions, not just a checklist.

## 10. Localization and text

- Use stable localization keys; do not hardcode player-facing strings in content definitions.
- Separate pluralization, units, key names, and dynamic values.
- Avoid placing essential instructions only inside images.
- Allow expansion for longer translated text.
- Support text input/search without assuming a specific keyboard layout.
- Test recipe names, item IDs, and numeric units across locales.
- Machine diagnostics should use consistent terminology across UI, logs, and documentation.

## 11. Content production requirements

Each asset definition should identify:
- Stable asset ID and type.
- Source project and export settings.
- Scale/origin/collision conventions.
- LOD or simplification expectations.
- Material and damage variants.
- Animation/state hooks.
- Audio event hooks.
- Accessibility/readability notes.
- Performance classification.
- License/provenance and revision metadata.

A machine is not complete when its model exists; it must communicate all defined states and connect to functional gameplay data.

## 12. Performance budgets

Do not set universal polygon, draw-call, particle, audio-voice, or texture budgets without profiling the target hardware. Establish budgets per asset class and scene density using representative factory layouts. Track worst-case and 95th-percentile values, not only average frame rate.

The project needs at least:
- Low-density wilderness scene.
- Dense factory scene with repeated machines.
- Night scene with lighting and weather.
- Busy logistics/vehicle scene.
- High-activity multiplayer combat scene when that system exists.

## 13. First playable boundary

The first playable needs a consistent minimal visual language, distinguishable machine states, readable construction previews, essential audio cues, interaction feedback, and scalable text/UI. It does not require final character art, cinematic animation, full biome art, complex damage shaders, advanced audio simulation, or a complete accessibility audit. However, color-independent state communication and control remapping should be designed early rather than retrofitted.

## 14. Acceptance tests

- Players can identify machine state without opening each machine UI.
- Critical alerts remain readable during heavy factory activity.
- No gameplay-critical information is communicated only by color or audio.
- Audio and VFX budgets are respected in worst-case test scenes.
- UI remains usable at supported resolutions and scaling settings.
- Localization keys exist for all player-facing text in content data.
- Accessibility settings apply consistently and persist.
- Asset provenance and revision metadata are present for shipped content.

## 15. Open decisions

- Final art style and world palette.
- Target hardware and performance tiers.
- Asset authoring tools and interchange formats.
- UI design system and diagnostic overlay approach.
- Audio middleware versus engine-native audio.
- Initial supported languages.
- Accessibility acceptance criteria and external testing plan.
- Per-class performance budgets.
