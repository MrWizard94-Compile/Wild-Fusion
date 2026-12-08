# Wild Fusion — Combat and multiplayer society requirement normalization
**Status:** Candidate, partial semantic review. [Requirements v0.7](../planning/requirements.v0.7.json), [test families v0.6](../planning/tests.v0.6.json), [bindings v0.9](../planning/work-package-bindings.v0.9.json).

| Source | Nonblank | Mapped | Structural | Unresolved |
|---|---:|---:|---:|---:|
| docs/15_COMBAT_DAMAGE_EQUIPMENT_AND_RAID_DESIGN_v0.1.md | 176 | 154 | 22 | 0 |
| docs/10_MULTIPLAYER_SOCIETY_AND_CONFLICT_RULES_v0.1.md | 194 | 171 | 23 | 0 |

16 new candidate requirements; 152 total. All source anchors pinned; open decision questions remain unresolved decisions, not accepted behavior. A mapped line may contain multiple distinct obligations.

| ID | Obligation | Families |
|---|---|---|
| R-137 | Combat supports industry, readable stakes, counterplay and recovery; no compulsory PvP or persistent offline total loss | T-CONFLICT, T-PLAY-JOURNEY |
| R-138 | Use abstract data-defined damage categories and authoritative state, validate tool, range, legal target, cooldown and charge; atomic health/condition/log and bounded latency handling | T-CONFLICT, T-NETWORK, T-TRANSACTIONS |
| R-139 | Equipment has role, material, inventory, cost, visibility and condition tradeoffs, no universal tier advantage; status effects readable, bounded and treatable | T-CONFLICT, T-PLAYER, T-ECONOMY |
| R-140 | Death is one durable snapshot and profile-specific disposition, one eligible recovery container, authorized loot/expiry and protection; no duplication or repeated kill loop | T-PLAYER, T-CONFLICT, T-SAVE-CRASH |
| R-141 | Conflict uses bounded objective and protected core; declaration, notice, predictable phases, costs, counterplay and bounded loss; no ownership/disconnect bypass | T-CONFLICT, T-SOCIETY |
| R-142 | Audit events, report harassment, protect privacy, validate group/gear imbalance; profile rules disclosed and high-risk/custom limited; no mandatory advanced combat in M6 | T-CONFLICT, T-ADMIN, T-STARTER-SCOPE, T-UX-ACCESS |
| R-143 | Server identity separate from authenticated session; stable character/group/audit data, idempotent reconnect, rate-limit and safe disconnect | T-NETWORK, T-SOCIETY |
| R-144 | Group lifecycle, capability-scoped roles, owned assets, markers/research/logs; review removal impacts and atomic ownership, no online-based ownership | T-SOCIETY, T-TRADE |
| R-145 | Enumerate capability actions and enforce effective deny precedence at action and commit; revoke cached permissions immediately | T-SOCIETY, T-ADMIN |
| R-146 | Bounded registered cores and outposts, visible claim rules and public access; no monopoly/obstruction or daily upkeep, profile changes explicit and disclosed before joining | T-SOCIETY, T-WORLD-SEED, T-CONFLICT |
| R-147 | Escalation preserves peaceful competition, exposed objectives and protected core; bounded losses, report, emergency crafting, repair and relocation | T-CONFLICT, T-PLAY-JOURNEY |
| R-148 | Combat validation, protection anti-abuse, private spawn data, audited damage, rate limits and repair; no unsupported anti-cheat claims | T-CONFLICT, T-NETWORK, T-ADMIN |
| R-149 | Trade exact revision confirmation, commit-time permissions, atomic inventory and durable receipts, disconnect safe; contracts later and no automatic price-setting market | T-TRADE, T-TRANSACTIONS |
| R-150 | Player-authored diplomacy and explainable trust; shared research scope and no hidden reputation farming | T-SOCIETY |
| R-151 | Persist offline protection/conflict, safe server clock and reconnect summary; no downtime attack window, private notices and audited admin actions | T-CONFLICT, T-SAVE-CRASH, T-ADMIN |
| R-152 | Test moderation and abuse: repeated targeting, claims, shell groups, invitations, trades, combat logging, rate flooding, resource obstruction, time and unload exploits; scoped administrative recovery/audit | T-ADMIN, T-SOCIETY, T-CONFLICT, T-OPERATIONS |

Reconcile D-20 precedence with 14; D-21 latency and damage with 15; D-22 exact item disposition; D-23 contest eligibility and bounded payout; D-12 profile choice; D-36 deferred high-risk profile and major siege. M6 controlled test-only damage interaction is not a full combat feature. Do not infer current approved behavior from draft source.
