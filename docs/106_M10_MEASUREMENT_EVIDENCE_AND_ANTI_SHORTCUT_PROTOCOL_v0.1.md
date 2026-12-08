# Wild Fusion — M10 measurement evidence and anti-shortcut protocol
**Status:** Candidate measurement protocol and executed synthetic screen only. [Report](../planning/m10-evidence-evaluator-screen.v0.1.json) · [Replay](../planning/tools/m10-evidence-evaluator-screen.mjs). Sources 24, 41, T-SERVER-PERF/T-SOAK/T-CLIENT-PERF/T-NETWORK, D-15/D-41.

## Evidence contract before assigning optimization
A measurement record binds build/commit/content hashes, OS/driver/hardware and available RAM/VRAM, preset/resolution, workload and scene seed, actual logical and rendered machine counts, active/idle/dormant mix, actual clients and synthetic clients separately, scenario script and instrument/version, exact warmup/window, raw sample locations and hashes, missing sample counts, observed metrics and thresholds, crash/integrity counters, reviewer and defects. Record start/end elapsed time and tick ordinal, process generation, reason for restart, actual queue depth and drain behavior. Record memory by process generation and workload phase; aggregate peak plus per-epoch steady-state comparisons. Missing, corrupted, stale or uninstrumented mandatory evidence is inconclusive, not zero or pass. Threshold changes require accepted decision, new comparison baseline and impact review. No invented hardware or headroom.

| Area | Existing candidate target and required evidence |
|---|---|
| Server cadence | 30Hz; 100/500/1000 logical machines; 2–4 actual clients plus synthetic sweep; 3×600s after 60s warmup; p95 ≤16.67ms, p99 ≤33.33ms; zero dropped authoritative transactions. Report each run and worst run, never pooled acceptance. |
| Client scene | T-CLIENT-PERF at M5/M9 and affected regressions: actual 1080p agreed preset, 3×600s after 60s warmup; p95 ≤16.7ms, p99 ≤33.3ms; RAM/VRAM within 80% measured available budget; real scenes and device. |
| Soak | 24h candidate with minute telemetry, rotating scenarios, real reconnect and repeated save/restart; zero crash/data defect, ≤10% growth after steady-state warmup, no unbounded queue. Define accepted warmup and workload-matched comparison; restart must not conceal leak. |
| Network | Prior T-NETWORK actual 2–4 clients, 100ms baseline and 150ms/1% loss stress, current authoritative receipts; candidate p95 acknowledgement ≤350ms baseline; rerun where affected. |
| Storage / startup | Actual install/update/restore on each declared OS; record cold/warm startup, join, save/checkpoint, restore times and disk requirements; no selected timing or storage threshold beyond accepted contract. |
| Quality | QSC-01–07 actual scene and UI captures, audio mix/captions and reduced effects where applicable; no performance win purchased by weakening accepted content, readability, accessibility or simulation. |

Proposed percentile screen uses nearest-rank, integer microseconds, no rounding to pass. A known failure remains fail even with missing unrelated evidence; otherwise missing mandatory evidence is inconclusive. Distinguish synthetic fixture pass from measured gate pass; independent invocation must reproduce critical actual runs. D-15 capacity may use only measured passing workloads and accepted headroom; no extrapolation. D-41 cannot claim an untested tier. Correctness, privacy, content and quality gates remain conjunctive.

## Optimization procedure
Pin last accepted baseline and scenario before changing anything; profile actual subsystem and identify bottleneck; define hypothesis and lease; make bounded change; measure identical workload and all affected correctness/scene regressions; compare raw distributions, peak memory, queue/drain, responsiveness and captures. Reject if any mandatory gate regresses or evidence stale. Quarantine rejected artifacts, preserve failure trace and restore accepted baseline. No silent reduction of tick frequency, population, LOD quality floor, supported feature or mandatory tests. Escalate repeated unsuccessful approaches under existing retry limits.

## Executed synthetic evaluator screen
15 performance fixtures and 8 soak fixtures; 23 expected verdicts matched. Combined crash and incomplete-trace negative case retains the known crash failure instead of downgrading it to inconclusive. Synthetic 3-run fixtures use generated integer samples, not wall-clock measurements. One bad p99 can disappear when three runs are pooled; deliberately inject wrong evaluator policies and verify a false pass is observable.

| Injected bad evaluator policy | Incorrectly passing fixtures |
|---|---:|
| pool_runs | 2 |
| ignore_identity | 1 |
| synthetic_as_real | 1 |
| ignore_integrity | 2 |
| ignore_missing | 8 |

Five bad evaluator policies detected by fixture counterexamples. Soak fixtures cover restart-masked growth, missing minute, unexplained restart, unbounded queue flag, absent queue analysis, data defect and no settled epoch. Queue flag and endpoint comparison are fixture simplifications, not a proven leak/queue detector. Actual tick sampling, instrumentation, hardware, 24h execution, concurrency, storage and independent reproduction remain pending. No new mandatory case or accepted threshold created. No production authorization.
