# Wild Fusion — PLAN-002 UX and presentation semantic review

**Date:** 2026-12-13. **Input:** `dc9a2bb9e0fcc5690f2630b3e0e885a909822fbe` (doc 163 checkpoint); v0.52 remains active candidate. **Status:** bounded source review and concrete correction candidate for PF-02/PF-07, not independent acceptance, gate closure, normative scope expansion or production dispatch. Continues doc161 T1. No new registry, test framework, requirement ID, asset slot or owner.

## 1. Executed review

Read both complete primary specifications (11 and 19), compared requirements v0.9, 126 candidate cases, 30 screen definitions/assertions, relevant milestone packet and review pairs, and existing M7/M8/M10 acceptance coverage. Reviewed doc37 separately as detailed candidate implementation, not source override.

- All 336 nonblank lines of the two primary specifications have exactly one disposition range (35 ranges; 201 lines/18 ranges in 11, 135 lines/17 ranges in 19). Checked every range for missing or double-covered nonblank lines; zero found. All referenced requirement and case IDs exist. These are clause-group dispositions, not a claim of 336 atomic mandatory requirements.
- 30/30 screen definitions have a combined state assertion. Thirty distinct screen-name localization keys exist; this is not complete player-text coverage.
- Twelve M7/M8 screens link only to the M9-007 case in catalog assertions. Earlier acceptance coverage already specifies local owner/gate review slices; no new owner or graph node is needed merely to distinguish local assertions from later full regression.
- Both M10 screens reference M9-007 and M10-005. The M9 case's “all frozen UI surfaces” must not be interpreted as requiring M10 functionality at M9.
- Broad UI cases/packets fail to explicitly enumerate all named accessibility, localization and failure clauses; a green aggregate test could mask a missing control.

A fresh shell `git ls-remote https://github.com/MrWizard94-Compile/Wild-Fusion.git HEAD` returned exit 128 (DNS resolution failure); Node v22.16.0 available. Authenticated connector reads succeeded. No clean checkout or actual runtime test executed. Live main-only, zero PRs, empty ruleset list and disabled automatic deletion re-observed. PLAN-001 remains blocked; independent review of this authored mapping outstanding.

## 2. Source 11 — complete clause-group dispositions

[UX specification](11_PLAYER_EXPERIENCE_AND_UX_SPEC_v0.1.md), blob `277dda9c9fee4c8b5c74253d527fc28ad9fafea8`. Candidate normalized IDs remain unchanged. Mandatory subclauses are conjunctive; conditional features and examples remain bounded.

