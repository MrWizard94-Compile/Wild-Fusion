# WILD FUSION
## Player Experience and UX Specification

**Version:** 0.1  
**Status:** Draft for design review  
**Authority:** GDD v0.1 and First Playable Specification v0.1.

## 1. UX design objective

The interface should make a complex industrial sandbox understandable without removing the joy of discovery or requiring external spreadsheets for routine play.

The player should be able to answer:

- What am I looking at?
- What can I do here?
- What does this machine need?
- Why is this system not working?
- Where is the missing input coming from?
- Who owns this structure and what can I do with it?
- What changed while I was away?
- What is a useful next step?

The interface must scale from an early workbench to a huge industrial network without turning every screen into a dense engineering dashboard.

## 2. Core UX principles

1. Contextual information appears near the object or action it explains.
2. Important system state is communicated through text, icons, shape, and sound—not color alone.
3. The player can inspect details without stopping the world indefinitely; pause behavior is server/profile-specific and must be explicit.
4. Destructive actions require clear confirmation and explain consequences.
5. Machine and logistics failures use actionable language.
6. Repeated actions can be streamlined, but never at the cost of silent item loss.
7. Keyboard/mouse is the initial target; controller and accessibility support should be designed for, even if delivered later.
8. UI state must reconcile with server truth after latency, denial, disconnect, or reconnect.

## 3. First-session experience

### 3.1 Arrival flow

1. Server/profile selection explains PvE/PvP, loss, raid, and persistence rules.
2. Character entry places the player in a viable start area with basic context and limited starter equipment.
3. A short field guide introduces movement, interaction, inventory, and the map.
4. An optional guided objective teaches gathering and one small craft.
5. The player is directed toward a safe initial worksite or can choose a nearby location.
6. First production chain teaches workbench, smelter, generator/power, extractor, assembler, and belt/storage behavior in staged steps.
7. The guide ends once the player has created a working chain, not after forcing every UI panel open.

### 3.2 Guidance rules

- Use contextual hints, not long unskippable text pages.
- Every guided step can be dismissed and revisited.
- Do not assume the player will follow one fixed build layout.
- Do not require an exact placement coordinate.
- If the player discovers a mechanic independently, mark the step complete.
- Explain failure messages at the moment of failure.

## 4. Interaction model

The default interaction loop:

1. Aim/focus at an interactable.
2. Show a compact context prompt with object name and available action.
3. Open detailed interaction only when requested.
4. Validate the action on the server.
5. Show pending state if a response is in flight.
6. Reconcile accepted/rejected result.
7. Preserve user context if the object changes or the connection drops.

The client may predict harmless presentation but must not finalize inventory, ownership, research, trade, or damage state without authoritative confirmation.

## 5. Inventory and crafting UI

### 5.1 Inventory

Required information:

- Item icon and name.
- Quantity and stack limit.
- Relevant quality/variant only when gameplay uses it.
- Equipped/hotbar state.
- Container/source context.
- Weight or volume only if one is selected as a meaningful game rule.

Actions: move, split, merge, equip, drop, inspect, transfer. Every action must state its destination and be recoverable from server rejection.

### 5.2 Crafting

Recipe detail should show:

- Inputs and required quantities.
- Available quantity and shortfall.
- Output quantity.
- Craft duration or machine throughput.
- Required station/machine.
- Technology prerequisite.
- Power/fuel requirement where relevant.
- Byproducts/overflow behavior.
- Where the recipe can be produced.

Do not display a craft button as available merely because the client has a stale inventory snapshot.

## 6. Construction UX

Construction placement must expose:

- Valid/invalid placement.
- Snap points and orientation.
- Terrain/slope compatibility.
- Collision and clearance.
- Connection endpoints for belts, power, pipes, or roads.
- Material cost and available amount.
- Ownership/permission status.
- Expected foundation/support requirement.

Use a preview ghost and clear placement feedback. Color can supplement but cannot be the only validity cue. The player should be able to rotate, snap, cancel, and inspect cost before committing materials.

Important edge cases:

- Placement becomes invalid between preview and server commit.
- Player loses connection mid-placement.
- Another player occupies or modifies the target location.
- Materials are consumed by another queued action.
- A structure is placed across a region boundary.
- A group permission changes after the preview opens.

## 7. Machine inspection and diagnostics

### 7.1 Compact machine status

Each machine should expose an at-a-glance state:

- Idle.
- Running.
- No input.
- Output blocked.
- No power/fuel.
- Disabled.
- Locked by technology.
- Access denied.
- Faulted.

### 7.2 Detailed panel

Show:

