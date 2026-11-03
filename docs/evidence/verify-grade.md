# Verify as grade

`BDU_VERIFY=grade` checks evidence-backed returns with the existing independent
verifier. A rejected first candidate gets one verifier-triggered repair re-entry
with all failed predicates and probabilities, the verifier's rejection text,
requirement descriptions, proof citations, evaluated reads and passed guards.
The Decisions response contains probabilities, not a free-text explanation;
the reason text is the verifier's existing “not demonstrated by observations”
diagnostic for each failed predicate.

An accepted candidate returns `verified: true`. A second rejected candidate
returns its answer unchanged with `verified: false`; no prose prefix is added.
The JSON verifier object holds final `verdicts`, final-check `latency_ms`, and
`attempts` (2 after repair). Every check remains in the diagnostic trace.
Executor deopts retain their ordinary call budget. If the first candidate reaches
the overall call cap, it returns unverified without a repair rather than exceeding
the cap. Unverified answers are never stored as registry capabilities.

Transport/schema failures still retry once internally, then abstain with
`verifier: "unavailable"` and no `verified` label. Runs which never reach a terminal
assessment also have no label; the harness records null and reports these as
unassessed, separately from false. Gate mode remains selectable with
`BDU_VERIFY=1`; default is off. The report splits eligible judge A/B passes by label.

## Validation

Implementation was rebased onto main `7c8b182` (including the SDK runtime merge)
before the release benchmark. SDK loading/routing and registry replay are disabled
for this DSL comparison. The browser is build 3, fresh profile
`/tmp/bdu-verify-grade/profile`, port **19231**.

Commands (run from `.worktrees/verify-grade`; credentials never saved to artifacts):

```sh
cargo test -p bdu --bin bdu
cargo test -p bdu-verify --lib
uv run --with httpx --with websockets --no-project python -m unittest discover -s bench -p test_harness.py
cargo build --release -p bdu
git diff --check

WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000 \
/nix/store/xbxz077kh6zk5hkxi0qalnba3b2bv8zv-chromium-149.0.7827.114/bin/chromium \
  --user-data-dir=/tmp/bdu-verify-grade/profile --remote-debugging-port=19231 --enable-agent-protocol \
  --ozone-platform=wayland --disable-gpu-compositing --no-first-run --no-default-browser-check \
  --disable-background-timer-throttling --disable-renderer-backgrounding --disable-backgrounding-occluded-windows \
  --window-position=-5000,-5000 --window-size=1280,900 about:blank

export OPENAI_API_KEY=$(cat /home/rathi/Documents/Git/computer-use/.openai-api-key)
export BDU_CDP=http://127.0.0.1:19231 BDU_SESSION=verify-grade BDU_NO_REGISTRY=1
export BDU_VERIFY=grade BDU_SDK=0 ANTHROPIC_MODEL=claude-sonnet-5-5
unset HARNESS_LOCK BDU_PROMPT BDU_ENGINE BDU_BRIEF_SDK BDU_BRIEF_DATA BDU_LANG
uv run --script bench/harness.py --arms bdu --repeats 1 --tasks-file bench/omw-easy.json --bdu "$PWD/target/release/bdu" --results bench/results/verify-grade/grade.jsonl
uv run --script bench/judge.py bench/results/verify-grade/grade.jsonl
uv run --no-project python bench/report.py --judged bench/results/verify-grade/grade.jsonl
pkill -f '[c]hromium.*--user-data-dir=/tmp/bdu-verify-grade/profile'
```

The gate uses per-repeat eligible tasks (the same denominators as the prior
56–59%/50% judge B headlines). Report all-task wall/call/cap statistics separately.
Require B >= 56%, median wall no more than 15% above either off repeat
(the stricter bound is 30.996 s), and B on verified=true >= 70%.
Default stays off regardless of the gate outcome.

## Final source and execution audit

The submitted branch was subsequently rebased onto main `30893da` (SDK pass two).
The measured binary remains the recorded pre-rebase build; all 83 executions used
DSL, SDK loading/routing was disabled, and upstream changes in the shared run path
add SDK diagnostics and flag-gated examples. The grading diff is confined to the
verifier/terminal-return path. CLI/verifier unit tests passed again after rebase:
21 CLI tests passed (one pre-existing navigation integration test ignored), seven
verifier tests passed. Harness/report tests: 34 passed.