| Source lines | Candidate semantic disposition / required check | Existing case references | Phase |
|---|---|---|---|
| 1–9 | Metadata/heading; retain draft source. | — | — |
| 10–24 | R-010, R-111, R-113: answer all eight player questions (object/action/context, need, fault, source, access, return digest, next step) through actual tasks; scalable detail from bench to network; no routine external spreadsheet requirement. | M6-013, M6-027, M9-007 | M6/M7/M9 |
| 25–35 | R-005, R-006, R-010, R-015, R-111: contextual prompts, redundant cues, explicit pause/profile, destructive confirmation, actionable errors, no silent loss, keyboard/mouse baseline, reconcile latency/denial/disconnect. Controller is not implied launch scope. | M6-021, M6-014, M9-007 | M6 onward |
| 36–47 | R-049, R-051, R-113, R-146: profile/risk disclosure before join, viable spawn/equipment, optional field guide and craft, choice of worksite, staged chain; guidance ends after working chain, not opening panels. | M6-024, M6-027, M6-030 | M6 |
| 48–56 | R-049, R-113: contextual dismiss/revisit each step, no forced layout/coordinate, independent accomplishment marks complete, explain actual failure. | M6-027, M6-030 | M6 |
| 57–70 | R-005, R-010, R-067, R-075, R-084, R-088: focus/name/action, deliberate detail, validated request, pending, reconcile exact result, preserve context on change/disconnect; no optimistic finalization of inventory/ownership/research/trade/damage. | M6-021, M6-005, M8-002, M8-007 | M6 baseline; later domain cases |
| 71–85 | R-075, R-094, R-067: icon/name, quantity/stack, scoped variants, equipped/hotbar, container; mass/volume only if D-05 selects it. Exercise move/split/merge/equip/drop/inspect/transfer individually, destination and rejection recovery. | M6-005, M6-021 | M6 |
| 86–101 | R-057, R-059, R-101: recipe inputs/available/shortfall, output, time/rate, station, technology, power/fuel, byproducts/overflow, production location; stale enablement must not mislead or commit; later fields scope-filtered. | M6-006, M6-021, M7-003 | M6/M7 |
| 102–125 | R-011, R-063, R-115, R-117: valid/invalid, orientation/snap, slope, clearance, endpoints, cost/stock, rights/support; ghost not color only; rotate/snap/cancel/inspect. Six races: invalidated preview, disconnect, occupied target, spent material, region boundary, revoked grant. | M6-007, M6-014, M6-021, M7-016 | M6/M7 |
| 126–166 | R-010, R-067, R-102, R-111: nine named compact states, eight detail fields, plain failure and action; authoritative reason not raw error only. Full fields per scoped variant; no future maintenance or tech implementation merely for M6 display. | M6-013, RC-R-102, M9-007 | M6 onward |
| 167–181 | R-010, R-102, R-104, R-111, R-165: six overlay modes power/conveyor/storage/ownership/production/survey and listed attributes; boundaries, filter, uncluttered play. Equivalent existing screens permitted; no six new assets mandated. | M6-012, M6-013, M7-004, M7-008, M8-010, M9-007 | M6–M9 |
| 182–195 | R-084, R-167: progressive terrain/landmark/location/routes/survey/private markers/settlements/future networks/events; permission-filter query and replication; no hidden intel or stale grant leakage. | M7-008, RC-R-167, M8-001, M9-007 | M7 onward |
| 196–208 | R-144, R-145, R-111: membership/role, effective actions, selected owner, duration, grantor/time when available, removal impact, plain capability names and effective preview; stale/forbidden commits denied. | M8-001, M8-010, M9-007 | M8 |
| 209–220 | R-149, R-075, R-005: both offers, edit invalidates confirmations, atomic exact revision, pending/accepted/failed and receipt; disconnect/edit/spend/group permission/retry faults. No receipt before durable acceptance. | M8-002, M9-007 | M8 |
| 221–232 | R-113, R-151: critical/important/info categories, rate limiting, coalesced prioritized digest, current permitted action links, configurable policy; no external push by default. M7 local stale/no-event/access cases, later society events. | M6-030, M9-007 (later regression) | M7/M8/M9 |
| 233–249 | R-015, R-111: named controls independently verified (section 4), architecture from beginning; no later controller/voice promise. | M6-021, M9-007, M10-005 | M6/M9/M10 |
| 250–267 | R-043, R-114, R-023: minimized aggregate telemetry, no personal/chat analytics without disclosed need; nine observable UX measures or reasoned N/A, uncoached tasks; human feedback optional and separately labeled. D-31 controls telemetry. | M6-027, M6-030, RC-R-114, M10-001 | M6/M9/M10 |
| 268–278 | R-005, R-015, R-043, R-111, R-114: conjunctive workflow acceptance all states, truthful latency/rejection, focus/scale, redundant status, destructive clarity/recovery, localization keys and uncoached task. | M6-021, M9-007, M10-005, REL-001 | M6/M9/M10/1.0 |

## 3. Source 19 — complete clause-group dispositions

[Presentation specification](19_AUDIOVISUAL_FEEDBACK_ACCESSIBILITY_AND_PRESENTATION_v0.1.md), blob `9fd7fe02839c84ef1a9059627d600a4e6c55d9e4`. Separate concept evidence, actual runtime, rights and performance.

