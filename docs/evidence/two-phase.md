# Two-phase returns

`BDU_TWO_PHASE=1` enables a separate Haiku return-completion call for whole DSL
programs that reach EOF after executing a read. Default remains off while the
paired gate is measured. Python and programs ending in failed actions, guards,
or invalid explicit returns retain their existing planner re-entry.

The planner may stop after its reads when it cannot yet write the return; it
still writes its own return when possible. The completion receives only the goal,
stable require IDs, current-program read variables (32 maximum, 4,000 characters
per value, 16,000-character aggregate excerpt budget), passing guards, URL and
title. It uses `claude-haiku-5-5`, streaming, explicitly disabled thinking, no
browser tools and a 20-second deadline. It emits only `return … proved r1=var` or
abstains. The existing citation-grounded return validator checks the result
without resetting provenance or replaying reads. Missing/empty/stale/duplicate/
unknown citations retain their existing rejection behavior. Normal raw-dump,
blocked-page and screenshot checks still apply. Rejected candidates, abstentions
and transport errors fall back to the normal Sonnet continuation.

Requirement labels remain opaque: syntactic citations do not prove semantic
entailment. The unchanged judges assess the answer against the goal and observed
execution. Completion does not bypass those limits or repair failed browser work.

Completion calls, input/output tokens, elapsed milliseconds, accepted returns and
fallbacks are separate from planner accounting. Input includes cache reads/writes.
A completion is accepted only when it becomes the terminal answer. The 12-call
cap counts planner calls; each eligible planner EOF can incur at most one
completion. A timeout may have unreported provider usage. The trace retains the
completion source, contract acceptance and failures; the harness also exports
host read observations to judge B. EOFs resolved by completion are routed before
planner deopt recording and therefore do not appear in the planner histogram.

## Protocol

All 83 original goals in `bench/omw-easy.json`, two repeats each, paired by task.
Repeat one completes before repeat two. First arm alternates per task and reverses
in repeat two. Same binary and private build-3 Chromium for both arms, port 19235,
profile `/tmp/bdu-two-phase/profile`, `--enable-agent-protocol`. Sonnet 5.5 agent,
Opus 5.5 judges A and B from unchanged `bench/judge.py`, observations included,
12 planner calls and 180-second task timeout. Registry, SDK brief, atlas compilation,
warm-first and other verifiers are disabled. No historical rows are compared.

Each row records host load, binary hash, task hash, model, traces and usage.
`bench/results/two-phase/manifest.json` pins binary/harness/judge/task hashes.
The runner uses `bench/harness.py::run_one`, including its per-port browser lock,
ordinary cleanup and accounting, then invokes `bench/judge.py` incrementally.
Failures stay in the full-83 denominator. Missing CLI JSON means unknown usage,
not zero actual usage. Live sites, shared cache/cookies and concurrent host/provider
load remain limitations even with paired ordering.

Default flips only with complete coverage and judge B no lower in **each** repeat
and median wall lower in **each** repeat. Partial repeats cannot justify a flip.

## Commands and verification

All commands run from `.worktrees/two-phase`; code was committed and pushed before
checks and measurement. Credentials are inherited, never stored in artifacts.

```sh
git push origin two-phase
cargo test
uv run --no-project python -m unittest discover -s bench -p test_harness.py
cargo build --release -p bdu
export WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000
# Copy /tmp/bdu-agent-b3/launch.sh, replacing only profile and port.
/tmp/bdu-two-phase/launch.sh > /tmp/bdu-two-phase/chromium.log 2>&1
uv run --script bench/two_phase.py --repeat 1 --deadline 1793835600
# After saving and pushing the first pair:
uv run --script bench/two_phase.py --repeat 2 --deadline 1793835600
uv run --no-project python bench/two_phase_report.py
git diff --check
```

The deadline is 2026-11-04 23:40 UTC, reserving time within the three-hour budget
for reporting and cleanup. The runner invokes unchanged judging as:

```sh
uv run --script bench/judge.py bench/results/two-phase/off-r1.jsonl
uv run --script bench/judge.py bench/results/two-phase/on-r1.jsonl
# Likewise off-r2.jsonl and on-r2.jsonl.
```

`cargo test`: 274 passed, 10 intentionally ignored, zero failures.
Harness: 34 passed. The new executor regression checks completion acceptance with
current reads, no repeated surface calls, stale-read and failed-action refusal,
and invalid/duplicate citation rejection. Ignored live integration tests were not
run. The initial compile exposed a missing `Clone` derive in the completion
client; it was fixed and pushed before the successful full test run and release.

## Results

Measurement in progress. Default remains off; no acceptance conclusion yet.
