# Alternative-program race

`BDU_RACE=2` or `3` opts into racing the first planner call. Default is off.
The experiment uses whole DSL, the existing evidence contract and URL policy,
and a single Sonnet response containing complete alternatives separated by
`=== BDU ALTERNATIVE ===`. Fewer alternatives are accepted. Other flag values
leave racing off; Python/explore combinations are rejected explicitly.

Every candidate gets a fresh background Chromium tab in the same
profile, its own executor, requirement IDs, reads, guards and screenshot buffer.
The first evidence-contract return wins; remaining futures are aborted and drained
before their targets close. Existing final-answer, block and optional verifier
checks still run on the selected result. A syntactically valid citation does not
prove semantic relevance; unchanged offline judges assess task completion.

If every candidate deopts, rank by valid requirement citations reached at an
attempted return, then distinct current-program reads, then response order.
An EOF has no proven requirements unless a return was attempted. Re-entry retains
the selected executor, tab, requirements and values; all later calls use the normal
single-program streaming path. Registry replay/storage is bypassed for racing.
The planner cap remains twelve; one response counts once with gateway-reported
input, cache-read, cache-write and output usage. There is no N-times token estimate.

Each candidate has a 60-second setup/execution deadline. If all candidates fail
setup or time out, usage is retained and the planner continues in the original tab.
Owned targets are cleaned up on error as well as success; the harness additionally verifies popup/tab cleanup. Same-profile cookies/cache/storage remain shared.

`race_n`, `race_winner` (one-based, null for all-deopt), `race_outcome`, and
`race_programs` preserve sources, selected candidate, statuses, deopt/error reasons,
read/proof counts and observed navigation. `race_incidents` records target/setup/
execution/close failures, storage notifications and telemetry gaps. Cross-target
main-frame identity reuse is flagged. Storage notifications indicate shared-state
exposure, **not confirmed collisions**. Cookie/server-side collisions and causal
cross-tab navigation cannot be fully attributed by this telemetry; zero detected
incidents would not prove their absence. Cancelled programs retain cancellation
status; their unfinished reads/proofs are not exported as completed evidence.

## Measurement protocol

All 83 tasks from `bench/omw-easy.json`, off versus N=2, two paired repeats.
Task order is fixed; first arm alternates by task and reverses in repeat two.
First complete pair is run before repeat two. N=3 is optional within the 3.5-hour
budget. Only fresh arms on the same scratch browser are compared, never historical
results or the concurrent experiment on another port.

Build-3 patched Chromium, `--enable-agent-protocol`, scratch port 19235 and profile
`/tmp/bdu-race/profile`. Sonnet 5.5 agent/formatting model, unchanged Opus 5.5 A/B
judges with host observations, 12 planner calls, 180-second harness task deadline.
Registry, warm-first, SDK hints, atlas compilation and verifier are disabled.
Task failures, blocks, caps and judge errors stay in the denominator. Unknown
usage is reported separately rather than treated as actual zero usage.

The runner calls `bench/harness.py::run_one`, preserving the per-port lock,
load readings, task/binary identity and observations. Incremental judging resumes
without changing existing verdicts. Manifest pins the binary, harness, judges and
task file. Popup cleanup occurs after measured wall and is recorded per row.

Default flips only with complete paired repeats, judge B higher in both repeats,
median wall no higher, and tokens at most 1.6 times off. Partial coverage cannot
justify a flip. Repeated-run consistency is the intersection and union of passes
on the same tasks in both repeats, reported separately for A and B.

## Commands

Run from `.worktrees/race`; commits pushed before checks and measurement.
Credentials are inherited and never copied into artifacts.

```sh
git push origin race
cargo test
BDU_CDP=http://127.0.0.1:19235 cargo test -p bdu race_cancels_loser_and_retains_deopt_state -- --ignored
BDU_CDP=http://127.0.0.1:19235 cargo test -p bdu background_clicks_work_and_hidden_targets_reject_native_clicks -- --ignored
cargo build --release -p bdu
mkdir -p /tmp/bdu-race
cp /tmp/bdu-agent-b3/launch.sh /tmp/bdu-race/launch.sh
sed -i 's@/tmp/bdu-agent-b3/profile@/tmp/bdu-race/profile@g; s/19225/19235/g' /tmp/bdu-race/launch.sh
export WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000
/tmp/bdu-race/launch.sh > /tmp/bdu-race/browser.log 2>&1
env -u HARNESS_LOCK -u BDU_ENGINE -u BDU_ALLOW_URL_GUESS -u ANTHROPIC_API_KEY uv run --script bench/race.py --repeat 1 --deadline 1793847600
# Commit and push first-pair artifacts before repeat two.
env -u HARNESS_LOCK -u BDU_ENGINE -u BDU_ALLOW_URL_GUESS -u ANTHROPIC_API_KEY uv run --script bench/race.py --repeat 2 --deadline 1793848080
uv run --no-project python bench/race_report.py > bench/results/race/report.md
```

