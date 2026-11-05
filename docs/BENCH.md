# Bench ledger

Same attached Chrome 149 on Spark, same model class (Opus 5.5 for programs, Sonnet 5.5 for
formatting), tasks in `/tmp/ab-bench/tasks.json` of the computer-use lab repo. agent-browser
numbers are a Claude subagent driving `agent-browser` 0.38.1 on the same Chrome the same day.

## 2026-11-02, webjit 0.1.0 (cd02dfd), release build

| Task | agent-browser | webjit run | calls | env | model | result |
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

## 2026-11-02, ten use cases, webjit at 7557f73 (prose reads, waiting guards, corpus merged)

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

Four live `webjit run` invocations total, on the two allowed sites only, using a newly
created `WEBJIT_SESSION=stream` tab and read-only tasks. No existing user tabs were used.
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
WEBJIT_SESSION=stream target/release/webjit --json --verbose run 'Read https://the-internet.herokuapp.com/login without submitting or changing the form. Report the page heading, form field labels and submit button label. Use only this page.' --max-calls 2
WEBJIT_SESSION=stream target/release/webjit --json --verbose run 'On https://news.ycombinator.com read the number 1 story title, open its comments page, and report its first comment. Stay on news.ycombinator.com and do not open external story links. Read only; do not vote, reply, log in, or submit anything.' --max-calls 3
WEBJIT_SESSION=stream target/release/webjit --json --verbose run 'On https://news.ycombinator.com read the number 1 story title and first comment. Use click on the first story comments link to open its comments page, then read it. Stay on news.ycombinator.com; do not open external links, vote, reply, log in, or submit anything.' --max-calls 3
WEBJIT_SESSION=stream target/release/webjit --json --verbose run 'Execute one read-only program with these steps in order: navigate https://the-internet.herokuapp.com/login; read all fields = textbox; navigate https://news.ycombinator.com; expect url https://news.ycombinator.com/; read brand = link "Hacker News"; return Login fields: {fields}. HN brand: {brand}. Each semicolon above separates a program line. Do not change or submit forms, vote, reply, log in, or visit any other site.' --max-calls 2
WEBJIT_SESSION=stream target/release/webjit close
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

## 2026-11-02, head-to-head: 30 tasks, three arms, one repeat (webjit at 26d2104)

`bench/harness.py`, same Chrome, same model (Opus 5.5; webjit formats answers with Sonnet 5.5),
same 30 goals, judged by required substrings. `ab-step`: a harness-written agent issuing one
agent-browser command per turn. `ab-batch`: the same agent emitting all commands as one script,
then one call to answer. Full table: `uv run --script bench/report.py bench/results/full-r1.jsonl`.

| Arm | Success | Total wall | Median wall | Model calls | Tasks in one call | Input tokens |
|---|---|---|---|---|---|---|
| **webjit run** | 29/30 | **187 s** | **4.1 s** | **48** | **17** | 241k |
| agent-browser, step | 30/30 | 348 s | 9.1 s | 139 | 0 | 382k |
| agent-browser, batch | 30/30 | 294 s | 8.2 s | 69 | 0 | 267k |

webjit is 1.9x faster than step mode and 1.6x faster than batch mode in total, 2.2x and 2.0x at
the median, with a third of the model calls of step mode. Seventeen of thirty tasks finished in
a single call. Per task, webjit wins 23 of 30 against batch and 25 of 30 against step; it loses
on add-remove (18 s, three calls), ddg-search, and gh-repo/docs-dependencies by a second or two.

The one failure: books-next asked for the first book on page 2 and the program read
`article @1`, which is the second match (indexes were zero-based). Fixed by making `@n`
one-based in the language, the natural reading for a model.

Caveats: single repeat; both agent-browser arms run a harness-written agent while webjit runs its
own loop; wall includes model latency, which varied 2x within the hour; the registry was on
for webjit but every goal here was new, so no run replayed.

## 2026-11-02, Haiku runtime fixes (haiku-fixes)

Baseline: release build from unchanged main at `5e2eaeb`, built in the new `haiku-fixes`
worktree before edits. Final runtime: `cc4ec9b`. Same Chrome endpoint
`http://127.0.0.1:19222`, dedicated `WEBJIT_SESSION=haiku-fixes`, registry disabled, program and
formatting model both `claude-haiku-4-5-20251001`, default four-call limit. Session closed
with `webjit close` after each five-task sample and after the direct program check.

Judgment uses the case-insensitive required substrings in `bench/tasks.json`, plus runtime
success. A successful return alone does not mean the task passed. All raw outputs, programs,
deopts and source commits are in `bench/results/haiku-fixes.jsonl`.

| Task | Before | Final after | Final failure / recovery |
|---|---|---|---|
| books-next | Pass | Fail | Read page heading and star rating instead of book title and price |
| dropdown-one | Pass | Pass | Baseline needed three unrenderable-option deopts; final needed none |
| add-remove | Fail | Fail | Returned `Delete buttons: Delete`, not a numeric count |
| books-category | Fail | Pass | Recovered from malformed click target and read `11` with a regex |
| hn-newest | Fail | Pass | Direct link read included its href |
| Total | 2/5 | 3/5 | Required 4/5 threshold **not met** |

