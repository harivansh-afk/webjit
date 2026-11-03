# Untuned Easy seed-31 comparison and trace follow-up

The follow-up explicitly authorizes merging PR #16's retained changes and trace
instrumentation if tests pass. This supersedes the earlier historical-quality merge
hold in oneshot-easy.md. No default prompt or language is changed.

## Sampling and binary

Pinned Stagehand mirror and its SHA-256, the excluded IDs/files, and the main commit
are in `bench/omw-easy-heldout-31.source.json`. The sampler uses the official `level`
field (case-insensitive Easy), excludes all 30 IDs in bench/omw-tasks.json and all
10 IDs from the seed-23 file found in the read-settle worktree, sorts eligible
records by task_id, and takes random.Random(31).sample(pool, 10). Eligible pool: 63.
The selected goals were not inspected for tuning, and no changes are based on them.

All arms use one unmodified main binary built from `ae12c679408c5bb7f081e2019b89e09e08018a9c`:
`target/bdu-heldout-main`, SHA-256
`1a785976906fe157033188291bcf535b20cca14c11f7be0f8b2ec346f54595da`.
It was built from git archive in this worktree's ignored target directory. It is
not the PR binary and includes none of the new trace instrumentation. Registry
replay is disabled, agent and fast model are both claude-sonnet-5-5. One repeat per
arm, fixed order explore, whole, whole-py; page/cookie warmth and shared host load
are limitations. Every harness invocation is wrapped as a whole in
`flock /tmp/bdu-chrome-19222.lock`, with BDU_CDP=http://127.0.0.1:19222.

All 30 rows record raw `/proc/loadavg` at start and end. Rows with CLI JSON also
record binary SHA-256 and explicit prompt variant. The timed-out row lacks those
post-execution fields; the fixed invocation and binary manifest identify it. The
retained harness now captures invocation identity before execution, with a timeout
unit test, so future timeout rows retain those fields too. Results paths are bench/results/heldout31-{variant}.jsonl and their
.judged.jsonl companions. The fixture and binary remain fixed between arms.

## Trace and judging

The CLI now exports each model call's executed program and host feedback, capped
at 4000 Unicode characters each, with call/program indices and truncation flags.
Deopt feedback is the exact text returned to the model, without changing the model
conversation or its existing truncation policy. A successful final program has no
subsequent model turn: its actual executor read values and final page brief are
recorded as terminal observations with returned_to_model=false, never represented
as having been sent to another model call. Budget-exhausted deopt feedback is also
marked unsent; the test verifies that no follow-up model request occurs at a one-call
cap. Missing tool calls retain null program
indices and the actual corrective feedback.

The harness copies only these fields into the row's trace, stripping unrelated
reasoning/response fields. Legacy binaries get program records with tool_result=null
and trace_available=false; observations are never reconstructed from final answers.

Judge A's request is unchanged. Judge B alone receives a bounded whitelist of
execution records and can credit observed values/briefs. Corrective instructions,
restated goals and program intentions are explicitly not page observations. The
payload excludes assistant reasoning and unrelated diagnostics. Truncated evidence
cannot support omitted content. judge_b_tool_result_count and evidence version
are persisted for auditing.

**Control limitation:** because these three held-out arms use unmodified main, they
have no exported tool results; judge B still has its original evidence gap on this
comparison. This keeps the binary identical to main rather than mixing a telemetry
patch into the control. New PR binaries supply real observations; the full path is
verified using a local mock model and disposable headless Chrome, in both DSL/Python.
No model tokens are used for that mechanism check. Shared-host work, including
brief local mechanism-check builds, is not isolated; load samples remain available
for interpreting wall-time differences.

## Checks

- Python offline harness/judge/report tests: 30 passed after the timeout provenance fix.
- Workspace Rust library/binary unit tests: 73 passed on the integrated head.
- Executor/parser integration tests: 93/47 passed.
- `BDU_CDP=http://127.0.0.1:19327 cargo test -p bdu --test screenshots program_observations_trace -- --ignored --nocapture`: passed. It verifies exact equality between the recorded deopt and the next request's tool result, plus actual terminal reads and terminal provenance in DSL and Python.
- Disposable headless Chrome terminated using the bracket-safe, profile-specific pkill pattern.

## Results

| Variant | Judge A | Judge B | Recorded calls | Median wall | Median start load (1 min) |
|---|---:|---:|---:|---:|---:|
| explore | 5/10 | 0/10 | >=52 | 38.1 s | 39.445 |
| whole | 5/10 | 0/10 | 22 | 15.5 s | 37.050 |
| whole-py | 2/10 | 0/10 | 19 | 11.7 s | 36.215 |