| Source lines | Candidate semantic disposition / required check | Existing cases | Phase |
|---|---|---|---|
| 1–9 | Metadata/heading; no chosen art or budget. | — | — |
| 10–13 | R-010, R-112: distinguish powered/idle, blocked/slow, damaged/healthy, safe/dangerous; presentation functional. | M6-013, RC-R-112, M9-008 | M6/M9 |
| 14–22 | R-038, R-040, R-112: distinguish infrastructure, coherent low-noise materials, early/late scale, material semantics, instancing/LOD/occlusion and bounded effects. | RC-R-112, M9-008, REL-003 | M5/M9/M11 |
| 23–33 | R-112, R-041: provisional rugged identity, biomes, modular equipment, silhouettes and visual continuity; D-35 three samples before bulk. | PLAN-CASE-06, RC-R-112 | PLAN-003/M5 |
| 34–48 | R-010, R-102, R-111: unpowered, ready, running, starved, blocked, disabled, unsafe, transport/storage wait, maintenance/reserved; combined cues, not tiny text or color alone. | M6-013, RC-R-102, M9-007 | M6 onward |
| 49–59 | R-010, R-102, R-111: at-a-glance, inspect, network, factory overview, useful history; filters, zoom, legend, source-to-destination trace; not generic screenshot. | M6-013, M7-004, M9-007 | M6/M7/M9 |
| 60–69 | R-112, R-038: ambience/fauna/machine/transport/combat/UI roles, own-phase events, avoid UI fatigue. | POT-07, RC-R-112, M9-008 | M1/M5/M9 |
| 70–77 | R-112, R-015, R-018: attenuation, priority, loop/transient caps, distant aggregation, category disable, relative mix, distinguish danger under load. | RC-R-112, M9-008, REL-003 | M5/M9/M11 |
| 78–88 | R-038, R-040, R-112, R-018: effects illustrative, not additional mandatory assets; regional/client caps, visibility, quality/distance scaling, authority separation, avoid excessive forced motion/flash/distortion. | M9-008, REL-003 | Own phase/M9/M11 |
| 89–96 | R-015, R-111: first-person candidate D-03, collision/comfort, readable targets/resolutions; consider FOV/sensitivity/invert/shake/blur/bob; defer extra camera. | M6-002, M6-021, M9-007 | M6/M9 |
| 97–113 | R-015, R-111: eleven minimum commitments separately checked, actual tasks not checklist, meaningful non-speech captions and feasible source/direction, hold/toggle, color vision, no needless timed factory UI. | M6-021, M9-007, M10-005 | M6/M9/M10 |
| 114–123 | R-043, R-019, R-111: stable keys, plural/unit/key-name/dynamic values, no essential image-only instructions, expansion, independent keyboard layout, recipe names/IDs/units across locales, consistent terms. | M9-007, M10-005, REL-001 | M6 architecture; M9/M10/1.0 |
| 124–139 | R-038, R-039, R-016: ten separate asset metadata fields, functional hooks and full machine states, linked gameplay data; no model-only completion. | POT-07, M9-008, REL-001 | M1/own phase/M9/1.0 |
| 140–150 | R-018, R-040, R-044: per-class/hardware/density budgets polygons/draw calls/particles/voices/textures, worst and p95; wilderness, dense, night/weather, logistics, combat when exists; no unprofiled universal budgets. | M6-023, M9-008, REL-003 | M6/M9/M11 |
| 151–154 | R-051, R-052, R-015, R-112: M6 minimal visual language, states, previews, essential cues, feedback/scale; no final art, full biome, advanced effects/full accessibility audit; design remap/redundant cues early. | M6-013, M6-021, M6-023 | M6 |
| 155–165 | R-010, R-015, R-016, R-038, R-043: eight acceptance tests individually: visible states, dense alerts, non-color/audio-only, worst-scene budgets, usable resolutions/scale, every key, persisted settings, provenance/revision. | M6-021, M9-007, M9-008, REL-001, REL-003 | M6/M9/M11/1.0 |
| 166–176 | Open design items routed not selected: D-35 identity, D-41 hardware, D-42 authoring, D-32 accessibility, D-43 languages, D-33 budgets. UI overlay/audio middleware scoped A0/A1 within architecture or A2 if cross-system, no new mandatory middleware. | PLAN-CASE-05, PLAN-CASE-06, M9-007, M9-008 | Declared decision phases |

