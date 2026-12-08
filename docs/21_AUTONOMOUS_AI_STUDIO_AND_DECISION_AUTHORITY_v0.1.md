# Wild Fusion — Autonomous AI Studio and Decision Authority
**Date:** 2026-12-08 | **Status:** Draft production governance extension; no implementation authorized.
**Director requirement:** All production work is AI-executed. Once the complete plan is approved, no routine human direction shall be required.

## Operating contract
The approved plan is the studio's executable authority. AI performs design, programming, assets, animation, audio/music, QA, build engineering, documentation and operational preparation. Roles are work packages, not assumptions about headcount or persistent agents. The director approves the completed plan once, including scope, quality targets, resource limits and decision delegation. Thereafter agents close delegated DDRs and ADRs on evidence without human approval at each milestone. This replaces the repeated-owner-approval model only when adopted in a reconciled charter and final plan. Until then existing authority applies.

Human playtesters are optional external evidence, not production labor. If unavailable, record the limitation; synthetic sessions cannot establish real audience satisfaction. No agent may represent unavailable perception, tooling, test results, purchases, credentials or permissions as available. No paid services or public distribution are authorized here. Approval of a plan does not override account permissions, law, safety, or platform requirements.

## Decision algorithm
1. Read accepted plan, requirement registry, latest decision records and current baseline. Identify the question and affected requirements.
2. Apply an explicit accepted requirement; never reopen it for convenience.
3. If a delegated choice remains, enumerate feasible options and evaluate the specified mandatory gates and scoring rule. Discard gate failures. Use evidence, not preference. For equal scores use lowest lifecycle risk, then lowest cost/rework, then the registered default; if still equal choose the stable lexical option ID.
4. For an unanticipated but reversible low-impact choice, choose the smallest compatible implementation meeting all acceptance criteria; log a local decision and expiry/revisit trigger.
5. For cross-system or irreversible choices, create an ADR/DDR candidate, test alternatives in isolation, have a different review invocation challenge evidence and downstream impacts, then accept if all preauthorized gates pass. Inconclusive results trigger the specified bounded retry/alternate approach.
6. When no compliant option exists, quarantine the package, retain the last verified baseline, continue independent work and log the blocking constraint. Do not weaken scope, delete tests or invent evidence to continue. Only external permissions, actual lack of capability/budget, or irreconcilable hard constraints may require human intervention; consolidate these rather than asking routine design questions.

## Roles and independent review
Virtual producer maintains dependency DAG and readiness; design agent specifies player rules; architect owns candidate interfaces; engineering agents implement; art/audio agents create editable source and game-ready outputs; UX agent specifies every UI state; test agent creates independent normal/adversarial/regression tests; integration agent verifies combined changes; release agent packages and checks evidence. Reviewers must examine the actual diff and reproduce critical checks. Distinct invocations are not statistically independent by default. Never certify self-review as independent.

## Work package contract
Each WP contains ID, baseline SHA, milestone, dependencies, authoritative requirement IDs, inputs, allowed write paths, forbidden changes, outputs and formats, resource ceiling, acceptance commands, required visual/audio/runtime evidence, retry budget, rollback procedure and reviewer role. Lifecycle: proposed → ready → assigned → produced → self-tested → independently reviewed → integrated → verified → accepted, or blocked/rejected/superseded. Acceptance requires artifact hashes, actual test results and integrated commit. A prose completion report is insufficient.

Parallel WPs must have disjoint write sets or explicit integration leases. Read current head at start and before integration, reconcile changes, run affected plus cross-system regression checks, publish accepted commits and record evidence. No force-overwrite, unreviewed dependency changes, secret exposure or dangling PRs; follow the approved branch policy. WPAI Constitution adoption is not assumed under charter §13; reconcile governance before production.

## Context and capability compensation
Canonical context is repository state, not chat history. Generate a bounded task packet with relevant spec sections, interfaces, current decisions, dependency versions and examples. Agents rehydrate from it every invocation. Verify actual tool access (build, GUI, graphics, audio, assets, networking, tests) before assignment. If a capability is absent, route to an equipped agent or use an approved alternate method; do not substitute a description for the requested artifact. Preserve checkpoints, logs, failure traces and source assets. Limit attempts: three per unchanged approach as provisional policy; change method on repeated failures, then mark blocked after two distinct approaches unless a package specifies another evidence-based limit.

## Plan completion gate
Before autonomous production: all required features enumerated; authority reconciled; release scope and budgets established; every open question has a resolution rule/default/test/fallback; all deliverables have IDs and acceptance gates; dependencies form a DAG; agents have tested access to required tools; scope and quality gates cannot be bypassed. External legal, spend and platform authorizations are collected in advance where possible. No claim of guaranteed zero human contact in an inaccessible or changed external environment.
