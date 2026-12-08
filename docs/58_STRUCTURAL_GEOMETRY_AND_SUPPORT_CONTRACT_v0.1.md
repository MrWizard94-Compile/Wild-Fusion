# Wild Fusion — Structural geometry and support contract
**Status:** Candidate D-17/18/19; [structured contracts](../planning/structural-transport-event-contracts.v0.1.json).
M6 remains direct terrain/foundation support with no advanced simulation. Advanced rules are candidate gameplay abstractions, not real structural engineering.
## Geometry
- grid_m: 2
- vertical_storey_m: 2
- rotation_degrees: 90
- socket_position_tolerance_m: 0.025
- socket_angle_tolerance_degrees: 2
- collision_tolerance_m: 0.01
- foundation_max_slope_degrees: 15
- road_max_slope_degrees: 12
- rail_max_slope_degrees: 4
- service_clearance_m: 1
- notes: All gameplay geometry in logical meters. Terrain sampled at footprint corners/center; slope is max pairwise rise/run on supported footprint; terrain/water rules and clearance use authoritative volume not mesh. Snap only to declared compatible socket; candidate offsets must be validated. Foundation surface and 2m storey datum distinct; adapters derive actual socket height from catalog dimensions.
## Loads, support and bounded failure
    {
      "load_units": {
        "light": 1,
        "standard": 2,
        "heavy": 4,
        "exceptional": 8
      },
      "capacity_units": {
        "build.foundation": 12,
        "build.stone_foundation": 20,
        "build.reinforced_foundation": 32,
        "build.column": 12,
        "build.beam": 8,
        "build.metal_floor": 8,
        "build.timber_roof": 2,
        "build.wall": 0,
        "build.opening": 0,
        "build.metal_wall": 0,
        "build.belt_support": 2
      },
      "machine_load_units": {
        "machine.workbench": 2,
        "machine.smelter": 4,
        "machine.generator": 4,
        "machine.extractor": 4,
        "machine.assembler": 4
      },
      "default_machine_load": "max(2, footprint area in cells); exceptional devices cap at 8 only if declared; no load discount for rendering",
      "cargo_load": "Fixed declared maximum service load per container/vehicle loading pad, not actual fluctuating inventory; candidate 2 additional units for normal container, 4 bulk container. Moving players excluded from structural load in baseline.",
      "max_horizontal_span_cells": 2,
      "max_vertical_storeys": 4,
      "max_affected_cluster_nodes": 256,
      "stressed_fraction": 0.8,
      "overloaded_fraction": 1,
      "warning_seconds": 30,
      "collapse_enabled_default": false,
      "optional_collapse_max_nodes": 8,
      "optional_debris_max": 16,
      "optional_debris_lifetime_s": 60
    }

Directed load-support forest: roots are verified terrain foundations. Candidate support edges only declared sockets and valid bearing directions; derive shortest legal root path by ordered BFS, then choose stable parent ID from previous depth; prohibit cycles and span/storey violations. Non-bearing attachments have a support path but carry no children. Each footprint support pad on a multi-cell machine takes a deterministic share of integer load (quotient and lexical remainder); aggregate child loads bottom-up per support branch. If chosen path exceeds capacity, reject new placement; do not claim optimal load balancing. Cap cluster work before mutating; exceeding 256 blocks modification or requires deliberate cluster segmentation; never silently skip a load. Structural failure caused by committed damage/removal becomes stressed/overloaded/failing with persisted countdown; default disable function and retain recoverable structures, optional collapse only if D-19 accepted and damage cap/profiles tested. Support recomputation after restart derives same result from same topology/condition.

Candidate single evaluator D-20: server restrictions > claim restrictions > explicit per-object access > group role > owner baseline; any applicable hard deny wins; no UI-only override. Distinct place, repair, demolish, blueprint and transfer; reconcile source 14 precedence conflict before acceptance.
## Blueprint contract
- schema: blueprint_id, version, definition_version, local_transform, connections, author, share_policy, hash
- max_entries: 256
- max_commit_batch: 16
- escrow_seconds: 10
- rule: Ghosts do not own inventory/power. Validate each batch at commit, assign independent idempotency keys, charge only successful pieces; cancel uncommitted reservations, report completed/blocked entries; migration explicit, never silently substitute removed definition. Rotation/mirror only when declared compatible sockets and transforms preserve geometry.
Test M7-016, existing M7-001/013; review actual geometry and candidate capacity before lock. Load values per machine beyond starter use declared footprint-derived candidate until precise per-ID calibration. No actual structural runtime or collapse approval.
