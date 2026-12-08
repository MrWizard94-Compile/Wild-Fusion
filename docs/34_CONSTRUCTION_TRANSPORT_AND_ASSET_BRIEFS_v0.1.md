# Wild Fusion — Construction, transportation and industrial asset briefs
**Status:** Proposed. Extends 14, 16, 23, 31, 32, 33. Catalog is the detailed source for candidate dimensions, costs, unlocks, asset IDs and test IDs.

## Building catalog
| Build | Family | W x H x D m | Unlock | Cost |
|---|---|---|---|---|
| build.foundation | foundation | 2 x 0.3 x 2 | technology.starter | 4 resource.wood; 2 resource.stone |
| build.wall | wall | 2 x 2 x 0.2 | technology.starter | 3 resource.wood |
| build.opening | doorframe | 2 x 2 x 0.2 | technology.starter | 4 resource.wood |
| build.storage | container | 1 x 1 x 1 | technology.starter | 6 resource.wood; 2 resource.scrap |
| build.power_node | power | 0.4 x 2.5 x 0.4 | technology.starter | 2 resource.wood; 1 component.wire |
| build.conveyor | belt | 2 x 0.65 x 0.6 | technology.starter | 1 component.conveyor_segment |
| build.obstacle | barrier | 2 x 1.1 x 0.5 | technology.starter | 4 resource.wood; 2 resource.stone |
| build.timber_roof | roof | 2 x 0.25 x 2 | technology.fabrication | 4 material.plank |
| build.timber_stairs | access | 2 x 2 x 2 | technology.fabrication | 5 material.plank |
| build.stone_foundation | foundation | 2 x 0.4 x 2 | technology.fabrication | 8 resource.stone |
| build.metal_floor | floor | 2 x 0.2 x 2 | technology.metallurgy | 3 material.steel_ingot; 2 material.iron_plate |
| build.metal_wall | wall | 2 x 2 x 0.2 | technology.metallurgy | 3 material.steel_ingot; 2 material.iron_plate |
| build.column | support | 0.35 x 2 x 0.35 | technology.metallurgy | 2 material.steel_ingot |
| build.beam | support | 2 x 0.3 x 0.3 | technology.metallurgy | 2 material.steel_ingot |
| build.ramp | access | 2 x 2 x 4 | technology.metallurgy | 4 material.steel_ingot; 2 material.iron_plate |
| build.catwalk | access | 2 x 0.2 x 1 | technology.metallurgy | 2 material.steel_ingot; 1 material.iron_plate |
| build.reinforced_foundation | foundation | 2 x 0.5 x 2 | technology.metallurgy | 6 material.concrete; 2 material.steel_ingot |
| build.gate | access | 4 x 3 x 0.3 | technology.metallurgy | 6 material.steel_ingot; 1 component.motor |
| build.window | wall | 2 x 2 x 0.2 | technology.metallurgy | 2 material.steel_ingot; 2 material.glass |
| build.bulk_storage | container | 2 x 2 x 2 | technology.fabrication | 6 material.iron_plate; 1 component.machine_frame |
| build.belt_splitter | belt | 2 x 0.65 x 2 | technology.fabrication | 2 material.iron_plate; 2 component.mechanical_parts |
| build.belt_merger | belt | 2 x 0.65 x 2 | technology.fabrication | 2 material.iron_plate; 2 component.mechanical_parts |
| build.belt_filter | belt | 2 x 0.65 x 1 | technology.fabrication | 2 material.iron_plate; 1 component.mechanical_parts; 1 component.basic_circuit |
| build.belt_lift | belt | 1 x 2 x 1 | technology.fabrication | 4 material.iron_plate; 2 component.mechanical_parts |
| build.belt_support | support | 0.4 x 1 x 0.4 | technology.fabrication | 2 material.iron_rod |
| build.switch | power | 0.5 x 1 x 0.5 | technology.grid | 1 material.steel_ingot; 2 component.wire |
| build.pipe_segment | fluid | 2 x 0.25 x 0.25 | technology.fluids | 1 component.pipe |
| build.road_segment | road | 4 x 0.2 x 4 | technology.freight | 4 material.concrete; 4 resource.stone |
| build.claim_marker | claim | 0.5 x 1.5 x 0.5 | technology.metallurgy | 2 material.steel_ingot; 1 component.basic_circuit |
| build.alarm | utility | 0.5 x 0.5 x 0.5 | technology.grid | 1 component.basic_circuit; 2 component.wire |
| build.light | utility | 0.4 x 0.4 x 0.4 | technology.grid | 1 material.glass; 2 component.wire |
| build.rail_segment | rail | 4 x 0.2 x 2 | technology.rail | 4 material.steel_ingot; 2 material.concrete |
| build.rail_signal | rail | 0.5 x 2 x 0.5 | technology.rail | 1 material.steel_ingot; 1 component.basic_circuit; 2 component.wire |
| build.sensor_block | control | 0.5 x 0.5 x 0.5 | technology.control | 1 component.sensor; 1 component.cable |

