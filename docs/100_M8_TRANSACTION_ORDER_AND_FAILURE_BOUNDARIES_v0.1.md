# Wild Fusion — M8 transaction ordering and failure boundaries
**Status:** Synthetic candidate planning screen only. [Report](../planning/m8-transaction-order-screen.v0.1.json) · [Replay](../planning/tools/m8-transaction-order-screen.mjs).

## Logical contract proposed for implementation review
A value-changing action must be resolved at a single authoritative transaction boundary. A candidate request envelope contains actor, authenticated session, stable action ID, intent payload hash, target ID/revision, current policy/ownership revision, life epoch, and applicable offer/manifest revision. Durable successful receipt identifies the exact debits, credits, escrow changes, resulting revisions, and correlation ID. A rejected action does not change valuable state except explicitly specified protection transition or audited control action; rejection reasons are filtered by caller rights. Identical retry returns original receipt; conflicting payload under the same action ID fails closed. Retention and expiry of receipt identity must be reconciled with persistence and reconnect protocols before freeze. No silent fallback to client authority.

| Race | Required resolution and test |
|---|---|
| Offer edit vs confirm | Both confirmations bind the same current revision; edit invalidates earlier consent; no settlement on mixed revision. |
| Revoke vs commit | Recheck current permission at commit; a pre-revoke durable completion remains completed; post-revoke intent denied; filter private query separately. |
| Death vs transfer | Serialize with life epoch and single inventory owner; one death partition; escrow remains with durable owner; no duplication on retry. |
| Full destination vs trade | Capacity checked against both post-exchange inventories at commit; abort both sides on failure. |
| Cargo contest vs delivery | Reserve only declared contestable manifest lines; settlement and contest cannot credit the same unit; recheck current eligibility before bounded result. |
| Restart vs resolution | Persist outcome and receipt together; retry replays outcome, not economic effect; use actual crash points before and after acknowledgement. |
| Claim transfer vs cooldown | Preserve target/control ancestry across rename, transfer and disband; hard public/core deny remains; suspicious history reviewed. |
| Moderation vs ordinary player | Separate privileged recovery path and audit; no implicit admin grant or leaked private report. |

These are supplemental test scenarios bound to existing cases, not new normalized requirements, approved rules or registered cases. Actual concurrent transactions, malformed requests, capacity, quantity arithmetic, stale network packets, durability, identity and authority must be tested in the selected architecture.

## Bounded ordering screen
Enumerated 7! = 5040 orders of two confirmations, revision edit, revocation, death, settlement and retry. Two unique tokens, one offer, one life epoch transition. Intentional mutants disable consent revision validation, ignore revocation, or permit duplicate retry. Results:

| Model | Orders | Orders violating invariant | Orders with a commit |
|---|---:|---:|---:|
| none | 5040 | 0 | 120 |
| stale_confirmation | 5040 | 48 | 168 |
| stale_authority | 5040 | 40 | 160 |
| duplicate_retry | 5040 | 40 | 192 |

The baseline model has a positive commit control and no invariant violation in this bounded domain; all three injected mutants are detected. This is not evidence of actual gameplay safety, networking, trade balance or persistence. No actual crash, concurrency or capacity test performed. Standalone Node replay and independent review pending. Denial caching and token partition here are fixture assumptions only. Exact rules still require accepted authority. No production authorization.
