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

## 2026-11-02, Haiku runtime fixes (haiku-fixes)

Baseline: release build from unchanged main at `5e2eaeb`, built in the new `haiku-fixes`
worktree before edits. Final runtime: `cc4ec9b`. Same Chrome endpoint
`http://127.0.0.1:19222`, dedicated `BDU_SESSION=haiku-fixes`, registry disabled, program and
formatting model both `claude-haiku-4-5-20251001`, default four-call limit. Session closed
with `bdu close` after each five-task sample and after the direct program check.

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
BDU_CDP=http://127.0.0.1:19222 BDU_SESSION=haiku-fixes \
ANTHROPIC_MODEL=claude-haiku-4-5-20251001 BDU_MODEL_FAST=claude-haiku-4-5-20251001 \
BDU_NO_REGISTRY=1 target/release/bdu --json run "$goal"
BDU_CDP=http://127.0.0.1:19222 BDU_SESSION=haiku-fixes target/release/bdu close
```

The direct check executed `target/release/bdu --json program /tmp/haiku-runtime-smoke.bdu`
with the same CDP/session, then `bdu close`. It succeeded in 1.56 s with zero model calls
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
for both arms (bdu formats with the same model, registry off), one repeat, 180 s cap per run,
bdu built from `eval-omw` at 457a62b (main 9dbe410 merged), agent-browser 0.38.1. `ab-step`
was not run. `--skip-write` marked two tasks `skipped` on both arms, both matching
`add ... to my cart` (Costco Mac Studio 2c8ef01a, Macy's e-gift card 199be0b5); the other 28
are read, browse, filter, calculator or quiz tasks. Each run opened one tab in the attached
Chrome and closed it (`pages_before`/`pages_after` per row; no `about:blank` left behind).
No run hit the 180 s cap (max 89 s); no captcha or impossible-task flags were raised.

Judges: `bench/judge.py` with `claude-opus-5-5`, inputs restricted to task text, action
history (bdu programs; agent-browser command lines) and final answer. (a) one-call Browser
Use-style boolean verdict; (b) WebJudge-style three stages (key points, per-step evidence,
verdict), adapted to text only: no screenshots or observed stdout are sent, so (b) sees
intentions, not page states, and is stricter than the paper's protocol. Both fail closed: a
run with an error, an empty answer or no actions is `ineligible` and counted as a failure.

| Level | Arm | Judge a pass | Judge b pass | Skipped | Median wall | Median calls | Median tokens (in + out) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| easy | bdu | 8/10 | 6/10 | 0 | 15.76s | 1 | 4810 |
| easy | ab-batch | 1/10 | 0/10 | 0 | 48.47s | 2 | 7348 |
| medium | bdu | 0/9 | 0/9 | 1 | 18.21s | 2 | 5394 |
| medium | ab-batch | 0/9 | 0/9 | 1 | 38.27s | 2 | 7760 |
| hard | bdu | 0/9 | 0/9 | 1 | 12.76s | 2 | 8720 |
| hard | ab-batch | 0/9 | 0/9 | 1 | 34.43s | 2 | 5395 |

Totals over the 28 attempted tasks per arm: bdu 8/28 by (a), 6/28 by (b), 525 s total wall,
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

- bdu: 24 of 28 runs returned an answer; 4 (REI, Google Maps, Chronicle jobs, Kohl's)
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
ANTHROPIC_MODEL=claude-sonnet-5-5 BDU_NO_REGISTRY=1 uv run --script bench/harness.py \
  --tasks-file bench/omw-tasks.json --arms bdu,ab-batch --repeats 1 --skip-write \
  --timeout 180 --results bench/results/omw-sonnet-5-5.jsonl --bdu target/release/bdu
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
export ANTHROPIC_MODEL=claude-sonnet-5-5 BDU_NO_REGISTRY=1
export BDU_SESSION=hard-tasks BDU_CDP=http://127.0.0.1:19222
uv run bench/harness.py --tasks-file bench/omw-tasks.json --levels medium,hard \
  --arms bdu --repeats 1 --skip-write --results bench/results/omw-hard-tasks.jsonl
uv run bench/harness.py --tasks-file bench/omw-tasks.json --levels medium,hard \
  --tasks b320c68bffc1f3c7f2a8dc9d5478fb27,442a450e696a96085257db6297891a4d \
  --arms bdu --repeats 1 --skip-write --results bench/results/omw-hard-tasks-block-fix.jsonl
# Replace those two task IDs with their latest rows, retaining the original full file.
uv run bench/judge.py bench/results/omw-hard-tasks.jsonl
BDU_SESSION=hard-tasks target/release/bdu close
```

