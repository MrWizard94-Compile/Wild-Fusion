# D-37/AP-501-02-A: matched CMSP observer slice (candidate evidence only)

## Contract and scope

Frozen D-37 contract hash 5c87395b1acb5dbdd9481ddf2164487a50d13e4323b33a0b673b604d3841dd87 (planning/adopted-decision-contracts.v1.0.json); AP-501-02-A measured pair comparison. Baselines: Wild Fusion 15baba7d014937fa9feb4f853ddc64fbd8a64b07; actual CMSP c60bb2d483738840587ca0fba80877f580516742 (clean detached checkout). No D-37 selection; identical mandatory gameplay/verification gates and rights review remain open. Default remains standalone unless reuse measurably wins at the actual production boundary. CMSP pin's license is MIT, Copyright (c) 2026 MrWizard94-Compile; retain that notice if copying/substantially distributing its source. The experiment imports the external checkout and vendors none.

The matching slice is **read-only numbered authority-journal observation**. Source is prior independently-reviewed AP-202-02 deny-replay-ledger.v1.0.json (8 journal entries, initial 10 stock, accepted 7, remaining 3, conservation verified, journal chain verified in historical source). Three fields projected from each actual journal row: post-revision, accepted flag, durable-commit flag. Stock only initial/final, not fabricated per-row; 26 packed events. Oracle derives each row's previous value directly from source typed rows. No gameplay state mutation or new authority is inferred. Induced reverse-order delivery and five negative variants are explicitly constructed transport tests. Every route uses same ASCII hex triplet request, same expected output line, same parent subprocess IPC and response timing.

- STANDALONE: independent Rust observer executable, no CMSP/Node runtime in worker; no crates or paid dependencies. The measuring harness is Node for all arms.
- ISOLATED: persistent subprocess invoking actual CMSP replayOrdered from pinned event-replay.ts; component reuse only.
- FULL_HOST_OBSERVER_PROBE: actual CMSP compose + callService with registered observer provider and trusted in-process host policy inside that Node subprocess. This is supporting evidence, **not FULL game integration**. FULL remains unexecuted/unqualified because rendering/network/gameplay authority and mandatory M5 gate parity are not integrated. Trusted CMSP module policy is not proof of a security sandbox. A separate production security/rights review is required.

## Executed result (Windows; pinned sources)

Node v25.6.0 and rustc 1.97.1. Positive smoke: 1 cold + 1 warmup + 6 measured calls per route. Measured: 3 counterbalanced trial orders, each route 1 cold + 18 warmup + 60 measured requests per trial; 540 measured total, all oracle matched, 450 negative refusals. 30 positive measurements per mode. Parent timing includes equivalent line serialization/IPC and worker response; it is **not simulation tick, CPU-only function cost, throughput, renderer, or final-game FPS**. Cold first request includes process startup/import/host composition.

| bounded route | positive p50 ms | positive p95 ms | positive max ms | all request p95 ms |
|---|---:|---:|---:|---:|
| Native standalone process | 0.0717 | 0.1416 | 0.2685 | 0.1088 |
| CMSP isolated component | 0.1405 | 0.2388 | 0.2526 | 0.2388 |
| CMSP composed host observer | 0.1666 | 0.3436 | 0.3538 | 0.3434 |

Cold first ms per three measured trials: standalone 53.83 / 25.83 / 25.95; isolated 113.83 / 111.54 / 109.30; host probe 186.84 / 182.26 / 180.90. No score, tier extrapolation, change-hours estimate, or production selection. Actual measured bounded cost is additional observer startup/IPC latency, not whole architecture overhead; no standard deviation or causal performance claim from 30 samples. Total production integration/rework cost and ongoing resource budget not measured.

The first local clone approach failed because the neighboring CMSP folder was not a Git repository; pinned remote clone succeeded. Initial normalization produced a literal backslash-n at script EOF; syntax checks caught it, corrected before any timed run. Both smoke and measured receipts retained; no trial discarded. Source and evidence hashes bound in receipts.

## Reproduction

In a detached checkout at the exact Wild Fusion baseline, copy the three source files from this artifact set into prototypes/benchmarks. With the external CMSP checkout at the exact pin and clean, create a new output path and new native executable path:

    node prototypes/benchmarks/run-d37-matched.mjs <CMSP-root> <new-receipt.json> <new-native.exe> [--smoke]

Runner refuses wrong baseline, wrong CMSP pin or dirty CMSP checkout, existing outputs, worker oracle mismatch, or subprocess error. It writes all observations and errors to the specified receipt. Compiles standalone via rustc --edition=2021 -D warnings -O. Receipt verifier:

    node prototypes/benchmarks/verify-d37-matched-receipt.mjs

Verifier checks both stored receipts, exact source hashes, independent typed-ledger-derived oracle, all sample parity and recomputed percentiles. No fresh hardware timing replay is attributed to this static verification. For D-37 decision acceptance, implement matched actual production slice across legitimate candidates (or record unsupported FULL), prove mandatory gameplay and verification gates equally, measure change/rebuild/repair and resource costs, complete licensing/security review, obtain independent review under approved role procedure.
