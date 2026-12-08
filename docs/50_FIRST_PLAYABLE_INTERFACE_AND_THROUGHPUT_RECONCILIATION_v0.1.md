# Wild Fusion — First-playable reconciliation: interface and throughput
**Status:** Proposed overlay; no implementation. [Machine-readable reconciliation](../planning/first-playable-reconciliation.v0.1.json).

## Numerical fixture
The seven M6 recipes are consistent with prior fixture. One extractor produces 20 ore/min, one smelter 12 iron ingots/min, one assembler 10 parts/min in isolation. The chain yields 6 parts/min at steady state because smelting limits input to the assembler. Nominal demand 6 kW against 10 kW generator; smelter uses 3 coal/min, generator 1 coal/min at continuous demand. No fuel-free source assumed. Belt nominal 120 items/min, not guaranteed end-to-end rate. The chain must not be tested as though warm-up has zero latency. M6-011 checks isolated recipe capacity; M6-024 checks actual journey and expansion plus separate deterministic reference event trace, with finite-window batch boundaries and sufficient buffers/fuel. D-04/11 and actual runtime evidence pending.

## Embedded M6 interfaces
| Surface | Parent | Actions | Failure states |
| --- | --- | --- | --- |
| ui.inventory.storage | ui.inventory | Authorized storage owner, contents, capacity, stack/reservation and revision; take/deposit/split | full, stale, denied, pending, disconnected |
| ui.machine_inspector.permissions | ui.machine_inspector | Show owner, group/visitor access and allowlist; authorized grant/revoke; no M8 role editor | denied, invalid target, stale revision, grant revoked, pending |
| ui.machine_inspector.belt_status | ui.machine_inspector | Direction, active/blocked/disconnected, upstream/downstream reason and permitted recovery hint | blocked destination, invalid topology, removed, stale, denied |
| ui.hud.connection_status | ui.hud | Connected/reconnecting/disconnected, pending intent status, retry/cancel and confirmed resync | timeout, mismatch, denied, stale state, disconnected |
| ui.join.save_status | ui.join | Developer/admin-only save revision, last confirmed save outcome, restart progress and failure; no privileged mutation granted by panel | saving, committed, failed, restarting, unauthorized, disconnected |
All five are embedded in existing M6 interfaces, use existing UI asset bundles and WP-M6-UX; no new full screen or M8 role hierarchy. Exact state captures and test cases required. Connection and save status remain distinct; ordinary clients cannot access private operational data. This specifies the gap found in 46 but does not claim runtime implementation or completed asset files. Original 30 screen inventory retained. Freeze must incorporate these subcontracts and localizable strings.

## Acceptance
M6-021 includes all embedded surfaces; verify keyboard navigation, scaling, readable error states and deny/revoke. M6-024 separates fresh-start completion from ideal steady state. No change in scope or approved values.