Judging is unchanged:

```sh
uv run --script bench/judge.py bench/results/race/off-r1.jsonl
uv run --script bench/judge.py bench/results/race/n2-r1.jsonl
# Likewise off-r2.jsonl and n2-r2.jsonl.
```

## Chromium visibility correction

The initial model-free read/cancellation fixture passed on `hidden:true` CDP targets,
but the first benchmark race failed native actions. A local button fixture isolated
the cause: background targets click successfully; `hidden:true` targets consistently
fail with `target did not become stable and visible` on build 3. Production therefore
uses the existing background-tab mechanism (`background:true`, no foreground activation)
in the off-screen scratch browser. These are not CDP hidden targets. Literal hidden
target support remains unavailable with this Chromium's native action readiness rule.

The short initial run and its interrupted in-flight task are diagnostic only,
retained under `bench/results/race-hidden-diagnostic/`. Acceptance restarts from
task one in both arms with the corrected runtime; no task-specific prompt tuning.

## Verification

`cargo test` passes: 275 passed, zero failed, 12 intentionally ignored. Two
model-free scratch-browser fixtures were then run explicitly: cancellation and
retained-state re-entry (including fewer-than-N alternatives), and background
click success versus the observed CDP-hidden native-action refusal. Both pass.
The initial visibility fixture failed before the background-tab correction; that
failure is retained with the diagnostic results. Other ignored live integration
tests were not run. `git diff --check` passes.

## Results

<!-- RACE_RESULTS -->
**Default stays off.** The complete first repeat loses eleven judge-B passes
(46 to 35 of 83), and median wall rises 58% (26.61 to 42.03 seconds). The default
rule has already failed. Repeat two is running for the consistency measurement;
its results must not be inferred from this first repeat.

| Repeat / arm | Rows | Judge A | Judge B | Median wall | Calls median / recorded total | Tokens median / recorded total | Usage rows |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1 / off | 83/83 | 37/83 | 46/83 | 26.61s | 6 / 529 | 72,891.5 / 8,684,278 | 80/83 |
| 1 / N=2 | 83/83 | 32/83 | 35/83 | 42.03s | 5 / 444 | 59,875 / 7,198,019 | 81/83 |

On the 80 tasks with usage in both arms, the planner-token ratio is **0.818x**
(7,100,245 / 8,684,278); matched first-call token ratio is **1.207x**. The
unmatched recorded-total ratio is 0.829x. Unknown usage is excluded, not treated
as actual zero usage; recorded totals are lower bounds. Median start load is
10.51 off and 11.51 N=2.

N=2: **18 won, 63 all-deopt, 2 without CLI JSON**. All 81 available races returned
two alternatives. Winners: candidate 1 seven times, candidate 2 eleven times.
Candidate statuses: 18 done, 134 deopt, 10 cancelled. Only **5/18 contract wins**
pass judge B, compared with **30/63 all-deopt continuations**. This is evidence
about this buffered, contract-first implementation, not about independent sampling
in general. The first response is buffered before execution, and fresh tabs reload
the entry page; the original tab remains available for setup-error fallback.

There are 30,453 recorded shared-storage notifications and no recorded target,
frame-isolation, setup, or per-program timeout errors in available CLI results.
Storage notifications are not confirmed collisions. Cookie/server-side effects,
causal cross-tab navigation, and telemetry from the two missing CLI results remain
unverified. All 166 attempted rows verified one blank page after cleanup.

Failures retained in the denominator: off has three execution errors and N=2 two.
Both fail the first Weather Network task on a redirect loop. Off additionally has
a gateway connection timeout on the Vancouver weather task. NBA fails on CDP
accessibility-tree timeouts off and the 180-second harness deadline N=2. Off has
two fail-closed judge errors; N=2 has none. Incomplete runs: 15 off, 13 N=2;
13 usage-bearing rows per arm reach the planner cap. No failed task or judge was
rerolled.

The short hidden-target diagnostic is excluded symmetrically. The browser stayed
running through that correction, retaining cookies/cache. Live-site changes,
shared profile state, concurrent load and judge errors remain confounds.

First-repeat artifacts were committed and pushed in `df3fded` before repeat two.
Both arms use the frozen runtime from `3579e80`; binary/harness/judge/task hashes
are in [manifest.json](../../bench/results/race/manifest.json).

**Not yet done:** repeat-two coverage and repeat consistency. N=3 is not scheduled
within the remaining wall budget. Final cleanup and the PR follow measurement.
<!-- END_RACE_RESULTS -->