All required checks passed at `cce1d1c`: 186 Rust tests passed (four live-browser/report
tests ignored by default), and 17 Python checks passed, including all 14 harness checks.

### In-loop self-check rerun (`self-check`)

The executor now reviews each validated return with a separate short completion prompt
and a strict `check` tool on the same Sonnet 5.5 model. It receives the goal, final compact
brief, attempted program texts and answer. An unsatisfied review names the missing work
and returns it to the program conversation. There are at most two reviews; a subsequent
validated answer is accepted without another review. A review failure always gets a
repair turn, including at the program budget boundary. Reviews are additional to the
12 program-generation calls and are included in total calls, tokens and model time.
`self_check` records passes, fails, last missing requirement and review-only time/tokens.
`BDU_NO_SELF_CHECK=1` disables reviews.

A failed review or two consecutive matching guard/lookup failures attach a viewport
JPEG (quality 60, at most 1280 physical pixels wide) beside the brief. Capture failures
leave text recovery available; `screenshots` counts successful attachments only.
`BDU_NO_SCREENSHOT=1` disables capture. Three consecutive identical post-program compact
briefs (including URL) send a different-approach hint; `stalls` counts these interventions.
The language prompts also remind the executor to establish every named filter and condition.

The first attempted run stopped after REI exposed an API compatibility error:
Sonnet 5.5 rejects forced `tool_choice` (`tool`/`any`). The final client keeps
`strict: true` on the check tool, requests that tool in the system prompt, and allows
automatic selection. It validates exactly one typed result; malformed or missing
results fail closed and still count their usage. The aborted one-row result is
`bench/results/omw-self-check.aborted.jsonl`, excluded from the full rerun.
The second partial run is `omw-self-check.short-review.jsonl`, excluded from the final table.
Its Ohio City reviews each used the entire 512-token output budget and failed validation;
the final client allows 2048 output tokens for reviews.


Commands (from `.worktrees/self-check`; credentials already in the environment):

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --release
cargo build --release
uv run --with pytest python -m pytest bench/test_harness.py bench/test_judge.py
export ANTHROPIC_MODEL=claude-sonnet-5-5 BDU_NO_REGISTRY=1
export BDU_SESSION=self-check BDU_CDP=http://127.0.0.1:19222
uv run bench/harness.py --tasks-file bench/omw-tasks.json --levels medium,hard \
  --arms bdu --repeats 1 --skip-write --results bench/results/omw-self-check.jsonl