Four post-edit samples were run, all on just these five tasks; none reached 4/5. Keep the
intermediate samples visible to avoid implying a stable gain from a favorable single sample:

| Raw phase | Commit | Passes | Changes |
|---|---|---|---|
| before | 5e2eaeb | 2/5 | Main baseline |
| runtime-v1 | 87fa363 | 2/5 | Runtime fixes and two new prompt lines |
| prompt-v1 | 80c3fcd | 2/5 | Additional generic navigation/counting/container guidance |
| prompt-v2 | 7b96e01 | 3/5 | Explicit counting example, variable dependency serialization |
| final | cc4ec9b | 3/5 | Removed ineffective extra guidance; kept requested terse documentation |

This validates the four runtime paths, but does not establish the requested Haiku success
rate. Counting and guessed targets remain model failures; no counting semantics, answer
rewriting, or extra model calls were added to the runtime to hide those failures.

Final checks (all exit 0):

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --release
cargo build --release
git diff --check
```

Release tests: **162 passed, 0 failed, 2 existing ignored** (corpus report generator and
opt-in MCP/CDP integration). New tests cover parser round trips and quoted literals,
plain and structured read targets, missing variables in all target positions, streaming
refs and dependent read segments, native select rewrites by role/name/ref, custom combobox
clicks, the option error hint, direct/all link reads without changing container prose, and
short/empty/long returns with assistant preambles.

Exact live driver invocations were `uv run --python 3.12 /tmp/haiku-five.py PHASE`, with
PHASE respectively `before`, `after`, `final`, `accepted`, and `final-code` (raw records rename
these to the descriptive phases above). The driver selected these five task goals from
`bench/tasks.json` and invoked this command once per goal, serially:

```sh
WEBJIT_CDP=http://127.0.0.1:19222 WEBJIT_SESSION=haiku-fixes \
ANTHROPIC_MODEL=claude-haiku-4-5-20251001 WEBJIT_MODEL_FAST=claude-haiku-4-5-20251001 \
WEBJIT_NO_REGISTRY=1 target/release/webjit --json run "$goal"
WEBJIT_CDP=http://127.0.0.1:19222 WEBJIT_SESSION=haiku-fixes target/release/webjit close
```

The direct check executed `target/release/webjit --json program /tmp/haiku-runtime-smoke.webjit`
with the same CDP/session, then `webjit close`. It succeeded in 1.56 s with zero model calls
and no deopts. The program (also preserved with its output in the raw results):

```text
navigate https://the-internet.herokuapp.com/dropdown
click combobox
click option "Option 1"
read selected = combobox
navigate https://books.toscrape.com/
read lines next_button = link "next"
click {next_button}
expect url **/page-2.html
read book = article @1
read url = link "In Her Wake"
return {selected}
{book}
{url}
```

It returned Option 1, In Her Wake at £12.84, and the book's full href. No whole 30-task
suite, VM, snapshot, merge, or deployment was performed.

## External benchmarks

Online-Mind2Web slice (`bench/omw-tasks.json`): 30 tasks, 10 per difficulty tier by
`reference_length` (easy 1-5, medium 6-10, hard 11+), seed 7, drawn by `bench/omw.py`. The
goal is the benchmark's task text prefixed with "Go to <website> and ". The HF dataset
`osunlp/Online-Mind2Web` (CC BY 4.0) is gated and returned 401 without a token, so the sample
was drawn with `--mirror` from a pinned Stagehand redistribution of the same file
(`bench/omw-source.json` records the URL and sampling rule). A WebBench READ slice of 40
distinct starting URLs (`bench/webbench-read-tasks.json`, `bench/webbench.py`, pinned
revision) is checked in but not yet run.

Run 2026-11-02 on the user's Chrome 149 at `127.0.0.1:19222`, executor `claude-sonnet-5-5`
for both arms (webjit formats with the same model, registry off), one repeat, 180 s cap per run,
webjit built from `eval-omw` at 457a62b (main 9dbe410 merged), agent-browser 0.38.1. `ab-step`
was not run. `--skip-write` marked two tasks `skipped` on both arms, both matching
`add ... to my cart` (Costco Mac Studio 2c8ef01a, Macy's e-gift card 199be0b5); the other 28
are read, browse, filter, calculator or quiz tasks. Each run opened one tab in the attached
Chrome and closed it (`pages_before`/`pages_after` per row; no `about:blank` left behind).
No run hit the 180 s cap (max 89 s); no captcha or impossible-task flags were raised.

Judges: `bench/judge.py` with `claude-opus-5-5`, inputs restricted to task text, action
history (webjit programs; agent-browser command lines) and final answer. (a) one-call Browser
Use-style boolean verdict; (b) WebJudge-style three stages (key points, per-step evidence,
verdict), adapted to text only: no screenshots or observed stdout are sent, so (b) sees
intentions, not page states, and is stricter than the paper's protocol. Both fail closed: a
run with an error, an empty answer or no actions is `ineligible` and counted as a failure.

| Level | Arm | Judge a pass | Judge b pass | Skipped | Median wall | Median calls | Median tokens (in + out) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| easy | webjit | 8/10 | 6/10 | 0 | 15.76s | 1 | 4810 |
| easy | ab-batch | 1/10 | 0/10 | 0 | 48.47s | 2 | 7348 |
| medium | webjit | 0/9 | 0/9 | 1 | 18.21s | 2 | 5394 |
| medium | ab-batch | 0/9 | 0/9 | 1 | 38.27s | 2 | 7760 |
| hard | webjit | 0/9 | 0/9 | 1 | 12.76s | 2 | 8720 |
| hard | ab-batch | 0/9 | 0/9 | 1 | 34.43s | 2 | 5395 |

Totals over the 28 attempted tasks per arm: webjit 8/28 by (a), 6/28 by (b), 525 s total wall,
56 model calls, 375k input + 16k output tokens; ab-batch 1/28 by (a), 0/28 by (b), 1113 s,
61 calls, 580k input + 24k output tokens. Judge agreement where both judges graded: **31/34
(91.2%)**; the three disagreements are all (a) pass / (b) fail, two of them because (b) found
no execution evidence in a command-only history (justice.gov forms, Mayo Clinic fever page)
and one a stricter reading of "open box" on Best Buy. Judge cost: 136 calls, 224k input +
69k output tokens, 832 s. For scale, published full-set Online-Mind2Web numbers in
`docs/evidence/benchmarks-landscape.md` are 30.0% for Browser Use with gpt-4o (paper, human
evaluated), 40.0% for Browser Use with Claude Sonnet 4 (HAL) and 55.0% for Stagehand with
Sonnet 4.5 (vendor); those use screenshots in judging and are not directly comparable with
this text-only, single-sample slice.

Failure modes, from the raw rows (`bench/results/omw-sonnet-5-5.jsonl`, judged sibling, and
`bench/results/omw/<task_id>/result.json`; the top-level file is the last arm written, with
per-arm copies under `<task_id>/<arm>/<repeat>/`):

- webjit: 24 of 28 runs returned an answer; 4 (REI, Google Maps, Chronicle jobs, Kohl's)
  exhausted the four-call limit after 3-4 deopts. Every medium and hard run that answered
  was failed by both judges, mostly because the program could not apply the site's filters
  (price, rating, color, playtime) and the answer reported an unfiltered or partial list.
- ab-batch: 18 of 28 runs ended in a protocol violation, the model calling `script` a
  second time (with `lines` as a JSON string) when only `done` was permitted. The smoke
  matrix shows the same mode at 2/30 with Sonnet; live multi-step sites raise it to 18/28.
  Of the 10 runs that answered, one passed (a) and none passed (b).

Commands, from `.worktrees/eval-omw` with `ANTHROPIC_BASE_URL`/`ANTHROPIC_AUTH_TOKEN` set:

```sh
cargo build --release
uv run bench/omw.py --mirror            # or without --mirror with an HF token
uv run bench/omw.py --dry-run
uv run bench/webbench.py
export PATH=/nix/store/xizhyix8137yasasjw1jg6wk71mhmpl5-agent-browser-0.38.1/bin:$PATH
ANTHROPIC_MODEL=claude-sonnet-5-5 WEBJIT_NO_REGISTRY=1 uv run --script bench/harness.py \
  --tasks-file bench/omw-tasks.json --arms webjit,ab-batch --repeats 1 --skip-write \
  --timeout 180 --results bench/results/omw-sonnet-5-5.jsonl --webjit target/release/webjit
