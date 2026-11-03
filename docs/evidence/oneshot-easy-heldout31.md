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

Every row records raw `/proc/loadavg` at start and end, binary SHA-256, and explicit
prompt variant. Results paths are bench/results/heldout31-{variant}.jsonl and their
.judged.jsonl companions. The fixture and binary remain fixed between arms.

## Trace and judging

The CLI now exports each model call's executed program and host feedback, capped
at 4000 Unicode characters each, with call/program indices and truncation flags.
Deopt feedback is the exact text returned to the model, without changing the model
conversation or its existing truncation policy. A successful final program has no
subsequent model turn: its actual executor read values and final page brief are
recorded as terminal observations with returned_to_model=false, never represented
as having been sent to another model call. Missing tool calls retain null program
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
No model tokens are used for that mechanism check.

## Checks

- Python offline harness/judge/report tests: 29 passed.
- Workspace Rust library/binary unit tests: 72 passed.
- Executor/parser integration tests: 93/47 passed.
- `BDU_CDP=http://127.0.0.1:19327 cargo test -p bdu --test screenshots program_observations_trace -- --ignored --nocapture`: passed. It verifies exact equality between the recorded deopt and the next request's tool result, plus actual terminal reads and terminal provenance in DSL and Python.
- Disposable headless Chrome terminated using the bracket-safe, profile-specific pkill pattern.

## Results

Pending locked runs and judging. This set is a one-repeat held-out comparison,
not a population-level estimate or proof that the historical 6/10 versus 4/10 gap
was caused by the prompt default.
