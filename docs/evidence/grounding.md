# Grounding and verifier default

**Keep verifier grade opt-in; default remains off.** Smoke improves from 24/30
to 28/30. Final gate judge A improves 10/20 to 13/20; judge B improves 11/20 to
15/20, satisfying the no-loss gate. The 30/30 smoke target is not reached.

Grade judge B is lower in repeat 1 (41 versus 45) and higher in repeat 2
(46 versus 44). True-label precision is 68.6% and 73.6%, below 75% in both.
Thus grade fails the predeclared default-on rule: no B loss in either repeat and
at least 75% precision. This is an operational decision, not a significance claim.

## Implementation and interpretation

The existing `require`/`proved` mapping stays mandatory. A current, non-empty
read or passed guard citation is the alternative to copying its value into the
answer. Every accepted return therefore takes the citation branch of “substring
OR cited”; no heuristic association between opaque labels and uncited variables
is introduced. Case, whitespace and equivalent numeric presentation cannot reject
a properly cited answer. The model may extract, summarize and format freely.

The old placeholder/prose word budget is removed. Optional placeholders are still
validated and substituted once. Missing, empty, stale, duplicate and unknown proofs
retain their deopt diagnostics; invalid placeholders still deopt. Empty answers
retain the `Ungrounded answer` category. Citations do not establish semantic
entailment, as before. Python, the raw-page-dump heuristic and the 12-call cap are
unchanged. Prompt/re-entry guidance no longer demands short connective prose.

The first trial (`f5e7b10`) scored smoke 24→26/30 and gate A/B 9→13/20.
Both checkbox variants still pasted control descriptions. One generic prompt
follow-up (`f01639b`) instructs the model to inspect reads before extracting,
counting or reformatting; its example is a neutral product/price, not a benchmark
answer. The complete before/after suites were then measured fresh again.
Initial results remain in [grounding](../../bench/results/grounding/).
No selective task retries or judge retries were used.

## Protocol and results

Sonnet 5.5 agent and formatting model, whole DSL, registry/SDK/warm paths disabled,
12 planner calls, 180-second task deadline. Smoke is all 30 `bench/tasks.json`
tasks; gate is all 20 `bench/omw-easy-gate20.json` tasks. Grade uses all 83
`bench/omw-easy.json` tasks twice in each mode. All score denominators retain
failures, blocks and judge errors; no eligibility exclusions are applied.

Every task is paired, alternating first arm; grade reverses first arm in repeat 2.
Both arms use the same build-3 Chromium, port 19235, private fresh starting profile
`/tmp/bdu-grounding/profile`. `bench/judge.py` is unchanged: Opus 5.5 A/B, with
host observations supplied to B. Raw traces, model/binary identities, task hashes,
start/end host load and all judge stages are retained. Wall comparisons use only
these fresh runs, never historical files. Live sites, shared cookies/cache and
concurrent host/provider load remain confounds despite paired ordering.

Precision is B passes among `verified=true`; recall is true-labelled B passes
among all B passes. False and absent labels remain distinct. Grade can request one
repair, so this measures its effect on answers as well as its trust label.

Wall is end-to-end harness task wall; extra popup cleanup is outside measured wall.
Calls/tokens are Sonnet planner median and recorded total; tokens include cached
input. Missing usage is excluded from usage statistics and explicitly counted in
coverage. The lost smoke row also has unknown wall, excluded from that median.

| Set / arm | Smoke pass | Judge A | Judge B | Median wall | Calls median / total | Tokens median / total | Usage rows |
|---|---:|---:|---:|---:|---:|---:|---:|
| smoke before | 24/30 (80.0%) | — | — | 5.14s | 1 / 49 | 5527 / 286804 | 29/30 |
| smoke after | 28/30 (93.3%) | — | — | 5.90s | 2 / 63 | 12371 / 419994 | 30/30 |
| gate before | — | 10/20 (50.0%) | 11/20 (55.0%) | 18.46s | 6 / 128 | 77928.5 / 1819426 | 20/20 |
| gate after | — | 13/20 (65.0%) | 15/20 (75.0%) | 22.03s | 5.5 / 125 | 66073 / 1599031 | 20/20 |

| Mode / repeat | Judge A | Judge B | True-label precision | True-label recall | Median wall | Calls median / total | Tokens median / total | Usage rows |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| off r1 | 40/83 (48.2%) | 45/83 (54.2%) | — | — | 21.68s | 5 / 508 | 63234 / 7774856 | 83/83 |
| grade r1 | 45/83 (54.2%) | 41/83 (49.4%) | 35/51 (68.6%) | 35/41 (85.4%) | 28.77s | 6 / 549 | 72394 / 8580932 | 82/83 |
| off r2 | 40/83 (48.2%) | 44/83 (53.0%) | — | — | 21.91s | 5 / 511 | 63674 / 8137593 | 83/83 |
| grade r2 | 41/83 (49.4%) | 46/83 (55.4%) | 39/53 (73.6%) | 39/46 (84.8%) | 27.62s | 6 / 550 | 68763 / 8885789 | 83/83 |

Default decision: OFF.

Calls and tokens above are planner usage; Decisions token usage is not exported.

| Mode / repeat | True / false / unassessed | Verifier checks | Capped | Median start load |
|---|---:|---:|---:|---:|
| off r1 | 0 / 0 / 83 | 0 | 11 | 3.41 |
| grade r1 | 51 / 22 / 10 | 100 | 16 | 3.52 |
| off r2 | 0 / 0 / 83 | 0 | 10 | 2.13 |
| grade r2 | 53 / 16 / 14 | 97 | 15 | 2.17 |

