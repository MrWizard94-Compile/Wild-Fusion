# Matched creative treatment studies — PF-03-A / D-35

**Status:** actual authored draft comparison artifacts; not independently reviewed, not scored or approved. Source briefs [22](../../../docs/22_CREATIVE_DIRECTION_AND_FULL_GAME_SCOPE_v0.1.md), [49](../../../docs/49_CREATIVE_TREATMENTS_AND_QUALITY_BENCHMARKS_v0.1.md), [creative benchmarks](../../creative-benchmarks.v0.1.json), PLAN-CASE-06. Parent `bed258a945edb2271afe5f4cc5a0d6be157290fd`. Candidate preparation only; PLAN-001 prerequisite still open. No production asset or engine runtime claim.

Before generation, bounded common study: exactly A/B/C; same 1600×1000 SVG board, terrace camera/route geometry, ore/shelter/starter smelter and optional landmark positions, 1.75m reference silhouette, same machine dimensions/left input/right output, same night fault shape and label; 10s mono PCM 22050Hz 16-bit sample, equal background RMS target and identical warning cue at 6.25s. One generated source/board/audio per treatment plus deterministic repeat; no iterative mass generation or external spend. These are editable stylized 2D concept illustrations and synthetic sound-design studies, not photorealistic renderings, production meshes, composed full soundtrack or runtime captures. No external art/audio/reference files used; original SVG and procedural audio authored here from project briefs, no third-party samples. Fonts are display fallbacks, not bundled licensed font files. No unsupported exclusivity or legal conclusion.

| Treatment | Editable concept board | Actual audio file | Design direction |
|---|---|---|---|
| A | [SVG](A.svg) | [WAV](A.wav) | Abandoned industrial frontier |
| B | [SVG](B.svg) | [WAV](B.wav) | Fractured expedition |
| C | [SVG](C.svg) | [WAV](C.wav) | Reclaiming wild |

[Editable generation source](author-studies.mjs). Actual execution of source functions generated all six artifacts and repeated byte equality in JavaScript. Audio RIFF headers/sample counts and peak/clipping inspected numerically. Source contains all authored shapes, material colors and oscillator/envelope parameters, no hidden dependencies. Node command from root: `node planning/evidence/creative-treatments-v0.1/author-studies.mjs /tmp/wf-creative-review` then compare files using `git hash-object --no-filters`. Audio checks below are signal checks, not listening or aesthetic review. No independent visual or audio review, no actual renderer/capture, no measured review yield or approved full resource envelope; D-35 hard gates and production feasibility scoring remain open. A/B/C names and corresponding briefs are disclosed here; reviewer can first inspect artifacts without this key where practicable.

| Sample | Duration | Peak dBFS | RMS dBFS | Clipped samples | Git WAV blob |
|---|---:|---:|---:|---:|---|
| A | 10s | -6.52 | -23.57 | 0 | `c0a560ba0549178fbaa63a33589f0b64e07af41b` |
| B | 10s | -8.64 | -23.56 | 0 | `2bfdc9f67525152c45e475ab6aa5ffa40f66bc50` |
| C | 10s | -9.95 | -23.57 | 0 | `8469922a69a09ebcd5704a0f41155bd33634b443` |

Review exactly the existing D-35/PLAN-CASE-06 hard gates: provenance and editable source, two separate reviewers identify path, tool silhouette, input/output and warning, no mandatory narrative/faction, solo/co-op route preserved. Each reviewer must actually see board and hear sample; note ambiguity and disagreement, distinctiveness 30%, gameplay fit 30%, coherence 25%, production feasibility 15%; existing minimum 3/5 each, no score if required evidence missing. Final release target 4/5 remains runtime proof. Actual review capacity and iteration cost not measured; do not select by default. This addresses the prior absence of actual creative sample artifacts, not acceptance of PLAN-003. No new gate or registry; artifacts are unpinned candidates pending adoption.