All 83 task IDs appear exactly once. No run exceeded 12 planner calls or two
verifier checks. There were 613 planner calls and 112 verifier checks. Terminal
labels: 42 true (28 first-check acceptances, 14 after repair), 28 false (26 after
two checks, two first candidates arriving at call 12), 13 unassessed (including
two repairs which never produced another verifiable return). No transport/schema
abstentions occurred. One navigation failed with `net::ERR_TOO_MANY_REDIRECTS`.
The answer remains the executor's answer, with no added trust-label prefix.

The scratch browser was stopped with the bracket-safe command above; a subsequent
process and listening-socket check confirmed no browser/profile process or listener
on 19231. Generated compatibility copies under `bench/results/omw` were restored/
removed; the canonical raw and judged JSONL files are retained. Artifact scans
found no supplied API credentials.

Early resumable judge batches overlapped browser execution; another SDK worker
also ran on this host. Per-row host load and binary hashes are retained.
Historical controls and concurrent host/provider load limit causal attribution;
the numerical gate is still applied without adjustment or selective retries.

## Final gate: do not merge

**Accuracy and precision pass; timing fails. Leave the PR unmerged. Grade should
not become the default; default remains off.** Eligible judge B is 41/72 (56.9%),
and B among verified=true is 29/40 (72.5%). Eligible median wall is 35.97 s,
33.47% above off repeat 1 and 19.67% above repeat 2; it exceeds even the more
permissive repeat-2 ceiling (34.57 s), as well as the strict 31.00 s ceiling.

| Mode | Eligible | Judge A | Judge B | B verified=true | B verified=false | B unassessed | Median wall | Median calls | Capped |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| off r1 | 72 | 42/72 (58.3%) | 40/72 (55.6%) | — | — | 40/72 (55.6%) | 26.95s | 5 | 11 |
| off r2 | 71 | 33/71 (46.5%) | 42/71 (59.2%) | — | — | 42/71 (59.2%) | 30.06s | 6 | 8 |
| gate r1 | 72 | 33/72 (45.8%) | 36/72 (50.0%) | 36/46 (78.3%) | — | 0/26 (0.0%) | 40.13s | 8 | 27 |
| grade r1 | 72 | 34/72 (47.2%) | 41/72 (56.9%) | 29/40 (72.5%) | 12/23 (52.2%) | 0/9 (0.0%) | 35.97s | 7 | 12 |

Pass, trust splits, timing and capped counts above use each repeat's eligible tasks. All 83 tasks were attempted per repeat; errors remain failures. Off/gate files are historical, not concurrent controls. Legacy gate true is inferred only for completed returns with accepting final verdicts; uncompleted rejected candidates are unassessed.

| Mode | All-task median wall | Median calls | Capped | Run errors | Judge errors |
| --- | ---: | ---: | ---: | ---: | ---: |
| off r1 | 26.36s | 5 | 13 | 1 | 2 |
| off r2 | 30.06s | 6 | 9 | 1 | 4 |
| gate r1 | 48.66s | 9 | 35 | 1 | 0 |
| grade r1 | 38.88s | 8 | 18 | 1 | 2 |

Wall ceiling: 30.996s. Gate: FAIL.
- judge_b_at_least_56_percent: PASS
- wall_within_15_percent_of_both_off_repeats: FAIL
- verified_precision_at_least_70_percent: PASS

The two grade-arm judge errors were retained as failures; there were no selective
retries. Eleven tasks were ineligible. Nine eligible runs had no terminal verifier
label and none passed judge B. The false label is useful uncertainty, not a failure
verdict: 12/23 eligible unverified answers still passed B.

The legacy gate file has no explicit trust label. Its reconstructed accepted
terminal subset is 36/46 eligible (78.3%), rather than the older note's 34/45;
the table uses the supplied artifact and the runtime threshold (all non-loading
predicates >= 0.5), and requires a completed return. It never treats a stale last
verifier record on an unfinished run as a terminal label.

Artifacts: [raw](../../bench/results/verify-grade/grade.jsonl),
[judged](../../bench/results/verify-grade/grade.judged.jsonl),
[comparison](../../bench/results/verify-grade/report.md),
[provenance](../../bench/results/verify-grade/metadata.json).
Regenerate the comparison with:

```sh
uv run --no-project python bench/verify_grade_report.py > bench/results/verify-grade/report.md
```

PR: https://git.harivan.sh/harivansh-afk/browser-dom-use/pulls/38 (open, unmerged; timing gate failed).
