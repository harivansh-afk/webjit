# Two-phase returns

<!-- CURRENT_RESULTS -->
## Current acceptance result

**Keep the default off.** Repeat one is complete: judge B drops from 41/83 to 36/83, so the accuracy gate fails. Repeat two is running within the remaining wall budget.

| Repeat / arm | Judge A | Judge B | Median wall | Planner calls | Completion calls | Planner tokens | Completion tokens | Accepted / fallback |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 / off | 36/83 | 41/83 | 30.01 s | 528 | 0 | 8,198,858 | 0 | 0 / 0 |
| 1 / on | 29/83 | 36/83 | 27.73 s | 431 | 209 | 7,674,218 | 294,905 | 31 / 178 |

Recorded completion acceptance is **31/209 (14.8%)**, with 178 fallbacks, including 163 explicit abstentions. Completion wall totals 379,477 ms. Planner calls have medians 5.5 off and 4 on among rows with usage.

Counts/tokens are recorded lower bounds: CLI usage is missing for one off row and two on rows. The lost cleanup row has unknown wall; the on median uses 82 known values, while all 83 attempts remain in score denominators. Judge B has one invalid-JSON failure off and two on; no grades were rerolled.

Full first-pair snapshot: [report](../../bench/results/two-phase/repeat1-report.md), [summary](../../bench/results/two-phase/repeat1-summary.json).
<!-- END_CURRENT_RESULTS -->

`BDU_TWO_PHASE=1` enables a separate Haiku return-completion call for whole DSL
programs that reach EOF after executing a read. Default remains off pending the complete paired gate. Hari approved Haiku 4.5 after the gateway rejected Haiku 5.5. Python and programs ending in failed actions, guards,
or invalid explicit returns retain their existing planner re-entry.

The planner may stop after its reads when it cannot yet write the return; it
still writes its own return when possible. The completion receives only the goal,
stable require IDs, current-program read variables (32 maximum, 4,000 characters
per value, 16,000-character aggregate excerpt budget), passing guards, URL and
title. It defaults to `claude-haiku-4-5-20251001` (override with `BDU_COMPLETION_MODEL`), streaming, explicitly disabled thinking, no
browser tools and a 20-second deadline. It emits only `return … proved r1=var` or
abstains. The existing citation-grounded return validator checks the result
without resetting provenance or replaying reads. Missing/empty/stale/duplicate/
unknown citations retain their existing rejection behavior. Normal raw-dump,
blocked-page and screenshot checks still apply. Rejected candidates, abstentions
and transport errors fall back to the normal Sonnet continuation.

Requirement labels remain opaque: syntactic citations do not prove semantic
entailment. The unchanged judges assess the answer against the goal and observed
execution. Completion does not bypass those limits or repair failed browser work.

Completion calls, input/output tokens, elapsed milliseconds, accepted returns and
fallbacks are separate from planner accounting. Input includes cache reads/writes.
A completion is accepted only when it becomes the terminal answer. The 12-call
cap counts planner calls; each eligible planner EOF can incur at most one
completion. A timeout may have unreported provider usage. The trace retains the
completion source, contract acceptance and failures; the harness also exports
host read observations to judge B. EOFs resolved by completion are routed before
planner deopt recording and therefore do not appear in the planner histogram.

## Protocol

All 83 original goals in `bench/omw-easy.json`, two repeats each, paired by task.
Repeat one completes before repeat two. First arm alternates per task and reverses
in repeat two. Same binary and private build-3 Chromium for both arms, port 19235,
profile `/tmp/bdu-two-phase/profile`, `--enable-agent-protocol`. Sonnet 5.5 agent,
Opus 5.5 judges A and B from unchanged `bench/judge.py`, observations included,
12 planner calls and 180-second task timeout. Registry, SDK brief, atlas compilation,
warm-first and other verifiers are disabled. No historical rows are compared.

Each row records host load, binary hash, task hash, model, traces and usage.
`bench/results/two-phase/manifest.json` pins binary/harness/judge/task hashes.
The runner uses `bench/harness.py::run_one`, including its per-port browser lock,
ordinary cleanup and accounting, then invokes `bench/judge.py` incrementally.
Failures stay in the full-83 denominator. Missing CLI JSON means unknown usage,
not zero actual usage. Live sites, shared cache/cookies and concurrent host/provider
load remain limitations even with paired ordering.

Default flips only with complete coverage and judge B no lower in **each** repeat
and median wall lower in **each** repeat. Partial repeats cannot justify a flip.

## Commands and verification

All commands run from `.worktrees/two-phase`; code was committed and pushed before
checks and measurement. Credentials are inherited, never stored in artifacts.

```sh
git push origin two-phase
cargo test
uv run --no-project python -m unittest discover -s bench -p test_harness.py
cargo build --release -p bdu
export WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000
# Copy /tmp/bdu-agent-b3/launch.sh, replacing only profile and port.
/tmp/bdu-two-phase/launch.sh > /tmp/bdu-two-phase/chromium.log 2>&1
uv run --script bench/two_phase.py --repeat 1 --deadline 1793836560
# After saving and pushing the first pair:
uv run --script bench/two_phase.py --repeat 2 --deadline 1793835900
uv run --no-project python bench/two_phase_report.py
git diff --check
```

Measurements stop by 2026-11-04 23:45 UTC, reserving report and cleanup time within the original three-hour budget
for reporting and cleanup. The runner invokes unchanged judging as:

```sh
uv run --script bench/judge.py bench/results/two-phase/off-r1.jsonl
uv run --script bench/judge.py bench/results/two-phase/on-r1.jsonl
# Likewise off-r2.jsonl and on-r2.jsonl.
```

