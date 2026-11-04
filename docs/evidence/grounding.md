# Grounding and verifier default experiment

Protocol: fresh build-3 Chromium on port 19235, private profile
`/tmp/bdu-grounding/profile`; Sonnet 5.5, whole DSL, 12-call cap,
registry/SDK/warm paths disabled. Smoke: all 30 `bench/tasks.json` tasks.
Grounding gate: all 20 `bench/omw-easy-gate20.json` tasks, Opus 5.5
judges A and B with observations. Grade: all 83 `bench/omw-easy.json`
tasks, two repeats each off/on, same browser and judges. Fresh controls only.
Failures remain in denominators. Record eligible results separately if needed.

Decision fixed before measurement: enable grade by default only if its judge B
score is no lower than off in each repeat and verified=true precision against B
is at least 75%. Otherwise retain off. Report recall, median wall, calls and tokens.

## Exact commands

Run from `/home/rathi/Documents/Git/browser-dom-use/.worktrees/grounding`.
Every source change was committed and pushed before tests or measurements.
The baseline release was built at `001549e`; the changed runtime is `f5e7b10`.
The binaries are copied once and never rebuilt in place during measurements.

```sh
git push -u origin grounding
cargo build --release -p bdu
cp target/release/bdu /tmp/bdu-grounding/bdu-before
# After the grounding implementation commit and push:
cargo build --release -p bdu
cp target/release/bdu /tmp/bdu-grounding/bdu-after
cargo test

mkdir -p /tmp/bdu-grounding
cp /tmp/bdu-agent-b3/launch.sh /tmp/bdu-grounding/launch.sh
sed -i 's@/tmp/bdu-agent-b3/profile@/tmp/bdu-grounding/profile@g; s/19225/19235/g' /tmp/bdu-grounding/launch.sh
export WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000
/tmp/bdu-grounding/launch.sh > /tmp/bdu-grounding/browser.log 2>&1 &
export OPENAI_API_KEY=$(cat /home/rathi/Documents/Git/computer-use/.openai-api-key)
export BDU_CDP=http://127.0.0.1:19235 BDU_SESSION=grounding BDU_NO_REGISTRY=1
export BDU_VERIFY=0 BDU_SDK=0 BDU_WARM_FIRST=0 ANTHROPIC_MODEL=claude-sonnet-5-5
export BDU_PROMPT=whole BDU_LANG=dsl
unset HARNESS_LOCK BDU_ENGINE BDU_BRIEF_SDK BDU_BRIEF_DATA BDU_MODEL
uv run --script bench/grounding_compare.py grounding
git push
uv run --script bench/grounding_compare.py grade
# Judging is resumable and runs incrementally while measurements continue:
uv run --script bench/judge.py bench/results/grounding/gate-before.jsonl
uv run --script bench/judge.py bench/results/grounding/gate-after.jsonl
uv run --script bench/judge.py bench/results/grounding/easy-off.jsonl
uv run --script bench/judge.py bench/results/grounding/easy-grade.jsonl
uv run --script bench/grounding_report.py
```

`grounding_compare.py` calls unchanged `harness.run_one`, with `skip_write=False`,
180-second task deadline and the harness's 12-call cap. It avoids legacy OMW
compatibility-file overwrites. Each task pair alternates execution order; grade
reverses order in repeat two. `bench/judge.py` is unchanged. Its observations and
all intermediate A/B stages remain in the judged rows. No task is selectively
retried. Concurrent host work and changing live sites still limit causal claims.

Results pending.

## Contract interpretation

The existing `require`/`proved` mapping stays mandatory. A valid explicit proof
citation is the alternative to copying its value into the answer. Therefore every
accepted return takes the citation branch of “substring OR cited”; no heuristic
association between opaque requirement labels and uncited variables is introduced.
Case, whitespace and numeric presentation cannot reject a properly cited answer.
The executor does not prove semantic entailment, as before; the independent judge
checks it. Unknown/duplicate/missing/empty/stale citations and invalid placeholders
retain their existing diagnostics. Empty answers still deopt as `Ungrounded answer`.
Python remains unchanged. The raw-dump heuristic and 12-call cap remain unchanged.

