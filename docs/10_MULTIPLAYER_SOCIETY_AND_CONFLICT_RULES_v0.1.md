# WILD FUSION
## Multiplayer Society and Conflict Rules

**Version:** 0.1  
**Status:** Draft for design review; raid values and timings require playtesting.  
**Authority:** Project Charter v0.1, GDD v0.1, TDD v0.1.

## 1. Multiplayer design objective

Multiplayer should turn industrial systems into social systems. Players can specialize, collaborate, trade, compete, negotiate, defend, and attack. The game must not require a large group to make progress, and it must not make offline attendance a condition of retaining months of work.

The goal is meaningful risk, not compulsory harassment.

## 2. Player identity and account/session model

Separate persistent player identity from a live connection/session.

A player identity has:

- Stable server-scoped player ID.
- Display name and moderation state.
- Character state and respawn/recovery state.
- Group memberships and invitations.
- Personal permissions/blueprints/notes as applicable.
- Audit history sufficient for moderation and transaction investigation.

A session has:

- Authenticated connection identity.
- Current character/controller state.
- Network session token/sequence information.
- Reconnect grace state.
- Rate-limit and abuse counters.

Disconnecting must not destroy the identity, release ownership incorrectly, or leave an exploitable character state. Reconnect must be idempotent and must not duplicate inventory or transactions.

## 3. Groups and organizations

Start with a simple group model. Add formal corporations/factions only if player behavior demonstrates the need.

### 3.1 Group capabilities

- Create, invite, accept, leave, disband.
- Roles and permission sets.
- Group-owned structures and storage.
- Shared map markers and survey information.
- Shared research ledger according to server profile.
- Activity and access log.
- Member removal and ownership-transfer process.

### 3.2 Suggested roles

| Role | Example permissions |
|---|---|
| Owner | Manage group, roles, settlement registration, disband/transfer |
| Officer | Invite/kick members, manage access, authorize conflict actions |
| Builder | Place, modify, and repair authorized structures |
| Operator | Configure and operate machines/logistics |
| Quartermaster | Manage designated shared storage and trade inventory |
| Member | Standard group access |
| Guest/Contractor | Narrow, time-limited access |

Roles are templates. Permission checks should operate on individual capabilities, allowing custom role creation later.

### 3.3 Ownership and leaving

Structures can be personally owned, group-owned, or server-neutral. Group-owned assets remain with the group if a member leaves. Personal assets remain with the player subject to local access and conflict rules. Ownership must never be inferred from who is online or who last interacted with a structure.

Before removing a member, show the owner what assets, permissions, research contributions, and contracts will be affected. Do not let a departing member revoke access to group-critical infrastructure they do not own.

## 4. Permissions model

Permissions are checked server-side at action time, not only when a UI panel opens.

Minimum capability set:

- `structure.view`
- `structure.build`
- `structure.modify`
- `structure.demolish`
- `inventory.view`
- `inventory.deposit`
- `inventory.withdraw`
- `machine.configure`
- `machine.operate`
- `power.configure`
- `logistics.configure`
- `group.invite`
- `group.manage_members`
- `group.manage_roles`
- `settlement.manage`
- `trade.create`
- `conflict.authorize`
- `vehicle.use`
- `map.view_private`

Permissions may be granted by ownership, group role, settlement policy, temporary contract, or server admin. Define an explicit precedence order and test conflicting grants/denials. Revocation must take effect immediately for new requests and must invalidate cached permission state.

## 5. Settlements, outposts, and claims

### 5.1 Settlement concept

A settlement is a registered ownership and permission boundary around a coherent base. It may have a protected core, shared storage, alarms, member access, and an audit trail. Registration is not a magic shield over unlimited land.

### 5.2 Outposts

An outpost is smaller and more exposed. It exists to operate a mine, power relay, logistics transfer, survey station, or remote production site. The value of an outpost comes from its location and connection to the wider network.

### 5.3 Claims and land use

The system must prevent unlimited land hoarding, invisible building obstruction, and claims that block essential resources. Possible controls include claim upkeep only for registered cores, diminishing claim value, limited active settlements per group, and protected public access corridors. Any upkeep must be predictable and must not require daily attendance.

Exact claim dimensions and costs are open balance decisions.

## 6. Server profiles

Treat profiles as configuration over shared systems, not separate code branches.

| Profile | Intended experience | Conflict baseline | Persistence/loss posture |
|---|---|---|---|
| Cooperative frontier | Build, automate, explore together | PvE or consent-based conflict | Strong asset protection; minimal loss on death |
| Mixed frontier (candidate default) | Trade and cooperate with meaningful contested areas | Localized/structured PvP; protected settlement core | Outposts and exposed cargo at risk; core attack has a clear process |
| High-risk frontier | Competitive survival and territorial warfare | Broad PvP; faster and more permissive conflict | Greater loss, explicitly disclosed at server selection |
| Private/custom | Community-controlled rules | Admin-configurable | Clear server-specific rules and admin tools |

Server profile is selected before character creation or joining. The UI must summarize material rule differences in plain language. No server may silently change its loss or raid posture after players invest in it.

## 7. Conflict spectrum

Conflict should escalate through distinguishable states:

1. Competitive resource prospecting.
2. Access or trade disagreement.
3. Cargo theft/interception where PvP rules permit it.
4. Local skirmish.
5. Declared settlement conflict.
6. Siege/breach objective.
7. Post-conflict settlement, repair, salvage, and diplomacy.

The design should preserve the possibility of peaceful industrial competition. Combat is one tool, not the only way to progress.

## 8. Recommended default raid model to test

The existing GDD recommends a settlement-core model. Expand it as follows, while keeping all timings provisional:

### 8.1 Protected core

