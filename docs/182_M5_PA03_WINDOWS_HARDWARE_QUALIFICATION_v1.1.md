# Wild Fusion â€” PA-03 Windows hardware qualification (v1.1)

**Status:** hardware measurement obtained; AP-501-02 consolidation and all M5 decision selections remain separate. Director authorized this hardware run on Dec 22, 2026. Baseline: ccc8aa2a70c75b3380b8f7983e950a5b71dcac37. Frozen WPAI law: v7.19.0, 6c4995cc6e5c786c3df5f0835832c4bac46f7868 (26 binding files verified); installed v7.18 loader was stale. Historical project planning pin and M0â€“M4 records remain immutable.

## Actual results

Windows 11 Home, Core i7-9700, 47.9 GiB RAM, **NVIDIA GeForce GTX 1660 Ti**, Vulkan NVIDIA driver 621.47, Bevy 0.20.1, 1920 Ã— 1080 offscreen. Each scene had 15 warmup frames and 60 measured frames with actual GPU queue completion.

| Scene | p50 ms | p95 ms | p99/max ms |
|---|---:|---:|---:|
| Wilderness terrace | 2.712 | 3.157 | 3.464 |
| Factory 100 | 2.566 | 2.892 | 3.217 |
| Factory 500 | 2.620 | 3.042 | 3.458 |
| Factory 1000 | 2.677 | 2.907 | 3.429 |

[Receipt and 240 raw samples](../prototypes/benchmarks/gpu-bench-workstation-v1.1/receipt.v1.1.json), digest ac20a707e676025b8532e8f28bef0c0be7e6187845c2012151b8e1583b9a7edc.
Captures: [terrace](../prototypes/benchmarks/gpu-bench-workstation-v1.1/wilderness_terrace.png), [100](../prototypes/benchmarks/gpu-bench-workstation-v1.1/dense_factory_100.png), [500](../prototypes/benchmarks/gpu-bench-workstation-v1.1/dense_factory_500.png), [1000](../prototypes/benchmarks/gpu-bench-workstation-v1.1/dense_factory_1000.png). Actual captures inspected: visible greybox assets and progressively denser proxy grids. Large grids extend beyond camera bounds, not all proxies are necessarily visible.

**Measurement boundary:** serial whole-frame wall-clock interval, including completion of the preceding GPU queue submission, not accelerator-only timestamp or final-game FPS. Offscreen prototype proxy workload; shadow maps, anti-aliasing and tonemapping disabled; no live network/gameplay simulation; no final renderer quality or sustained VRAM claim. Do not reinterpret these numbers as final frame budget, high-fidelity performance, or complete engine comparison.

## Qualification changes and reproducibility

The original AP-501-01 v1.0 source, evidence, gate and all 21 input hashes remain unchanged. The qualified version has a separate source directory, locked package identity, binary, runner and receipt; keeping both is intentional because the historical verifier rehashes original files. Exact discrete adapter is required, all three GLB assets and dependencies must load, warmup precedes nonblank preflight, submission completion is bounded via RenderDevice.poll, pipelined rendering is disabled, every final screenshot is validated, and raw samples are retained. Distinct executable identity prevents prior executable reuse in shared target caches.

Run on the actual Windows workstation from a clean isolated checkout; use a fresh output directory/checkout for a new trial, never overwrite the archived receipt:
~~~powershell
$env:CARGO_HOME = "<isolated-cargo-cache>"
$env:CARGO_TARGET_DIR = "<absolute-isolated-target>"
cargo fetch --locked --manifest-path prototypes/benchmarks/wf-gpu-bench-qualified/Cargo.toml
node prototypes/benchmarks/run-workstation-gpu-bench-qualified.mjs
cargo test --release --offline --locked --manifest-path prototypes/benchmarks/wf-gpu-bench-qualified/Cargo.toml -j 4
node prototypes/benchmarks/verify-workstation-gpu-receipt.mjs
~~~

## Validation and negative evidence

- Actual corrected release build and four hardware scenes exited zero without owned errors or warnings. One Rust test, six adapter assertions; actual invalid parameter refused exit 2 and nonexistent asset refused exit 3. The read-only receipt verifier independently recomputes hashes, scene coverage, PNG dimensions, raw percentile arithmetic, and six tamper controls.
- Initial attempt reused the original binary after Cargo considered the identical package identity fresh. It identified the hardware but failed screenshot capture (exit 6, runner exit 1); a dithering warning was also observed. Distinct binary/package identity, disabled ineffective dithering and successful fresh qualified build address the root causes. Initial failure and both successful runs retained, not cherry-picked. One trailing LF was normalized for the Git whitespace gate; rerun bound the exact final runner SHA. The first successful 1,000-proxy p95/p99 was 3.191/3.327 ms; repeat was 2.907/3.429 ms. All four capture SHA-256 values matched across the two successful trials. See [comparison](../prototypes/benchmarks/gpu-bench-workstation-v1.1/verification/repeat-comparison.json) and [first successful receipt](../prototypes/benchmarks/gpu-bench-workstation-v1.1/verification/first-qualified-run/receipt.v1.1.json).
- The original AP-501-01 verifier was attempted on Windows and refused at its hardcoded Linux tool environment (cargo_tree_failed:undefined); no test edited or disabled. All 21 historic input hashes match; the existing Linux evidence remains historical. This is not a fresh Windows requalification of the CPU/network benchmark.
- [Validation checks](../prototypes/benchmarks/gpu-bench-workstation-v1.1/verification/checks.json) and [log provenance](../prototypes/benchmarks/gpu-bench-workstation-v1.1/verification/log-provenance.json) retain attempts with private temporary root redacted, raw digests retained. No API or external spend.

## Disposition

This provides actual bounded PA-03 hardware evidence for AP-501-02 consolidation. Keep D-01/D-33/D-41 and the eight other M5+ selections unselected until their governing gates; D-37 remains only a CMSP compatibility probe, not a matched performance comparison. The next step is consolidation plus a visible interactive vertical slice. No planning freeze, historical receipt or existing checkout was modified.
