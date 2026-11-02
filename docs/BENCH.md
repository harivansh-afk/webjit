# Bench ledger

Same attached Chrome 149 on Spark, same model class (Opus 5.5 for programs, Sonnet 5.5 for
formatting), tasks in `/tmp/ab-bench/tasks.json` of the computer-use lab repo. agent-browser
numbers are a Claude subagent driving `agent-browser` 0.38.1 on the same Chrome the same day.

## 2026-11-02, bdu 0.1.0 (cd02dfd), release build

| Task | agent-browser | bdu run | calls | env | model | result |
|---|---|---|---|---|---|---|
| Log in and out through the form | 40 s, 29 cmds | **4.7 s** | 1 | 0.6 s | 3.6 s | correct |
| Extract and sort a table | 1.7 s env only | **3.4 s** | 1 | 0 s | 3.1 s | correct |
| GitHub issues list, open first | 9.8 s | **9.3 s** | 2 | 2.2 s | 6.3 s | correct |
| Canvas, 8 course pages, GUI only | 70 s | **35.6 s** | 4 | 15.8 s | 26.4 s | correct, 16 parallel segments |
| HN top story, first comment | 17 s | 12.1 s | 4 | 2.4 s | 10.2 s | **failed**: `table` target misses on the comments page |

One-shot command costs on the login page: connect 4 ms, snapshot 19 ms, fill 20 ms, click
with navigation 319 ms. Wikipedia snapshot: 336 ms lift (full accessibility tree; incremental
lifting is the next milestone), 6 KB output at the 1.5k-token budget.

Known: the main tab must be in the foreground; Chrome drops synthetic Enter and clicks in
background tabs (agent-browser fails the same way). Helper tabs for parallel reads stay in the
background because they only navigate and read.

## 2026-11-02, ten use cases, bdu at 7557f73 (prose reads, waiting guards, corpus merged)

Same Chrome, Opus 5.5 programs, Sonnet 5.5 formatting. Runs are single samples; model latency
varies 2x between runs, so compare calls and environment time, not wall alone.

| Task | wall | calls | env | result |
|---|---|---|---|---|
| HN #1 story, open comments, first comment | 11.0 s | 2 | 1.4 s | correct |
| Wikipedia search box, open article, first sentence | 4.8 s | 1 | 2.5 s | correct |
| DuckDuckGo search, first three titles | 7.3 s | 2 | 2.7 s | correct |
| Dropdown select, report selection | 2.2 s | 1 | 0.2 s | correct |
| Checkboxes: set 1 on, 2 off, report | 4.0 s | 2 | 1.0 s | correct |
| Dynamic loading: click Start, wait, report | 8.5 s | 1 | 2.7 s | correct (guard waited for the timer) |
| GitHub repo: stars, release, language | 16.8 s | 4 | 5.1 s | correct, three re-entries |
| PyPI httpx version and date | 3.3 s | 1 | 0.03 s | version right, date omitted |
| MDN flatMap description and return value | 5.8 s | 1 | 0.07 s | correct |
| Login, then dropdown on a second page, report both | 6.6 s | 1 | 0.9 s | correct |

10 of 10, 70 s, 16 model calls. Seven tasks finished in one call. Environment time is 17 of
the 70 s; the rest is model latency, and re-entries are the only lever left on it.

Fixes that moved this suite from 84 s with raw-dump answers to 70 s with readable ones:
`read` returns prose with values and states, `read lines` for structure; `expect` waits up to
10 s and settles before each re-check; `main`/`article` fall back to the page; container names
are not repeated in text; Chrome's layout-table roles are spliced; the deopt message restates
the goal. Lifter invariants now run on 33 real-page fixtures (`docs/CORPUS.md`).

## 2026-11-02, streamed execution (`stream`, runtime at 8c41e5d)

Messages SSE now emits complete decoded program lines to a running executor. The
executor reuses the normal action/guard/read path, buffers action batches, and starts
a completed pure navigate/expect/read segment on a helper tab when the next navigate
arrives. A candidate pure segment waits for its boundary; the final segment runs on
the main tab after outstanding helpers finish. Return consumes the channel tail.
Helper results merge in source order, helper concurrency is bounded, tabs are reused,
and errors report absolute statement indices. The CLI preserves full assistant content
and the deopt/formatting conversation; formatting calls remain non-streaming.

Four live `bdu run` invocations total, on the two allowed sites only, using a newly
created `BDU_SESSION=stream` tab and read-only tasks. No existing user tabs were used.
All calls used the configured `claude-opus-5-5`, including formatting calls (the
historical ledger used Sonnet for formatting). These are single samples, not a
controlled latency comparison. No old code was rerun and no stashes were used.

| Task | wall | calls | env | model | overlap | background segments | result |
|---|---:|---:|---:|---:|---:|---:|---|
| Login form inspection | 3.504 s | 1 | 0 ms | 3110 ms | 0 ms | 0 | correct, no deopt |
| HN #1 + first comment | 9.597 s | 2 | 396 ms | 8628 ms | 0 ms | 0 | correct, formatting re-entry |
| HN #1 + first comment, click requested | 9.561 s | 2 | 515 ms | 8654 ms | 0 ms | 0 | correct after table-target lookup deopt |
| Login fields + HN brand, two navigations | 3.684 s | 1 | 772 ms | 2603 ms | 5 ms | 1 | correct, no deopt |

