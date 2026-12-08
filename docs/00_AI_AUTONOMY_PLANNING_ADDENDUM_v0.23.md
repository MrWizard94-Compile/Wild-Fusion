# Wild Fusion — AI-native planning increment v0.23
**Status:** Candidate planning only, corrected evidence.

[82 Starter factory throughput and power v0.2](82_STARTER_FACTORY_THROUGHPUT_AND_POWER_CONTRACT_v0.2.md), [fixture](../planning/starter-throughput-fixture.v0.2.json), [report](../planning/starter-throughput-report.v0.2.json), [replay](../planning/tools/starter-throughput-screen-v0.2.mjs).

36 corrected finite-source cases, 1080 daily traces; 6 on-time passes. Serial vs parallel shared power/worker/stock, actual M6 recipe output with explicit copper and separate generator/smelter coal. Two identical executions and positive control. Original v0.1 run rejected due to incorrect function lookup preventing coal gathering; preserved, not counted. Six THR and six TV proposals; no registry count change or accepted policy. Capital and bare footprint disclosed, not charged. All ten planning gates open; no production approval.

Independent arithmetic bounds: 30/36 violate at least one necessary fuel/time bound; 0 failed cases remain not excluded by bounds. See [bounds](../planning/starter-throughput-bounds.v0.1.json).
