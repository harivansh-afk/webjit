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