uv run --script bench/judge.py bench/results/omw-sonnet-5-5.jsonl
uv run --script bench/report.py --judged bench/results/omw-sonnet-5-5.jsonl
uv run --with pytest python -m pytest bench/test_harness.py bench/test_judge.py
```


### Exploration mode rerun (`hard-tasks`)

Sonnet 5.5 executor, Opus 5.5 text judges, registry disabled, the same medium/hard
slice and 180 s timeout. `--levels medium,hard` selected 20 rows: 18 attempts and the
same two cart tasks skipped by `--skip-write`. No easy or agent-browser rows were run.
The complete slice ran at `6967385`; IGN and Chase were rerun at `cce1d1c` after fixing
false block detections for Zelda's "Forbidden City Entry" and retirement "403(b)"
plans. The table therefore uses two executor revisions: 16 attempts from the complete
run and the latest two affected attempts, replaced unconditionally before judging.
It is a single sample per task in the combined results, with two targeted repairs.

Evidence: `bench/results/omw-hard-tasks.jsonl` and `.judged.jsonl` are the combined
20-row results; `omw-hard-tasks.before-block-fix.jsonl` preserves the complete original
run and `omw-hard-tasks-block-fix.jsonl` preserves both replacement runs. An earlier
four-row run was stopped after missing-tool-result API errors and is retained as
`omw-hard-tasks.aborted.jsonl`; its rows are excluded from this table. The runner now
acknowledges every tool call and explicitly reports additional programs as unexecuted.
Judging began on the 18 unaffected rows while the two repairs ran, then resumed on the
combined file for those two rows. The judges receive `blocked` and `blocked_text` in
addition to the existing task, attempted programs and final answer whitelist.

| Level | Run | Judge a pass | Judge b pass | Median calls | Median wall | Blocked flags |
| --- | --- | --- | --- | --- | --- | --- |
| medium | before | 0/9 | 0/9 | 2 | 18.21s | 0 |
| medium | after | 2/9 | 0/9 | 6 | 35.70s | 1 |
| hard | before | 0/9 | 0/9 | 2 | 12.76s | 0 |
| hard | after | 0/9 | 0/9 | 3 | 19.82s | 2 |

Judge-a passes rose from **0/18 to 2/18**, both medium (IRS 2022 Form 8843 PDF and IGN
Breath of the Wild walkthrough). Judge b stayed at **0/18**. The **5/18 target was not
met**. Both levels exclude one skipped task; all attempted failures remain in the
medians and denominators. DBLP timed out at 180 s without emitting JSON: its real call
count is unknown, while the harness records 0. The displayed medium median is therefore
the median of reported counts; excluding that unknown count gives 6.5 calls. Baseline
blocked flags are 0 because the old result schema had no detector, even though its
answers described Apartments.com and Petfinder blocks.

What changed: the default budget is 12 calls (CLI and MCP); both language prompts permit
short exploration programs ending without a return; re-entry no longer assumes reads
mean the task is done or accepts assistant prose as an executed answer. Large briefs
send changed lines, metadata and removals when that is shorter; already compact briefs
stay intact. Returns with a majority of role/quoted-name lines, or over 1,500 characters
without sentence punctuation, deopt with a request for a written answer. The Macy's and
Discogs structured dumps from the old judged file are regression fixtures. Missing
targets and failed guards include up to five names for the role, ranked with the same
normalized name tiers used by resolution. Brief headers expose detected blocks, and
successful returns from a newly blocked page re-enter once for an explanation.

Remaining failures and limits:

- **Prose dumps evade the heuristic.** No live answer in this rerun triggered a raw-dump
  rejection. Maps returned search results, with no station above 4.0 and no review sort;
  Steam returned the awards page instead of negative reviews from 100-hour players;
  Discogs returned menu labels and Ahri returned carousel text. Chase's repaired run
  returned only "Personal current product / Business / Commercial". Punctuation and
  plain prose pass this syntactic validator; semantic completion still needs work.
- **Exploration can loop.** REI (12 calls, 144.24 s), Macy's (12, 41.87 s), and the quiz
  (12, 72.20 s) exhausted the budget without an answer. DBLP timed out. The quiz's
  embedded interaction remains incomplete. Four of 18 final attempts have empty answers.
- **Filters remain unverified.** Chronicle's final selection text does not establish
  tenure-track plus California; Ohio City apartments do not confirm parking or location;
  Houston returns the filter panel without establishing area or move-in date. Cars.com
  returns listings/filter text without identifying the cheapest matching V8.
- **Blocks are explicit, not passes.** REI, Kohl's and Petfinder are flagged. Kohl's
  explains Access Denied; Petfinder explains temporary unavailability. REI kept trying
  after a block and ultimately returned no answer. Block matching remains heuristic;
  regression tests cover HTTP 403 versus 403(b), Forbidden errors versus quest names,
  and common human-check wording.
- **Judge b lacks observations.** It rejected even IRS's correct PDF URL because attempted
  navigate/expect/read programs and the answer do not prove observed page state. Its
  result is the same text-only protocol described above, not the official visual judge.

The harness closed the `hard-tasks` session after each run and reported no cleanup errors.
A final explicit close left no session file; Chrome had 17 page targets both before and
after all work. Intermediate page counts varied, so counts alone do not prove tab identity.
Legacy per-task OMW exports were restored to preserve the earlier benchmark; the new
JSONL files contain the full current evidence.

Commands (from `.worktrees/hard-tasks`, existing `ANTHROPIC_*` credentials in the environment):

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --release
cargo build --release
uv run --with pytest python -m pytest bench/test_harness.py bench/test_judge.py
export ANTHROPIC_MODEL=claude-sonnet-5-5 WEBJIT_NO_REGISTRY=1
export WEBJIT_SESSION=hard-tasks WEBJIT_CDP=http://127.0.0.1:19222
uv run bench/harness.py --tasks-file bench/omw-tasks.json --levels medium,hard \
  --arms webjit --repeats 1 --skip-write --results bench/results/omw-hard-tasks.jsonl
uv run bench/harness.py --tasks-file bench/omw-tasks.json --levels medium,hard \
  --tasks b320c68bffc1f3c7f2a8dc9d5478fb27,442a450e696a96085257db6297891a4d \
  --arms webjit --repeats 1 --skip-write --results bench/results/omw-hard-tasks-block-fix.jsonl
# Replace those two task IDs with their latest rows, retaining the original full file.
uv run bench/judge.py bench/results/omw-hard-tasks.jsonl
WEBJIT_SESSION=hard-tasks target/release/webjit close
```

