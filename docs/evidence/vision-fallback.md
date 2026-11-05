# Vision fallback after deopt

`BDU_VISION_FALLBACK=1` switches a task from the existing streamed whole-program
planner to a bounded screenshot step loop. Default remains off: judge B declined in both paired repeats. Worktree `.worktrees/vision-fallback`, branch `vision-fallback`, base
`6af3561`; concurrent work on main is not part of this control.

The trigger is the second deopt of any reason, or the first exact `program ended
without return` after navigation (including initial goal navigation). Before the
trigger the planner prompt, streaming executor and browser viewport are unchanged.
Each visual turn sends Sonnet 5.5 the goal, stable requirement IDs and contract
status, host read values, action history, latest failure, a fresh compact page brief
with refs, and a fresh 1280x900 viewport JPEG at quality 70. No earlier images are
resent in the vision conversation. Tool output is buffered and validated before
execution: one current-ref click, ref fill, key, scroll, seen-link navigation,
page-text read, or proof-bearing return. Multiple actions, Python, declarations,
select, guards, data operations and screenshots are rejected without execution.

Vision is one interactive evidence scope. Entry retains requirement labels and
starts fresh read provenance; if no planner requirements exist, the whole goal is
the requirement. Only host page-text reads inside the interactive scope can ground
its return. Those reads survive the individual steps and navigation. Variables
inherited from the planner and screenshots are not proof reads. Existing executor
return validation and final raw-dump/block checks still apply. Requirement status
is explicitly unproven until a return passes the contract; nonempty reads alone
are not semantic proof. The offline judges assess relevance and task completion.

At most ten visual calls and twelve total planner-plus-vision calls run per task.
A vision transport/capture error stops with an explicit diagnostic and preserves
prior accounting. Provider usage for a failed request may be unknown. Standard
planner errors and harness timeouts can still lose the CLI JSON, as in main; those
rows have unknown usage and trigger state rather than measured zero usage.

Run JSON and harness rows expose `vision_triggered`, `vision_steps`,
`vision_trigger_reason`, `vision_image_bytes`, `planner_tokens`, and `vision_tokens`.
Token totals include uncached input, cache reads/writes, and output. Vision image
bytes are decoded JPEG payload bytes sent on visual calls (one fresh image per
call); existing planner screenshot accounting remains in `bdu.screenshot_bytes`.

## Rendering check

Literal CDP `hidden:true` targets failed `Page.captureScreenshot` with a ten-second
deadline on build 3. A background tab in the visible offscreen window rendered the
fixture correctly at 1280x900 and a native click changed its button text to `123`.
The screenshot was visually inspected. The benchmark therefore uses ordinary
background/foreground tabs in that offscreen window, not literal hidden targets.
The browser uses only port 19234 and profile `/tmp/bdu-vision/profile`.

The initial hidden-target fixture failed, then the diagnostic was made tolerant
of that observed unsupported case so it also verifies the working offscreen path.
No benchmark data was produced by either model-free fixture.

## Protocol

All 83 original goals in `bench/omw-easy.json`, flag off/on, two repeats, same
scratch build-3 patched Chromium with `--enable-agent-protocol`. Arm order
alternates per task and reverses in repeat two. The first pair completes before
starting repeat two. Only this job's fresh rows enter comparisons. Sonnet 5.5 agent,
unchanged Opus 5.5 judges A and B with host observations, 12-call cap, 180-second
task timeout. Registry, warm-first, SDK hints, atlas compilation and additional
verifiers are disabled. The paired runner calls `bench/harness.py::run_one`,
retaining per-port locking, original task text, cleanup, traces and host load.
`bench/judge.py` runs incrementally without rerolling valid judgments.

The manifest pins binary, harness, judge and task hashes. Failed/blocked/ungraded
tasks stay in the attempted-task denominator. The triggered subset is selected
by on-arm trigger state and compared to the exact same IDs off. The non-triggered
wall comparison uses the same pairing. Unknown trigger state is excluded from
subsets and reported separately. Shared browser cookies/cache and concurrent
host/provider load remain limitations; this is not an official visual WebJudge
score.

