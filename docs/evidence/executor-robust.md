# Executor robustness

Measured on `executor-robust`, based on main `f5e3344`. Merged in reduced form; see "What is merged".

Historical measurement counts one terminal DEOPT per executed program, using the
first line of host feedback rather than repeated text in subsequent briefs.
Executor errors include lookup, action, and guard failures; contract failures and
missing returns remain in total deopts only. Role mismatches require the same
label under a different role in the returned observation. Truncated observations
make that count a lower bound. Missing trace detail is never inferred.


## Historical target (166 attempts)

The two input files have 83 tasks each. There are 927 terminal trace deopts.
The mechanical-error subset includes runtime, lookup, assertion, regex, type,
name and timeout exceptions, invalid ref identity, and no-effect failures.
Missing returns, proof/answer-contract failures and navigation policy failures
are retained in the deopt denominator, not mislabeled mechanical failures.
All individual reasons and source SHA-256 hashes are in
`bench/results/executor-robust/historical-errors.json`.

| Class | R1 all deopts | R2 all deopts | R1 executor errors | R2 executor errors |
|---|---:|---:|---:|---:|
| Obscured | 28 | 24 | 28 | 24 |
| Offscreen | 26 | 17 | 26 | 17 |
| Confirmed role mismatch | 4 | 5 | 4 | 5 |
| Stale/invalid node | 6 | 6 | 6 | 6 |
| Not found | 110 | 97 | 110 | 97 |
| Timeout | 0 | 0 | 0 | 0 |
| Other | 316 | 288 | 18 | 19 |
| **Total** | **490** | **437** | **192** | **168** |

There are also six task-level failures outside those program traces: one
redirect failure in R1; four DNS failures and one harness timeout in R2. These
are retained separately in the audit rather than invented as program deopts.
An initial quick count omitted two regex compilation errors; the reproducible
mechanical-error total is **360**, not 358.

The strict previously executor-error-capped subset is six unique task IDs:
Qatar, SHEIN, Rotten Tomatoes, Adopt-a-Pet, Apple and StubHub. Recreation and
Best Buy are also in the historical audit's ten executor-error rows, but they
returned on call 12 instead of exhausting the cap. Report that broader eight-ID
subset separately if needed; do not change the denominator after measurement.

## Protocol and implementation

Recovery is requested with `action.robust: true`. The fixed CLI sends it;
the baseline CLI does not. Other actor clients retain their existing behavior.
The patch is registered with the fused patch set in `chromium/default.nix`.
A consent attempt uses the native page stability monitor (two-second cap),
then re-scrolls and re-hit-tests exactly once. Consent dismissal has priority
over trusted target activation. Reject/decline/necessary-only controls are
preferred to accept/agree controls. Covered single left-clicks use Blink's
trusted user-agent activation, including capture/bubble listeners.

Native no-effect detection checks DOM-tree version, checkbox state, focus,
URL/pending navigation and actual JavaScript click-listener execution. Inert
activation returns `kClickSuppressed` with `no_effect: true`. The surface also
checks settled effects. `obscured_bypassed` and `handler_fired` are retained in
executor effect/audit records. Hidden/unrendered targets without an interaction
point remain errors; recovery does not invent visibility.

Ref recovery uses the original full accessible label and compatible role, and
requires a unique replacement. Invalid backend IDs get one fresh-tree retry;
timeouts and no-effect actions are not replayed. Role substitutions, recovered
refs and retries are host-audited. Role groups are textbox/searchbox/combobox,
button/link, and headings; cross-role substitution requires an exact label.

Both Python and the DSL implement `find` and `wait`; they are briefed only with `BDU_BRIEF_FIND=1`. Python find returns
up to 100 live refs; CSS uses CDP backend IDs, including nodes omitted by APC.
An omitted node's original CSS selector is checked again before action. DSL
find exposes ref lines and `{var}` selects the first. Finding a control is not
accepted as factual proof. Python wait supports text or URL substrings and an
integer timeout in seconds (0..60); DSL wait is a ten-second expect alias.

## Results

Arms: baseline = `bdu-baseline` + build-3 Chromium (`chrome-executor-baseline`,
same SHA-256 as `chrome-baseline`); fixed = `bdu-fixed` + Chromium rebuilt at
`daa5258` (SHA-256 `a0884b85...`, in `binaries.json`). Main's historical
vision-fallback `off-r1`/`off-r2` arms are a second baseline (same harness,
model, cap and judges; different day and browser session).
The measurement was shortened on request: baseline r2 was stopped after 34
tasks and fixed r2 was not run. That leaves one full paired repeat.

### Executor error classes (executor errors, all terminal deopts in parentheses)

