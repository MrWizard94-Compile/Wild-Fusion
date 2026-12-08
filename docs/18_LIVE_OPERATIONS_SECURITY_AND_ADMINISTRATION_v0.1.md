# WILD FUSION
## Live Operations, Security, and Server Administration

**Version:** 0.1  
**Status:** Proposed operational design; hosting, telemetry, moderation policy, and service levels unapproved  
**Scope:** Dedicated-server lifecycle, administration, updates, persistence operations, security, anti-cheat, moderation, observability, and community health.

## 1. Purpose

Wild Fusion is planned around persistent dedicated-server worlds. That makes operations part of the game design, not an afterthought. A fun simulation is not trustworthy if world saves corrupt, updates silently break worlds, exploits create resources, or moderators cannot investigate abuse.

This specification defines the operating capabilities the product will need without selecting a hosting provider or backend vendor prematurely.

## 2. Operational principles

1. **World integrity first.** Backups, recovery, migrations, and auditability are release-critical.
2. **Server authority is a security boundary.** Never trust clients with inventory, production, ownership, currency, damage, or world-state outcomes.
3. **Operators need bounded control.** Admin tools must be powerful, logged, permission-scoped, and difficult to misuse.
4. **Players deserve rule transparency.** Server profile, wipe policy, moderation policy, version, and maintenance state must be visible.
5. **Telemetry should be purposeful.** Collect what improves reliability, security, balance, and support; minimize personal data.
6. **Operations must be testable.** Every release candidate must pass restore, migration, rollback, and incident exercises.

## 3. Server lifecycle

A dedicated server needs explicit states:
- Provisioning.
- Starting.
- Loading content and world state.
- Ready/accepting players.
- Degraded (some noncritical subsystem unavailable).
- Draining (rejecting new sessions and safely completing/rolling back operations).
- Saving/checkpointing.
- Updating/migrating.
- Restarting.
- Failed/recovering.
- Maintenance/offline.

The state must be visible to operators and, where relevant, players. Do not report a server as ready until required world data and authoritative systems are consistent.

### 3.1 Graceful shutdown
1. Stop accepting new sessions.
2. Notify connected players using a clear countdown.
3. Stop or safely finish in-flight transfers and high-risk actions.
4. Persist a consistent checkpoint.
5. Flush durable event/audit records.
6. Close sessions and release resources.
7. Mark shutdown outcome with reason and version.

If the shutdown is interrupted, recovery must use durable state and idempotent operations.

## 4. Observability

Use structured logs, metrics, traces, and durable gameplay audit events as separate tools.

### 4.1 Operational metrics
- Server tick/frame time and over-budget duration.
- CPU, memory, storage, network, and region load.
- Active sessions, reconnects, disconnect reasons, and queue times.
- Save/checkpoint duration and size.
- Backup completion/age and restore-test results.
- Crash rate and recovery time.
- Simulation work by subsystem: logistics, power, fluids, AI, combat, world generation.
- Replication bytes and entity/interest counts.
- Transaction failures, retries, idempotency conflicts, and invariant violations.

### 4.2 Game-health metrics
- New-player completion of onboarding and first automation milestone.
- Session duration and return rate by server profile.
- Factory uptime, blocked-output frequency, and common bottlenecks.
- Resource concentration and trade flows.
- Death, raid, loss, recovery, and dispute rates.
- Group sizes and solo/group progression gaps.
- Report volume and confirmed moderation outcomes.

### 4.3 Privacy rules
- Avoid collecting real names, precise location, or unrelated device details.
- Keep telemetry events pseudonymous where possible.
- Separate security/audit retention from general balance analytics.
- Define access roles, retention windows, export/delete obligations, and incident procedures before public launch.
- Do not expose private chat or player-specific audit trails to ordinary server members.

## 5. Security and trust boundaries

### 5.1 Client is untrusted
The server validates:
- Movement and interaction envelopes.
- Inventory and storage mutations.
- Crafting and production completion.
- Machine configuration and network connections.
- Construction, ownership, and permissions.
- Trade, currency, cargo, and vehicle transfers.
- Damage, death, loot, and raid state.
- Research and progression unlocks.

Client-side prediction is allowed for responsiveness but must reconcile against authoritative results.

### 5.2 Transaction safety
Important economic actions require:
- Stable operation/transaction identifiers.
- Atomic state transitions.
- Idempotent retry behavior.
- Explicit failure outcomes.
- Durable audit records for high-value changes.
- Invariant checks for quantity conservation and ownership.

### 5.3 Abuse controls
- Rate limits for commands and expensive queries.
- Bounds on inventory, entity, network, route, and blueprint complexity.
- Validation of malformed or oversized content.
- Protection from replay, duplication, automation spam, and resource exhaustion.
- Server-side detection of impossible state changes.
- Secure defaults for admin endpoints and private server interfaces.

### 5.4 Anti-cheat
Begin with server-authoritative simulation and validation, not invasive client monitoring. Detect impossible movement, action frequency, inventory deltas, fire rates/cooldowns, machine production, and ownership changes. Use confidence thresholds and human review for punitive action; false positives can permanently damage player trust.