Default flips only if both full repeats have higher judge B, and matched
non-triggered median wall changes by at most one second in each repeat. Missing
coverage or an empty matched non-triggered subset cannot justify the flip. Unknown
usage is reported separately, never counted as measured zero. Judge errors remain
fail-closed in the accuracy counts.

## Results

All four arms attempted all 83 tasks once (332 total). Default stays **OFF**:
judge B fell by six tasks in repeat one and nine in repeat two. The fallback
triggered on at least 91.6% and 88.0% of tasks, respectively; it was not selective
on this split. Both triggered-subset comparisons also declined.

| Repeat / arm | Rows /83 | Judge A | Judge B | Median wall s | Calls median / total | Tokens median / total | Planner tokens | Vision tokens | Vision JPEG bytes | Triggered | Usage rows |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| off-r1 | 83 | 36/83 | 42/83 | 32.49 | 6.00 / 577 | 85,367.00 / 9,898,227 | 9,898,227 | 0 | 0 | 0/83 | 82/83 |
| on-r1 | 83 | 30/83 | 36/83 | 33.23 | 8.00 / 620 | 55,760.00 / 5,135,768 | 692,909 | 4,442,859 | 46,564,768 | 76/83 | 81/83 |
| off-r2 | 83 | 38/83 | 42/83 | 30.24 | 6.00 / 524 | 79,144.50 / 8,117,216 | 8,117,216 | 0 | 0 | 0/83 | 78/83 |
| on-r2 | 83 | 30/83 | 33/83 | 28.60 | 7.50 / 596 | 57,440.00 / 4,975,731 | 645,339 | 4,330,392 | 44,822,590 | 73/83 | 78/83 |

Subsets are selected by **on-arm** trigger state, then paired to the same task IDs off. Unknown trigger state is excluded from subsets; the overall trigger fraction is a lower bound when state is unknown. All attempted tasks, including blocks/errors, stay in the main denominator. Tokens include cached input and output; usage totals are lower bounds where CLI JSON is missing.

| Repeat | Triggered pairs | B off | B on | Non-triggered pairs | Median wall off | Median wall on | Delta s |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | 76 | 38 | 32 | 5 | 30.41 | 8.58 | -21.83 |
| 2 | 73 | 38 | 31 | 5 | 10.43 | 7.36 | -3.07 |

Default decision: **OFF: required two-repeat gate failed or is incomplete**.

off-r1: 1 execution errors; 1 rows without CLI accounting; 0 vision transport/capture errors; 0 calls without provider usage; 14,368 legacy planner JPEG attachment bytes (retransmissions not counted); 0 rejected action formats; 18 runs reaching 12 calls; 0 vision-step caps; 0 unjudged rows; 0 ungraded judge cells; median host load 1.29.

on-r1: 2 execution errors; 2 rows without CLI accounting; 4 vision transport/capture errors; 0 calls without provider usage; 0 legacy planner JPEG attachment bytes (retransmissions not counted); 55 rejected action formats; 15 runs reaching 12 calls; 23 vision-step caps; 0 unjudged rows; 0 ungraded judge cells; median host load 1.30.

off-r2: 5 execution errors; 5 rows without CLI accounting; 0 vision transport/capture errors; 0 calls without provider usage; 68,288 legacy planner JPEG attachment bytes (retransmissions not counted); 0 rejected action formats; 13 runs reaching 12 calls; 0 vision-step caps; 0 unjudged rows; 3 ungraded judge cells; median host load 1.00.

on-r2: 5 execution errors; 5 rows without CLI accounting; 4 vision transport/capture errors; 0 calls without provider usage; 0 legacy planner JPEG attachment bytes (retransmissions not counted); 47 rejected action formats; 11 runs reaching 12 calls; 18 vision-step caps; 0 unjudged rows; 0 ungraded judge cells; median host load 1.00.