`cargo test`: 274 passed, 10 intentionally ignored, zero failures.
Harness: 34 passed. The new executor regression checks completion acceptance with
current reads, no repeated surface calls, stale-read and failed-action refusal,
and invalid/duplicate citation rejection. Ignored live integration tests were not
run. The initial compile exposed a missing `Clone` derive in the completion
client; it was fixed and pushed before the successful full test run and release.

## Unavailable-model diagnostic (superseded)

The original attempt kept the default off because the requested model was unavailable.
The configured endpoint returns HTTP 400 for `claude-haiku-5-5`:
`{"type":"error","error":{"type":"invalid_request_error","message":"unknown provider for model claude-haiku-5-5"}}`.
Its authenticated `/v1/models` list includes `claude-haiku-4-5-20251001` but no
Haiku 5.5. No alternate model was silently substituted. `BDU_COMPLETION_MODEL`
now permits an explicit override; the requested 5.5 ID remains the default.
The runner preflights model availability before spending further benchmark calls.

The run was interrupted after three paired tasks. All six saved rows were judged
with observations; the interrupted fourth task was not persisted and is not
included. Raw rows, judgments, hashes and summary are preserved in
[`two-phase-unavailable`](../../bench/results/two-phase-unavailable/).
These are **diagnostic results, not an easy-83 acceptance comparison**. Remaining
80 tasks in repeat one and all 83 in repeat two were not measured. Scores below
use the three observed tasks, not a misleading full-83 claim.

| Repeat / arm | Measured tasks | Judge A | Judge B | Median wall | Planner calls | Completion calls | Planner tokens | Completion tokens | Accepted / fallback |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 / off | 3/83 | 0/3 | 1/3 | 19.13 s | 17 | 0 | 208,974 | 0 | 0 / 0 |
| 1 / on | 3/83 | 1/3 | 1/3 | 21.19 s | 17 | 10 | 311,145 | 0 | 0 / 10 |
| 2 / off | not run | — | — | — | — | — | — | — | — |
| 2 / on | not run | — | — | — | — | — | — | — | — |

Completion acceptance: **0/10 (0%)**; all ten failed at transport and correctly
fell back. Total recorded completion time was 5 ms (integer milliseconds per
request), with zero provider usage reported. This is not evidence about Haiku's
answer quality or latency. Planner input/output: off 204,134 / 4,840; on
305,673 / 5,472. All six persisted rows have CLI usage and judge results; no judge
API/schema errors occurred. One task in each arm exhausted the planner cap and
has an incomplete verdict. Median start load: off 11.57, on 8.67.

| Planner deopt category | Off repeat 1 | On repeat 1 |
|---|---:|---:|
| EOF without return | 7 | 10 |
| Guard failure | 1 | 0 |
| LookupError | 1 | 0 |
| RuntimeError | 4 | 4 |
| missing run_program | 2 | 0 |
| AssertionError | 0 | 1 |

The final code was again committed/pushed, then `cargo test` and the release build
passed after adding the explicit model override and model-request regression.
That test verifies the small completion prompt, absence of tools, disabled
thinking, and unchanged planner request. This final binary has not had a valid
model-backed completion acceptance run.

Additional commands actually run:

```sh
# Finish judging every persisted diagnostic row:
uv run --script bench/judge.py bench/results/two-phase/off-r1.jsonl
# Preserve interrupted experiment, never mix it into a fresh model comparison:
mv bench/results/two-phase bench/results/two-phase-unavailable
uv run --no-project python bench/two_phase_report.py --results-dir bench/results/two-phase-unavailable
```

At that interruption, the full 83-task pair, repeat two and accepted live Haiku completion were not measured. The approved continuation below supersedes the model-availability blocker. Diagnostic rows are excluded from the fresh comparison.

PR: [#46](https://git.harivan.sh/harivansh-afk/browser-dom-use/pulls/46).
The private port-19235 Chromium was stopped after preserving the diagnostic run.

## Approved Haiku 4.5 continuation

On 2026-11-04, Hari approved `claude-haiku-4-5-20251001` as the default completion
model. `BDU_COMPLETION_MODEL` remains an explicit override. The unavailable-model
rows above remain a separate diagnostic artifact and are never reused for the
fresh acceptance run in `bench/results/two-phase/`. The fresh run repeats the
same 83-task protocol, one complete paired repeat before the second.

### Output-grammar correction before acceptance

The first Haiku 4.5 attempt revealed a generic completion-format defect: the
model often emitted literal `ANSWER`, invented proof variable names, or appended
justifications. None of the first 39 attempts was accepted. This interrupted
calibration is preserved under `bench/results/two-phase-format-calibration/`;
its rows and partial judgments are excluded from acceptance. One generic prompt
correction clarifies that browser actions already ran, shows the exact input/read
shape, requires exact existing proof names and prohibits literal placeholders or
trailing explanation. A neutral lamp-price example contains no benchmark facts.
A streamed live syntax probe returned `return The lamp costs $12. proved r1=price`.
The final paired measurement restarts from task one with the corrected prompt;
no further prompt tuning is performed during acceptance.

### Cleanup interruption

After on-arm task `bb518416a786fdb9b9bbf0c78515595e` (task 63), extra tab-cleanup
verification timed out before the runner persisted the returned harness row.
The same Chromium process recovered and its original blank tab was present; no
browser restart occurred. The lost task is retained as an explicit failed row
with unknown outcome, wall and usage, not rerun. Its cleanup traceback is saved.
The runner now persists the row even if extra cleanup fails, then stops. Harness,
judges, binary and prompt are unchanged. Median wall excludes this unknown value,
and incomplete wall coverage cannot justify a default flip.