Do not promise cheat-proof play. Establish a threat model, layered defense, incident response, and transparent enforcement policy.

## 6. Administration and permission model

Candidate roles:
- **Owner:** controls server ownership, billing/hosting relationship, profile, and destructive actions.
- **Administrator:** operational control, maintenance, restore, and configuration.
- **Moderator:** reports, chat, player behavior, and temporary restrictions.
- **Support/observer:** read-only diagnostics and player assistance.
- **System/service identity:** narrowly scoped automated maintenance actions.

Every admin action that affects player state must record actor, time, target, action, reason, before/after summary, and correlation ID. Sensitive values should not be copied into ordinary logs.

### 6.1 Required tools
- Player lookup and session history.
- Report queue and evidence review.
- Warn, mute, kick, temporary ban, permanent ban, appeal, and reversal workflow.
- Region/claim/structure lookup.
- Inventory and transaction audit.
- Server health, save state, backup status, and version.
- Controlled item/structure recovery with reason and audit event.
- Maintenance broadcast and server drain.
- Safe world reset/wipe controls with preview and confirmation.

Admin tools must not provide hidden arbitrary item creation in public competitive servers without explicit, auditable policy. Any recovery grant should be distinguishable from ordinary production and excluded from normal economic statistics.

## 7. Persistence, backups, and recovery

- Use consistent snapshots or checkpoints with explicit transaction boundaries.
- Backups must be independent of the primary storage failure domain.
- Define backup frequency, retention, encryption, and access control.
- Perform restore drills on a schedule and before major migrations.
- Test crash points during transfers, saves, region handoff, and update.
- Maintain world schema versions and ordered migrations.
- Make migrations resumable or safely repeatable.
- Preserve a pre-migration backup and a tested rollback/recovery path.
- Record save version, content version, server version, world ID, and migration history.

A backup that has never been restored is not a proven recovery mechanism.

## 8. Updates and compatibility

Every release needs:
- Versioned server and client builds.
- Content/schema compatibility matrix.
- Migration notes and known risks.
- Automated preflight checks.
- Rollback procedure.
- Staged rollout and canary server where practical.
- Clear player-facing maintenance notice.
- Post-update health checks and error thresholds.

Competitive multiplayer may require matched client/server versions. Private servers need clear notice before forced updates and a documented supported-version policy.

## 9. Wipes and world lifecycle

A wipe must be an explicit server policy, not a surprise consequence of an update. Profiles can support:
- No scheduled wipes.
- Optional seasonal resets.
- Admin-triggered world reset with advance warning.
- Map regeneration while retaining selected player or group metadata only if the profile explicitly defines it.

Wipes must explain what persists: identity, cosmetics, entitlements, blueprints, group data, progression, or nothing. Never imply that paid or account-level entitlements are stored only in a world save.

## 10. Moderation and community health

- Publish conduct and enforcement rules before players join.
- Support player reports with categories and optional evidence.
- Provide appeal and review workflows.
- Keep moderation decisions auditable and consistent.
- Offer private/community servers control within platform rules.
- Prevent doxxing, harassment, impersonation, and targeted stalking through privacy-safe tools and moderation.
- Provide server discovery filters for profile, region, rules, language, population, and wipe policy.
- Do not use dark patterns or artificial pressure to keep a player logged in.

## 11. Service objectives

Service-level objectives are not yet approved. Before public launch, define measurable targets for:
- Server availability and maintenance notice.
- Crash-free sessions.
- Save completion and restore success.
- Data-loss exposure and recovery point.
- Incident acknowledgement and resolution.
- Matchmaking/server discovery availability if provided.
- Player report handling.

Targets must be based on hosting cost, simulation demands, and realistic operational capacity.

## 12. First playable boundary

The first playable needs only local/dedicated server start, health/status output, clean save/load, crash-safe core transactions, a basic admin shutdown/reset path, and logs sufficient to diagnose failures. It does not need a public server browser, global account service, large moderation console, automated anti-cheat model, commercial telemetry stack, or multi-region operations.

## 13. Acceptance tests

- A server can drain and shut down without corrupting active transactions.
- Restart restores the same authoritative inventory, machine, structure, and ownership state.
- Backup restore is demonstrated in an isolated environment.
- Migration runs on a copy and can be resumed or rolled back.
- Invalid client actions cannot create resources or bypass permissions.
- Admin actions are permission-checked and audit-logged.
- Sensitive data is excluded from general analytics.
- Release procedures include staged rollout, health checks, and rollback.
- A moderation report can be investigated with sufficient evidence and appropriate privacy controls.

## 14. Open decisions

- Hosting model: self-hosted, managed, rented dedicated, or hybrid.
- Identity/account provider and data retention.
- Backup frequency and recovery objectives.
- Server profile enforcement and operator permissions.
- Telemetry and observability stack.
- Anti-cheat scope and enforcement thresholds.
- Server browser and matchmaking responsibilities.
- Wipe policy and progression persistence.
- Mod support and sandbox security model.
