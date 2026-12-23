# Wild Fusion runtime regression (M5 candidate)

The planning workflow verifies frozen planning contracts. This separate workflow
builds and executes the existing Rust domain implementation on Windows and
Linux, with Rust 1.97.1, the checked-in lockfiles, a fresh temporary target
directory and compiler warnings treated as errors. It is a forward-only
regression gate, not a replacement for the existing M0-M4 acceptance evidence.

Run from the repository root:

```
rustup toolchain install 1.97.1 --profile minimal
python prototypes/test-harness/runtime-regression.py
node prototypes/benchmarks/verify-pot06-windows-reference.mjs
```

The first command in the harness builds/tests eleven locked manifests. It then
runs the actual hardened CLI and compares the coupled seven-crate chain,
authority, dormant policy and terrain reports to the archived M4 reference.
Three separate child processes are terminated only after emitting their
durable crash-boundary marker; two fresh recoveries must match the historical
state and data-conservation oracle, with no replay on the second recovery.
Windows uses native process termination; Linux uses SIGKILL. Both preserve
the same semantic expectations, without falsely describing Windows as POSIX.

The workflow runs on every main/staging push, checks that tracked sources do
not change, and verifies the existing M5 receipts. A failure is actionable;
an archived receipt or a skipped runtime check is not a replacement.

This is bounded domain runtime evidence. The engine client/server clean-build,
live render, real multiplayer through the same integrated world, final
architecture selections, content/interaction and G-M5 acceptance are separate
gates. Nothing here changes the frozen planning baseline or accepts D-01.
