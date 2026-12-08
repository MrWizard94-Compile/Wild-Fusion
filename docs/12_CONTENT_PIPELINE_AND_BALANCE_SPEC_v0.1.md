# WILD FUSION
## Content Pipeline and Balance Specification

**Version:** 0.1  
**Status:** Draft for design and engineering review  
**Authority:** GDD v0.1, TDD v0.1, Production Roadmap v0.1.

## 1. Purpose

This document defines how game content is authored, validated, tested, versioned, localized, and balanced. The goal is to make adding items, recipes, machines, biomes, and structures predictable without embedding every content decision in code.

A data-driven pipeline does not mean arbitrary runtime scripts. Content definitions must be validated, versioned, and safe to load on both server and client.

## 2. Content taxonomy

Core content definition types:

- Item.
- Recipe.
- Machine family and machine variant.
- Technology/research node.
- Resource deposit.
- Biome and region modifier.
- Structure/build piece.
- Vehicle and transport module.
- Survival/consumable definition.
- Combat equipment definition (separate balance ownership).
- POI template.
- Server profile/rule configuration.
- Localization and presentation metadata.

## 3. Stable IDs and naming

Use lowercase, namespaced, stable identifiers such as:

- `item.material.iron_ingot`
- `recipe.material.iron_ingot`
- `machine.processing.basic_smelter`
- `technology.automation.basic_mechanization`
- `biome.temperate_forest`
- `structure.foundation.basic`

The exact namespace format may change before content schema freeze, but IDs must never be derived from localized display names. Display names can change; stable IDs cannot be casually renamed.

When an ID must change, provide an explicit alias or migration mapping and test old saved worlds.

## 4. Definition schema requirements

Every definition includes, as relevant:

- Stable ID.
- Schema version.
- Content version.
- Localization key(s).
- Asset references (icon, mesh, material, sound, animation).
- Gameplay fields with explicit units and ranges.
- Required/optional fields.
- Deprecation or replacement metadata.
- Scope tags (`first_playable`, `alpha`, `post_release`, etc.).
- Designer notes and validation metadata.

Numeric fields must include units in schema or field documentation. Do not mix seconds, ticks, frames, energy units, and throughput without explicit conversion rules.

## 5. Data versus code

Content data should define values and combinations. Code should define invariants and simulation behavior.

Good data-driven content:

- Recipe inputs/outputs and duration.
- Machine capacity, supported recipe families, and power demand.
- Item stack limits and tags.
- Technology prerequisites.
- Deposit quantity/grade distribution.
- Build material costs and placement constraints.

Keep behavior in code where it affects security/correctness:

- Inventory transaction semantics.
- Permission validation.
- Damage authorization and hit validation.
- Network protocol and authority.
- Save/migration invariants.
- Machine transaction lifecycle.

Never allow arbitrary untrusted server content to execute native code. Modding/scripting needs a separate sandbox design.

## 6. Authoring workflow

Recommended workflow:

1. Designer authors or edits content in the canonical source format.
2. Schema validator checks types, required fields, units, ranges, and IDs.
3. Reference validator checks all item/recipe/machine/technology/asset references.
4. Economy validator builds the dependency graph and detects unreachable or cyclic outputs.
5. Balance simulator runs standard production scenarios.
6. Asset validator checks referenced files, dimensions, formats, and import settings.
7. Localization validator checks keys and fallback languages.
8. Content bundle is compiled/generated for client and server.
9. Automated tests load the bundle and execute representative recipe/machine scenarios.
10. Build records the manifest and content hashes.

No content file should require manual code edits merely to change a recipe quantity or localized string.

## 7. Validation rules

At minimum:

- IDs are unique and conform to naming policy.
- Required fields exist.
- Numeric values are within safe bounds.
- Units are known and consistent.
- Every referenced item/recipe/machine/technology exists.
- Technology graphs have no unintended cycles.
- Recipes have valid inputs/outputs and supported machine types.
- Outputs cannot overflow configured bounds.
- Machine power/fuel demand is non-negative and interpretable.
- All player-facing content has localization keys.
- All referenced assets exist or have an explicitly approved placeholder.
- Scope tags prevent future content from entering a restricted milestone build.
- Deprecated IDs include replacement/migration policy.

## 8. Content manifests and compatibility

A build should include a content manifest containing:

- Content bundle version.
- Schema version.
- Stable IDs and definition hashes.
- Asset manifest references.
- Localization catalog version.
- Required client/server compatibility range.
- Migration notes for changed/deprecated definitions.

Clients with incompatible gameplay content must be rejected or prompted to update. Cosmetic-only differences can use a less strict compatibility policy if they cannot affect gameplay or reveal hidden information.

## 9. Asset production pipeline

### 9.1 3D assets

Each production asset should have:

- Functional silhouette readable from normal gameplay distance.
- Defined scale and attachment points.
- Collision model separate from render mesh where appropriate.
- LOD strategy for distant factories.
- Material/texture budget.
- UV and lightmap requirements according to rendering approach.
- Naming and export convention.
- Performance/overdraw notes.
- Technical owner and review status.

Machines need clear input/output connection points and service/access sides. Those points are part of the gameplay asset contract, not arbitrary decoration.

### 9.2 Animation and VFX

Machine animations should communicate state (idle, running, overloaded/faulted, shutdown) without requiring expensive skeletal animation on thousands of distant machines. Use instancing, simple transforms, or aggregated effects where practical.

VFX must have distance, concurrency, and quality limits. A large factory cannot produce unbounded smoke, sparks, lights, and particles.

### 9.3 Audio

Define event/state audio for machines, alarms, transport, environment, UI, and combat. Use distance attenuation, concurrency limits, and sound aggregation for repeated machines. Critical fault sounds must remain distinguishable from ambience without becoming constant noise.

## 10. Visual language and industrial readability

The art direction should support functional readability:

- Each machine family has a recognizable silhouette.
- Inputs and outputs are physically legible.
- Material identity is visible at close and medium distance.
- Power/ownership/network overlays remain clear over the environment.
- Damage and fault states are recognizable without color alone.
- Large factories have visual hierarchy so players can navigate them.

Avoid over-realistic small piping and cable detail that looks attractive in screenshots but is difficult to inspect in first-person play.

## 11. Localization

All player-facing text uses keys. Include:

- Item/machine/recipe names and descriptions.
- Tutorial and contextual hints.
- Status and error messages.
- Trade/permission/raid notices.
- Accessibility labels and control prompts.
- Server profile explanations and rules.

Avoid concatenating fragments that produce grammatically broken localized sentences. Use parameterized message templates with typed values.

## 12. Balance workflow

Balance is a repeatable experiment, not an intuition-only activity.

For each recipe/machine/system change:

1. State the player problem or intended outcome.
2. Record current values and proposed values.
3. Identify affected progression paths and resource sinks.
4. Run automated economy simulation.
5. Run a controlled playtest scenario.
6. Measure throughput, idle time, resource cost, and player effort.
7. Record observations and unexpected effects.
8. Approve or revert with a decision record.

Separate the following measures:

- Wall-clock time to progress.
- Active player labor time.
- Machine production time.
- Logistics travel time.
- Resource acquisition effort/risk.
- Group coordination effort.

A recipe that takes 30 seconds in a machine may still require 20 minutes of travel and gathering; raw crafting duration is not a complete balance measure.

## 13. Balance guardrails

- Early automation should feel achievable, not trivial.
- Each new machine should solve a clear bottleneck.
- Technology gates should introduce capability, not just multiplied costs.
- No core recipe should require a rare item controlled by one unavoidable location.
- Death and raids should not create unrecoverable economic spirals by default.
- The solo progression path must remain viable.
- A group should gain coordination efficiency, not an unbounded combat/stat advantage.
- Idle production should not become an infinite wealth exploit while players are offline.
- Maintenance should be limited to assets with a demonstrated gameplay purpose.

## 14. Content production stages

| Stage | Content commitment | Validation |
|---|---|---|
| Greybox | Placeholder meshes, basic icons, prototype recipes | Gameplay function and interaction tests |
| First playable | Small curated catalog and one biome | Complete loop and performance tests |
| Alpha expansion | More resource families, machines, POIs, and biomes | Economy and usability tests |
| Content-complete beta | Intended launch catalog and visual/audio coverage | Compatibility, localization, balance, asset QA |
| Live development | New content behind versioned manifests | Regression, migration, server compatibility |

## 15. Modding policy

Mod support is a valuable future capability but is not part of first playable. Before public modding, decide:

- Data-only versus executable/script mods.
- Server authority and client compatibility.
- Content signature/trust model.
- Sandboxing and resource limits.
- Save compatibility and mod removal behavior.
- Admin approval/allowlist policy.
- Distribution and version dependencies.

Never promise secure arbitrary scripting until a real threat model and sandbox test suite exist.

## 16. Content pipeline acceptance tests

1. Invalid IDs or missing references fail the build.
2. Changing a recipe value does not require code changes.
3. A removed/deprecated ID has a defined migration outcome.
4. A content bundle is reproducible and hash-manifested.
5. Client/server receive compatible gameplay definitions.
6. A missing visual asset produces an approved diagnostic placeholder rather than a silent invisible object.
7. Localization coverage is measurable.
8. A scope-tagged future item cannot accidentally appear in first-playable builds.
9. Economy validation catches an infinite positive-output cycle.
10. A recipe change produces a reviewable before/after balance report.