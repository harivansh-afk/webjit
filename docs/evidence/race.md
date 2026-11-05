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
uv run --script bench/judge.py bench/results/race/off-r2.jsonl
uv run --script bench/judge.py bench/results/race/n2-r2.jsonl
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
**Default stays off.** The complete first repeat loses eleven judge-B passes (46 to 35 of 83), and median wall rises 58% (26.61 to 42.03 seconds). The acceptance rule fails independently of the second repeat.

| Repeat / arm | Rows | Judge A | Judge B | Median wall s | Calls median / total | Tokens median / total | Usage rows |
|---|---:|---:|---:|---:|---:|---:|---:|
| off-r1 | 83/83 | 37/83 | 46/83 | 26.61 | 6.0 / 529 | 72891.5 / 8684278 | 80/83 |
| n2-r1 | 83/83 | 32/83 | 35/83 | 42.03 | 5 / 444 | 59875 / 7198019 | 81/83 |
| off-r2 | 52/83 | 27/52 | 24/52 | 25.61 | 6.0 / 337 | 72513.0 / 5004875 | 52/52 |
| n2-r2 | 52/83 | 23/52 | 25/52 | 39.19 | 4.0 / 276 | 45164.5 / 4321254 | 52/52 |

Consistency uses the same tasks present in all four arm/repeat datasets; missing judgments fail closed.

| Arm | Paired tasks | A both / at least once | B both / at least once |
|---|---:|---:|---:|
| off | 52/83 | 17 / 30 | 19 / 31 |
| n2 | 52/83 | 14 / 28 | 19 / 27 |

Repeat two stopped at the wall-budget cutoff. Consistency uses only the 52 tasks present in all four datasets; it is not a full-split repeatability estimate. 62 of the requested 332 task runs remain unrun. No missing run is counted as a measured failure. All attempted runs and failed judgments stay in their measured denominators.

Repeat 1: matched planner-token ratio **0.818x** over 80 known-usage pairs; matched first-call ratio **1.207x**. Recorded-total ratio 0.829x. Usage totals are lower bounds where CLI JSON is missing.

Repeat 2: matched planner-token ratio **0.863x** over 52 known-usage pairs; matched first-call ratio **1.201x**. Recorded-total ratio 0.863x. Usage totals are lower bounds where CLI JSON is missing.

| Repeat | Won | All deopt | Missing CLI JSON | Winner 1 / 2 | Candidate done / deopt / cancelled | Judge B among wins / all-deopt |
|---|---:|---:|---:|---:|---:|---:|
| 1 | 18 | 63 | 2 | 7 / 11 | 18 / 134 / 10 | 5/18 / 30/63 |
| 2 | 10 | 42 | 0 | 5 / 5 | 10 / 90 / 4 | 2/10 / 23/42 |

The first response is buffered before execution, and fresh tabs reload the entry page. The original tab is retained for setup-error fallback. These results concern this implementation; they do not isolate the effect of independent sampling. A contract win can still be semantically wrong. In repeat one, N=2 gains five judge-B passes but loses sixteen relative to off.

| Repeat / arm | Execution errors | Incomplete | Capped usage rows | Missing usage | Judge errors | Median start load |
|---|---:|---:|---:|---:|---:|---:|
| off-r1 | 3 | 15 | 13 | 3 | 2 | 10.51 |
| n2-r1 | 2 | 13 | 13 | 2 | 0 | 11.51 |
| off-r2 | 0 | 6 | 9 | 0 | 0 | 5.04 |
| n2-r2 | 0 | 7 | 7 | 0 | 1 | 5.08 |

Concurrency telemetry by repeat:

- Repeat 1: `{"shared_storage_notification": 30453}`. Returned alternative counts: `{"2": 81}`.
- Repeat 2: `{"shared_storage_notification": 17533}`. Returned alternative counts: `{"2": 52}`.

Storage notifications indicate shared-state exposure, **not confirmed collisions**. Cookie/server-side effects, causal cross-tab navigation and telemetry from missing CLI results remain unverified. Cleanup and usage audits are recorded in `bench/results/race/audit.json`. Per-program deopt reasons and sources remain in the JSONL files; aggregated deopt reasons are in `summary.json`.

Execution failures were retained without rerolls:

- First Weather Network task: redirect loops in both arms.
- Vancouver weather: gateway connection timeout in off.
- NBA: CDP accessibility-tree timeout in off; 180-second harness timeout in N=2.
- Judge errors: two in off/repeat one and one JSON-decode error in N=2/repeat two; all fail closed.

All 270 rows recorded one page after cleanup: 269 in the additional cleanup
check, one in the harness check only. No cleanup error was recorded. The final
browser process exited and `ss -ltn 'sport = :19235'` showed no listener.

The short hidden-target diagnostic is excluded symmetrically. The browser remained running through that correction, retaining cookies/cache. Live-site changes, shared profile state, concurrent load and judge errors remain confounds. All four arms use the same frozen runtime from `3579e80`; binary/harness/judge/task hashes are in [manifest.json](../../bench/results/race/manifest.json). First-repeat artifacts were committed and pushed in `df3fded` before repeat two.

**Not done:** full repeat-two coverage; N=3 measurement; literal CDP-hidden native-action support; exhaustive attribution of shared-state/cross-tab navigation collisions. No default flip or merge. Scratch browser shutdown and port closure were verified.

[PR #49](https://git.harivan.sh/harivansh-afk/browser-dom-use/pulls/49).
<!-- END_RACE_RESULTS -->
