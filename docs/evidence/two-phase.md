# Two-phase returns

<!-- CURRENT_RESULTS -->
## Final measured result

**Keep the default off.** The complete first pair loses five judge-B passes (41 to 36), despite a lower median wall. The second pair covers only 24/83 tasks per arm and is slower with completion enabled. The required default gate fails.

| Repeat / arm | Rows /83 | Judge A | Judge B | Median wall | Planner calls | Completion calls | Planner tokens | Completion tokens | Accepted / fallback | Usage rows |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 / off | 83 | 36/83 | 41/83 | 30.01s | 528 | 0 | 8,198,858 | 0 | 0 / 0 | 82/83 |
| 1 / on | 83 | 29/83 | 36/83 | 27.73s | 431 | 209 | 7,674,218 | 294,905 | 31 / 178 | 81/83 |
| 2 / off | 24 | 7/24 | 12/24 | 22.41s | 138 | 0 | 2,424,639 | 0 | 0 / 0 | 24/24 |
| 2 / on | 24 | 9/24 | 12/24 | 27.06s | 129 | 70 | 2,635,840 | 102,998 | 13 / 57 | 24/24 |

on-r1: completion acceptance 31/209 (14.8%); 178 fallbacks, including 163 explicit abstentions; 379477 ms recorded completion wall; 0 calls without provider usage.

on-r2: completion acceptance 13/70 (18.6%); 57 fallbacks, including 55 explicit abstentions; 131826 ms recorded completion wall; 0 calls without provider usage.

Default gate: OFF (gate not met or incomplete)

- off-r1: 1 execution errors; 1 rows missing usage; 0 rows missing wall; 0 rows not judged; 1 judge cells not graded; median load 2.12.
- on-r1: 2 execution errors; 2 rows missing usage; 1 rows missing wall; 0 rows not judged; 2 judge cells not graded; median load 2.245.
- off-r2: 0 execution errors; 0 rows missing usage; 0 rows missing wall; 0 rows not judged; 0 judge cells not graded; median load 26.78.
- on-r2: 0 execution errors; 0 rows missing usage; 0 rows missing wall; 0 rows not judged; 0 judge cells not graded; median load 26.665.

| Deopt | Off r1 | On r1 | Off r2 | On r2 |
|---|---:|---:|---:|---:|
| AssertionError | 49 | 34 | 7 | 9 |
| Blocked return | 1 | 2 | 1 | 1 |
| EOF without return | 269 | 203 | 80 | 63 |
| Guard failure | 6 | 0 | 2 | 0 |
| LookupError | 41 | 54 | 13 | 14 |
| Parse error | 0 | 1 | 0 | 0 |
| RuntimeError | 57 | 51 | 13 | 18 |
| Target missing | 7 | 2 | 0 | 0 |
| click had no effect on button "Mac menu" | 0 | 1 | 0 | 0 |
| click had no effect on link "Learning and Perception" | 1 | 1 | 1 | 1 |
| landed on an error page (Access Denied); go back and use the site's own navigation | 3 | 2 | 0 | 0 |
| landed on an error page (Department of Justice / Homepage / United States Department of Justice); go | 1 | 1 | 0 | 0 |
| landed on an error page (Just a moment...); go back and use the site's own navigation | 1 | 1 | 0 | 0 |
| landed on an error page (seatgeek.com); go back and use the site's own navigation | 4 | 0 | 0 | 0 |
| missing run_program | 18 | 7 | 0 | 0 |
| navigate to https | 3 | 2 | 0 | 1 |

Across recorded calls, **44/279 completions were accepted (15.8%)**, with **235 fallbacks**, including 218 explicit abstentions. Total recorded completion wall is 511,303 ms. Tokens include cached input and output. Counts and tokens are lower bounds where CLI usage is missing; no recorded completion response is missing provider usage. All saved rows have judgments. Three judge-B JSON failures remain fail-closed, without grade rerolls.

Repeat two is **partial**, with the identical first 24 tasks in both arms: **59 tasks per arm (118 runs) remain unmeasured**. A cleanup timeout stopped execution; the later resume reached the reserved deadline without starting another task. No full second-repeat claim is made. Concurrent host load was substantially higher in repeat two; compare arms within each repeat only.

Artifacts: [final report](../../bench/results/two-phase/report.md), [machine-readable summary](../../bench/results/two-phase/summary.json), [manifest](../../bench/results/two-phase/manifest.json).
<!-- END_CURRENT_RESULTS -->

`BDU_TWO_PHASE=1` enables a separate Haiku return-completion call for whole DSL
programs that reach EOF after executing a read. Default remains off because the paired gate failed. Hari approved Haiku 4.5 after the gateway rejected Haiku 5.5. Python and programs ending in failed actions, guards,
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
Failures stay in the attempted-task denominator (83 in repeat one, 24 in repeat two). Missing CLI JSON means unknown usage,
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
uv run --no-project python -m unittest discover -s bench -p test_two_phase.py
cargo build --release -p bdu
export WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000
# Copy /tmp/bdu-agent-b3/launch.sh, replacing only profile and port.
/tmp/bdu-two-phase/launch.sh > /tmp/bdu-two-phase/chromium.log 2>&1
uv run --script bench/two_phase.py --repeat 1 --deadline 1793836560
# Resume repeat one after cleanup interruption:
uv run --script bench/two_phase.py --repeat 1 --deadline 1793835900
# After saving and pushing the first pair:
uv run --script bench/two_phase.py --repeat 2 --deadline 1793835900
uv run --no-project python bench/two_phase_report.py > bench/results/two-phase/report.md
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
Harness: 34 passed. Cleanup-result persistence regression: 1 passed. The new executor regression checks completion acceptance with
current reads, no repeated surface calls, stale-read and failed-action refusal,
and invalid/duplicate citation rejection. Ignored live integration tests were not
run. The initial compile exposed a missing `Clone` derive in the completion
client; it was fixed and pushed before the successful full test run and release.

## Excluded diagnostics

The unavailable Haiku 5.5 diagnostic is preserved in [two-phase-unavailable](../../bench/results/two-phase-unavailable/). Hari then approved `claude-haiku-4-5-20251001`, which is the implemented default with `BDU_COMPLETION_MODEL` override. Diagnostic rows are excluded from the final comparison.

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

Repeat two stopped after task 24 (`47186fac8e7c7277af01144644eb4e0b`) on another extra cleanup timeout. The fix preserved this completed row before stopping. Both timeout tracebacks are retained as `cleanup-failure.txt` and `cleanup-failure-r2.txt` in the results directory. The same browser recovered, with no browser restart during final measurements. Other repeat-one failures were a planner connection timeout and an NBA task CDP `Accessibility.getFullAXTree` timeout.

Final saved repeat-two judgments were completed with:

```sh
BDU_CDP=http://127.0.0.1:19235 uv run --script bench/judge.py bench/results/two-phase/off-r2.jsonl
BDU_CDP=http://127.0.0.1:19235 uv run --script bench/judge.py bench/results/two-phase/on-r2.jsonl
```

The owned scratch Chromium was stopped and port 19235 verified closed. No additional benchmark calls were made after the measurement deadline. The remaining 118 runs and ignored live integration tests are not done.

PR: [#46](https://git.harivan.sh/harivansh-afk/browser-dom-use/pulls/46).