M6 uses seven non-machine builds plus five machine builds from 30. No additional M6 catalog family. The prior compact foundation/floor is represented by foundation; opening is an access opening, not a lockable door unless explicitly approved. 2 m grid candidate; floor and foundation edges share snap sockets; wall uses centered edge; supports connect on grid intersections; stairs/ramps align rise 2 m to floor; roads/rails use path anchors. Validate slope, collision, support, clearance, ownership, topology and materials on authoritative server. Support recompute localized, with warning states and bounded failure only after D-18/19 pass. Blueprint uses versioned IDs and transforms, validates full preview, bounded batch commit and cancellation without duplicate cost; no free copy. Storage, belt, power and claim use functional permissions rather than cosmetic placement. Exact support load limits, damage/repair/refund, snap tolerance and capacities still need quantitative fixtures.

## Transport catalog
| Vehicle | Unlock | W x H x D m | Cargo slots | Speed cap m/s | Cost |
|---|---|---|---:|---:|---|
| vehicle.utility_cart | technology.freight | 2.4 x 1.8 x 3.6 | 16 | 12 | 4 material.steel_ingot; 1 component.motor; 1 component.machine_frame |
| vehicle.freight_truck | technology.freight | 3 x 3 x 7 | 48 | 20 | 12 material.steel_ingot; 3 component.motor; 3 component.machine_frame; 2 component.basic_circuit |
| vehicle.locomotive | technology.rail | 3 x 4 x 12 | 8 | 25 | 24 material.steel_ingot; 6 component.motor; 5 component.machine_frame; 4 component.basic_circuit |
| vehicle.freight_wagon | technology.rail | 3 x 3.4 x 10 | 96 | 0 | 14 material.steel_ingot; 3 component.machine_frame; 2 material.concrete |

Speed caps are gameplay tuning candidates. Utility cart and freight truck use fuel candidate D-24; locomotive pulls freight wagon (wagon has no self-propulsion). No vehicle in M6. Server owns movement authority, cargo, owner, fuel, coupling, path reservation and damage; clients render interpolation. Freight depot interaction includes manifest, capacity, load/unload permissions, blocked output and recovery. Manual routes first; saved stops/scheduled dispatch after D-25 proves handoff. Rail uses single-owner block reservation, signal states, stop before unreserved block, safe deadlock recovery, persistence of reservations and cargo. Exact handling/fuel/range, braking, rail clearance, loading rates and route policy are not set by this ledger.

## Asset manifest structure
The catalog registers 107 brief-only deliverable bundles: item icons, machine bundles, build bundles and vehicle bundles. Each has stable asset ID, target content ID, scope, deliverables, rights status and quality gate. A bundle is not an individual file or completed asset. Machine bundles include editable mesh/material, LODs, simplified collision, sockets, icon, animation/audio/VFX hooks, runtime captures; structures include seam/snap and repair variants; vehicles include rigs, cargo/door/wheel sockets and movement/audio. Item icons are separate editable 256px RGBA masters with 64/32px variants, no baked text. Use original work, preserve provenance and source/export hashes, no purchased dependencies without authority. Art is not accepted until D-35 style selection and D-33 budget validation; no placeholder in final 1.0. No assets generated in this increment.

## Starter style brief (candidate A)
Timber/salvage: exposed joinery, reused fasteners and modest safety guards. Primitive industry: refractory brick, dark iron, visible access panels, functional gauges. Manufactured industry: engineered frames, painted modular metal, service panels and clear socket shapes; advanced: enclosed precision mechanisms and cable management, not generic neon. Use coherent scale, readable silhouette, subtle wear and consistent functional markings; symbols and text/captions supplement color. Asset labels and icon color cannot convey hidden multiplayer information.

## Tests and dependencies
T-BUILD-COMMON: preview rejection codes, rotation/snap, concurrent placement, material accounting, permissions, repair/deconstruction, blueprint/restart. T-BUILD-* checks geometry/socket and role-specific behavior. T-CARGO-COMMON: unique owner through transfer/retry, boundary/crash and unauthorized access. T-VEHICLE-* checks cargo/handling/coupling, safe route and audio/visual feedback. Define exact test harness, tolerances and workload before freeze; no test claimed executed. All IDs remain candidates until integrated review.
