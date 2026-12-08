# Wild Fusion — Transport dispatch, route and rail contract
**Status:** Candidate D-24/25/26; [structured contracts](../planning/structural-transport-event-contracts.v0.1.json).
## Road and loading
- surface_speed_factor: {"rough":0.5,"path":0.75,"engineered":1}
- slope_limit_degrees: 12
- clearance_each_side_m: 0.5
- cart_turn_radius_m: 3
- truck_turn_radius_m: 6
- route_graph: Nodes are validated centerline anchors, edges include surface, grade, width, occupancy, permission and revision. Route search cap 4096 expanded nodes; deterministic cost by travel time then stable edge ID; no arbitrary off-road autonomous drive. Manual road handling M7, saved/scheduled route M9 only.
- rate_items_per_s: 4
- transfer_batch_max: 16
- solid_only: true
- rule: Reserve destination capacity/source quantity, explicit matching manifest and owner; charge/commit only transferred integer items, no visual authority; partial load only if route policy explicitly allows, default exact load.
## Rail
- block_min_length_m: 32
- station_usable_track_m: 32
- coupling_gap_m: 1
- vehicle_lengths_m: {"locomotive":12,"freight_wagon":10}
- game_braking_decel_mps2: 3
- braking_control_margin_s: 0.5
- max_reserved_lookahead_blocks: 4
- notes: Candidate one locomotive+one wagon length 23m; block and station must fit consist plus stopping margin. Speed cap governed by available reserved clear distance d: v*0.5 + v²/(2*3) <= d; never claim physical train simulation. At 25m/s needs approximately 116.7m clear. Slow near unreserved block, junction or station; never enter without atomic reservation. Reserve current occupied blocks until entire tail clears; acquire next blocks as one ordered set if available; never release occupied block to break a deadlock. If no path or cyclic wait, hold, release only unused future reservations, choose deterministic replan by stable dispatch sequence; if unresolved after 3 retries mark blocked and require safe alternate route/authorized reversal, not teleport. Persist route, position, consist, reservations, cargo and handoff epoch; no duplicated authority.
- freight_project: Existing 40m trial minimum is insufficient to establish a usable two-station route at full speed. Candidate 128m total test corridor (32 rail segments), speed dynamically limited, two usable 32m station zones and protected clearance validated; old 10-segment project cost is retained historical and requires economy re-run if new fixture accepted.
## Dispatch
- max_stops: 8
- minimum_dispatch_interval_s: 60
- max_active_dispatches_per_route: 1
- retry_delay_s: 15
- max_automatic_retries: 3
- states: disabled → scheduled → reserving → loading → departing → en_route → blocked → unloading → complete → cancel_pending → recovering → faulted
- rule: Stable route revision and dispatch ID derived from route+scheduled ordinal, one active dispatch; no duplicate after restart or missed-time catch-up. Missed intervals coalesce to one eligible future dispatch, not burst. Validate current graph/permissions/fuel/cargo and destination before load; reserve committed cargo and exact delivery receipt. If blocked, hold current safe state, retry on topology change or 15s up to 3 attempts; after limit expose actionable fault, no silent cargo deletion. Cancel before departure releases uncommitted reservations; in transit stop at safe authorized depot, retain cargo ownership, return or unload by policy. Revoke/ownership transfer pauses dispatch at safe point, no private map leak.
- fuel: Keep existing abstract fuel rates and capacity from 39. Accumulate distance in integer fixed-point, reserve fuel for actual planned route plus candidate 20% reserve; do not charge estimated fuel, debit actual committed distance; no free progress at zero fuel.
M7 player-driven road freight; M9 scheduled routes/rail only if scope accepted. M6 excluded. Candidate 128m commissioning corridor is a new test geometry and cost change if accepted; prior economy arithmetic still uses 10 segments, not reconciled. M9-011/012 verify scheduling and safe reservations; actual topology/turning/clearance and performance need graybox. No real-world vehicle engineering claim.