The five on-arm non-triggered tasks per repeat had different planner trajectories
off. Their median wall differences (-21.83 s and -3.07 s) fail the specified absolute
one-second gate. This selected subset does not isolate flag-check overhead;
stochastic trajectories, browser cache/cookies and host/provider load limit the
comparison. No subset or threshold was changed after seeing the results.

Repeat-two tasks 80–83 failed initial navigation with `ERR_NAME_NOT_RESOLVED` in
both arms (Reddit, AccuWeather, Best Buy, The Weather Network). Repeat one had a
Weather Network redirect error in both arms and one on-arm accessibility timeout.
Repeat two additionally had an on-arm CDP discovery timeout and an off-arm
180-second task timeout. None were rerun. Three off-r2 judge cells were ungraded
(one JSON parse error and two provider InternalServerErrors); these remain
fail-closed in the denominator, with no valid judgments rerolled. Even granting
all three cells success cannot reverse the negative judge-B comparison.

Each on arm had four vision transport/capture failures, including real-site
`Page.captureScreenshot` timeouts. The 55/47 action-format rejections and 23/18
incomplete ten-step caps are retained, not repaired by sampling new attempts.
Missing CLI accounting remains unknown; usage and trigger totals are lower bounds.
Vision JPEG bytes count one fresh decoded payload per visual call. Legacy planner
JPEG attachment bytes are reported separately and do not include retransmissions.

Artifacts: [report](../../bench/results/vision-fallback/report.md),
[summary](../../bench/results/vision-fallback/summary.json),
[manifest](../../bench/results/vision-fallback/manifest.json),
[rendering fixture](../../bench/results/vision-fallback/visibility.jpg),
[final native fixture log](../../bench/results/vision-fallback/visibility-final.txt),
[capture probe](../../bench/results/vision-fallback/capture-probe.json), and
[scrolled capture](../../bench/results/vision-fallback/capture-scroll.jpg).
Raw and judged JSONL rows for every arm are beside the report.

## Exact commands

Commands run from `/home/rathi/Documents/Git/browser-dom-use/.worktrees/vision-fallback`.
Code was committed and pushed before each test/measurement; credentials were inherited
and never printed or stored in artifacts.

```sh
git push origin vision-fallback
cargo test
BDU_CDP=http://127.0.0.1:19234 uv run --no-project python -m unittest discover -s bench -p test_harness.py
cargo build --release -p bdu
mkdir -p /tmp/bdu-vision
cp /tmp/bdu-agent-b3/launch.sh /tmp/bdu-vision/launch.sh
sed -i 's@/tmp/bdu-agent-b3/profile@/tmp/bdu-vision/profile@g; s/19225/19234/g' /tmp/bdu-vision/launch.sh
export WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000
/tmp/bdu-vision/launch.sh > /tmp/bdu-vision/browser.log 2>&1
BDU_CDP=http://127.0.0.1:19234 cargo test -p bdu vision_capture_visibility -- --ignored --nocapture
env -u HARNESS_LOCK -u BDU_ENGINE -u BDU_ALLOW_URL_GUESS -u ANTHROPIC_API_KEY uv run --script bench/vision_fallback.py --repeat 1 --deadline 1793869380
# Commit/push first-pair artifacts before repeat 2.
env -u HARNESS_LOCK -u BDU_ENGINE -u BDU_ALLOW_URL_GUESS -u ANTHROPIC_API_KEY uv run --script bench/vision_fallback.py --repeat 2 --deadline 1793869380
uv run --no-project python bench/vision_report.py > bench/results/vision-fallback/report.md
uv run --script bench/vision_capture_probe.py --chromium /nix/store/xbxz077kh6zk5hkxi0qalnba3b2bv8zv-chromium-149.0.7827.114/bin/chromium --output /tmp/bdu-vision/capture-probe
# After measurement, commit/push the hardening before verification:
cargo test > /tmp/bdu-vision-tests-hardened.log 2>&1
BDU_CDP=http://127.0.0.1:19234 cargo test -p bdu vision_capture_visibility -- --ignored --nocapture > /tmp/bdu-vision/visibility-final.log 2>&1
# After merging concurrent main changes, commit/push again, then:
cargo test > /tmp/bdu-vision-tests-merged.log 2>&1
BDU_CDP=http://127.0.0.1:19234 uv run --no-project --with selectolax python -m unittest discover -s bench -p 'test_*.py'
# After validating PID 373466's profile and port, send SIGTERM:
kill -TERM 373466
```