All required checks passed at `cce1d1c`: 186 Rust tests passed (four live-browser/report
tests ignored by default), and 17 Python checks passed, including all 14 harness checks.
## 2026-11-03, competitors: Browser Use and Stagehand on the same 30 tasks (Sonnet 5.5)

Two more arms in `bench/harness.py` run the two most-used open-source browser agents on the
same 30 goals, judged by the same `expect` substrings, with the same per-task budget (25
steps, 180 s) and the same model (`claude-sonnet-5-5`, through the same gateway). Each arm
is one process per task (`bench/arms/`) launching its own headless system Chromium 149,
never the user's Chrome on 19222. webjit / ab rows are the existing
`bench/results/matrix-claude-sonnet-5-5.jsonl`; the new rows are
`bench/results/competitors-claude-sonnet-5-5.jsonl`. One repeat. Full per-task table:

```sh
uv run --script bench/report.py bench/results/matrix-claude-sonnet-5-5.jsonl bench/results/competitors-claude-sonnet-5-5.jsonl
```

| Arm | Pass | Sum of per-task median wall | Median wall | Model calls | Input tokens | Output tokens | Tasks in one call |
|---|---|---|---|---|---|---|---|
| **webjit run** | **30/30** | **202 s** | **5.4 s** | **42** | **224k** | 8.5k | **22** |
| ab-step (agent-browser) | 29/30 | 440 s | 13.4 s | 152 | 433k | 14.8k | 0 |
| ab-batch (agent-browser) | 28/30 | 423 s | 11.7 s | 66 | **209k** | 17.6k | 0 |
| browser-use 0.13.14 | 29/30 | 522 s | 11.9 s | 69 | 1,371k | 31.6k | 11 |
| stagehand 3.7.3 | 27/30 | 420 s | 11.8 s | 171 | 1,677k | 23.7k | 0 |