- Selected recipe and production progress.
- Input buffer and output buffer.
- Current and required power/fuel.
- Machine condition/maintenance state if used.
- Connected network/route.
- Recent state transitions.
- Owner and permissions.
- Relevant alerts and suggested next actions.

### 7.3 Diagnostics language

Examples:

- “No iron ore in input buffer.”
- “Output storage is full. Clear space or add storage.”
- “Power network supplies less than this machine requires.”
- “Conveyor route is disconnected at segment 12.”
- “You can operate this machine but cannot change its recipe.”

Avoid messages such as “Error 0x0A14” without a human explanation.

## 8. Logistics and power visualization

A large factory needs overlays and network inspection.

Candidate modes:

- Power: show connected network, generators, consumers, supply, demand, overload, priorities.
- Conveyor: show direction, speed/capacity, blocked points, buffer fill, route connection.
- Storage: show capacity and filtered item categories.
- Ownership: show personal/group/neutral ownership and access boundary.
- Production: show machine family, current recipe, throughput and blocked time.
- Survey: show deposit confidence, depth/grade category, and known extraction sites.

Overlay modes must not clutter normal play. Make network boundaries and selection filtering explicit.

## 9. Map and navigation

Map layers should be progressively unlocked and permission-aware:

- Terrain and landmarks.
- Player location and discovered routes.
- Known resource survey data.
- Personal/group markers.
- Owned settlements/outposts.
- Known roads, rail, power, and logistics later.
- Events and public POIs.

Private markers, hidden deposits, or group-only infrastructure must not leak through map replication. A server-authoritative map query must respect information permissions, not just world visibility.

## 10. Group and permission UX

The player should see:

- Group membership and role.
- Actions they are allowed to perform.
- Who owns the selected asset.
- Whether access is temporary or permanent.
- Who granted access and when, where audit information is available.
- What changes when leaving a group or removing a member.

For administrators and owners, permission editing should use capability names in plain language and show a preview of the resulting effective permissions.

## 11. Trade UX

A trade window must show both parties' offers side by side. Confirmation is invalidated whenever either side changes an offer. The final commit is atomic on the server. Show pending/accepted/failed states and a transaction receipt after commit.

Edge cases to test:

- One player disconnects after confirmation but before commit.
- One player changes an offer while the other confirms.
- A stack is moved or consumed elsewhere before trade commit.
- Group storage is used as a trade source without permission.
- A duplicate network request retries after latency.

## 12. Notifications and re-entry summary

Notifications should be categorized and rate-limited:

- Critical: structure breach, major machine failure, loss of power to critical systems.
- Important: production stopped, trade result, group permission change, outpost damage.
- Informational: production completed, survey discovery, group marker update.

A returning player sees a short digest of material events since last session, prioritized by impact. Do not dump every machine cycle or minor item transfer into the digest.

Notification policy should be configurable by the player. External push notifications are a later operations/product decision and must respect privacy and opt-in.

## 13. Accessibility and comfort

Plan for:

- Remappable keyboard controls.
- Adjustable mouse sensitivity and FOV.
- Scalable UI text and UI scale.
- Subtitles and speaker labels.
- Separate volume controls for ambience, machines, combat, UI, and voice if present.
- Color-independent state communication.
- Reduced camera shake and motion effects.
- Toggle/hold alternatives where appropriate.
- Clear interaction focus for high-contrast/readability options.
- Avoiding rapid flashing and unnecessarily aggressive screen effects.

Accessibility must be included in UI architecture and content data from the beginning, not treated as a final polish item.

## 14. UX telemetry and usability tests

Measure only what is needed to improve the product. Prefer aggregate server/gameplay telemetry; do not collect chat or personal data for analytics without a clear need and disclosure.

Useful measures:

- Time to first successful craft.
- Time to first working production chain.
- Frequency of machine status inspection.
- Time required to diagnose a deliberately introduced bottleneck.
- Number of failed/abandoned construction placements and reasons.
- Trade completion and cancellation rates.
- Reconnect recovery success.
- Tutorial step completion and skip rate.
- Player reports of confusion/friction during structured playtests.

Run tests with players unfamiliar with the prototype. Ask them to verbalize goals and diagnosis, but avoid leading them toward the intended answer.

## 15. UX definition of done

A UI workflow is complete when:

- All required states and failure states are represented.
- Server rejection and latency are handled without misleading success states.
- Keyboard focus and text scaling work where applicable.
- Important status is not communicated by color alone.
- Destructive actions are clear and recoverable where possible.
- Localization keys are used for user-facing strings.
- Usability tests demonstrate that players can complete the task without developer instruction.