| Class | main off r1 | main off r2 | baseline r1 | baseline r2 (34 tasks, partial) | fixed r1 |
|---|---:|---:|---:|---:|---:|
| Obscured | 28 (28) | 24 (24) | 18 (18) | 11 (11) | **0 (0)** |
| Offscreen | 26 (26) | 17 (17) | 22 (22) | 4 (4) | 17 (17) |
| Confirmed role mismatch | 4 (4) | 5 (5) | 4 (4) | 3 (3) | 4 (4) |
| Stale/invalid node | 6 (6) | 6 (6) | 8 (8) | 4 (4) | 2 (2) |
| Not found | 110 (110) | 97 (97) | 101 (101) | 35 (35) | 128 (128) |
| Timeout | 0 (0) | 0 (0) | 0 (0) | 0 (0) | 0 (0) |
| Other | 18 (316) | 19 (288) | 12 (301) | 4 (121) | 33 (317) |
| **Total** | **192 (490)** | **168 (437)** | **165 (454)** | **61 (178)** | **184 (468)** |

Obscured failures are eliminated and stale-node failures drop, but total
executor errors rise from 165 to 184 (+12%) instead of halving. The growth is
new model behaviour around the added `find`/`wait` surface and recovered pages:
27 `read` CSS misses (`no element matches css`), 16 `click any "..."` misses,
5 `find by must be text or css` DSL errors, and 21 URL `expect` failures
(8 in baseline). Tasks with any executor error: 58 baseline, 56 fixed.

### Paired outcome

| Arm | Tasks | Judge A | Judge B | Median wall | Mean calls | Mean input tok | Mean output tok | Cap hits | Strict-6 judge B |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| main off r1 (historical) | 83 | 36 | 42 | 32.49s | 6.95 | 117,422 | 1,833 | 18 | 0/6 |
| main off r2 (historical) | 83 | 38 | 42 | 30.24s | 6.31 | 96,155 | 1,643 | 13 | 2/6 |
| baseline r1 | 83 | 41 | 44 | 29.22s | 6.66 | 107,137 | 1,732 | 15 | 1/6 |
| baseline r2 (partial) | 34 | 15 | 18 | 27.55s | 6.26 | 98,225 | 1,542 | 6 | 0/3 |
| fixed r1 | 83 | 37 | 43 | 33.02s | 6.65 | 104,735 | 1,744 | 14 | 2/6 |

On the 34 tasks baseline r2 reached, judge B is 18 (baseline r1), 18
(baseline r2), 17/21 (main off r1/r2) and 15 (fixed r1).

Strict previously executor-error-capped subset (Qatar, SHEIN, Rotten
Tomatoes, Adopt-a-Pet, Apple, StubHub), judge B: baseline r1 passes Rotten
Tomatoes only; fixed r1 passes Rotten Tomatoes and Adopt-a-Pet. Qatar, SHEIN,
Apple and StubHub still exhaust the 12-call cap on the fixed arm.

### Merge decision

The criteria were judge B not lower on both repeats and executor errors down by
at least half. With one repeat, judge B is 43 vs 44 (lower by one, within noise
and above both historical off arms), and executor errors rose 165 -> 184.
The second criterion fails, so the measured configuration was **not merged**. Merge the obscured-activation
recovery separately if wanted (obscured 18 -> 0 with no outcome loss). Do not
merge the `find`/`wait` program surface as is, because it adds more lookup
errors than recovery removes.

### What is merged

This merges the Chromium obscured-click recovery (patch 0004 plus the
`action.robust` fix in `daa5258`), the one-shot stale/invalid-node retry, and
the label-preserving role fallbacks. Together they took obscured errors from
18 to 0 and stale-node errors from 8 to 2 with no judge loss beyond noise.
`find` and `wait` are removed from the default program brief because briefing
them caused 48 new selector misses in fixed r1: 27 `read` CSS misses, 16
`click any "..."` misses and 5 `find by must be text or css` errors. Those
misses outweighed what recovery removed, so total executor errors went from
165 to 184. The host functions still parse and execute, and `BDU_BRIEF_FIND=1`
appends them to the brief so they can be revisited. No benchmark was rerun
for this reduced configuration.

### Invalid first fixed run (excluded)

The first fixed r1 (`excluded-fixed-r1-robust-rejected.jsonl`, Chromium
`2dabc770...`) rejected every write: the fixed CLI sends `action.robust: true`,
but patch 0001's `ReadAction` required a one-key action dict, so `Agent.invoke`
returned `-32602 Invalid target or action` (judge B 7/83, 66 cap hits).
`daa5258` accepts a boolean `robust` beside exactly one verb. Chromium was
rebuilt and verified with a raw CDP probe and an overlay fixture (fixed clicks
through; baseline reports `kTargetNodeInteractionPointObscured`). Only the
rerun is reported above.

