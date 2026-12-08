# Wild Fusion — Planning compiler and work package registry
**Status:** Proposed, 2026-12-08. Planning itself is the experiment.

## Design objective
After the plan is complete, a newly initialized AI must be able to derive its next task, retrieve authoritative context, produce outputs, check them, resolve delegated decisions, and hand off without asking the director. A static prose library is insufficient. Maintain a machine-readable registry alongside canonical Markdown; future schema/tooling choice is itself delegated and validated.

## Registry model
- REQUIREMENT: id, source document/section, normative statement, authority, milestone, scope, dependency IDs, verification IDs, acceptance rule, status.
- DECISION: id, question, options, hard gates, measurement recipe, scoring weights, tie-break/default, fallback, delegation class, dependencies, evidence IDs, status, supersedes.
- FEATURE: id, player purpose, rules/state transitions, input/output contracts, UI states, failure/recovery, permissions, save/network semantics, content IDs, requirements, WP IDs.
- ASSET: id, family, source/export format, brief, style revision, budget, rights, evidence and dependent features.
- WP: id, baseline, dependencies, write set, inputs/outputs, constraints, expected commands, thresholds, resource limit, retries, rollback, reviewer.
- EVIDENCE: id, producer/reviewer, commit, artifact hashes, raw logs, environment, observation, pass/fail/inconclusive.
- GATE: id, dependencies, mandatory requirements/tests, decision rules, evidence freshness, blocking severity, outcome.
- RESOURCE: tool capability, access state, quota/compute/storage, measured yield, fallback and preauthorized limits.

Use stable IDs and versioned schemas; generated views cannot overwrite canonical accepted decisions. Verify no orphan references, cycles in task/gate DAG, duplicated IDs, contradictory accepted rules, missing tests, unclassified release features, unresolved external dependencies, missing rights or placeholders. Distinguish semantic content cycles from task dependencies; production loops can be valid but positive output without input is not. Machine-readable validation is required before plan freeze, not claimed implemented here.

## Planning dependency sequence
| WP | Output | Prerequisite |
|---|---|---|
| PLAN-001 | Reconciled charter, authority hierarchy and AI autonomy contract | Director premise |
| PLAN-002 | Complete requirement inventory from documents 00–25, conflict ledger | 001 |
| PLAN-003 | Creative variants, style targets, full release feature scope | 001 |
| PLAN-004 | Full player progression and content ledger, explicit inclusions/exclusions | 002,003 |
| PLAN-005 | All decision gates and objective defaults for D-01–D-34 and new decisions | 002,004 |
| PLAN-006 | Tool/capability matrix, asset factory briefs and cost envelope | 003,004 |
| PLAN-007 | Quality rubrics, acceptance test catalog and evidence schemas | 004,005,006 |
| PLAN-008 | Complete executable package DAG M0 through 1.0 and support | 005,006,007 |
| PLAN-009 | Independent dry-run on representative task packets; defect audit | 008 |
| PLAN-010 | Single consolidated approval/freeze; record delegated authority | 009 |

Planning dry-run: give fresh agent only repository and WP ID; require it to recover context, identify dependencies, resolve a mock ambiguity, reject invalid evidence, simulate an integration conflict, and identify next ready WP without a chat history. Repeat for design, code, asset, QA and release packages. Test intentionally missing tool, inconsistent spec, failed performance gate and blocked external authorization. Fail if routine questions require director intervention. Do not write game code in this planning pass.

## Capacity and commercial prerequisites
Measure accepted outputs per generation/review cycle, cost, tool availability and rework before estimating delivery. Plan for infrastructure/hosting/storage, service terms, original asset rights, distribution, privacy, moderation, support and shutdown/archival. Compare local/self-hosted vs managed hosting, free vs paid distribution, Early Access vs direct 1.0; final choices require preauthorized ceilings and objective selection rules. No actual expenditure or legal assent authorized. Plan must state what is impossible with current access and what fallback is acceptable.

## Completion status
This document defines the path toward autonomous execution, not completion of the registry or authorization to build. The current planning baseline lacks exact final content counts, accepted quality thresholds, fully enumerated packages, evaluated tools and delegated decision rules. Close these before declaring plan complete. No false claim that a plan can eliminate every future uncertainty; it must prescribe handling for uncertainty.