Explore has one 180-second execution timeout; its call count for that row is unknown
(the legacy placeholder is zero). The recorded total is a lower bound, with a
52–64 range under the 12-call per-task cap. The timeout is included in both the
10-task denominator and the median wall. Explore also has one other incomplete
run; both are ineligible/fail-closed. No failures were selectively rerun or replaced.
Whole and whole-py have no execution errors. All cleanup checks passed.

Judge B receives zero real tool-result records for every unmodified-main control.
All B verdicts are fail-closed: explore has 8 graded failures and 2 ineligible runs;
whole has 10 graded failures; whole-py has 9 graded failures and one ungraded
JSONDecodeError from the judge. The latter is retained, not counted as a pass or
silently retried. B is not informative about the relative quality of these untraced
arms. No judge A request was changed by the evidence work.

**Conclusion:** the provenance confound is real for calls and wall time. Holding
main's binary fixed, whole matches explore's 5/10 judge-A pass rate with far fewer
calls and lower median wall. The historical 6/10 versus 4/10 accuracy drop does not
reproduce here; this one repeat does not establish its cause. Neither alternative
beats whole on pass rate. Whole-py wins on calls/wall but loses on judge A (2/10
versus 5/10), so it is not an accuracy improvement on this slice. The default and
Python-default worker's decision are unchanged.

Exact aggregates, status counts and host load ranges are in
`bench/results/heldout31-summary.json`; raw and judged rows are retained per arm.
This is a one-repeat held-out comparison, not a population-level estimate.


Timeout accounting: all 10 tasks remain in each pass denominator. A harness
wall-clock timeout kills the CLI before its final JSON, so that row's model-call
counter is unavailable (the legacy harness placeholder is zero). Arm totals with
such rows must be labeled recorded-call lower bounds, not exact call savings.


## Reproduction and release verification

Credentials are inherited from env, never in these commands or artifacts:

```sh
# Source archive ae12c679408c5bb7f081e2019b89e09e08018a9c was extracted under target/heldout-main-source.
CARGO_TARGET_DIR="$PWD/target" cargo build --release --manifest-path target/heldout-main-source/Cargo.toml -p bdu
cp target/release/bdu target/bdu-heldout-main
export ANTHROPIC_MODEL=claude-sonnet-5-5 BDU_MODEL=claude-sonnet-5-5 BDU_NO_REGISTRY=1 BDU_CDP=http://127.0.0.1:19222
BDU_LANG=dsl BDU_PROMPT=explore BDU_SESSION=heldout31-explore flock /tmp/bdu-chrome-19222.lock uv run bench/harness.py --tasks-file bench/omw-easy-heldout-31.json --arms bdu --repeats 1 --bdu target/bdu-heldout-main --results bench/results/heldout31-explore.jsonl
BDU_LANG=dsl BDU_PROMPT=whole BDU_SESSION=heldout31-whole flock /tmp/bdu-chrome-19222.lock uv run bench/harness.py --tasks-file bench/omw-easy-heldout-31.json --arms bdu --repeats 1 --bdu target/bdu-heldout-main --results bench/results/heldout31-whole.jsonl
BDU_LANG=py BDU_PROMPT=whole-py BDU_SESSION=heldout31-whole-py flock /tmp/bdu-chrome-19222.lock uv run bench/harness.py --tasks-file bench/omw-easy-heldout-31.json --arms bdu --repeats 1 --bdu target/bdu-heldout-main --results bench/results/heldout31-whole-py.jsonl
uv run bench/judge.py bench/results/heldout31-explore.jsonl
uv run bench/judge.py bench/results/heldout31-whole.jsonl
uv run bench/judge.py bench/results/heldout31-whole-py.jsonl
uv run python -m unittest discover -s bench -p 'test_*.py'
cargo test --workspace --lib --bins
cargo test -p bdu-program --test executor --test parser
BDU_CDP=http://127.0.0.1:19327 cargo test -p bdu --test screenshots program_observations_trace -- --ignored --nocapture
cargo clean --release -p bdu
cargo build --release -p bdu
```

All browser arms finished before these judge invocations began; the three judges
ran in parallel. The harness snapshot used for the controls is commit 93d3455,
identified by hash in the source manifest. The later timeout metadata fix does
not retroactively alter those raw rows.

Because the archived control source shared the Cargo target directory, Cargo later
reported Fresh while the published release executable still contained the control
binary. A forced package-only release rebuild corrected that artifact ambiguity.
The final PR release has SHA-256
`703fb5087e61defd2f02a8e8bd95a6b43ac8c9b69bb5b828e23a5a8eed4aa7da`
and contains the new trace field; the held-out control remained byte-identical to
its pinned hash throughout. Do not use Cargo's Fresh status as binary provenance.

PR #16 retains diagnostics, bounded traces and regression coverage only. All agent
prompt/re-entry experiments remain reverted. The follow-up's required checks pass,
and the user-authorized merge is ready. Actual merge state is available on
https://git.harivan.sh/harivansh-afk/browser-dom-use/pulls/16.