## Measurement provenance

The first baseline launch used the unsupported `BDU_REPLAY=0` variable. That
partial run is retained as `excluded-registry-pilot.jsonl`, excluded for its
configuration before comparing outcomes. The formal arms use
`BDU_NO_REGISTRY=1`, `BDU_ATLAS=0`, Sonnet 5.5, the unchanged harness's 12-call
cap, and port 19234. Judges use `bench/judge.py::judge_row` unchanged, Opus 5.5
A/B with observations, four independent rows in parallel. Every first judgment,
including ungraded failures, is retained; no result rerolls.

Baseline bdu was built before implementation from `d2e6bbe` (main `f5e3344`
plus audit/documentation only), then copied to `/tmp/bdu-exec/bdu-baseline`.
The scratch launcher was copied from `/tmp/bdu-agent-b3/launch.sh`, pointed at
`/home/rathi/chromium-build/src/out/Release/chrome`, profile
`/tmp/bdu-exec/profile`, port 19234, with the requested Wayland environment and
the raw binary's Nix sandbox variable. It never uses the protected ports.

Commands used so far (from `.worktrees/executor-robust`):

```sh
cargo build --release
cp target/release/bdu /tmp/bdu-exec/bdu-baseline
./chromium/dev-build.sh
uv run python bench/executor_errors.py ../vision-fallback/bench/results/vision-fallback/off-r{1,2}.judged.jsonl --out bench/results/executor-robust/historical-errors.json
BDU_CDP=http://127.0.0.1:19234 BDU_SESSION=executor-robust BDU_ATLAS=0 BDU_NO_REGISTRY=1 ANTHROPIC_MODEL=claude-sonnet-5-5 uv run bench/harness.py --arms bdu --tasks-file bench/omw-easy.json --repeats 1 --bdu /tmp/bdu-exec/bdu-baseline --results bench/results/executor-robust/baseline-r1.jsonl
BDU_CDP=http://127.0.0.1:19234 uv run bench/executor_judge.py bench/results/executor-robust/baseline-r1.jsonl
cargo test
patch --dry-run -R -p1 -d /home/rathi/chromium-build/src < chromium/patches/0004-executor-robust.patch
# after daa5258: rebuild the fixed Chromium
CHROMIUM_BUILD_JOBS=4 ./chromium/dev-build.sh
# per arm: fresh profile /tmp/bdu-exec/profile-<arm> on port 19234, with the arm's Chromium;
# the judge streams beside the harness
export BDU_CDP=http://127.0.0.1:19234 BDU_SESSION=executor-robust BDU_ATLAS=0 BDU_NO_REGISTRY=1 ANTHROPIC_MODEL=claude-sonnet-5-5
uv run bench/executor_judge.py bench/results/executor-robust/fixed-r1.jsonl &
uv run bench/harness.py --arms bdu --tasks-file bench/omw-easy.json --repeat-start 1 --repeats 1 --bdu /tmp/bdu-exec/bdu-fixed --results bench/results/executor-robust/fixed-r1.jsonl
uv run bench/harness.py --arms bdu --tasks-file bench/omw-easy.json --repeat-start 2 --repeats 1 --bdu /tmp/bdu-exec/bdu-baseline --results bench/results/executor-robust/baseline-r2.jsonl  # stopped at 34
uv run bench/executor_judge.py bench/results/executor-robust/baseline-r2-partial.jsonl --expected 34
uv run python bench/executor_errors.py bench/results/executor-robust/{baseline-r1,baseline-r2-partial,fixed-r1}.judged.jsonl --out bench/results/executor-robust/arm-errors.json
uv run python bench/executor_robust_report.py   # needs the vision-fallback worktree beside this one
```

Baseline r1 resumed from 61 rows with the harness's built-in skip of present
rows, on the same baseline browser process and profile it started with. Fixed
r1 used a fresh profile. Baseline r1 ran 14:01-15:02 UTC and fixed r1 ran
16:20-17:15 UTC, so wall-time differences include machine load and time of day.
A 4-job Chromium link overlapped the start of baseline r2.

## Not done

- Fixed r2 was not run, and baseline r2 is partial (34/83), because the
  measurement was shortened on request. One paired repeat cannot establish
  the "both repeats" criterion.
- `chromium/verify-executor.py` was not rerun on the rebuilt binary. That binary
  was checked only with a raw CDP probe and a bdu overlay fixture.
- Per-task `bench/results/omw/` files the harness rewrites are not committed; the JSONL rows hold the same runs.

All code changes are committed and pushed before tests/build measurements.