uv run bench/judge.py bench/results/omw-self-check.jsonl
BDU_SESSION=self-check BDU_CDP=http://127.0.0.1:19222 target/release/bdu close
```

All required checks passed at `b3d3862`: 189 Rust tests (four live-browser/report
checks ignored by default) and 17 Python tests. The full slice uses that executor
revision, Sonnet 5.5, no registry, and the existing 180-second per-task timeout.

Evidence: `bench/results/omw-self-check.jsonl` and `.judged.jsonl` contain the
complete 20-row slice (18 attempts, two cart skips). Both text judges ran unchanged
with Opus 5.5. The table excludes the two partial runs above and all skipped rows.

| Run | Judge a pass | Judge b pass | Median reported calls | Median wall | Self-check P/F | Screenshots | Stalls |
| --- | --- | --- | --- | --- | --- | --- | --- |
| hard-tasks (before) | 2/18 | 0/18 | 3.5 | 30.01s | 0/0 | 0 | 0 |
| self-check (after) | 0/18 | 0/18 | 12 | 63.00s | 4/15 | 17 | 16 |

**Judge a fell from 2/18 to 0/18; judge b stayed at 0/18. The 6/18 target was not
met.** This run does not demonstrate a task-completion improvement. Median wall
rose from 30.01 s to 63.00 s. Empty answers rose from 4/18 to 11/18. Internal
self-checks passed four times (IRS, Chronicle, IGN, Petfinder), but none of those
rows passed either judge. Chronicle's accepted answer was empty.

DBLP timed out without JSON in both runs. The harness reports zero calls, but the
actual calls, tokens, self-checks, screenshots and stalls are unknown. The aggregate
call medians above include those reported zeros for consistency with earlier tables;
excluding DBLP gives 4 before and 12 after. Unknown intervention counts are excluded
from totals, so these are measured totals for 17 reporting tasks. The old executor
had none of these interventions. Medium medians changed from 6 calls / 35.70 s to
9 / 45.93 s; hard changed from 3 / 19.82 s to 12 / 69.79 s. All failures remain in
the wall medians and pass denominators.

P/F means pass/fail; each judge pair is a/b. Calls include review calls, and SC is
self-check passes/fails. `?` means unavailable, not zero. Short IDs identify the
full task IDs in the JSONL evidence.

| Task (ID prefix) | Level | Before a/b | After a/b | SC P/F | Shots | Stalls | Calls | Wall | Remaining failure |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| REI shoes (`d730f4ff`) | medium | F/F | F/F | 0/1 | 1 | 0 | 13 | 89.42s | Bot check; budget exhausted |
| DBLP CVPR (`5d542a7e`) | medium | F/F | F/F | ? | ? | ? | ? | 180.23s | 180 s timeout; no JSON |
| Maps gas station (`0e42c3a7`) | medium | F/F | F/F | 0/2 | 2 | 1 | 9 | 41.54s | Unlabeled ratings; no sorted reviews |
| IRS Form 8843 (`2c20d87a`) | medium | P/F | F/F | 1/0 | 0 | 0 | 4 | 22.51s | PDF load not established in judge evidence |
| Chronicle jobs (`b9225088`) | medium | F/F | F/F | 1/0 | 0 | 1 | 9 | 42.01s | Empty answer despite passing check |
| IGN walkthrough (`b320c68b`) | medium | P/F | F/F | 1/0 | 0 | 0 | 5 | 38.35s | Walkthrough load not established in judge evidence |
| Ohio City apartments (`207e933d`) | medium | F/F | F/F | 0/1 | 3 | 1 | 13 | 56.29s | Amenity filters not applied; budget exhausted |
| Macy's bags (`636b07af`) | medium | F/F | F/F | 0/0 | 0 | 1 | 12 | 93.47s | Filter interaction loop; budget exhausted |
| Discogs submissions (`fb7b4f78`) | medium | F/F | F/F | 0/0 | 0 | 2 | 12 | 45.93s | Navigation loop; budget exhausted |
| Steam reviews (`c801d1c9`) | hard | F/F | F/F | 0/2 | 2 | 0 | 14 | 93.65s | Missing winner/reviews; budget exhausted |
| PhET decay (`1ab384fb`) | hard | F/F | F/F | 0/1 | 1 | 2 | 13 | 154.58s | Nucleus/decay result unverified; budget exhausted |
| Houston condo (`367d843c`) | hard | F/F | F/F | 0/2 | 2 | 1 | 15 | 75.14s | Rent/area/date evidence insufficient |
| Kohl's swimsuit (`824eb7bb`) | hard | F/F | F/F | 0/2 | 2 | 0 | 14 | 77.79s | Access Denied; budget exhausted |
| Cars.com BMW (`fcf4952d`) | hard | F/F | F/F | 0/2 | 2 | 2 | 12 | 62.39s | Filter dump; cheapest car/price missing |
| Ahri skin (`c39d6c24`) | hard | F/F | F/F | 0/2 | 2 | 2 | 11 | 38.67s | Data Dragon dump; final website skin not browsed |
| Petfinder rabbits (`f707d765`) | hard | F/F | F/F | 1/0 | 0 | 0 | 9 | 69.79s | Female filter/zero-results claim unverified |
| Multiplication quiz (`1223b075`) | hard | F/F | F/F | 0/0 | 0 | 2 | 12 | 44.48s | Embedded quiz unfinished; budget exhausted |
| Chase calculator (`442a450e`) | hard | F/F | F/F | 0/0 | 0 | 1 | 12 | 63.62s | Calculator not completed; budget exhausted |

Review-only overhead (included in the main counters; excludes subsequent repair
programs and screenshot costs):

| Task | Extra calls | Input tokens | Output tokens | Review model time |
| --- | --- | --- | --- | --- |
| REI shoes | 1 | 1,833 | 218 | 3.538s |
| DBLP CVPR | ? | ? | ? | ? |
| Maps gas station | 2 | 9,051 | 472 | 5.137s |
| IRS Form 8843 | 1 | 1,351 | 151 | 2.198s |
| Chronicle jobs | 1 | 3,767 | 365 | 3.495s |
| IGN walkthrough | 1 | 4,132 | 82 | 1.467s |
| Ohio City apartments | 1 | 1,910 | 260 | 2.477s |
| Macy's bags | 0 | 0 | 0 | 0.000s |
| Discogs submissions | 0 | 0 | 0 | 0.000s |
| Steam reviews | 2 | 11,240 | 663 | 7.261s |
| PhET decay | 1 | 2,284 | 340 | 4.806s |
| Houston condo | 2 | 9,001 | 1,087 | 10.280s |
| Kohl's swimsuit | 2 | 3,288 | 433 | 4.239s |
| Cars.com BMW | 2 | 11,090 | 641 | 6.110s |
| Ahri skin | 2 | 7,041 | 479 | 5.318s |
| Petfinder rabbits | 1 | 4,483 | 1,104 | 9.929s |
| Multiplication quiz | 0 | 0 | 0 | 0.000s |
| Chase calculator | 0 | 0 | 0 | 0.000s |
| **Measured total (17 tasks)** | **19** | **70,471** | **6,295** | **66.255s** |

Across the 17 reporting tasks, mean review overhead was **1.12 calls, 4,516 tokens
(4,145 input + 370 output, rounded), and 3.90 s per task**. Median review overhead
was 1 call, 3,721 tokens and 3.54 s. Thirteen tasks reached a review;
the remaining four reporting tasks used none. These are measured review costs,
not a causal estimate of the whole-run slowdown: repair programs, screenshot inputs,
longer exploration and site variability also affect the run. No dollar estimate is
made because provider pricing was not measured.

Remaining causes and limits:

- **Detection did not yield completion.** Fifteen failed checks named
  missing work, including Maps' >4.0 station and lowest-rating sort, Ohio City's
  three amenities, and Cars.com's missing cheapest qualifying listing. The runner
  still exhausted budgets or returned incomplete results. Eleven attempts ended
  with empty answers (including DBLP's timeout), versus four previously.
- **Passing checks can be wrong or insufficient.** Chronicle returned an empty
  `read jobs = list @7` value and passed. Petfinder's answer claimed zero female
  matches but the judges found no evidence the Female filter was applied. These
  false positives remain; this change is not a proof of goal satisfaction.
- **The two-check cap permits bad final answers.** Maps returned unlabeled ratings,
  Cars.com returned chips and a link without a price, and Ahri returned 15,373
  characters of Data Dragon JSON after both checks were spent. The syntactic dump
  heuristic still accepts these forms. Houston used 15 total calls (13 program
  calls + 2 reviews): a failed review at the program budget boundary got the
  guaranteed repair turn, but availability was still not established.
- **Screenshots and stall hints are insufficient for control failures.** Ohio City
  captured three screenshots; Discogs and the quiz had two stalls each. None
  completed. Macy's alternated lookup/action errors and exploration, avoiding the
  consecutive matching-failure trigger. Screenshots supply visual context, but
  action targeting still depends on the brief's named elements/refs.
- **Access and embedded interactions remain blockers.** REI encountered a bot
  check, Kohl's returned Access Denied, DBLP timed out, and PhET/the quiz did not
  establish the requested simulation/quiz state. Honest block explanations are
  still failures of the original task.
- **Judge evidence remains limited and variable.** Both judges rejected IRS and
  IGN for missing observed page/load evidence in the whitelisted action history
  and answer, even though judge a accepted them previously. Self-check sees the
  final brief; judges do not. The judges remain text-only, not the official visual
  protocol. We retained every new verdict without replacements or reranking.

The harness reported no cleanup errors. A final explicit `bdu close` left exactly
the same 17 page target IDs as the initial snapshot: zero missing and zero new.
Legacy per-task OMW exports were restored; the new JSONL files preserve this run.