## 4. Concrete correction A — named accessibility/localization acceptance

Candidate additions to existing assertions/cases during PF-02/PF-07 review. Owners WP-F-013/WP-M6-UX (M6-021/M6-027), WP-F-034 (M9-007; M9P-F-034-019-A/B), WP-M10-UX (M10-005; M10P-M10-UX-010-A/B) and G-1.0 (REL-001). Each row separate verdict, not a screenshot/checklist. Do not replace existing tests. D-32 cannot trade away the baseline; D-43 chooses locale list, not permission to omit architecture.

| Named obligation | Positive oracle | Negative oracle |
|---|---|---|
| Remap/key conflict | Rebind supported actions; keyboard focus/navigation/activation; displayed keys match map | Conflict explained, cancel/reset/revert work, mandatory action never lost |
| Sensitivity/FOV | Actual camera/input effect in declared bounds; save/reload | Invalid value rejected/normalized by rule; no comfort claim from code alone |
| Text size/UI scale | Both settings individually affect text/layout; all mandatory actions reachable | No critical clipping, hidden focus, inaccessible confirmation; unsupported mode revert |
| Color-independent and color-vision cues | Critical power/ownership/condition/placement/fault states identifiable without color; high-contrast option works | Desaturate color, retain state distinction; not same-color duplication |
| Meaningful captions | Meaningful non-speech danger/operation cues; speaker labels if speech, feasible source/direction | Mute audio and still complete warning/recovery; no invented source |
| Audio categories | Independently control ambience, machines, combat, UI and voice if present; actual buses/master | Category mute does not silence unrelated category; no sole danger channel or false voice promise |
| Reduced motion/shake | Independently change applicable shake/motion/effects, safe alternatives to flash/forced motion | Toggle that leaves named effect unchanged fails; warnings remain |
| Hold/toggle | Both modes on repeated non-skill-test actions, equivalent outcomes | Interrupt/reconnect no stuck action; no skill-test automation advantage |
| Focus/errors | Visible focus, action/destination, readable denial and recovery; retain context | No keyboard trap, raw code-only, false success or lost context |
| No needless timed UI | Slower interaction still completes core factory workflows | Preserve real simulation deadlines; reject artificial UI-only timeout |
| Persistence | Restart/reload all supported settings; reset/revert and conflict recovery | Invalid/migrated values safely recover; unrelated settings unchanged |
| Optional comfort settings | Explicit disposition invert/blur/bob/collision/later cameras under D-03/D-32; actual tests if retained | No implied unsupported extra camera or silent promised feature removal |
| Localization keys | Enumerate every rendered player-facing string incl. errors/captions/tooltips/dynamic values, stable semantic keys for declared locales | Missing/duplicate semantic IDs, missing locale values, hardcoded or essential image-only text fail |
| Formatting/input | Locale-independent IDs, localized names/plurals/units/key names/numbers; layout-independent input/search; consistent UI/log/doc terms | Alternate layout, singular/plural, units/decimal, missing glyph/placeholders/ambiguous terms fail |
| Expansion/actual locale | Candidate +30% pseudo expansion, 720p–4K / 75–200% matrix when approved; actual declared corpus before release | Pseudolocale is not translation quality; critical clipping/missing text fail |
| Uncoached usability | Actual scoped tasks, record goal/diagnosis/friction/failure/recovery; optional real human evidence separately | Checklist-only/scripted success or AI trace as human satisfaction fails |

