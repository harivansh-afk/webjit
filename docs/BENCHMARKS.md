# Benchmarks

Current function wiring uses the five shipped MCP tools, identical task prompts
and guidance for cold/warm runs, and fresh browser state for both tools. Learned
webjit functions and agent-browser flows live in each arm's retained data root;
`AGENT_BROWSER_FLOWS_DIR` preserves flows independently of the fresh HOME/profile.
No task-specific program or answer is supplied by the harness. The tables below
are historical runtime measurements; current wiring acceptance is recorded with
its frozen binary and transcript manifests.


These are measurements of the Rust runtime with host-authored Python programs. Retired figures from the earlier runtime are not evidence for this version. No historical screenshot-agent timing or accuracy claim is carried forward.

## Method

Each attempt runs real headless Claude Code through `claude -p`, rather than a model SDK or a synthetic agent loop. Both arms receive the same task prompt and recorded model. The earlier runs record `claude-opus-5-5`; the Reliability cohort below uses Sonnet. Manifests and transcripts identify the actual model, binary, guidance and versions. The exact protocol and metric definitions are in [bench/README.md](../bench/README.md); the harness and judge are [measure.py](../bench/measure.py) and [judge.py](../bench/judge.py).

Headless browser arms use isolated per-task profiles and local storage. A warm webjit attempt retains its own learned function/atlas state but gets a fresh browser profile; agent-browser gets another fresh attempt. The real-Chrome arms attach to separate harness-owned headed Chromium profiles, running under a private display when needed. Their profiles persist within each arm across tasks; they are initially clean profiles, not the user's authenticated daily Chrome. Claude Code remains headless even when Chrome is headed. Parallel workers and profile history can affect timing.

The smoke suite uses substring checks on final answers. Those checks do not prove task completion, factual correctness or that an action happened. Online-Mind2Web uses a strict Opus text-evidence judge: it checks every task requirement against recorded tool inputs/results and the final answer. Submitted code and plausible claims are not evidence of execution. Screenshots are omitted, so this is not the official visual WebJudge protocol. Missing, errored or invalidated judgments are pending, never passes. No recorded attempt is excluded for CAPTCHA, blocked access, impossible tasks, execution errors or poor answers. Selected development cohorts remain labelled as selected cohorts. The OMW split is named Easy; descriptions of hard sites here refer to live-site difficulty, not a different dataset split.

Wall time includes Claude/browser startup through Claude process exit and excludes harness preparation, cleanup and judging. Turns are Claude's `num_turns`, not tool calls. Tokens sum input, output, cache-read and cache-creation input tokens. Cost is Claude's estimate, not an invoice. Each median includes failures with available metrics; unavailable metrics are omitted. Costs and timing are not causal ablations across runtime revisions, task sets or host load.

## Reliability

The [ten-task cohort](../bench/reliability-tasks.json) replaces full OMW runs
for a bounded release regression gate. Five tasks extend existing smoke questions;
five add new questions on census-visited sites. Eight hosts cover Wikipedia
search, PyPI release history, MDN cross-reference navigation, GitHub tags,
archived HN comments, versioned Rust docs, book pagination/categories and quote
filtering. Every selected [census record](../bench/results/census/sites.jsonl)
loaded normally; [cohort provenance](../bench/results/2026-11-07-reliability-v1/task-evidence.md)
links the fixed answer sources. Three tasks share Books to Scrape, so this is
a selected public-site regression suite rather than an estimate across the web.

[reliability.py](../bench/reliability.py) reuses `measure.run_one`, arm guidance,
model selection, isolation and case-insensitive all-substring judging. Both
headless arms receive identical prompts. Each task requires at least two page
transitions or a filter; the checker validates the final answer and runner
status, not that every transition occurred. Pinned releases and archived or
static content avoid changing-count expectations. There is no model judge.
Failures, challenges and timeouts stay in the denominator. This can detect
regressions in the selected tasks; a substring pass alone cannot prove general
reliability or factual correctness.

The cold matrix is ten tasks × five independent repeats × two arms: 100 real
Claude Code processes, `--model sonnet`, `--phase cold`, `--parallel 2`. The
recorded model is `claude-sonnet-5-5`. Every repeat wipes learned storage and
uses fresh HOME/config/state/runtime and a fresh headless Chromium profile.
Port 19222 is never selected. The executable is built from this branch and
frozen per label; manifests retain binary/source hashes, guidance and versions.
Cold refers to local browser/webjit state, not provider prompt caches. Timing
is measured with two contending workers and the inherited 600-second timeout.