Historical numbers from the sections above: HN #1 + first comment was **11.0 s,
2 calls, 1.4 s env** at 7557f73; these streamed samples were **9.597 s** and
**9.561 s**, both 2 calls. Login/logout was **4.7 s** at cd02dfd, but the new
**3.504 s** login inspection does not perform login/logout and is not the same task.
There is no historical baseline for the two-page brand/field read.

`overlap_ms` sums `max(0, model_ms + env_delta_ms - phase_wall_ms)` per call/execute
phase. Environment counters and parallel segment counts use deltas across deopts;
helper busy intervals count once even when concurrent. Initial navigation/brief time
is in total wall but outside the overlap phase. The final verbose sample logged model
completion at 2915 ms, then the first navigation at 2923 ms, so the reported 5 ms is
negligible approximate overlap, not evidence of a material generation-time saving.
The live samples do not establish an overlap speedup. Delayed-channel tests explicitly
verify actions before later lines are sent, batching, and helper launch before the
stream closes. No additional paid calls were made to pursue a better number.

Exact smoke commands, from `.worktrees/stream` (first two at f3178cf, third at
8fa5ead, fourth at 8c41e5d; later changes before the fourth concern failure handling
and verbose logging):

```sh
cargo build --release
BDU_SESSION=stream target/release/bdu --json --verbose run 'Read https://the-internet.herokuapp.com/login without submitting or changing the form. Report the page heading, form field labels and submit button label. Use only this page.' --max-calls 2
BDU_SESSION=stream target/release/bdu --json --verbose run 'On https://news.ycombinator.com read the number 1 story title, open its comments page, and report its first comment. Stay on news.ycombinator.com and do not open external story links. Read only; do not vote, reply, log in, or submit anything.' --max-calls 3
BDU_SESSION=stream target/release/bdu --json --verbose run 'On https://news.ycombinator.com read the number 1 story title and first comment. Use click on the first story comments link to open its comments page, then read it. Stay on news.ycombinator.com; do not open external links, vote, reply, log in, or submit anything.' --max-calls 3
BDU_SESSION=stream target/release/bdu --json --verbose run 'Execute one read-only program with these steps in order: navigate https://the-internet.herokuapp.com/login; read all fields = textbox; navigate https://news.ycombinator.com; expect url https://news.ycombinator.com/; read brand = link "Hacker News"; return Login fields: {fields}. HN brand: {brand}. Each semicolon above separates a program line. Do not change or submit forms, vote, reply, log in, or visit any other site.' --max-calls 2
BDU_SESSION=stream target/release/bdu close
```

Validation on the final runtime: **147 passed, 1 existing corpus-report test ignored**,
including 14 new tests (5 model/SSE and 9 streamed-executor tests). SSE fixtures cover
three-way splits, escaped quotes/newlines, split Unicode escapes, arbitrary transport
chunks, usage merging, reconstructed tool blocks, early line delivery, and interrupted
streams. Executor tests cover early actions, batching, return tails, waiting guards,
absolute progress/deopt indices, ordered parallel merges, pool reuse/concurrency, and
cleanup on failure. The pinned toolchain succeeded; nightly was unnecessary.

```sh
cargo fmt
cargo test --workspace
cargo clippy --workspace -- -D warnings
cargo fmt --check
git diff --check
```

No merge or deployment was performed. Material live latency benefit remains unproven.

## 2026-11-02, head-to-head: 30 tasks, three arms, one repeat (bdu at 26d2104)

`bench/harness.py`, same Chrome, same model (Opus 5.5; bdu formats answers with Sonnet 5.5),
same 30 goals, judged by required substrings. `ab-step`: a harness-written agent issuing one
agent-browser command per turn. `ab-batch`: the same agent emitting all commands as one script,
then one call to answer. Full table: `uv run --script bench/report.py bench/results/full-r1.jsonl`.

| Arm | Success | Total wall | Median wall | Model calls | Tasks in one call | Input tokens |
|---|---|---|---|---|---|---|
| **bdu run** | 29/30 | **187 s** | **4.1 s** | **48** | **17** | 241k |
| agent-browser, step | 30/30 | 348 s | 9.1 s | 139 | 0 | 382k |
| agent-browser, batch | 30/30 | 294 s | 8.2 s | 69 | 0 | 267k |

bdu is 1.9x faster than step mode and 1.6x faster than batch mode in total, 2.2x and 2.0x at
the median, with a third of the model calls of step mode. Seventeen of thirty tasks finished in
a single call. Per task, bdu wins 23 of 30 against batch and 25 of 30 against step; it loses
on add-remove (18 s, three calls), ddg-search, and gh-repo/docs-dependencies by a second or two.

The one failure: books-next asked for the first book on page 2 and the program read
`article @1`, which is the second match (indexes were zero-based). Fixed by making `@n`
one-based in the language, the natural reading for a model.

Caveats: single repeat; both agent-browser arms run a harness-written agent while bdu runs its
own loop; wall includes model latency, which varied 2x within the hour; the registry was on
for bdu but every goal here was new, so no run replayed.