**Apply-ready case wording additions:** M6-021 retains every 02 §12 surface and adds currently scoped 11/19 controls with individual control/state verdict, restart persistence and actual tasks. M9-007 reruns prior controls and all currently scoped expanded surfaces; each verdict identifies screen/state/control/locale/scale/resolution, raw trace and capture. M10-005 extends this to actual browser/setup surfaces and prior regressions; no M10 dependency at M9. REL-001 compares all mandatory keys and supported locale evidence to frozen manifest. Preserve existing test and review requirements; approved configurations/locale remain D-41/D-43.

## 5. Concrete correction B — local screen assertions, no future gate dependency

Require local actual screen/state/field/action proof at existing owner pair and milestone. Domain case is a contributor, not proof of UI. Existing G-M7/G-M8 per-ID review slices retain responsibility; M9-007 is later regression, not earlier pass. All pairs named below exist in the milestone packet inventories.

| Screen | Owner | Existing work/review pair (A/B) | Provider contributor | Local acceptance addition |
|---|---|---|---|---|
| ui.blueprints | WP-M7-UX | M7P-M7-UX-173 | M7-001 | Versioned select/save, invalid ID/version, partial placement, paid preview; cancel releases only uncommitted reservations |
| ui.logistics_overlay | WP-M7-UX | M7P-M7-UX-174 | M7-004 | Flow/filter/capacity/blocked route, direction trace, zoom/legend, stale/disconnected truth, denied edits |
| ui.map | WP-M7-UX | M7P-M7-UX-175 | M7-008 | Terrain/markers/survey/routes/layers; private/undiscovered query and replication deny, no stale disclosure |
| ui.research | WP-M7-UX | M7P-M7-UX-176 | M7-002 | Prerequisites/costs/owner/station/progress; locked/insufficient/denied; exact cost, no early unlock |
| ui.cargo | WP-M7-UX | M7P-M7-UX-177 | M7-011 | Slots/fuel/condition/load/unload; full/zero fuel/handoff; exact ownership and denial |
| ui.return_summary | WP-M7-UX | M7P-M7-UX-178 | Local assertion, no suitable complete M7 direct case | Prioritized critical/important/info, repeated coalescing, no events, stale/inaccessible links, reconnect/revoke, configurable policy, no private data or external push |
| ui.groups | WP-M8-UX | M8P-M8-UX-032 | M8-001 | Invite/leave/transfer/roles/impact preview; expired/last owner/revoke, effective rights, no hidden owner change |
| ui.claims | WP-M8-UX | M8P-M8-UX-033 | M8-010 | Core/outpost/rights/audit; overlap/corridor/contest lock; query/commit authorization, hard-deny wins |
| ui.trade | WP-M8-UX | M8P-M8-UX-034 | M8-002 | Both offers/confirm/cancel/pending/result/receipt; revision/capacity/expiry/disconnect/retry/unauthorized source |
| ui.contracts | WP-M8-UX | M8P-M8-UX-035 | M8-002 | Offer/escrow/accept/deliver/expiry/wrong cargo/denial/dispute; exact receipt, no duplicate payout or hidden confiscation |
| ui.conflict | WP-M8-UX | M8P-M8-UX-036 | M8-008 | Eligibility/objective/window/recovery, protected/expired/downtime, rules before commitment, durable cooldown, deny unauthorized harm |
| ui.report | WP-M8-UX | M8P-M8-UX-037 | M8-005 | Category/context/mute/block/status, rate limit/deny/escalation, private content filtered |

Return-summary requires actual local proof via the existing pair and G-M7. PF-07 reviewer determines whether a direct registered case is indispensable; none automatically added. M7 only available-system events, M8 society/conflict reruns. New critical events must not be lost by coalescing; doc37 10s candidate remains unselected. Deny cached inaccessible details and links. No forced daily return or push.

For the two M10 definitions use M10-005 and existing M10P-M10-UX-008/009/010/031/032 pairs. M9-007 is methodology/earlier regression, never proof of M10 operations. At M9 test unavailable later features where applicable, not simulated success. Four M9 and twelve M6 screens retain exact owner/case controls. This correction is distinct from twelve M7 machine-inspector variant gaps and two M9 extensions already covered by separate overlays.