webjit is 2.1x faster than Stagehand and 2.6x faster than Browser Use in total, 2.2x at the
median, with a quarter of Stagehand's model calls and a sixth to an eighth of their input
tokens (both competitors send a screenshot and a tree on most steps; webjit sends prose). Input
tokens include cache reads and cache creation for every arm.

Failures: browser-use 1 (wiki-table: the live table has no release-year column and its
`done` answer said so; its first step also produced a malformed `AgentOutput` that
browser-use retried). stagehand 3 (ddg-search: DuckDuckGo bot challenge, declined;
gh-repo: correct values but wrote "Star count" instead of the required `stars` label;
wiki-table: same missing column, `done` with task_complete=false). No task was skipped and
no run errored or timed out; the longest runs were browser-use ddg-search (131 s, 13 calls,
it retried the bot wall) and stagehand form-multi (76 s, 26 calls: it hit the 25-step
limit, then finished through Stagehand's own `done` call).

Versions: `browser-use==0.13.14` (uses `cdp-use` 1.4.5 and `anthropic` SDK; pinned in the
script's inline metadata), `@browserbasehq/stagehand@3.7.3` (`v3-latest`; AI SDK
`@ai-sdk/anthropic` 2.0.111, `ai` 5.0.284; `bench/arms/package.json`, installed with bun
1.3.14, run with node 24.15.0), Chromium 149.0.7827.114 (NixOS package), uv 0.11.19.

Configuration, exactly:

- **browser-use**: `Agent(task=goal, llm=ChatAnthropic(model=ANTHROPIC_MODEL,
  base_url=ANTHROPIC_BASE_URL, auth_token=ANTHROPIC_AUTH_TOKEN, max_retries=0,
  timeout=180), browser=Browser(executable_path=chromium, headless=True, args=[...]),
  use_judge=False, calculate_cost=False).run(max_steps=25)` inside
  `asyncio.wait_for(..., 180)`. Everything else is the package default (vision on,
  thinking on, planning on, up to 5 actions per step). `use_judge=False` removes a
  post-run grading call that is not part of doing the task. The gateway rejects forced
  `tool_choice` (`type "tool" and "any" are not supported for this model`), so the arm
  subclasses `ChatAnthropic` with `_requires_auto_tool_choice() -> True`, the same code
  path browser-use already uses for its newest Claude models; without it every step
  failed with HTTP 400. Model calls are `usage.entry_count` (every LLM invocation);
  `steps` is `number_of_steps()`. browser-use exposes no per-call latency, so `model_ms`
  is 0 for this arm.
- **stagehand**: `new Stagehand({env: "LOCAL", localBrowserLaunchOptions: {headless:
  true, executablePath: chromium, args: [...]}, model: {modelName:
  "anthropic/<ANTHROPIC_MODEL>", apiKey: <token>, baseURL: ANTHROPIC_BASE_URL + "/v1"},
  disablePino: true, verbose: 0})`, then `stagehand.agent({model}).execute({instruction:
  goal, maxSteps: 25})` raced against a 180 s timer. Default `dom` tool mode. Its AI SDK
  provider sends the token as `x-api-key`; the gateway accepts that as well as a bearer
  token (checked with one minimal request each before the runs). Calls, tokens and model
  time are counted by wrapping `fetch` on `/v1/messages` and reading the SSE usage
  events, because Stagehand's own `usage` omits cache-creation tokens.
- Both: `--ozone-platform=headless --password-store=basic` appended to Chromium. The
  NixOS `chromium` wrapper injects `--ozone-platform=wayland --password-store=gnome-libsecret
  --remote-debugging-port=19222` before the launcher's flags; Chromium takes the last
  value of a repeated switch, so each launcher's own random port wins (verified with
  `ss`), and the two appended flags keep the bench off Wayland and the keyring.
  Telemetry and cloud sync are disabled through the environment.