The first `cargo test` found two assertions for the intentionally removed prose
restriction. Their invalid-proof cases were updated; the subsequent complete
`cargo test` passed. Runtime binaries remain frozen throughout measurement.

## Initial trial and single prompt follow-up

The initial runtime/prompt at `f5e7b10` removed the prose restriction but still
returned a checkbox description instead of the explicitly requested final-state
format. Both checkbox variants did this. Wikipedia reads also selected a contents
toggle and a Python row lacking the requested release year. A single generic prompt
correction (`f01639b`) tells the model to inspect reads before extracting/counting/
reformatting and gives a neutral product/price example. No task-specific expected
answer was added. Initial artifacts remain in `bench/results/grounding`; the full
fresh paired follow-up and grade repeats use `bench/results/grounding-final`.

Initial-trial cleanup limitation: unchanged harness session cleanup left navigation
popup tabs behind, despite zero cleanup command errors. Final runner `149a573`
closes all extra page targets on private port 19235 after each run, outside its
measured wall, preserving only the initial blank page. Final before/after and
all grade arms share this cleanup. `pages_after_extra_cleanup` verifies it.

Final follow-up commands (after committing and pushing the revised prompt/runner):

```sh
cargo build --release -p bdu
cp target/release/bdu /tmp/bdu-grounding/bdu-format
cargo test
uv run --script bench/grounding_compare.py grounding --results-dir bench/results/grounding-final --after-binary /tmp/bdu-grounding/bdu-format
uv run --script bench/grounding_compare.py grade --results-dir bench/results/grounding-final --after-binary /tmp/bdu-grounding/bdu-format
uv run --script bench/judge.py bench/results/grounding-final/gate-before.jsonl
uv run --script bench/judge.py bench/results/grounding-final/gate-after.jsonl
uv run --script bench/judge.py bench/results/grounding-final/easy-off.jsonl
uv run --script bench/judge.py bench/results/grounding-final/easy-grade.jsonl
uv run --script bench/grounding_report.py --results-dir bench/results/grounding-final
```

## Completed smoke evidence

Initial: 24/30 before, 26/30 after. Final paired follow-up: 24/30 before,
28/30 after. The final before denominator includes one row lost after execution
when popup cleanup timed out; it is explicitly a failure, with unknown timing and
usage, not rerun. Runner `88ecad2` now persists every row before stopping on any
cleanup failure. The browser recovered without a restart; resumption skipped all
persisted results. Medians exclude unknown wall values and usage, with row coverage
shown; score denominators retain every task.

Final changed failures: DuckDuckGo returned an acknowledgement instead of result
titles; `wiki-table` reported the original-purpose entry but no release year. Its
observed General comparison table lacked a release-year column. The unchanged
smoke check requires `1991`, so the result remains a failure. Both checkbox formats,
`add-remove`, and `wiki-contents` pass. No expected answer or task-specific workaround
was inserted. The requested 30/30 target was not reached.

## Final grounding results

| Set / arm | Smoke pass | Judge A | Judge B | Median wall | Calls median / total | Tokens median / total | Usage rows |
|---|---:|---:|---:|---:|---:|---:|---:|
| smoke before | 24/30 (80.0%) | — | — | 5.14s | 1 / 49 | 5527 / 286804 | 29/30 |
| smoke after | 28/30 (93.3%) | — | — | 5.90s | 2 / 63 | 12371 / 419994 | 30/30 |
| gate before | — | 10/20 (50.0%) | 11/20 (55.0%) | 18.46s | 6 / 128 | 77928.5 / 1819426 | 20/20 |
| gate after | — | 13/20 (65.0%) | 15/20 (75.0%) | 22.03s | 5.5 / 125 | 66073 / 1599031 | 20/20 |

Judge B improves from 11/20 to 15/20, so the no-loss gate passes.
The smoke target remains short by two tasks. Wall is harness end-to-end task wall;
extra popup cleanup is excluded. Tokens include input, cached input and output.
Usage totals are recorded totals where usage exists, not zero imputations.
