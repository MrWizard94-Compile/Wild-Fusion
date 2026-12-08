# Wild Fusion — M8 society, trade and conflict deep planning (v0.30)
**Status:** Candidate only; no scope expansion. [Packets](../planning/m8-task-packets.v0.1.json) · [Coverage](../planning/m8-acceptance-coverage.v0.1.json).

## Work decomposition
80 work/review slices across all 9 M8 parents; 22 feature/gate and 18 bundle-owner pairs.

| Parent | Deliverables |
|---|---|
| WP-F-025 | Identity and membership lifecycle; Capability resolver; Claim geometry and ancestry; Research, shared assets and exit |
| WP-F-026 | Direct trade revision; Delivery contract escrow; Concurrent trade recovery |
| WP-F-027 | Authoritative equipment action; Damage and treatment; Latency and protected intent; Equipment restoration and recovery |
| WP-F-028 | Profile and scope authority; Contest eligibility and escrow; Contest lifecycle and offline pause; Bounded resolution; Death and respawn integration |
| WP-F-029 | Report privacy and evidence queue; Privileged recovery and audit; Social exit and incident reconstruction |
| G-M8 | Integrated adversarial authority; Integrated contest and recovery; Moderation and gate coverage |
| WP-M8-ART | 53 exact scoped asset slots |
| WP-M8-AUDIO | 10 exact scoped asset slots |
| WP-M8-UX | 24 exact scoped asset slots |

## Cross-system ownership and failure boundaries
| Producer → consumer | Handoff |
|---|---|
| F-011/F-012 → F-025 | Durable identity, session, action and authorization revision; no cached authority on commit. |
| F-014/F-020 → F-025 | Actual occupied geometry, claim/public-route/reserve masks; reject protected obstruction. |
| F-025 → F-015/F-017/F-019/F-024/F-026/F-028 | Group, owner, entitlement, policy revision and scoped permission; revoke on commit; query filtering distinct from mutation. |
| F-024 → F-026/F-028 | Manifest, reservation, owner and route/target revision; no double settlement across trade, contest and ordinary transfer. |
| F-027 → F-002/F-028 | Authoritative game-action receipt, protection, equipment instance, damage result and life epoch; objective score separate from health. |
| F-028 → F-025/F-024/F-002 | Target ancestry, eligible scope, immutable deadline, bounded result; never implicitly transfer ownership or protected stock. |
| F-002 → F-026/F-028 | One death partition and life epoch serialized with cargo/trade; M8-009 actual rerun. |
| All → F-029 | Scoped investigation receipts; explicit audited privileged recovery. |
| ART/AUDIO/UX → G-M8 | Original provenance, source/export/import hashes, consent/loss/deny/warning/recovery captures, actual accessibility. |

Earlier and sibling providers may be exercised with labelled approved fixtures; no reverse parent dependencies; G-M8 owns actual integration. No high-risk profile, unrestricted siege, global auction, compulsory PvP or exclusive conflict progression introduced.

## Acceptance
10 original cases, 20 definitions, 29 assertions, 18 bundles, 87 unique slots; zero M8-specific embedded machine variants. M8-009 owned by WP-F-002, not reassigned. Every case mapped to gate and local owner when M8; exact asset slot IDs match existing ownership. All prior mandatory regressions remain. No runtime tests, approved numeric values or human player evidence.