Not usable, and why: Stagehand 4.x (`latest`, 4.3.0) is a client for the hosted Stagehand
API (`api.stagehand.browserbase.com`) with no `agent()` or local execution, so it cannot
reach a loopback gateway; 3.7.3 is the last fully local release. Running the Stagehand
script with bun hangs after "Launching local browser" (the CDP handshake never completes
under bun 1.3.14; chrome-launcher alone works), hence node. Playwright's downloaded
Chromium does not start on NixOS (`libnspr4.so` missing), hence the system binary.

Caveats: single repeat and wall includes model latency. The 22 tasks that do not use
the-internet.herokuapp.com ran first because that site returned 503 for about an hour;
the 8 herokuapp tasks ran once it answered 200 again, so the two batches are an hour
apart. The substring judge is lenient and literal in both directions: ab-step "passed"
ddg-search by naming `agent-browser` while explaining the bot wall, and Stagehand
"failed" gh-repo with correct values and a different label. Both competitors run their
own agent loops and prompts, as webjit does; agent-browser arms run a harness-written loop.

## Headline: official Online-Mind2Web Easy (2026-11-03)

The pinned Stagehand mirror contains **83 official Easy tasks**, selected by `level`
into `bench/omw-easy.json`; no reference-length sampling is used for this headline.
Agent: `claude-sonnet-5-5`, 12-call webjit cap, registry disabled, user's Chrome on
`http://127.0.0.1:19222`. Judge: `claude-opus-5-5`, existing two text judges;
judge b is the headline verdict. This is a text-only adaptation, not the paper's
screenshot-based evaluation. Blocked/challenge task-arm pairs are excluded across
all repeats and listed separately; other errors remain failures. All attempted
runs remain in wall medians; usage/env medians use reported measurements from
successful and failed attempts, with coverage shown. Judge errors are never passes.

### SOTA references

| System | Benchmark / evidence | Success / score | Median wall |
| --- | --- | --- | --- |
| Browser Use Cloud ultrafast | Vendor production completed-run median, Oct 16–29, 2026; not OMW Easy | Not reported | ~22 s |
| GPT-6.1 Sol medium + browser-use | Browser Use Bench v2.1, 180 tasks; encrypted benchmark, not runnable here | 79.6/100 rubric score | 7.9 min |
| Claude Computer Use 3.7 | Online-Mind2Web paper, Easy, human evaluation | 90.4% | Not stated for Easy |
| OpenAI Operator | Online-Mind2Web paper, Easy, human evaluation | 83.1% | Not stated for Easy |

