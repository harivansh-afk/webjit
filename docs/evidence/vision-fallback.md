# Vision fallback after deopt

`BDU_VISION_FALLBACK=1` switches a task from the existing streamed whole-program
planner to a bounded screenshot step loop. Default remains off pending the complete
paired gate. Worktree `.worktrees/vision-fallback`, branch `vision-fallback`, base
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

Pending completion of the first paired repeat. No default flip is justified yet.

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

`cargo test`: 276 passed, 11 intentionally ignored, zero failures. The separate
visibility fixture passed on the offscreen path; other ignored live tests were not
run. Harness tests: 34 passed. Tests cover exact trigger conditions, rejecting
multiple actions before execution, rejecting invented/image-only proof bindings,
retaining host reads across steps, and keeping normal planner provenance resets.

Pending: full paired measurements, final tables, default decision, browser cleanup,
and PR creation. No merge or deployment is included.