- A registered settlement core defines the protected home area and access policy.
- The core cannot be destroyed through unattended routine damage on the mixed-frontier profile.
- Core protection does not make all nearby infrastructure invulnerable.
- Protection state and its conditions are visible to all players.

### 8.2 Exposed infrastructure

- Unregistered outposts, exposed machines, vehicles, cargo, and remote logistics assets may be vulnerable under server rules.
- Damage and theft have clear ownership and audit records.
- Repair and recovery must be possible and must have bounded costs.
- Destruction must not create inventory duplication or delete protected contents silently.

### 8.3 Major settlement attack

A major attack requires an explicit conflict state and objective. Candidate requirements include a declaration, a public/target notification, a preparation interval, a limited conflict window or contest condition, and a server-defined maximum damage envelope. Choose the exact model only after playtests with attackers and defenders.

Do not require defenders to be online at a precise real-world hour as the only way to protect their base. Conversely, do not guarantee permanent invulnerability that makes settlement conflict meaningless.

### 8.4 Loss and recovery

A successful raid may create losses in exposed stock, damaged production, destroyed peripheral structures, or temporary access disruption. It should not erase group research, account identity, core blueprints, or every owned structure by default.

A recovery path should include:

- Clear damage/ownership report.
- Salvage rules with no double-claim exploit.
- Emergency basic crafting access.
- Repair recipes available without requiring the destroyed advanced factory.
- Relocation or reconstruction options.

## 9. Combat principles

Combat systems should be readable, server-authoritative, and balanced separately from industrial throughput. Avoid letting a high-tier industrial group manufacture an infinite combat advantage with no logistical counterplay.

Requirements:

- Combat equipment has meaningful costs and clear counters.
- New-player protection cannot be used as an offensive invulnerability exploit.
- Spawn locations do not reveal private base coordinates.
- Damage ownership is logged.
- High-value combat actions are rate-limited/validated server-side.
- Structures have explicit damage states and repair paths.
- Anti-cheat measures focus on server validation, impossible movement/action detection, and auditability; avoid invasive client security claims that cannot be guaranteed.

Detailed weapon, armor, projectile, and hit-registration design belongs in a separate Combat Design Document after the networking proof-of-technology.

## 10. Trade and contracts

### 10.1 Early trade

First implement direct player-to-player trade with an explicit two-party confirmation and atomic server-side transfer. Both sides must see exact offered and requested items. Changing either offer invalidates the prior confirmation.

### 10.2 Later trade

Contracts, escrow, group-to-group agreements, public markets, transport insurance, and recurring supply orders are candidates for later development.

### 10.3 Trade integrity

- Every transaction has a unique ID.
- Duplicate requests cannot apply twice.
- Both inventory updates commit atomically.
- Disconnect during commit resolves to exactly one valid outcome.
- Permissions are checked at commit time.
- Logs record participants, item IDs, quantities, and outcome.

Avoid a global NPC market that permanently fixes prices before a player economy exists. A neutral service can be added for specific utility, but not as an automatic replacement for trade.

## 11. Diplomacy and social infrastructure

Early diplomacy may be player-authored: alliances, access agreements, shared transport, non-aggression arrangements, and trade terms. The game can support this with group markers, access permissions, contracts later, and a clear relationship UI.

Avoid a single hidden reputation score as the only expression of trust. Reputation can be manipulated through alt accounts and low-cost actions. If introduced, it should be contextual, explainable, and resistant to farming.

## 12. Offline state and protection

Offline protection must not rely on a client being connected. The server owns structure protection and conflict status.

Required behavior:

- Disconnecting does not remove settlement protection or change ownership.
- Active raid/conflict state is persisted.
- Notifications are informative but do not expose private information.
- Reconnect summarizes material events since last session.
- Server downtime does not create a free attack window.
- Time calculations use server time and monotonic/UTC-safe persisted timestamps.
- Admin actions affecting a settlement are audited.

## 13. Abuse prevention and moderation

Plan for abuse before public release:

- Spawn camping and repeated kill loops.
- Claim/structure griefing and doorway blocking.
- Group invitation/permission manipulation.
- Alt-account or shell-group claim abuse.
- Trade confirmation exploits.
- Combat logging.
- DDoS/connection flooding and request spam.
- Harassment, chat abuse, and targeted offline harassment.
- Deliberate resource obstruction or extraction denial.
- Exploiting server time, downtime, or region unload behavior.

Required admin capabilities: inspect player/group/structure ownership; inspect transaction and damage logs; teleport/spectate in admin mode; mute/kick/ban; restore from backup; remove invalid structures; freeze/rollback a localized exploit where technically safe; export audit evidence.

## 14. Multiplayer scenario test matrix

Test each scenario on every relevant server profile:

1. Solo player reaches automation without group membership.
2. Two-person group shares a factory and divides permissions.
3. Member leaves after building group infrastructure.
4. Owner disconnects during a trade commit.
5. Player reconnects after a server restart during production.
6. A new player approaches an established group territory.
7. A remote outpost is attacked while owners are offline.
8. A settlement conflict is declared and both sides receive accurate state.
9. A group attempts to monopolize an essential resource region.
10. A player attempts to block another player's spawn/route.
11. Admin investigates alleged theft or duplication.
12. A server crash occurs during an active conflict.

## 15. Decisions still open

- Exact settlement core registration/claim rules.
- Conflict declaration and preparation model.
- Whether the mixed profile allows open-world PvP or only contested zones.
- Exact loss envelope and salvage percentages.
- Whether cargo insurance/contracts are base-game systems.
- Group research sharing when members leave.
- Claim limits and anti-hoarding mechanics.
- Combat logging treatment and reconnect grace period.