Sources: [Ultrafast vendor report](https://browser-use.com/posts/bu-ultrafast-is-live),
[Browser Use agent leaderboard](https://browser-use.com/benchmarks/agents),
[Online-Mind2Web paper v4, §4.2](https://arxiv.org/html/2504.01382v4#S4.SS2).
These different datasets, judges, scoring rules and environments do not establish
an apples-to-apples ranking. In particular, G1's 80% target is below both Easy
paper reference rows, and BU Bench's 79.6 is a rubric score, not an OMW pass rate.

### Baseline: main `62ad4e5`, one repeat

All 83 tasks attempted, no skips; 9 ineligible, 74 eligible. The frozen baseline
binary predates tonight's runtime merges. Execution ran 04:10–07:20 UTC with long
shared-Chrome queue intervals; lock waiting is excluded from per-task wall.

| Level | Arm | Judge a pass | Judge b pass | Ineligible tasks | Skipped | Median wall | Median env | Median calls | Median tokens | Usage rows | Repeat agreement (unanimous; pairwise) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| easy | webjit | 28/74 | 15/74 | 9 | 0 | 20.86s | 7.22s | 3 | 18691 | 82/83 | n/a (one repeat) |

Judge b: **15/74 (20.3%)**. Judge a: 28/74. The two judges agreed on 51/61
eligible rows where both graded. There was one 180 s execution timeout, no cleanup
errors, and four judge errors. The timeout produced no usage JSON (82/83 coverage);
it remains a failure and remains in wall, but is not a zero usage measurement.

| Gate | Baseline value | Target | Met? |
| --- | --- | --- | --- |
| G1 judge b pass | 15/74 = 20.3% | ≥80% eligible | Unmet |
| G2 median wall | 20.86 s | ≤12 s | Unmet |
| G3 median calls | 3 | ≤2 | Unmet |
| G4 median tokens | 18,691 | ≤30,000 | Met |

The usage gate decisions are unchanged even if the single unknown timeout's
usage is arbitrarily large. Raw evidence: `bench/results/easy83-main-r1.jsonl`
and `.judged.jsonl`; invocation and binary provenance: `easy83-provenance.json`.

Baseline ineligible tasks (excluded, never passes):

- `29b7372d5a3884a2ba831af2d117af3c` (https://www.google.com/finance/): 403
- `3dca7cbe7d086619d837ff9f5312cebc` (https://us.shein.com/): verify you are human; agent report: verify you are human I couldn't complete this: SHEIN is now showing a "verify you are human" check, and I won't try to get around it. I also couldn't apply a pink filter to Automotive -> Car Jack. The menu click on "Automotive" and the click on
- `3ec0f6138d37fadcb989347a6088ec45` (https://www.bbb.org/): captcha; agent report: captcha The BBB accreditation page is open at https://www.bbb.org/get-accredited. Its main heading is "Get Accredited" and it has a form titled "Learn more about BBB Accreditation".; judge b: No observed evidence shows that bbb.org loaded or that the get-ac
- `47186fac8e7c7277af01144644eb4e0b` (https://www.parkers.co.uk/): captcha; agent report: captcha The Parkers page is now titled "top buys 2026" (I couldn't find a "top buys 2025" list). Its first car is the Renault 4 E-Tech Electric, Parkers Car of the Year 2026. On its Ownership cost page, the running costs are rated 4.5 out of 5. Specifics: -
- `561693d6eec7bbfba3fefe9e4b26decb` (https://www.marriott.com/): access denied; agent report: access denied Access Denied You don't have permission to access "http://www.marriott.com/default.mi" on this server. Reference #18.4c6adc17.1793688000.3124e078 https://errors.edgesuite.net/18.4c6adc17.1793688000.3124e078
- `5e1b8254c123c80178cc28e0afdb14f0` (https://seatgeek.com/): captcha; agent report: captcha The SeatGeek Help page content: DataDome CAPTCHA; judge b: The agent was blocked by a DataDome CAPTCHA when trying to access SeatGeek's help pages. No help page content was retrieved, and no page about buying tickets was identified. The final answer
- `99daaed9a83c266341d28aa40067d376` (https://boardgamegeek.com/): judge b: The agent never showed that The Hotness list was loaded and instead returned the overall Board Game Rank page. The final answer does not identify any game. The 2-player requirement was never checked, and the rating filter was not applied to Hotness entries.
- `9ef1a8972f375db59c0e6329e11b7939` (https://www.landwatch.com/): access denied; agent report: access denied I couldn't find the lowest-priced farm land in Wilkes County, NC. LandWatch blocked access with an "Access Denied" error (Reference #18.a589cc17.1793689738.197e38d8). This happened on both the homepage and the Wilkes County listings page
- `ade4c09ad3fdb1607209750924cd232f` (https://www.flightaware.com/): captcha; agent report: captcha FlightAware showed a captcha block on the AeroAPI page, so I stopped there and did not try to get past it. The comparison below is partial. It comes from what I read before the block.  AeroAPI has three plans: Personal, Standard and Premium.  Person

Exact commands (baseline binary built at the initial worktree revision, with no
Rust changes relative to `62ad4e5`):

```sh
cargo build --release
cp target/release/webjit /tmp/webjit-easy83-main-62ad4e5
ANTHROPIC_MODEL=claude-sonnet-5-5 WEBJIT_SESSION=bench-easy83 WEBJIT_NO_REGISTRY=1 WEBJIT_CDP=http://127.0.0.1:19222 uv run bench/harness.py --tasks-file bench/omw-easy.json --arms webjit --repeats 1 --timeout 180 --webjit /tmp/webjit-easy83-main-62ad4e5 --results bench/results/easy83-main-r1.jsonl
uv run bench/judge.py bench/results/easy83-main-r1.jsonl
uv run bench/report.py --judged bench/results/easy83-main-r1.jsonl
```

The judge was drained incrementally while the harness ran; resumption skips
already judged triples. Duplicate legacy OMW exports were removed from this
worktree after completion; the JSONL evidence is retained.

Final measurements follow after the main-branch quiet-period gate.

## 2026-11-03, Online-Mind2Web matched three-arm comparison

webjit no replay, judge A: **2/20**, below browser-use (4/20) and below stagehand (3/20).

webjit no replay, judge B: **4/20**, above browser-use (0/20) and above stagehand (2/20).

webjit default, judge A: **2/20**, below browser-use (4/20) and below stagehand (3/20).

webjit default, judge B: **3/20**, above browser-use (0/20) and above stagehand (2/20).

| Level | Arm | Pass A | Pass B | Median wall | Median calls / steps | Median tokens (in + out) | Total tokens (in / out) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| easy | webjit no replay | 6/10 | 6/10 | 26.11s | 4 / — | 30,337.0 | 477,185 / 11,922 |
| easy | webjit default | 4/10 | 2/10 | 17.29s | 1.5 / — | 10,535.5 | 268,030 / 7,810 |
| easy | browser-use | 3/10 | 0/10 | 58.46s | 5.5 / 6.5 | 114,710.5 | 1,219,062 / 39,372 |
| easy | stagehand | 5/10 | 1/10 | 22.76s | 8 / 7 | 80,458.5 | 845,363 / 15,209 |
| medium | webjit no replay | 1/10 | 3/10 | 74.22s | ≥8 / — | ≥93,171.5 | ≥1,411,886 / ≥23,412 |
| medium | webjit default | 1/10 | 2/10 | 68.28s | ≥7.5 / — | ≥81,473.0 | ≥1,240,557 / ≥19,316 |
| medium | browser-use | 2/10 | 0/10 | 75.46s | 9 / 10 | 202,452.0 | 1,932,746 / 43,061 |
| medium | stagehand | 2/10 | 2/10 | 38.55s | 13 / 14 | 107,318.0 | 1,251,767 / 15,882 |
| hard | webjit no replay | 1/10 | 1/10 | 70.65s | 12 / — | 189,419.0 | 1,767,519 / 33,562 |
| hard | webjit default | 1/10 | 1/10 | 70.65s | 12 / — | 189,419.0 | 1,767,519 / 33,562 |
| hard | browser-use | 2/10 | 0/10 | 80.88s | 10 / 11 | 210,048.5 | 2,027,441 / 62,714 |
| hard | stagehand | 1/10 | 0/10 | 48.96s | 13.5 / 18.5 | 159,323.5 | 1,761,820 / 24,380 |

Same owned headful browser on 19223, Sonnet 5.5, unchanged Opus 5.5 judges, one scored trial per task/arm/variant, all 30 tasks including the two earlier skipped cart tasks. Competitors capped at 12 steps, webjit at default 12 calls. The literal default webjit includes registry replays; the extra no-replay control replaces cache-affected rows only. Judge B has additional page observations only for webjit, so the evidence is asymmetric. Calls and steps differ; Stagehand steps here are action counts. ≥ marks resource undercounts after missing webjit JSON. Full protocol, source/artifact provenance, commands, failures, default/cold distinction and task matrix: [evidence/competitors-omw.md](evidence/competitors-omw.md).


### Tonight's runs on the owned browser (2026-11-03, one repeat each)

Same 83 tasks, `webjit browser` (patched Chromium 149, fresh persistent profile), Sonnet 5.5,
12-call cap, registry disabled, Opus 5.5 judges with webjit's exported observations attached
(`judge_b_evidence_version` in the rows). Host load averaged 15-45 all night; a Chromium
build shared the box, so wall is inflated. Files: `bench/results/easy83-owned-*.judged.jsonl`.

| main at | engine | eligible | judge A | judge B | median wall | browser time | calls | tokens |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| pre-change (62ad4e5) | stock | 70 | 28 (40%) | 14 (20%) | 18.4 s | 5.6 s | 3 | 21k |
| evidence-return (70fda1b) | stock | 72 | 37 (51%) | 47 (65%) | 25.4 s | 9.6 s | 3.5 | 31k |
| + URL rule (b8ec6cc) | stock | 72 | 39 (54%) | 44 (61%) | 35.1 s | 9.7 s | 6 | 54k |
| + URL rule, build 3 (0eee380) | native | 74 | 38 (51%) | 36 (49%) | 25.6 s | 6.1 s | 5 | 54k |

Two judge-A passes over identical evidence-return rows differed by 8 tasks (45 vs 37), so
one judge pass carries about plus or minus 10 points; the pre-change rows judged 40% both
times. Judge B on the pre-change row saw no observations (older binary) and is a floor.
The matched competitor run on 30 tasks is in `docs/evidence/competitors-omw.md`.

### Current main, native engine on build 3, two repeats (2026-11-03 10:30-13:00 UTC)

`webjit browser` restarted on build 3, main 142a0f6 (evidence contract, URL checks, registry
contract, native engine), Sonnet 5.5, 12-call cap, registry disabled, Opus 5.5 judges with
observations. File: `bench/results/easy83-owned-main-native-r2.judged.jsonl`.

| repeat | eligible | judge A | judge B | median wall | browser time | calls | tokens |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | 72 | 42 (58%) | 40 (56%) | 26.9 s | 5.2 s | 5 | 60k |
| 2 | 71 | 33 (46%) | 42 (59%) | 30.0 s | 5.7 s | 6 | 71k |
| pooled | 143 | 52% | 57% | 28.3 s | 5.5 s | | |

Repeat agreement over 70 paired tasks: judge A 46, judge B 47. Judge-B pass in both repeats
29 (41%); in at least one 52 (74%). The gap between 41% and 74% is run-to-run variance on
live sites plus judge noise, and it is larger than any single change measured tonight.
