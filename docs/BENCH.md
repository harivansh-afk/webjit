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
