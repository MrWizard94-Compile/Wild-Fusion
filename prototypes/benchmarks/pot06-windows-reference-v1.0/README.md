# Wild Fusion — AP-501-02 Windows reference operating-envelope candidate

**Disposition:** bounded candidate evidence, **not** acceptance of WP-501, D-01/D-37 or G-M5. The Director authorized continuation December 23. Frozen Wild Fusion base 15baba7d014937fa9feb4f853ddc64fbd8a64b07; governing WPAI v7.19.0 6c4995cc6e5c786c3df5f0835832c4bac46f7868, verified byte-exact (26 binding files). Installed loader v7.18 was stale at intake. Historical AP-501-01 and M0–M4 are unchanged.

## Operating envelope, on the actual reference machine

Windows 11 Home, Intel Core i7-9700, 8 logical CPUs, 47.9 GiB visible RAM, NTFS; existing GTX 1660 Ti/driver 621.47 GPU evidence is separate. Exact original wf-perf-bench release CLI (sha256 a3d135893e39e4ed9f293eeb32ffdff5724927a311e9b2ca12bf14fb1ca7e759), Rust 1.97.1, no new dependencies, no paid spend. Both Windows and archived Linux run the same original synthetic factory fixture, not a live multiplayer world. Different hosts / time windows preclude a causal operating-system speed claim.

| Measurement | Historical Linux p95/p99 ms | Windows reference p95/p99 ms |
|---|---:|---:|
| Worst 15-cell matrix reported aggregate | 11.835 / 13.798 | 3.677 / 5.356 |
| Worst 3x600s paced soak | 0.937 / 8.595 | 0.301 / 4.253 |

Matrix: 100, 500, 1,000 machines × idle/active/blocked/topology-change/save-region-spike, each 300 ticks, 15/15 cells below original provisional 16.67 ms p95 / 33.33 ms p99 budgets, 900 critical commits and zero reported drops. Matrix does not independently prove recovery of each commit. Full paired rows are in [consolidated-candidate.json](consolidated-candidate.json).

Soak: exact 60-second warmup, three 600-second runs at 30 Hz, 18,000 ticks per run, 54,000 measured ticks total; 1,000-machine active cohort plus 1 Hz fsync WAL spike and 5-second topology toggle. External process elapsed 1,861.593 seconds.

| Run | Duration s | p95 ms | p99 ms | Max ms | >33.33ms | WAL frames recovered |
|---|---:|---:|---:|---:|---:|---:|
| 1 | 600.000 | 0.301 | 4.253 | 12.685 | 0 | 600 |
| 2 | 600.001 | 0.204 | 4.238 | 13.176 | 0 | 600 |
| 3 | 600.001 | 0.244 | 4.196 | 10.696 | 0 | 600 |

All 1,800 submitted/committed WAL frames recovered against the original revision/count/no-torn-tail oracle; zero dropped transactions. Windows p99 worst-case 4.253 ms leaves 29.077 ms of the provisional 30 Hz budget on this isolated fixture. No threshold change.

Windows external process telemetry: 17 matrix and 925 soak observations, peak observed working sets 9,420,800 B and 21,811,200 B; peak observed private bytes 4,931,584 B and 17,530,880 B respectively. Soak 62 actual process write-transfer samples (maximum observed cumulative 805,423 B); matrix only one early write-transfer sample, insufficient to estimate full I/O. Internal Linux /proc memory/I/O fields in the unchanged harness are unavailable on Windows and must not be interpreted as zero CPU/disk/RAM use. OS-accounted transfer count is not disk throughput, physical bytes or device latency. WAL fixture writes 262,189 B per soak run including snapshot. Heaviest observed Windows matrix workload was 1,000 save-region-spike; data suggest durable write spikes are the first notable measured cost in this bounded workload, not a proven production bottleneck. No simultaneous client/server/render proof.

## Rendering and networking (separate evidence classes)

PA-03 Windows GPU matched two headless offscreen greybox runs, after actual GPU submission completion: see [qualified GPU receipt](../gpu-bench-workstation-v1.1/receipt.v1.1.json). Final 1,000-proxy p95/p99 2.907/3.429 ms at 1920×1080, disabled shadows and antialiasing. This **is not** high-fidelity GPU-only timing, full game FPS, VRAM tier proof or equivalent Godot/Unreal GPU comparison; full D-33 and D-41 selections remain open.