Failures (retained; missing usage is not counted as zero):
- easy-grade.judged.jsonl: 1 execution errors, 4 judge errors, 1 cleanup errors.
- easy-off.judged.jsonl: 0 execution errors, 6 judge errors, 0 cleanup errors.
- gate-after.judged.jsonl: 0 execution errors, 0 judge errors, 0 cleanup errors.
- gate-before.judged.jsonl: 0 execution errors, 0 judge errors, 0 cleanup errors.

## Exact commands and provenance

Work only in `/home/rathi/Documents/Git/browser-dom-use/.worktrees/grounding`,
branch `grounding`, from main `6a5a736`. Source was committed and pushed before
measurements/tests. Baseline release: `001549e` (documentation-only change from
main). Initial changed runtime: `f5e7b10`; final runtime/prompt: `f01639b`.
Binaries were frozen throughout each trial. SHA-256 values and task hashes are in
[metadata.json](../../bench/results/grounding-final/metadata.json).

```sh
mkdir -p /tmp/bdu-grounding
git push -u origin grounding
# At the baseline commit:
cargo build --release -p bdu
cp target/release/bdu /tmp/bdu-grounding/bdu-before
# After committing and pushing the initial grounding change:
cargo build --release -p bdu
cp target/release/bdu /tmp/bdu-grounding/bdu-after
# After committing and pushing the final prompt:
cargo build --release -p bdu
cp target/release/bdu /tmp/bdu-grounding/bdu-format
cargo test
uv run --no-project python -m unittest discover -s bench -p test_grounding_compare.py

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

# Initial trial, before the final prompt follow-up:
uv run --script bench/grounding_compare.py grounding
# Final full paired trial and two grade repeats:
uv run --script bench/grounding_compare.py grounding --results-dir bench/results/grounding-final --after-binary /tmp/bdu-grounding/bdu-format
uv run --script bench/grounding_compare.py grade --results-dir bench/results/grounding-final --after-binary /tmp/bdu-grounding/bdu-format
# Judges were invoked incrementally and resumed without rejudging existing rows:
uv run --script bench/judge.py bench/results/grounding/gate-before.jsonl
uv run --script bench/judge.py bench/results/grounding/gate-after.jsonl
uv run --script bench/judge.py bench/results/grounding-final/gate-before.jsonl
uv run --script bench/judge.py bench/results/grounding-final/gate-after.jsonl
uv run --script bench/judge.py bench/results/grounding-final/easy-off.jsonl
uv run --script bench/judge.py bench/results/grounding-final/easy-grade.jsonl
uv run --script bench/grounding_report.py --results-dir bench/results/grounding-final
pkill -f '[c]hromium.*--user-data-dir=/tmp/bdu-grounding/profile'
ss -ltnp 'sport = :19235'
git diff --check
```

`grounding_compare.py` calls unchanged `harness.run_one` and avoids legacy OMW
compatibility-file overwrites. Resuming the same commands skips persisted rows.
Final cleanup restores the private browser to its initial blank tab after each
row. No other browser ports, VMs or snapshots were used.

## Failures, verification and what is not done

- Final smoke failures: DuckDuckGo returned an acknowledgement instead of titles;
  `wiki-table` omitted `1991`. The observed General comparison table lacked a
  release-year column; the model reported the purpose and explained the missing
  year. The unchanged judge still fails it. Both checkbox formats, `add-remove`
  and `wiki-contents` pass. The 30/30 target remains unmet.
- An early final-smoke cleanup timeout discarded the baseline `dropdown` row
  before persistence. It is retained as a failure with unknown wall/usage, not
  rerun. Runner `88ecad2` now persists results before surfacing cleanup errors.
  Its offline regression test passes. A later grade-r1 cleanup timeout preserved
  its row; CDP recovered to one blank tab and the run resumed without repeats.
- Grade r1 Thumbtack failed after CDP accessibility-tree timeouts, with no usage
  JSON. Its planner total is 549 recorded calls, bounded 549–561 by the call cap;
  token usage for that failed row is unknown. Other grade/off usage is complete.
  The repeat-2 Thumbtack runs returned measured results without execution errors.
- Ten judge API/schema errors across the grade comparison remain failed verdicts
  (six off, four grade). Their exact stages/reasons are retained in judged rows.
- Initial-trial harness cleanup left popup pages behind. Final paired trials and
  grade arms all use extra popup cleanup outside measured wall. All 332 grade/off
  rows verify one remaining page. The scratch browser is stopped and port 19235
  has no listener. Credential scans and `git diff --check` pass.
- `cargo test` passes for the final runtime/prompt. The initial test run found two
  assertions enforcing the intentionally removed prose restriction; those cases
  now test invalid citations, and the full suite subsequently passed. No live GUI
  tests or model-backed mechanism tests were added.
- The independent verifier remains opt-in. No uncited-variable inference or
  semantic proof checker was built; Decisions token usage is not exported.
  The PR is for review, not merged into main.

Artifacts: [final report](../../bench/results/grounding-final/report.md),
[final raw/judged rows](../../bench/results/grounding-final/),
[initial trial](../../bench/results/grounding/).

PR: https://git.harivan.sh/harivansh-afk/browser-dom-use/pulls/44
(open against main; creation reported no conflicts).
