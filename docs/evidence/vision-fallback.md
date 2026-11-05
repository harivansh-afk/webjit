# Vision fallback: second deopt and typed JSON actions

PR [#51](https://git.harivan.sh/harivansh-afk/browser-dom-use/pulls/51), branch
`vision-fallback`, worktree `.worktrees/vision-fallback`. Default remains **OFF**;
`BDU_VISION_FALLBACK=1` enables the experiment. No main checkout changes, merge,
or deployment are included.

## Revised mechanism

The trigger is **only the second task deopt, of any reason**. A first
`program ended without return` does not trigger vision, with or without navigation.
Before the trigger, the existing planner prompt, streaming execution and viewport
are unchanged. The expected one-third trigger share is a hypothesis, not a threshold
used to select or exclude tasks.

Each visual call sends Sonnet 5.5 the goal, stable requirements and proof status,
host reads, action history, latest failure, current compact text/refs, and a fresh
1280x900 viewport JPEG at quality 70. Earlier screenshots are not resent. The
browser uses native executor primitives and settle. Each reply is one
`browser_action` tool call containing a single JSON object, for example:

```json
{"action":{"type":"click","ref":12}}
```

The strict union has seven variants:

| Type | Typed fields in `action` |
|---|---|
| `click` | `ref`: positive integer below 1,000,000 |
| `type` | `ref`: integer, `text`: string; never submits |
| `press` | `key`: nonempty single-line string |
| `scroll` | `pixels`: signed integer |
| `navigate` | `url`: nonempty single-line string; existing seen-href policy applies |
| `read` | `name`: identifier, `selector`: one target or `/regex/`, `all`: boolean |
| `done` | `answer`: string, `proofs`: nonempty array of `{requirement, value}` citations |

The JSON schema rejects extra fields; host deserialization also rejects wrong
field types and unknown fields. Host checks validate refs, names, proof IDs,
duplicate citations and single-read selectors. The host constructs exactly one
executor statement, never executes model-supplied DSL, and maps `done` to the
unchanged `return … proved` contract. Tool prose/multiple calls cannot add actions.

On a format rejection, no action executes. The next call receives the validation
error and rejected object for **one correction attempt**. A second consecutive
format rejection stops the task; a valid corrected reply clears the retry state.
`vision_format_retries` counts correction calls actually attempted, including a
correction that subsequently fails transport. `vision_format_rejections` counts
received replies rejected by the host; `vision_format_responses` is the received
reply denominator. The rate includes initial and correction replies. Transport
failures without a reply are reported separately.

The ten-vision-call and twelve-total-call caps include correction attempts.
Screenshots, tokens and calls for corrections use the same accounting as other
visual calls. Capture/transport/observation failures preserve available accounting;
earlier CLI failures and harness timeouts may still leave usage unknown.

Vision begins a fresh evidence scope, retains requirement labels and uses the goal
as a requirement if none were declared. Only host page-text reads in that scope can
ground a return. Reads survive steps/navigation; inherited planner variables and
screenshots are not proof reads. Requirements remain unproven until a return passes
the existing contract. The screenshot chooses actions; it never supplies answer
facts. The offline judges still assess semantic relevance and completion.

## Revised paired measurement

One new off/on pair on all 83 original `bench/omw-easy.json` tasks. Both arms use
runtime `1edd480` and the same build-3 patched browser, profile and port 19234.
The pair started after the accepted-schema probe; its release binary stays fixed.
The manifest pins binary, harness, judge and task hashes. Earlier experimental
controls are not substituted. The current harness/judges include main's trajectory
recording integration; judge prompts and observation protocol are unchanged.

The paired runner calls `bench/harness.py::run_one`; unchanged `bench/judge.py`
uses Opus 5.5 judges A/B, with B receiving bounded host observations. Agent is
Sonnet 5.5, cap twelve calls, timeout 180 seconds. Off/on order alternates per task.
Registry, warm-first, SDK hints, atlas and additional verifiers remain disabled.
The same offscreen browser/profile from the prior experiment is reused; shared
cookies/cache and concurrent host/provider load remain limitations.

Failed/blocked/ungraded tasks stay in the attempted-task denominator. Triggered
subsets use on-arm state and match exact task IDs off; unknown trigger state stays
outside subsets. Missing usage is unknown, never a measured zero. Token totals
include cached input and output. Vision image bytes are fresh decoded JPEG payloads;
legacy planner attachment bytes exclude retransmissions.

The revised pair completed all **166 attempts**. The format target was met:
**7/457 replies rejected (1.53%), seven correction calls**, with each correction
followed by a schema-valid action. Judge B tied at **41/83** under the unchanged
fail-closed protocol; **four on-arm B cells were ungraded JSON parse errors**.
This is an observed score tie, not proof of equal underlying task accuracy.
Median wall rose by 4.28 seconds (29.75 to 34.03). Default remains **OFF**.

Triggering was **73/83 (88.0%)**, not roughly one third. All 73 transitions followed
exactly two planner calls, verified from the rows. Ordinary missing-return
exploration is still a deopt in this loop: 47 triggers were second missing-return
deopts and 26 had other reasons. Removing the first-deopt clause delayed fallback
but did not make this trigger selective on the split.

| Arm | Attempted | Judge A | Judge B | Median wall s | Calls median / total | Planner tokens | Vision tokens | Vision JPEG bytes | Triggered | CLI usage rows |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| off | 83/83 | 41/83 | 41/83 | 29.75 | 6.00 / 564 | 9,112,919 | 0 | 0 | 0/83 | 82/83 |
| on | 83/83 | 27/83 | 41/83 | 34.03 | 7.00 / 622 | 1,129,391 | 4,481,875 | 43,643,474 | 73/83 | 83/83 |

Triggered subset (73 matched tasks): judge B **off 34, on 34**. Selected by on-arm trigger state, paired to the same IDs off.

On-arm trigger share: **88.0%** (all trigger states known). JSON format rejections: **7/457 (1.53%)**; **7 correction calls**. Every correction counts toward the 12-call/10-vision-call caps. Denominator is received vision replies, including correction replies; transport failures without a reply are separate.

Second-deopt trigger reasons: 47 missing-return deopts, 26 other deopts.

Non-triggered matched tasks: 10; median wall off 15.11 s, on 7.55 s, delta -7.56 s. This is a selected stochastic subset, not an isolated overhead measurement.

off: 1 execution errors; 1 rows without CLI accounting; 0 vision capture/transport/observation failures; 0 calls without provider usage; 17 tasks reaching 12 calls; 0 incomplete ten-vision-call caps; 0 unjudged rows; 0 ungraded judge cells (A: 0, B: 0); 17,006 legacy planner JPEG attachment bytes (retransmissions not counted).

on: 0 execution errors; 0 rows without CLI accounting; 7 vision capture/transport/observation failures; 0 calls without provider usage; 19 tasks reaching 12 calls; 13 incomplete ten-vision-call caps; 0 unjudged rows; 4 ungraded judge cells (A: 0, B: 4); 0 legacy planner JPEG attachment bytes (retransmissions not counted).

Observed judge B: off 41, on 41. Ungraded cells are failed closed, not treated as completed assessments.

Default: **OFF**. This revised design has one paired repeat; the original default-flip requirement needs improvement on two repeats plus the matched non-triggered timing gate. Earlier-design repeats cannot supply the second repeat. Errors/blocks/ungraded judgments remain in the attempted-task denominator; token/image totals exclude unknown usage and are lower bounds.


The matched non-triggered median difference (-7.56 s) also fails the specified
absolute one-second gate. These ten tasks were selected by on-arm behavior and
had different off-arm planner trajectories; the comparison does not isolate the
cost of checking the flag. The before-trigger code path remains unchanged.

Failures retained in the denominator: one off-arm three-second CDP discovery
timeout, six on-arm 30-second screenshot timeouts, one on-arm accessibility-tree
timeout, and four on-arm B JSON parse failures. The accessibility failure retained
its CLI accounting. No task in the fresh pair was rerun and no valid judgment was
rerolled. Missing off-arm usage stays unknown. No failed observation was used as
proof of a completed task.

Artifacts: [full report](../../bench/results/vision-fallback-v2/report.md),
[summary and paired IDs](../../bench/results/vision-fallback-v2/summary.json),
[pinned manifest](../../bench/results/vision-fallback-v2/manifest.json),
[off raw](../../bench/results/vision-fallback-v2/off-r1.jsonl),
[on raw](../../bench/results/vision-fallback-v2/on-r1.jsonl),
[off judged](../../bench/results/vision-fallback-v2/off-r1.judged.jsonl),
[on judged](../../bench/results/vision-fallback-v2/on-r1.judged.jsonl),
[retry probe](../../bench/results/vision-fallback-v2/retry-probe.json),
[schema-only probe](../../bench/results/vision-fallback-v2/schema-probe.json), and
[rendering log](../../bench/results/vision-fallback-v2/visibility.txt).


Default policy is unchanged: improvement on **two** full paired repeats, plus
absolute matched non-triggered median wall difference at most one second in both.
This revision has only one requested pair; earlier-design pairs cannot count as
its second repeat.

## Schema compatibility failure, retained separately

The first revised attempt exposed a gateway incompatibility: it rejects a
top-level `oneOf`. It was stopped with five saved off and five saved on rows;
an in-flight task was interrupted. These incomplete diagnostic rows are preserved
in [vision-fallback-v2-schema-rejected](../../bench/results/vision-fallback-v2-schema-rejected/)
and excluded from the fresh pair. A schema-only probe then established that this
model also rejects forced `tool_choice`. Nesting the strict union under `action`
and using prompt-directed tool selection succeeded, returning
`{"action":{"type":"scroll","pixels":700}}`. No browser action executed in the
probe. The measured pair restarts both arms with the accepted schema; no failed
task from the fresh pair is selectively rerolled.

## Rendering and validation

The scratch browser is build-3 patched Chromium, `--enable-agent-protocol`, visible
offscreen window, profile `/tmp/bdu-vision/profile`, port 19234. Literal
`hidden:true` targets timed out on capture in the original diagnostic, and a later
native-availability check failed for them. Ordinary offscreen tabs passed capture
at 1280x900 and native click changed fixture text to `123`. That fixture passed
again before this revised pair. A separate prior headless scroll probe produced
six captures with byte-identical clipped/default pairs; it does not establish
why some real sites time out.

Current runtime tests: **284 passed, 12 ignored** (`cargo test`). Python suite:
**67 passed, one skipped**. The separate offscreen fixture passed. Other ignored
live tests were not run. Tests cover second-deopt-only triggering, all seven JSON
actions, wrong types, unknown fields, multiple actions, string injection, host-read
proof provenance, and retained observation-failure accounting. An initial test
compile error was fixed before the accepted-schema build/tests and measurement.

After measurement, a local fake streaming provider and real scratch-browser
fixture exercised the same release binary without model tokens. All three cases
passed: one invalid JSON action corrected into a host read and proven answer
(five total calls, one retry); two invalid actions stop after one retry (four
calls); an exhausted three-call cap prevents a correction (zero retries). The
probe also verifies that the first two calls remain whole-program planner calls
after initial navigation, that the validation error reaches the correction call,
and that image/token/retry accounting includes the rejected reply. Its synthetic
usage is excluded from benchmark totals.

All four raw/judged files have 83 unique matching task IDs. Available rows respect
the twelve-call/ten-vision-call caps; retries do not exceed rejections, and planner
plus vision tokens reconcile with input/output totals. Every triggered row has
exactly two planner calls. Binary, harness, judge and task hashes still match the
manifest after measurement. No runtime changes were made after `1edd480`.

## Exact commands

Run from `/home/rathi/Documents/Git/browser-dom-use/.worktrees/vision-fallback`.
Every implementation change was committed and pushed before testing/measurement.
Credentials were inherited, never printed or stored. No forbidden port was used.

```sh
git push origin vision-fallback
cargo test > /tmp/bdu-vision-tests-v2-final.log 2>&1
cargo build --release -p bdu > /tmp/bdu-vision-build-v2-final.log 2>&1
BDU_CDP=http://127.0.0.1:19234 uv run --no-project --with selectolax python -m unittest discover -s bench -p 'test_*.py'
# Launcher copied earlier from /tmp/bdu-agent-b3/launch.sh; profile/port changed only.
export WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000
/tmp/bdu-vision/launch.sh > /tmp/bdu-vision/browser-v2.log 2>&1
BDU_CDP=http://127.0.0.1:19234 cargo test -p bdu vision_capture_visibility -- --ignored --nocapture
# Accepted-schema fresh pair:
env -u HARNESS_LOCK -u BDU_ENGINE -u BDU_ALLOW_URL_GUESS -u ANTHROPIC_API_KEY uv run --script bench/vision_fallback.py --repeat 1 --deadline 1793876700 --output bench/results/vision-fallback-v2 > /tmp/bdu-vision/pair-v2-final.log 2>&1
uv run --no-project python bench/vision_report_v2.py > bench/results/vision-fallback-v2/report.md
# After the pair and judgments finish; no real provider calls:
uv run --script bench/vision_retry_probe.py --output bench/results/vision-fallback-v2/retry-probe.json
# After verifying the owned browser PID's exact profile/port:
kill -TERM 613179
# Judges are invoked incrementally by the paired runner:
BDU_CDP=http://127.0.0.1:19234 uv run --script bench/judge.py bench/results/vision-fallback-v2/off-r1.jsonl
BDU_CDP=http://127.0.0.1:19234 uv run --script bench/judge.py bench/results/vision-fallback-v2/on-r1.jsonl
```

The 2.5-hour budget started at 08:45 UTC on 2026-11-05, ending 11:15 UTC.
The runner deadline is 11:05 UTC (1793876700), reserving ten minutes for reporting
and cleanup; it stops starting tasks 190 seconds before that deadline.

## Historical design, not a control for this pair

The earlier first-deopt-after-navigation/DSL design produced B off/on 42/36 and
42/33, triggered at least 91.6%/88.0%, and had 55/47 rejected action replies.
Its default stayed off. [Original full report](../../bench/results/vision-fallback/report.md)
and raw/judged rows remain intact. Those results measured runtime `47aa0be` before
later accounting hardening/main integration and do not evaluate the revised design.

## Outstanding work

The owned browser (PID 613179) was stopped after the retry checks; port 19234 is
closed. No VMs or snapshots were created. The full pair, local checks and reporting
finished within the 2.5-hour budget.

Unresolved: six real-site screenshot timeouts, one accessibility timeout, and four
ungraded on-arm B cells. Literal hidden targets remain unsupported. No second
revised pair, merge into main or deployment is included. PR #51 is updated with
this revision and its measured limitations.