Historic Linux actual clients at 100ms RTT/5ms jitter/0% loss: Lightyear 2/4-client p95 126/122 ms, native Godot ENet 131/131 ms. The 2/4 client PIDs are real; 16/32 synthetic sweeps are not. Earlier M2 stress observations do not constitute fresh Windows or integrated M5 qualification. Reject production population, throughput, low/mid/high tiers, >1,000 machines and final quality-budget claims without comparable measured evidence. No new player cap.

## D-37: measured observer comparison, not gameplay integration

[Matched observer evidence](../d37-matched-observer-v1.0/README.md), pinned actual CMSP c60bb2d483738840587ca0fba80877f580516742, clean checkout and four source/license hashes independently inspected. Native standalone p95 0.1416 ms, isolated CMSP component 0.2388 ms, composed CMSP host observer 0.3436 ms. Each of three candidate probes has 180/180 requests matching independent oracle; 540 total with 450 negative refusals. CPU/IPC wall interval with same read-only authority-journal input. No full game integration or mandatory gameplay parity. No production selection, grade, total integration cost or efficacy claims. Default remains standalone unless actual reuse wins under the frozen D-37 contract; isolated tooling may be evaluated in a later matched gameplay slice. No CMSP source vendored; pinned MIT notice and separate production rights/security review remain applicable.

## Commands, evidence, and provenance

- [Matrix report](matrix/report.json), sha256 0c52e5e26ffab54c89c2a3f9f3fd96012a3cfce1da8ad3a4b829c01298c2e77f; [process telemetry](matrix/external-telemetry.json).
- [Soak report](soak/report.json), sha256 8380ec4c4676671c678d6b4e56dc91b026c32398ffa8136db3a49635a7132e00; [process telemetry](soak/external-telemetry.json); [done sentinel](soak/done.txt).
- [Initial failed build](build/initial-build-failure.json) and actual retry output [test](build/perf-test.log), [build](build/perf-build.log). Initial pinned syn archive verified; absent source file restored exactly, successful release test and build. No historical code changes. One original test exercises matrix, placement and mini soak. Exact captured raw report and telemetry bytes are retained; only local root paths in logs and text line endings normalized, with raw and published hashes. Scoped .gitattributes retains the actual two CRLF telemetry captures.
- Reproduce with PowerShell 7 on Windows from this frozen source, locked dependency cache and a new isolated absolute output directory:

~~~powershell
cargo test --release --offline --locked --manifest-path prototypes/benchmarks/wf-perf-bench/Cargo.toml -j 2
cargo build --release --offline --locked --manifest-path prototypes/benchmarks/wf-perf-bench/Cargo.toml -j 2
& ./prototypes/benchmarks/run-windows-pot06-reference.ps1 -Mode Matrix -Binary "<absolute target>/release/wf-perf-bench.exe" -OutputRoot "<new matrix directory>"
& ./prototypes/benchmarks/run-windows-pot06-reference.ps1 -Mode Soak -Binary "<absolute target>/release/wf-perf-bench.exe" -OutputRoot "<new soak directory>"
node prototypes/benchmarks/verify-pot06-windows-reference.mjs
node prototypes/benchmarks/verify-d37-matched-receipt.mjs
~~~

The read-only consolidated verifier rejects 13 mutations, invokes the existing qualified GPU and D-37 receipt verifiers, checks both Windows and historical Linux matrices/soaks, both real-client tiers, expected binary SHA and input digests. Exact archived input hashes and recomputed values are included. The verifier targets this specific evidence set, not a generic future receipt schema.

## Finite next action

The candidate supports bounded operating-envelope consolidation and reduces the Windows risk. Do not mark WP-501/G-M5 accepted solely from a nominally green planning CI, isolated numeric performance or the read-only CMSP experiment. Independent review of final candidate and remaining hard gates are required. The next implementation target is the real visible two-player factory loop across a region seam: construction and production on a shared clock/resource ledger, power cut and positive restoration, save/restart without dupes, visible and audible authoritative feedback. Qualify comparable D-01/D-33/D-41 choices and M5 gate alongside that gameplay evidence; no unsupported engine choice or deferred user-visible quality disguised as completion.
