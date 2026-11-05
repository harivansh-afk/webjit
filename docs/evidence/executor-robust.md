# Executor robustness

Work in progress on `executor-robust`, based on main `f5e3344`.

Historical measurement counts one terminal DEOPT per executed program, using the
first line of host feedback rather than repeated text in subsequent briefs.
Executor errors include lookup, action, and guard failures; contract failures and
missing returns remain in total deopts only. Role mismatches require the same
label under a different role in the returned observation. Truncated observations
make that count a lower bound. Missing trace detail is never inferred.

Commands and paired measurements will be recorded here. Not ready to merge.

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

Both Python and the default DSL document `find` and `wait`. Python find returns
up to 100 live refs; CSS uses CDP backend IDs, including nodes omitted by APC.
An omitted node's original CSS selector is checked again before action. DSL
find exposes ref lines and `{var}` selects the first. Finding a control is not
accepted as factual proof. Python wait supports text or URL substrings and an
integer timeout in seconds (0..60); DSL wait is a ten-second expect alias.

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
```

All code changes are committed and pushed before tests/build measurements.