Commands and resume rules are in [bench/README.md](../bench/README.md#reliability-release-gate).
For the cold matrix, `run` and `report` return nonzero for fewer than 50 successful webjit
attempts, any planned webjit failure or any missing comparison row. Resume
skips terminal failures; a new label starts a new sample. Per-task medians
include failures with measurements. Nearest-rank p90 of five runs is the
maximum. Displayed wall times round to one decimal and token medians to whole
tokens; ratios use the unrounded medians. Tokens sum input, output and both
cache categories. Summary ratios
are pooled median webjit / pooled median agent-browser; values below 1 favor
webjit. Rows also retain turns, costs and deopts from tool-result observations.

Source: [cold result file](../bench/results/2026-11-07-reliability-v1.jsonl).
Model: sonnet; repeats: 5; parallel: 2; mode: run.

| Task | webjit pass | Wall median / p90 s | Tokens median | agent-browser pass | Wall median / p90 s | Tokens median |
|---|---:|---:|---:|---:|---:|---:|
| wiki-search | 4/5 | 327.4 / 600.4 | 27,705 | 3/5 | 13.8 / 18.8 | 28,762 |
| pypi-history | 4/5 | 12.2 / 14.0 | 14,788 | 5/5 | 21.2 / 37.2 | 58,916 |
| mdn-methods | 5/5 | 300.3 / 512.3 | 29,928 | 5/5 | 8.5 / 9.6 | 20,663 |
| books-next | 5/5 | 11.3 / 13.2 | 13,501 | 5/5 | 13.5 / 14.9 | 42,120 |
| books-travel | 5/5 | 9.9 / 12.5 | 13,696 | 5/5 | 9.4 / 13.3 | 25,899 |
| github-tag | 2/5 | 600.2 / 600.2 | 31,394 | 5/5 | 16.1 / 18.6 | 28,591 |
| hn-comment | 5/5 | 14.6 / 73.8 | 14,088 | 5/5 | 12.1 / 13.6 | 21,009 |
| docs-buffer | 5/5 | 12.2 / 13.3 | 9,984 | 5/5 | 15.7 / 17.9 | 36,583 |
| quotes-author | 5/5 | 8.7 / 10.2 | 8,850 | 5/5 | 8.6 / 9.4 | 20,344 |
| books-poetry | 5/5 | 10.0 / 17.2 | 14,072 | 5/5 | 10.3 / 13.8 | 27,843 |

webjit all-pass tasks 7/10; overall pass 45/50; agent-browser 48/50; wall ratio 0.98; token ratio 0.51 (webjit / agent-browser).
Gate: FAIL; missing runs: 0; execution errors: 4; backfill errors: 0; deopts: 39 (unavailable: 4).
Medians include failures; unavailable metrics omitted. p90 is nearest rank. Summary ratios divide pooled medians; missing repeats fail the gate.

The release gate fails: Wikipedia 4/5, PyPI 4/5 and GitHub 2/5 prevent
50/50. Four attempts exceeded the 600-second deadline and lack complete
CLI tool traces and usage; the PyPI answer failure reported a Fastly client
challenge. Agent-browser failed two Wikipedia attempts after permission
denials. The passing GitHub repeat still records `pending_render` and
readiness-budget deopts. These observations do not identify the exact hanging
step in the timeout runs. Reported model cost is $2.294 across the 96
attempts with usage, excluding the 4 unpriced timeouts.

Deopts were recounted offline from saved MCP tool results, including the
plain-text `DEOPT` form. [Recount provenance](../bench/results/2026-11-07-reliability-v1/deopts-recount.json)
retains hashes, the extractor and an exact original-row backup. Scores,
timings, tokens, costs and task definitions were unchanged. The executed
harness snapshot remains beside each manifest.

The preparation comparison selects the six tasks marked for platform/API data.
For each webjit task, independent empty storage receives root-only preparation;
the browser is then stopped and the task runs once with learned data retained
and a fresh browser profile and agent state. This is **cold-after-backfill**,
not a second execution of the task. Agent-browser runs once from empty cold
storage. The frozen binary has no `backfill` command, so this measurement uses
the requested **emulation: `webjit look <root>`**. Preparation stdout/stderr,
wall time and learned-file inventories are saved beside the transcripts.
No claim is made that this equals the unmerged backfill implementation.

This comparison uses one worker alongside the cold matrix's sole remaining
GitHub worker, after all nine other cold tasks completed. Total concurrency
stays at two active browsers. The [overlap record](../bench/results/2026-11-07-reliability-backfill-v1/schedule.json)
records that scheduling choice. Backfill rows therefore record `parallel: 1`;
the cold matrix records `parallel: 2`. This overlap and differing worker limits
are additional reasons to treat cold/prepared wall changes as descriptive.

Preparation time is excluded from task wall, so the table measures first-task
cost after preparation, not total installation cost. Each cell has only one
attempt. Ratios compare prepared webjit with cold agent-browser; comparing
them with the cold cohort is descriptive, not a causal estimate of backfill
benefit. Provider caches, host load and agent choices can also change results.

Source: [prepared result file](../bench/results/2026-11-07-reliability-backfill-v1.jsonl).
Model: sonnet; repeats: 1; parallel: 1; mode: backfill.
Preparation: emulated: webjit look <root> (backfill command unavailable). Preparation time is excluded; no task was run before measurement.

| Task | webjit pass | Tokens | Wall s | agent-browser pass | Tokens | Wall s | Token ratio | Wall ratio |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| wiki-search | 0/1 | — | 600.7 | 1/1 | 36,545 | 21.0 | — | 28.57 |
| pypi-history | 1/1 | 13,740 | 15.4 | 1/1 | 34,936 | 14.3 | 0.39 | 1.08 |
| mdn-methods | 1/1 | 22,627 | 365.5 | 1/1 | 20,944 | 10.0 | 1.08 | 36.56 |
| github-tag | 1/1 | 33,887 | 488.9 | 1/1 | 28,693 | 24.3 | 1.18 | 20.16 |
| hn-comment | 1/1 | 14,305 | 11.0 | 1/1 | 21,086 | 10.9 | 0.68 | 1.01 |
| docs-buffer | 1/1 | 12,580 | 8.1 | 1/1 | 28,548 | 15.8 | 0.44 | 0.51 |

webjit all-pass tasks 5/6; overall pass 5/6; agent-browser 6/6; wall ratio 12.67; token ratio 0.50 (webjit / agent-browser).
Gate: FAIL; missing runs: 0; execution errors: 1; backfill errors: 0; deopts: 8 (unavailable: 1).
Medians include failures; unavailable metrics omitted. p90 is nearest rank. Summary ratios divide pooled medians; missing repeats fail the gate.

All six root preparations completed successfully and produced SDK/atlas files.
Their wall time totals 178.9 seconds, excluded from task wall. The prepared
Wikipedia task timed out despite successful preparation; its CLI usage and
complete tool trace are unavailable. The reported model cost is $0.262
across the 11 attempts with usage, excluding that timeout. The native backfill
command remains unmeasured.

On the same six tasks, prepared webjit / cold webjit pooled-median ratios are
1.32 for wall and 0.69 for tokens (6 prepared versus 30 cold attempts).
This is a descriptive comparison of the [cold](../bench/results/2026-11-07-reliability-v1.jsonl)
and [prepared](../bench/results/2026-11-07-reliability-backfill-v1.jsonl) files,
with missing usage omitted; it does not establish a causal backfill improvement.

## Available headline evidence

The cold smoke result and the agent-browser loop subset are different samples; there is no paired full-smoke baseline in the supplied files. Source: [writes-fix report](../crates/program/WRITES_FIX_V1.md), [loop report](../bench/results/2026-11-06-loop.md).

| Sample, measured date | Arm | Pass | Median wall s | Turns | Tokens | Cost $ | Source |
|---|---|---:|---:|---:|---:|---:|---|
| Cold smoke, 2026-11-06 | webjit | 30/30 | 8.047 | 2 | 8860.5 | 0.026 | [writes-fix](../crates/program/WRITES_FIX_V1.md) |
| Cold loop subset, 2026-11-06 | agent-browser | 6/6 | 10.601 | 3 | 20515 | 0.043 | [loop-v5](../bench/results/2026-11-06-loop.md#final-frozen-loop-v5) |
| Selected real-Chrome cohort, 2026-11-06 | webjit-real | 24/35 | 50.530 | 7 | 80464 | 0.135 | [real-v1](../bench/results/2026-11-06-omw-real-v1/report.md) |
| Selected real-Chrome cohort, 2026-11-06 | agent-browser-real | 27/35 | 34.930 | 9 | 89715 | 0.113 | [real-v1](../bench/results/2026-11-06-omw-real-v1/report.md) |

The selected cohort consists of tasks blocked for both arms in an earlier run. It is not a full-split score or a controlled browser-only change. Source: [selection and limitations](../bench/results/2026-11-06-omw-real-v1/report.md).

The requested `omw-real-v2` results are absent from this checkout. Full-split wall, turns and tokens are unavailable; pass rate is **pending results and judge**. The requested `omw-main-v1.jsonl` and its judge directory are also absent. The [real-v1 selection](../bench/results/omw-real-v1-selection.json) preserves baseline information for the selected cohort only; it cannot reconstruct the complete split. No full-split figures are inferred from that subset.

First-visit accuracy on unseen hard sites is level-to-behind the measured step baseline. There is no same-protocol screenshot-agent comparison here. Read-only registry hits execute live without model calls inside webjit; the host can still use model turns to request replay and present its answer. A second visit can miss, deopt or require repair. See [the actual cold/warm trace](../bench/results/2026-11-06-loop.md#example-cold-and-warm-trace).

## Whole-task loop iterations

Measured 2026-11-06. Every table below is transcribed from [the loop report](../bench/results/2026-11-06-loop.md). Each row's metrics are medians. The exploratory binary changed during measurement. Later frozen iterations are separate samples; none replaces earlier failures.

### Exploratory loop-v1

Source: [loop report](../bench/results/2026-11-06-loop.md), measured 2026-11-06.

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit | cold | 6/6 (100%) | 13.399 | 3.000 | 9458.000 | 0.025 | n/a |
| webjit | warm | 6/6 (100%) | 12.053 | 2.500 | 6888.000 | 0.019 | n/a |
| agent-browser | cold | 6/6 (100%) | 8.664 | 3.000 | 20609.500 | 0.044 | n/a |
| agent-browser | warm | 6/6 (100%) | 8.122 | 3.000 | 20560.000 | 0.041 | n/a |

### Frozen loop-v2

Source: [loop report](../bench/results/2026-11-06-loop.md), measured 2026-11-06.

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit | cold | 6/6 (100%) | 8.132 | 2.000 | 4740.000 | 0.015 | n/a |
| webjit | warm | 6/6 (100%) | 7.630 | 2.000 | 4711.500 | 0.014 | n/a |
| agent-browser | cold | 6/6 (100%) | 9.960 | 3.000 | 20558.500 | 0.041 | n/a |
| agent-browser | warm | 6/6 (100%) | 7.330 | 3.000 | 20528.000 | 0.041 | n/a |

### Frozen loop-v3

Source: [loop report](../bench/results/2026-11-06-loop.md), measured 2026-11-06.

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit | cold | 6/6 (100%) | 7.108 | 2.000 | 4769.000 | 0.017 | n/a |
| webjit | warm | 6/6 (100%) | 7.601 | 2.000 | 4751.000 | 0.014 | n/a |
| agent-browser | cold | 6/6 (100%) | 7.498 | 3.000 | 20570.000 | 0.043 | n/a |
| agent-browser | warm | 6/6 (100%) | 10.556 | 3.000 | 20471.500 | 0.041 | n/a |

### Frozen loop-v4

Source: [loop report](../bench/results/2026-11-06-loop.md), measured 2026-11-06.

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit | cold | 6/6 (100%) | 8.200 | 2.000 | 4785.000 | 0.016 | n/a |
| webjit | warm | 6/6 (100%) | 6.510 | 2.000 | 4601.500 | 0.012 | n/a |
| agent-browser | cold | 6/6 (100%) | 10.939 | 3.500 | 24024.000 | 0.045 | n/a |
| agent-browser | warm | 6/6 (100%) | 9.988 | 3.000 | 20550.000 | 0.041 | n/a |

### Final frozen loop-v5

Source: [loop report](../bench/results/2026-11-06-loop.md), measured 2026-11-06.

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit | cold | 6/6 (100%) | 7.614 | 2.000 | 4784.500 | 0.016 | n/a |
| webjit | warm | 6/6 (100%) | 7.485 | 2.000 | 4622.500 | 0.012 | n/a |
| agent-browser | cold | 6/6 (100%) | 10.601 | 3.000 | 20515.000 | 0.043 | n/a |
| agent-browser | warm | 5/6 (83%) | 9.021 | 3.000 | 20419.000 | 0.040 | n/a |

The substring judge passed a Wikipedia answer whose release year came from host general knowledge rather than the runtime's live evidence. Loop pass counts therefore do not establish grounded completion. The final frozen sample also shows that warm runs need not use fewer host turns. These limitations are retained in [the loop report](../bench/results/2026-11-06-loop.md).

## Write recovery and lenient execution

The write fix separated first execution from stored write-contract enforcement. Lenient execution added readiness argument handling, unique stale-ref repair and null-safe reads while retaining failed-write protection. Both are cold webjit-only samples; timings do not isolate the code change from model/site/load variation. Sources: [write report](../crates/program/WRITES_FIX_V1.md), [lenient report](../crates/program/LENIENT_V1.md).

### Write fix: Requested smoke measurement

Source: [WRITES_FIX_V1.md](../crates/program/WRITES_FIX_V1.md), measured 2026-11-06.

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit | cold | 30/30 (100%) | 8.047 | 2.000 | 8860.500 | 0.026 | n/a |

### Write fix: Deopt reason counts

Source: [WRITES_FIX_V1.md](../crates/program/WRITES_FIX_V1.md), measured 2026-11-06.

| Reason | Count |
|---|---:|
| Write-contract gate / unresolved contract target | 0 |
| Wait without a condition | 2 |
| Missing ref/target | 5 |
| Idempotency guard (identical write) | 1 |
| Empty done answer | 1 |
| Action evaluation TypeError (getAttribute) | 1 |
| Regex miss | 1 |
| Total | 11 |

### Write fix: Deopt reason counts

Source: [WRITES_FIX_V1.md](../crates/program/WRITES_FIX_V1.md), measured 2026-11-06.

| Task | Deopt category |
|---|---|
| wiki-search | Wait without a condition |
| wiki-search | Missing ref/target |
| ddg-search | Wait without a condition |
| checkboxes | Idempotency guard (identical write) |
| gh-repo | Empty done answer |
| pypi | Action evaluation TypeError (getAttribute) |
| form-multi | Missing ref/target |
| books-stock | Regex miss |
| quotes-first | Missing ref/target |
| quotes-tag | Missing ref/target |
| docs-version | Missing ref/target |

### Lenient runtime: Cold smoke measurement

Source: [LENIENT_V1.md](../crates/program/LENIENT_V1.md), measured 2026-11-06.

| Metric | writes-fix-v1 | lenient-v1 |
|---|---:|---:|
| Pass | 30/30 | 30/30 |
| Median wall (s) | 8.047 | 6.859 |
| Median turns | 2.0 | 2.0 |
| Exactly 2 turns | 17/30 (56.7%) | 24/30 (80.0%) |
| DEOPTs | 11 | 3 |
| Tasks with DEOPT | 10/30 | 3/30 |

### Lenient runtime: Cold smoke measurement

Source: [LENIENT_V1.md](../crates/program/LENIENT_V1.md), measured 2026-11-06.

| Reason | writes-fix-v1 | lenient-v1 |
|---|---:|---:|
| Missing re import | 0 | 0 |
| Wait argument rejection | 2 | 0 |
| Missing ref/target | 5 | 0 |
| Regex miss | 1 | 0 |
| Action evaluation TypeError (getAttribute) | 1 | 0 |
| Empty done answer | 1 | 1 |
| Idempotency guard (identical write) | 1 | 1 |
| Other JavaScript evaluation TypeError | 0 | 1 |
| Total | 11 | 3 |

Residual empty-answer, duplicate-write and arbitrary JavaScript failures remain visible in the lenient report. Its target of eliminating all deopts was not met.

## Headed Chrome cohort and smoke controls

Every result table below comes from [real-v1](../bench/results/2026-11-06-omw-real-v1/report.md), measured 2026-11-06. It includes the selected hard-site cohort, blocked/impossible flags, smoke controls, task timings and per-task verdicts. Release-validation tables remain in that source rather than being treated as benchmark outcomes.

Source: [real-v1 report](../bench/results/2026-11-06-omw-real-v1/report.md), measured 2026-11-06.

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit-real | cold | 24/35 (69%) | 50.530 | 7.000 | 80464.000 | 0.135 | n/a |
| agent-browser-real | cold | 27/35 (77%) | 34.930 | 9.000 | 89715.000 | 0.113 | n/a |

Source: [real-v1 report](../bench/results/2026-11-06-omw-real-v1/report.md), measured 2026-11-06.

| Arm | Phase | CAPTCHA / blocked | Impossible | Missing / errored judge |
|---|---|---:|---:|---:|
| webjit-real | cold | 4/35 | 1/35 | 0/35 |
| agent-browser-real | cold | 5/35 | 1/35 | 0/35 |

Source: [real-v1 report](../bench/results/2026-11-06-omw-real-v1/report.md), measured 2026-11-06.

| Arm | Baseline blocked (selected cohort) | Headed blocked |
|---|---:|---:|
| webjit | 35/35 | 4/35 |
| agent-browser | 35/35 | 5/35 |

Source: [real-v1 report](../bench/results/2026-11-06-omw-real-v1/report.md), measured 2026-11-06.

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit-real | cold | 5/6 (83%) | 7.867 | 2.000 | 6862.500 | 0.020 | n/a |
| agent-browser-real | cold | 6/6 (100%) | 12.191 | 3.000 | 20741.500 | 0.042 | n/a |

Source: [real-v1 report](../bench/results/2026-11-06-omw-real-v1/report.md), measured 2026-11-06.

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit | cold | 6/6 (100%) | 9.174 | 2.000 | 6859.500 | 0.021 | n/a |
| agent-browser | cold | 6/6 (100%) | 10.132 | 3.000 | 20580.500 | 0.041 | n/a |

Source: [real-v1 report](../bench/results/2026-11-06-omw-real-v1/report.md), measured 2026-11-06.

| Task | webjit-real (s) | webjit headless (s) | agent-browser-real (s) | agent-browser headless (s) |
|---|---:|---:|---:|---:|
| dropdown | 4.760 | 8.950 | 7.427 | 6.391 |
| checkboxes | 6.461 | 5.028 | 10.577 | 10.819 |
| books-price | 5.916 | 4.492 | 15.747 | 5.945 |
| dynamic-loading | 9.274 | 9.399 | 13.805 | 11.800 |
| form-multi | 10.384 | 10.012 | 8.891 | 9.444 |
| wiki-table | 12.552 FAIL | 13.652 | 15.557 | 13.688 |

Source: [real-v1 report](../bench/results/2026-11-06-omw-real-v1/report.md), measured 2026-11-06.

| Task ID | Site | webjit-real | agent-browser-real |
|---|---|---|---|
| 005be9dd91c95669d6ddde9ae667125c | www.qatarairways.com | FAIL | PASS |
| 180ed2ec377ef3a4af9035a21522091a | umich.edu | PASS | PASS |
| 20a460a8fe1971b84411c5b1e6ac4186 | www.stubhub.com | FAIL | BLOCKED |
| 23204728192da9f73197a613d9681c18 | www.mayoclinic.org | PASS | PASS |
| 26810ed9c123a62992e3eed31db3c5ee | www.accuweather.com | PASS | PASS |
| 29526b17a32485742b5ab63507e99417 | www.drugs.com | PASS | PASS |
| 3dca7cbe7d086619d837ff9f5312cebc | us.shein.com | IMPOSSIBLE | IMPOSSIBLE |
| 4091bdd3fa64a5b0d912bc08eaf9c824 | new.mta.info | PASS | PASS |
| 47b93b9e649eadeb8d96a6e3df715c2d | www.mayoclinic.org | PASS | PASS |
| 4e0f5561a76478da87995dee00b09572 | www.accuweather.com | PASS | PASS |
| 4f903626f632586fe4728d6664947bab | www.justice.gov | PASS | PASS |
| 5e1b8254c123c80178cc28e0afdb14f0 | seatgeek.com | PASS | PASS |
| 627f7a18d85f29a687234f1ade4585c2 | www.nba.com | PASS | PASS |
| 75a1b5dcd2c28508a971d98d51fe5767 | www.allrecipes.com | PASS | PASS |
| 783ce6a3499fa7cf25bc12f8f0ecbbbb | www.mayoclinic.org | PASS | PASS |
| 7b182a5087347d494b48a29dbc0f1d3e | www.adoptapet.com | PASS | PASS |
| 853afd530c72f4b00ffc32ae854efaf8 | www.accuweather.com | FAIL | PASS |
| 8f80e64e44e1fada018997b2fe869683 | www.reddit.com | PASS | PASS |
| 92160852a6bbbc165cee4e14ab0b1d59 | www.ups.com | PASS | PASS |
| 9829f3087ab1f9c8eba6b6dd2b831d25 | www.nba.com | FAIL | PASS |
| 96afb3c51146b0c2a9c55f039a5ea6d6 | www.merriam-webster.com | FAIL | FAIL |
| 99daaed9a83c266341d28aa40067d376 | boardgamegeek.com | BLOCKED | BLOCKED |
| 9bb63ad0e38d5691a618932a8b31c05a | www.google.com | BLOCKED | BLOCKED |
| 9c97bab9c2abfb90a426cbe9addae8d0 | www.macys.com | PASS | PASS |
| 9ef1a8972f375db59c0e6329e11b7939 | www.landwatch.com | BLOCKED | BLOCKED |
| 9f1cba613830ca1c6a58f9498c06e679 | www.redfin.com | PASS | PASS |
| a172a5d9ffaf5ef02bd550ec4fe24e6d | www.drugs.com | PASS | PASS |
| bbbc243b4f18a7a897f0bc84e11d293f | www.nba.com | FAIL | FAIL |
| c3307a70bb12ebf56cc9ec926b368f15 | www.drugs.com | PASS | PASS |
| c521933dad9c0ef9f1dfa2f38b8e4405 | www.accuweather.com | PASS | PASS |
| cad62d2be0c53f08a416457486b3db23 | www.adoptapet.com | PASS | PASS |
| d7c955b47af68e01766fa86d0bee08a7 | www.apartments.com | PASS | PASS |
| db1ffb5e60578597d1c3aa3c389ac7b1 | www.google.com | BLOCKED | BLOCKED |
| e7f6cca9a8875f98fee3b711ead3a444 | www.reddit.com | PASS | PASS |
| f00e7accfb4a5e09680bdb326e6274ad | www.accuweather.com | PASS | PASS |

## Typed-read development cohort

Selected baseline failures and passing controls, not a new full-split score. Changed parallelism and live-site/model variation prevent attributing differences to typed APIs alone. The report records limited direct table usage and no use of the pure comparison helpers. Source: [typed-read report](../bench/results/2026-11-06-typed-v1/report.md), measured 2026-11-06.

Source: [typed-read report](../bench/results/2026-11-06-typed-v1/report.md), measured 2026-11-06.

| Task ID | Task | omw-real-v1 | typed-v1 | Baseline seconds | Typed seconds |
|---|---|---|---|---:|---:|
| bbbc243b4f18a7a897f0bc84e11d293f | NBA assists / season | FAIL | PASS | 16.253 | 38.028 |
| 9829f3087ab1f9c8eba6b6dd2b831d25 | NBA latest video | FAIL | FAIL | 71.706 | 74.238 |
| 005be9dd91c95669d6ddde9ae667125c | Qatar baggage | FAIL | PASS | 84.410 | 43.575 |
| 96afb3c51146b0c2a9c55f039a5ea6d6 | Merriam-Webster rhyme | FAIL | FAIL | 164.655 | 74.330 |
| 20a460a8fe1971b84411c5b1e6ac4186 | StubHub theatre filter | FAIL | PASS | 48.081 | 54.573 |
| 3dca7cbe7d086619d837ff9f5312cebc | SHEIN Pink filter | IMPOSSIBLE | FAIL | 63.658 | 71.978 |
| 627f7a18d85f29a687234f1ade4585c2 | NBA total blocks | PASS | PASS | 11.681 | 17.049 |
| 180ed2ec377ef3a4af9035a21522091a | UM-Dearborn gifting | PASS | PASS | 29.652 | 33.020 |

The selected typed run passed 5/8 versus its baseline's 2/8; median wall was 49.074 s versus 55.870 s. Source: [typed-read report](../bench/results/2026-11-06-typed-v1/report.md). Some accepted outcomes still lacked explicit season or selected-filter state; these are limits of those judgments, not proof of complete UI-state evidence.

## Full-split loss classification

The source requested for this analysis, `omw-main-v1`, is missing. The both/webjit-only/ab-only/neither counts and the list of `failure_reason` values are **unavailable**, rather than reconstructed from another run. The following offline Python performs the requested calculation once that JSONL and its referenced transcripts and judge files are restored in this checkout. It validates cached judgments against the current evidence fingerprint, refuses incomplete pairing or pending judges, and lists every failure reason instead of inventing categories.

```sh
uv run python - <<'PYTHON'
import collections
import json
import pathlib
import sys
sys.path.insert(0, "bench")
from judge import judged_row

path = pathlib.Path("bench/results/2026-11-06-omw-main-v1.jsonl")
rows = [judged_row(json.loads(line)) for line in path.read_text().splitlines() if line.strip()]
pairs = collections.defaultdict(dict)
for row in rows:
    assert row["judge"], "pending or invalidated judge"
    key = (row["task"], row["repeat"], row["phase"])
    assert row["arm"] not in pairs[key], "duplicate arm"
    pairs[key][row["arm"]] = row
planned = {task["id"] for task in json.loads(pathlib.Path("bench/omw-easy.json").read_text())}
assert {key[0] for key in pairs} == planned, "incomplete full split"
counts = collections.Counter(dict.fromkeys(["both", "webjit-only", "ab-only", "neither"], 0))
failures = []
for key, pair in sorted(pairs.items()):
    assert set(pair) == {"webjit", "agent-browser"}, "incomplete pair"
    w, a = pair["webjit"]["pass"], pair["agent-browser"]["pass"]
    counts["both" if w and a else "webjit-only" if w else "ab-only" if a else "neither"] += 1
    for arm, row in sorted(pair.items()):
        if not row["pass"]:
            failures.append({"task": key, "arm": arm,
                             "failure_reason": row["judge"]["verdict"]["failure_reason"]})
print(json.dumps({"counts": counts, "failures": failures}, indent=2))
PYTHON
```

## Start-page census

Measured 2026-11-06: 113 visits covering 75 start URLs on 62 hosts, with 78 normal loads, 22 challenges, 9 failed loads and 4 HTTP errors. These were anonymous start-page observations, without task actions or model calls. Source: [census report](../bench/results/census/REPORT.md).

Accessibility was the strongest single lexical source on OMW: any-term coverage 61.4%, compared with DOM 59.0%, network 31.3%, hydration 21.7% and JSON-LD 18.1%. Hydration and JSON-LD each added terms beyond DOM on 5/78 normal loads. Source: [census coverage and priorities](../bench/results/census/REPORT.md). A task word appearing in metadata or navigation is not proof of answer availability, correctness or replay safety.

The following census tables retain presence, bytes, lexical coverage, normally loaded-site comparison, supporting measurements and collection completeness. Every table is from [the census report](../bench/results/census/REPORT.md), measured 2026-11-06. Byte medians are conditional on presence; sampled source text is bounded, and unsuccessful collection does not prove absence. Task-weighted rates include repeated URLs. Per-visit failure rows remain in the source report and raw dataset.

### Census: Presence and sizes

Source: [census report](../bench/results/census/REPORT.md), measured 2026-11-06.

| Source | OMW presence (83) | Tasks presence (30) | All visits (113) | Unique URLs | Median bytes OMW / Tasks |
|---|---:|---:|---:|---:|---:|
| network | 34/83 (41.0%) | 8/30 (26.7%) | 42/113 (37.2%) | 30/75 (40.0%) | 157,364 / 9,580 |
| hydration | 24/83 (28.9%) | 6/30 (20.0%) | 30/113 (26.5%) | 22/75 (29.3%) | 52,330 / 57,560 |
| json_ld | 27/83 (32.5%) | 3/30 (10.0%) | 30/113 (26.5%) | 19/75 (25.3%) | 1,683 / 717 |
| microdata_rdfa | 0/83 (0.0%) | 10/30 (33.3%) | 10/113 (8.8%) | 8/75 (10.7%) | n/a / 3,337 |
| meta | 56/83 (67.5%) | 27/30 (90.0%) | 83/113 (73.5%) | 58/75 (77.3%) | 1,157 / 182 |
| robots | 63/83 (75.9%) | 24/30 (80.0%) | 87/113 (77.0%) | 59/75 (78.7%) | 1,394 / 243 |
| sitemap | 45/83 (54.2%) | 18/30 (60.0%) | 63/113 (55.8%) | 44/75 (58.7%) | 22,084 / 1,282 |
| feeds | 1/83 (1.2%) | 8/30 (26.7%) | 9/113 (8.0%) | 7/75 (9.3%) | 160 / 144 |
| api_specs | 4/83 (4.8%) | 0/30 (0.0%) | 4/113 (3.5%) | 3/75 (4.0%) | 822 / n/a |
| well_known | 49/83 (59.0%) | 9/30 (30.0%) | 58/113 (51.3%) | 37/75 (49.3%) | 1,168 / 1,119 |
| forms | 31/83 (37.3%) | 17/30 (56.7%) | 48/113 (42.5%) | 32/75 (42.7%) | 461 / 875 |
| dom | 74/83 (89.2%) | 30/30 (100.0%) | 104/113 (92.0%) | 68/75 (90.7%) | 2,847 / 2,049 |
| accessibility | 78/83 (94.0%) | 30/30 (100.0%) | 108/113 (95.6%) | 71/75 (94.7%) | 260,155 / 504,119 |
| js_hints | 27/83 (32.5%) | 9/30 (30.0%) | 36/113 (31.9%) | 24/75 (32.0%) | 2,367,742 / 1,191,378 |

### Census: omw-easy (83 tasks)

Source: [census report](../bench/results/census/REPORT.md), measured 2026-11-06.

| Source | Mean matched-term fraction | Any term | At least half | All terms |
|---|---:|---:|---:|---:|
| network | 16.2% | 26/83 (31.3%) | 13/83 (15.7%) | 4/83 (4.8%) |
| hydration | 8.7% | 18/83 (21.7%) | 8/83 (9.6%) | 0/83 (0.0%) |
| json_ld | 6.3% | 15/83 (18.1%) | 5/83 (6.0%) | 0/83 (0.0%) |
| microdata_rdfa | 0.0% | 0/83 (0.0%) | 0/83 (0.0%) | 0/83 (0.0%) |
| meta | 10.3% | 29/83 (34.9%) | 7/83 (8.4%) | 0/83 (0.0%) |
| robots | 7.9% | 27/83 (32.5%) | 4/83 (4.8%) | 0/83 (0.0%) |
| sitemap | 10.0% | 20/83 (24.1%) | 10/83 (12.0%) | 0/83 (0.0%) |
| feeds | 0.0% | 0/83 (0.0%) | 0/83 (0.0%) | 0/83 (0.0%) |
| api_specs | 0.5% | 2/83 (2.4%) | 0/83 (0.0%) | 0/83 (0.0%) |
| well_known | 5.3% | 21/83 (25.3%) | 1/83 (1.2%) | 0/83 (0.0%) |
| forms | 2.4% | 9/83 (10.8%) | 0/83 (0.0%) | 0/83 (0.0%) |
| dom | 29.7% | 49/83 (59.0%) | 26/83 (31.3%) | 5/83 (6.0%) |
| accessibility | 31.6% | 51/83 (61.4%) | 26/83 (31.3%) | 6/83 (7.2%) |
| js_hints | 1.1% | 5/83 (6.0%) | 0/83 (0.0%) | 0/83 (0.0%) |

### Census: tasks (30 tasks)

Source: [census report](../bench/results/census/REPORT.md), measured 2026-11-06.

| Source | Mean matched-term fraction | Any term | At least half | All terms |
|---|---:|---:|---:|---:|
| network | 3.2% | 2/30 (6.7%) | 1/30 (3.3%) | 0/30 (0.0%) |
| hydration | 7.0% | 5/30 (16.7%) | 2/30 (6.7%) | 0/30 (0.0%) |
| json_ld | 2.0% | 3/30 (10.0%) | 0/30 (0.0%) | 0/30 (0.0%) |
| microdata_rdfa | 4.0% | 3/30 (10.0%) | 1/30 (3.3%) | 0/30 (0.0%) |
| meta | 13.9% | 8/30 (26.7%) | 3/30 (10.0%) | 2/30 (6.7%) |
| robots | 1.9% | 2/30 (6.7%) | 0/30 (0.0%) | 0/30 (0.0%) |
| sitemap | 5.3% | 7/30 (23.3%) | 0/30 (0.0%) | 0/30 (0.0%) |
| feeds | 0.0% | 0/30 (0.0%) | 0/30 (0.0%) | 0/30 (0.0%) |
| api_specs | 0.0% | 0/30 (0.0%) | 0/30 (0.0%) | 0/30 (0.0%) |
| well_known | 0.0% | 0/30 (0.0%) | 0/30 (0.0%) | 0/30 (0.0%) |
| forms | 4.5% | 5/30 (16.7%) | 0/30 (0.0%) | 0/30 (0.0%) |
| dom | 49.3% | 27/30 (90.0%) | 16/30 (53.3%) | 4/30 (13.3%) |
| accessibility | 53.8% | 27/30 (90.0%) | 19/30 (63.3%) | 5/30 (16.7%) |
| js_hints | 0.7% | 1/30 (3.3%) | 0/30 (0.0%) | 0/30 (0.0%) |

### Census: Sensitivity: normally loaded visits only

Source: [census report](../bench/results/census/REPORT.md), measured 2026-11-06.

| Source | Present / normally loaded | Mean matched-term fraction | Visits adding terms beyond network | Visits adding terms beyond DOM |
|---|---:|---:|---:|---:|
| network | 40/78 (51.3%) | 17.9% | 0 | 16 |
| hydration | 30/78 (38.5%) | 11.9% | 13 | 5 |
| json_ld | 30/78 (38.5%) | 7.4% | 11 | 5 |
| microdata_rdfa | 10/78 (12.8%) | 1.5% | 2 | 2 |
| meta | 75/78 (96.2%) | 16.3% | 24 | 8 |
| robots | 70/78 (89.7%) | 6.9% | 14 | 4 |
| sitemap | 51/78 (65.4%) | 10.2% | 14 | 9 |
| feeds | 9/78 (11.5%) | 0.0% | 0 | 0 |
| api_specs | 3/78 (3.8%) | 0.5% | 2 | 1 |
| well_known | 44/78 (56.4%) | 4.5% | 10 | 4 |
| forms | 48/78 (61.5%) | 4.3% | 10 | 1 |
| dom | 78/78 (100.0%) | 49.4% | 65 | 0 |
| accessibility | 78/78 (100.0%) | 52.3% | 65 | 10 |
| js_hints | 33/78 (42.3%) | 1.2% | 1 | 0 |

### Census: Failures, incomplete collection, and raw evidence

Source: [census report](../bench/results/census/REPORT.md), measured 2026-11-06.

| Source | Measured | Partial | Unmeasured | Sample at 64 KiB cap |
|---|---:|---:|---:|---:|
| network | 88 | 25 | 0 | 16 |
| hydration | 112 | 0 | 1 | 2 |
| json_ld | 112 | 0 | 1 | 0 |
| microdata_rdfa | 112 | 0 | 1 | 0 |
| meta | 112 | 0 | 1 | 0 |
| robots | 95 | 18 | 0 | 0 |
| sitemap | 76 | 37 | 0 | 0 |
| feeds | 112 | 0 | 1 | 0 |
| api_specs | 72 | 41 | 0 | 0 |
| well_known | 79 | 34 | 0 | 0 |
| forms | 112 | 0 | 1 | 0 |
| dom | 112 | 0 | 1 | 0 |
| accessibility | 112 | 1 | 0 | 3 |
| js_hints | 108 | 5 | 0 | 0 |

## Result inventory

The tables above give the requested result reports in context. This inventory covers the earlier Claude Code result JSONL files, including exploratory, incomplete and superseded development runs. The Reliability results are reported separately above. Each row links its own raw source; the linked directory contains its manifest, guidance, transcripts and any judges. Do not pool these rows or select the best revision to claim a current score. Loop timing with a changing binary, unpinned hook drafts, incomplete setup samples and old tool-surface development runs are diagnostic evidence only. Headline numbers use their cited reports' rounding; the inventory rounds directly from the raw rows.

Smoke passes use saved substring results. For OMW, this inventory recomputes evidence fingerprints using the current offline judge reader. A missing or invalidated judge is shown as pending and never counted as a pass. This performs no agent calls and no rejudging. All available metrics, including failures, enter medians. `n/a` means no measurement. Dates are the UTC dates in the result filenames; the unprefixed hardspeed files do not supply a measurement date in their names.

| Run / UTC date (source) | Arm / phase | Pass / attempts | Pending judge | Median wall s | Turns | Tokens | Cost $ |
|---|---|---:|---:|---:|---:|---:|---:|
| [2026-11-06-graph-wire-final](../bench/results/2026-11-06-graph-wire-final.jsonl) | webjit / cold | 6/6 | n/a | 9.125 | 2.000 | 7699.000 | 0.026 |
| [2026-11-06-graph-wire-final](../bench/results/2026-11-06-graph-wire-final.jsonl) | webjit / warm | 6/6 | n/a | 9.630 | 3.000 | 14613.500 | 0.033 |
| [2026-11-06-graph-wire-verified](../bench/results/2026-11-06-graph-wire-verified.jsonl) | webjit / cold | 6/6 | n/a | 9.979 | 2.000 | 7720.500 | 0.026 |
| [2026-11-06-graph-wire-verified](../bench/results/2026-11-06-graph-wire-verified.jsonl) | webjit / warm | 6/6 | n/a | 9.841 | 3.000 | 12588.500 | 0.031 |
| [2026-11-06-graph-wire](../bench/results/2026-11-06-graph-wire.jsonl) | webjit / cold | 6/6 | n/a | 10.356 | 2.000 | 7720.500 | 0.027 |
| [2026-11-06-graph-wire](../bench/results/2026-11-06-graph-wire.jsonl) | webjit / warm | 6/6 | n/a | 10.183 | 3.000 | 15395.500 | 0.038 |
| [2026-11-06-hardspeed-v1](../bench/results/2026-11-06-hardspeed-v1.jsonl) | webjit-real / cold | 5/8 | 0 | 41.325 | 6.000 | 39353.000 | 0.088 |
| [2026-11-06-hook-v1-initial](../bench/results/2026-11-06-hook-v1-initial.jsonl) | webjit / cold | 5/6 | n/a | 8.094 | 2.000 | 5281.500 | 0.016 |
| [2026-11-06-hook-v1-initial](../bench/results/2026-11-06-hook-v1-initial.jsonl) | webjit / warm | 6/6 | n/a | 7.786 | 2.000 | 5133.500 | 0.014 |
| [2026-11-06-hook-v1-initial](../bench/results/2026-11-06-hook-v1-initial.jsonl) | webjit-hook / cold | 6/6 | n/a | 9.886 | 2.000 | 14346.500 | 0.041 |
| [2026-11-06-hook-v1-initial](../bench/results/2026-11-06-hook-v1-initial.jsonl) | webjit-hook / warm | 6/6 | n/a | 7.261 | 1.500 | 10598.500 | 0.036 |
| [2026-11-06-hook-v1-unpinned](../bench/results/2026-11-06-hook-v1-unpinned.jsonl) | webjit / cold | 6/6 | n/a | 8.823 | 2.000 | 5298.500 | 0.016 |
| [2026-11-06-hook-v1-unpinned](../bench/results/2026-11-06-hook-v1-unpinned.jsonl) | webjit / warm | 6/6 | n/a | 8.857 | 2.500 | 7032.000 | 0.020 |
| [2026-11-06-hook-v1-unpinned](../bench/results/2026-11-06-hook-v1-unpinned.jsonl) | webjit-hook / cold | 5/6 | n/a | 7.402 | 2.000 | 14510.000 | 0.042 |
| [2026-11-06-hook-v1-unpinned](../bench/results/2026-11-06-hook-v1-unpinned.jsonl) | webjit-hook / warm | 6/6 | n/a | 5.514 | 1.000 | 6366.000 | 0.031 |
| [2026-11-06-hook-v1](../bench/results/2026-11-06-hook-v1.jsonl) | webjit / cold | 5/6 | n/a | 7.414 | 2.000 | 5288.000 | 0.012 |
| [2026-11-06-hook-v1](../bench/results/2026-11-06-hook-v1.jsonl) | webjit / warm | 6/6 | n/a | 7.310 | 2.000 | 5053.500 | 0.012 |
| [2026-11-06-hook-v1](../bench/results/2026-11-06-hook-v1.jsonl) | webjit-hook / cold | 6/6 | n/a | 8.405 | 2.000 | 14603.500 | 0.041 |
| [2026-11-06-hook-v1](../bench/results/2026-11-06-hook-v1.jsonl) | webjit-hook / warm | 6/6 | n/a | 5.159 | 1.000 | 6425.000 | 0.021 |
| [2026-11-06-hook-v2-initial](../bench/results/2026-11-06-hook-v2-initial.jsonl) | webjit / cold | 5/6 | n/a | 6.555 | 2.000 | 5742.500 | 0.017 |
| [2026-11-06-hook-v2-initial](../bench/results/2026-11-06-hook-v2-initial.jsonl) | webjit / warm | 5/6 | n/a | 7.186 | 2.000 | 5620.500 | 0.015 |
| [2026-11-06-hook-v2-initial](../bench/results/2026-11-06-hook-v2-initial.jsonl) | webjit-hook / cold | 4/6 | n/a | 7.488 | 2.000 | 13799.000 | 0.040 |
| [2026-11-06-hook-v2-initial](../bench/results/2026-11-06-hook-v2-initial.jsonl) | webjit-hook / warm | 6/6 | n/a | 10.300 | 1.000 | 6478.000 | 0.031 |
| [2026-11-06-hook-v2](../bench/results/2026-11-06-hook-v2.jsonl) | webjit / cold | 6/6 | n/a | 7.510 | 2.000 | 5868.500 | 0.017 |
| [2026-11-06-hook-v2](../bench/results/2026-11-06-hook-v2.jsonl) | webjit / warm | 6/6 | n/a | 6.931 | 2.000 | 5762.500 | 0.016 |
| [2026-11-06-hook-v2](../bench/results/2026-11-06-hook-v2.jsonl) | webjit-hook / cold | 6/6 | n/a | 7.158 | 2.000 | 14158.500 | 0.042 |
| [2026-11-06-hook-v2](../bench/results/2026-11-06-hook-v2.jsonl) | webjit-hook / warm | 6/6 | n/a | 6.848 | 1.500 | 10700.000 | 0.038 |
| [2026-11-06-hook-v3-initial](../bench/results/2026-11-06-hook-v3-initial.jsonl) | webjit / cold | 6/6 | n/a | 9.927 | 2.000 | 6909.500 | 0.025 |
| [2026-11-06-hook-v3-initial](../bench/results/2026-11-06-hook-v3-initial.jsonl) | webjit / warm | 6/6 | n/a | 8.204 | 2.000 | 6823.500 | 0.020 |
| [2026-11-06-hook-v3-initial](../bench/results/2026-11-06-hook-v3-initial.jsonl) | webjit-hook / cold | 6/6 | n/a | 8.688 | 2.000 | 15332.500 | 0.045 |
| [2026-11-06-hook-v3-initial](../bench/results/2026-11-06-hook-v3-initial.jsonl) | webjit-hook / warm | 6/6 | n/a | 7.257 | 1.000 | 7265.500 | 0.035 |
| [2026-11-06-hook-v3](../bench/results/2026-11-06-hook-v3.jsonl) | webjit / cold | 6/6 | n/a | 11.552 | 2.000 | 6957.500 | 0.023 |
| [2026-11-06-hook-v3](../bench/results/2026-11-06-hook-v3.jsonl) | webjit / warm | 6/6 | n/a | 8.466 | 2.000 | 7087.500 | 0.023 |
| [2026-11-06-hook-v3](../bench/results/2026-11-06-hook-v3.jsonl) | webjit-hook / cold | 6/6 | n/a | 6.758 | 2.000 | 15154.000 | 0.043 |
| [2026-11-06-hook-v3](../bench/results/2026-11-06-hook-v3.jsonl) | webjit-hook / warm | 6/6 | n/a | 3.875 | 1.000 | 7318.000 | 0.033 |
| [2026-11-06-lenient-v1](../bench/results/2026-11-06-lenient-v1.jsonl) | webjit / cold | 30/30 | n/a | 6.859 | 2.000 | 7341.000 | 0.022 |
| [2026-11-06-loop-v1](../bench/results/2026-11-06-loop-v1.jsonl) | agent-browser / cold | 6/6 | n/a | 8.664 | 3.000 | 20609.500 | 0.044 |
| [2026-11-06-loop-v1](../bench/results/2026-11-06-loop-v1.jsonl) | agent-browser / warm | 6/6 | n/a | 8.122 | 3.000 | 20560.000 | 0.041 |
| [2026-11-06-loop-v1](../bench/results/2026-11-06-loop-v1.jsonl) | webjit / cold | 6/6 | n/a | 13.399 | 3.000 | 9458.000 | 0.025 |
| [2026-11-06-loop-v1](../bench/results/2026-11-06-loop-v1.jsonl) | webjit / warm | 6/6 | n/a | 12.053 | 2.500 | 6888.000 | 0.019 |
| [2026-11-06-loop-v2](../bench/results/2026-11-06-loop-v2.jsonl) | agent-browser / cold | 6/6 | n/a | 9.960 | 3.000 | 20558.500 | 0.041 |
| [2026-11-06-loop-v2](../bench/results/2026-11-06-loop-v2.jsonl) | agent-browser / warm | 6/6 | n/a | 7.330 | 3.000 | 20528.000 | 0.041 |
| [2026-11-06-loop-v2](../bench/results/2026-11-06-loop-v2.jsonl) | webjit / cold | 6/6 | n/a | 8.132 | 2.000 | 4740.000 | 0.015 |
| [2026-11-06-loop-v2](../bench/results/2026-11-06-loop-v2.jsonl) | webjit / warm | 6/6 | n/a | 7.630 | 2.000 | 4711.500 | 0.014 |
| [2026-11-06-loop-v3](../bench/results/2026-11-06-loop-v3.jsonl) | agent-browser / cold | 6/6 | n/a | 7.498 | 3.000 | 20570.000 | 0.043 |
| [2026-11-06-loop-v3](../bench/results/2026-11-06-loop-v3.jsonl) | agent-browser / warm | 6/6 | n/a | 10.556 | 3.000 | 20471.500 | 0.041 |
| [2026-11-06-loop-v3](../bench/results/2026-11-06-loop-v3.jsonl) | webjit / cold | 6/6 | n/a | 7.108 | 2.000 | 4769.000 | 0.017 |
| [2026-11-06-loop-v3](../bench/results/2026-11-06-loop-v3.jsonl) | webjit / warm | 6/6 | n/a | 7.601 | 2.000 | 4751.000 | 0.014 |
| [2026-11-06-loop-v4](../bench/results/2026-11-06-loop-v4.jsonl) | agent-browser / cold | 6/6 | n/a | 10.939 | 3.500 | 24024.000 | 0.045 |
| [2026-11-06-loop-v4](../bench/results/2026-11-06-loop-v4.jsonl) | agent-browser / warm | 6/6 | n/a | 9.988 | 3.000 | 20550.000 | 0.041 |
| [2026-11-06-loop-v4](../bench/results/2026-11-06-loop-v4.jsonl) | webjit / cold | 6/6 | n/a | 8.200 | 2.000 | 4785.000 | 0.016 |
| [2026-11-06-loop-v4](../bench/results/2026-11-06-loop-v4.jsonl) | webjit / warm | 6/6 | n/a | 6.510 | 2.000 | 4601.500 | 0.012 |
| [2026-11-06-loop-v5](../bench/results/2026-11-06-loop-v5.jsonl) | agent-browser / cold | 6/6 | n/a | 10.601 | 3.000 | 20515.000 | 0.043 |
| [2026-11-06-loop-v5](../bench/results/2026-11-06-loop-v5.jsonl) | agent-browser / warm | 5/6 | n/a | 9.021 | 3.000 | 20419.000 | 0.040 |
| [2026-11-06-loop-v5](../bench/results/2026-11-06-loop-v5.jsonl) | webjit / cold | 6/6 | n/a | 7.614 | 2.000 | 4784.500 | 0.016 |
| [2026-11-06-loop-v5](../bench/results/2026-11-06-loop-v5.jsonl) | webjit / warm | 6/6 | n/a | 7.485 | 2.000 | 4622.500 | 0.012 |
| [2026-11-06-omw-real-v1](../bench/results/2026-11-06-omw-real-v1.jsonl) | agent-browser-real / cold | 27/35 | 0 | 34.930 | 9.000 | 89715.000 | 0.113 |
| [2026-11-06-omw-real-v1](../bench/results/2026-11-06-omw-real-v1.jsonl) | webjit-real / cold | 24/35 | 0 | 50.530 | 7.000 | 80464.000 | 0.135 |
| [2026-11-06-omw-verified-release](../bench/results/2026-11-06-omw-verified-release.jsonl) | agent-browser / cold | pending judge | 4 | 34.532 | 10.000 | 127600.000 | 0.129 |
| [2026-11-06-omw-verified-release](../bench/results/2026-11-06-omw-verified-release.jsonl) | webjit / cold | pending judge | 4 | 35.662 | 9.500 | 70574.000 | 0.110 |
| [2026-11-06-omw-verified](../bench/results/2026-11-06-omw-verified.jsonl) | agent-browser / cold | pending judge | 3 | 41.380 | 6.000 | 51737.000 | 0.077 |
| [2026-11-06-omw-verified](../bench/results/2026-11-06-omw-verified.jsonl) | webjit / cold | pending judge | 3 | 19.746 | 9.000 | 51886.000 | 0.062 |
| [2026-11-06-oneshot-v1-before-isolated](../bench/results/2026-11-06-oneshot-v1-before-isolated.jsonl) | webjit / cold | 30/30 | n/a | 10.268 | 2.000 | 6385.500 | 0.020 |
| [2026-11-06-oneshot-v1-before](../bench/results/2026-11-06-oneshot-v1-before.jsonl) | webjit / cold | 28/30 | n/a | 9.044 | 2.000 | 6226.500 | 0.019 |
| [2026-11-06-oneshot-v1-complete](../bench/results/2026-11-06-oneshot-v1-complete.jsonl) | webjit / cold | 30/30 | n/a | 7.221 | 2.000 | 6530.000 | 0.021 |
| [2026-11-06-oneshot-v1-final-isolated](../bench/results/2026-11-06-oneshot-v1-final-isolated.jsonl) | webjit / cold | 30/30 | n/a | 6.204 | 2.000 | 6373.000 | 0.019 |
| [2026-11-06-oneshot-v1-final](../bench/results/2026-11-06-oneshot-v1-final.jsonl) | webjit / cold | 27/30 | n/a | 7.771 | 2.000 | 6436.000 | 0.020 |
| [2026-11-06-oneshot-v1-omw-complete](../bench/results/2026-11-06-oneshot-v1-omw-complete.jsonl) | webjit / cold | pending judge | 6 | 35.365 | 7.500 | 57701.500 | 0.093 |
| [2026-11-06-oneshot-v1-omw-final-isolated](../bench/results/2026-11-06-oneshot-v1-omw-final-isolated.jsonl) | webjit / cold | pending judge | 6 | 29.742 | 7.000 | 52887.000 | 0.094 |
| [2026-11-06-oneshot-v1-omw-final](../bench/results/2026-11-06-oneshot-v1-omw-final.jsonl) | webjit / cold | pending judge | 6 | 33.081 | 7.500 | 57490.000 | 0.098 |
| [2026-11-06-oneshot-v1-omw](../bench/results/2026-11-06-oneshot-v1-omw.jsonl) | webjit / cold | pending judge | 6 | 24.231 | 6.500 | 46376.500 | 0.094 |
| [2026-11-06-oneshot-v1](../bench/results/2026-11-06-oneshot-v1.jsonl) | webjit / cold | 30/30 | n/a | 10.609 | 2.000 | 6449.000 | 0.020 |
| [2026-11-06-oneshot-v2-omw](../bench/results/2026-11-06-oneshot-v2-omw.jsonl) | webjit / cold | pending judge | 6 | 47.311 | 7.500 | 50672.000 | 0.088 |
| [2026-11-06-oneshot-v2-smoke](../bench/results/2026-11-06-oneshot-v2-smoke.jsonl) | webjit / cold | 29/30 | n/a | 11.492 | 4.000 | 17021.500 | 0.044 |
| [2026-11-06-real-smoke-headless-v1](../bench/results/2026-11-06-real-smoke-headless-v1.jsonl) | agent-browser / cold | 6/6 | n/a | 10.132 | 3.000 | 20580.500 | 0.041 |
| [2026-11-06-real-smoke-headless-v1](../bench/results/2026-11-06-real-smoke-headless-v1.jsonl) | webjit / cold | 6/6 | n/a | 9.174 | 2.000 | 6859.500 | 0.021 |
| [2026-11-06-real-smoke-v2](../bench/results/2026-11-06-real-smoke-v2.jsonl) | agent-browser-real / cold | 1/1 | n/a | 8.381 | 3.000 | 20528.000 | 0.044 |
| [2026-11-06-real-smoke-v2](../bench/results/2026-11-06-real-smoke-v2.jsonl) | webjit-real / cold | 3/3 | n/a | 6.486 | 2.000 | 6673.000 | 0.022 |
| [2026-11-06-real-smoke-v3](../bench/results/2026-11-06-real-smoke-v3.jsonl) | agent-browser-real / cold | 6/6 | n/a | 12.191 | 3.000 | 20741.500 | 0.042 |
| [2026-11-06-real-smoke-v3](../bench/results/2026-11-06-real-smoke-v3.jsonl) | webjit-real / cold | 5/6 | n/a | 7.867 | 2.000 | 6862.500 | 0.020 |
| [2026-11-06-smoke-verified](../bench/results/2026-11-06-smoke-verified.jsonl) | agent-browser / cold | 3/3 | n/a | 5.726 | 3.000 | 20377.000 | 0.040 |
| [2026-11-06-smoke-verified](../bench/results/2026-11-06-smoke-verified.jsonl) | agent-browser / warm | 3/3 | n/a | 6.253 | 3.000 | 20355.000 | 0.040 |
| [2026-11-06-smoke-verified](../bench/results/2026-11-06-smoke-verified.jsonl) | webjit / cold | 3/3 | n/a | 9.193 | 6.000 | 25842.000 | 0.031 |
| [2026-11-06-smoke-verified](../bench/results/2026-11-06-smoke-verified.jsonl) | webjit / warm | 3/3 | n/a | 8.385 | 3.000 | 20059.000 | 0.031 |
| [2026-11-06-typed-v1](../bench/results/2026-11-06-typed-v1.jsonl) | webjit-real / cold | 5/8 | 0 | 49.074 | 7.500 | 67518.500 | 0.122 |
| [2026-11-06-writes-fix-v1](../bench/results/2026-11-06-writes-fix-v1.jsonl) | webjit / cold | 30/30 | n/a | 8.047 | 2.000 | 8860.500 | 0.026 |
| [2026-11-07-determinism-v1](../bench/results/2026-11-07-determinism-v1.jsonl) | webjit / cold | 5/6 | n/a | 15.309 | 2.000 | 7852.500 | 0.025 |
| [2026-11-07-determinism-v1](../bench/results/2026-11-07-determinism-v1.jsonl) | webjit / warm | 6/6 | n/a | 17.477 | 3.000 | 13178.500 | 0.032 |
| [hardspeed-after](../bench/results/hardspeed-after.jsonl) | webjit-real / cold | 7/8 | 0 | 36.221 | 7.000 | 61228.000 | 0.098 |
| [hardspeed-before](../bench/results/hardspeed-before.jsonl) | webjit-real / cold | 6/8 | 0 | 61.597 | 8.500 | 63745.000 | 0.104 |

Hook stress tests, injected fault timings and profiles are separate from task-success scores. Those hook experiments describe the retired runtime; their raw task transcripts remain in the historical result directories. Graph and source extraction checks are recorded in [graph acceptance](GRAPH-WIRING-LIVE.txt) and [source acceptance](SOURCES-LIVE.txt); extraction/route availability is not judged task completion.

## What we do not claim

- A speed multiplier or accuracy score from the retired implementation applies today.
- Smoke substring passes prove every action, filter or answer correct.
- A selected hard-site cohort represents the full split, or incomplete judges establish a pass rate.
- Fewer turns guarantee lower wall time, cost or higher first-visit accuracy.
- Repeated requests always replay, or replay guarantees an unchanged page, fresh login or semantic correctness.
- No model calls inside replay means no host model calls, tokens or startup time.
- Platform sharing works on every site, theme or version, or a successful visit compiles every useful call.
- The source census measures task success, answer coverage or calibrated ranking probabilities.
- This text-only judge supplies a comparable score against screenshot agents or an official leaderboard result.
- Write contracts undo dispatched writes or replace the user's authorization.