The deadline is 2026-11-05 09:03 UTC, reserving ten minutes for reporting and cleanup
before the four-hour wall budget ends at approximately 09:13 UTC. The runner stops
starting new tasks 190 seconds before its deadline. Judges use these commands:

```sh
BDU_CDP=http://127.0.0.1:19234 uv run --script bench/judge.py bench/results/vision-fallback/off-r1.jsonl
BDU_CDP=http://127.0.0.1:19234 uv run --script bench/judge.py bench/results/vision-fallback/on-r1.jsonl
# Likewise off-r2.jsonl and on-r2.jsonl.
```

## Verification and outstanding work

`cargo test`: **284 passed, 12 intentionally ignored, zero failures**, after
integrating main at merge commit `a620c71` (hardening alone: 279 passed, 11 ignored). The separate native visibility fixture passed the
offscreen path; other ignored live tests were not run. Original harness tests: 34 passed. After integration, the full Python suite had
67 passed and one skipped (68 run). Its first invocation lacked `selectolax`;
rerunning with `uv --with selectolax` passed.
Tests cover exact triggers, SPA navigation versus DOM mutation, rejecting multiple
actions, rejecting invented/image-only proof bindings, retaining host reads across
steps, normal planner provenance resets, and retaining usage on observation errors.
All eight raw/judged files contain the same 83 unique task IDs. Every available CLI
row satisfies the 12-call/10-step caps and reconciles planner plus vision tokens
with total input/output tokens.

The measured release binary is from runtime commit `47aa0be`, pinned by the
manifest. Post-measurement hardening `8a2050c` counts SPA URL changes for goals
without an initial URL and preserves JSON accounting when post-action vision
observations fail. All 83 measured goals have an initial URL, so the added SPA
branch was short-circuited. No prompt, action, cap or default changed. The hardened
failure/no-URL paths were unit tested but not remeasured across the full split;
original lost usage was not reconstructed.

Main advanced to `a46455b` while the experiment ran. PR conflicts were resolved
by merging it into this worktree at `a620c71`, retaining both trajectory recording
and vision accounting. Vision input events now join main's local trajectory
recorder, which omits image payloads when persisting; call indices account for
vision's already-incremented counter. The integrated branch passed the suites
above but was not rebenchmarked. The manifest continues to describe the original
measured binary, harness and judges, not these later integrated files.

Literal hidden targets timed out during the original screenshot check. The final
fixture additionally checks native Agent availability and reports it unavailable
on hidden targets; ordinary offscreen tabs pass that check and the native click.
A separate model-free headless probe captured six images (scroll 0, 700, 1700,
with/without viewport clipping). Each clipped/default JPEG pair was byte-identical;
the scrolled image was inspected. This rules out the simple clipping-coordinate
hypothesis only in that fixture. Real-site screenshot timeout causes remain
unresolved, and literal hidden targets remain unsupported.

The owned scratch browser was stopped after verifying its profile and port; port
19234 is closed. The isolated headless probe also exited. No VMs or snapshots were
created. No merge or deployment is included. The three ungraded judge cells and
unmeasured hardening/integration paths are the outstanding evaluation limits.

PR: [#51](https://git.harivan.sh/harivansh-afk/browser-dom-use/pulls/51), targeting main.