## 6. Concrete correction C — layered diagnostics/presentation

R-010/R-102/R-111/R-112: union applicable semantic states from 11 §7 and 19 §4; separate underlying authority from reason/presentation (ready vs idle, no input vs transport wait, config disabled vs denied). Require deterministic reason precedence, no false healthy display, authorized visibility. Inject each scoped state, inspect and resolve, rerun with sensory channel disabled. No later systems implemented merely for M6 screenshot.

R-038/R-039/R-040/R-112: each scoped asset has type/ID, source/export settings, scale/origin/collision, LOD, variants, state/animation hooks, audio hooks, accessibility notes, performance class and provenance/revision; N/A reason required. Machine accepts only functional linkage and all required states. Existing POT-07, RC-R-112, M9-008 and REL-003 remain separate evidence stages. Each audio family/effect checks actual event/state, distance/quality, caps/priority, visibility and reduced/mute behavior; decorative presentation cannot control authority. D-33/D-41 measured per-class and scene budgets, worst and p95 with actual hardware/density, audio voice and VFX counts not frame rate alone. Preserve negatives.

## 7. Adoption boundary and next action

This is a complete bounded clause-group review of two identified primary documents, with precise source dispositions and acceptance amendments, not a complete corpus semantic audit or independent acceptance. Reviewer adopts/corrects mappings, propagates reviewed additions through existing candidate requirement/applicability/assertion/case/coverage projections, keeps old immutable pins/history. No new IDs merely for each line. Some broad normalized requirements/case arrays lack direct semantic references; cited cases are candidate contributor routes, not automatically direct coverage. Preserve all owners, scope and residual barriers.

Stop after review and one targeted correction/retest under doc161. Verify this immutable input, make the smallest synchronized repair to active candidate artifacts and re-pin only after validation. Do not restart this source pass to generate another report. No gate/selection/runtime verdict changed, no production authorization/spend. Formal PLAN-001/002/007 remain open.

### Reproduction evidence

Authenticated fetch at input SHA; checked single coverage of all nonblank lines, existence of all cited requirement/case IDs, 30 screen/assertion matches, 12 earlier future-case-only links, 30 unique screen-name keys; inspected existing work/review packet routes and coverage. These are author-side static checks, not independent game tests. Key input paths: planning/requirements.v0.9.json, prefreeze-candidate-case-registry.v0.1.json, presentation-catalog.v0.1.json, catalog-assertions.v0.2.json, m6/m7/m8/m9/m10-task-packets.v0.1.json, m7/m8/m10-acceptance-coverage.v0.1.json, work-packages.v0.1.json, docs/37_UX_CHARACTER_AUDIO_AND_PRESENTATION_CATALOG_v0.1.md. All at recorded immutable SHA.

Section 0 for requested closure: 1 FAIL (not all gates), 2 FAIL (governance/independent/runtime prerequisites), 3 FAIL (complete suite unavailable), 4 FAIL (runtime cases unexecuted; static checks passed), 5 PASS for unchanged registries and source references, 6 PASS bounded inspection/additive publication, 7 FAIL measured budgets unavailable, 8 PASS no implementation/stack changes and observed Node version, 9 FAIL complete freeze absent, 10 FAIL resource/reviewer constraints, 11 FAIL clean checkout unavailable, 12 N/A no new assets/dependencies, 13 FAIL independent multi-agent acceptance, 14 PASS source-linked partial evidence, 15 PASS self-audit. SOP stages 1–5 bounded review performed; 6 static checks only, 7–8 independent adoption incomplete, 9 publication verified separately, 10 full closure and Constitution evolution not accepted. No Done claim.

Self-audit:
- Two primary source documents read end-to-end, clause-group coverage and referenced IDs checked.
- Twelve screen timing risks distinguished from existing inspector-specific gaps.
- Named controls and failure oracles made explicit; no scope reduced.
- No invented runtime receipts, reviewer, locale completeness or hardware performance.
- Source authority, old pins and formal gate state retained.
