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
