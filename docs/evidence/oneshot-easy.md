# Easy one-shot evidence

Historical tuning result: **the original one-shot goal was not met**.
The user subsequently authorized merging retained changes after passing tests and
the [held-out seed-31 / trace follow-up](oneshot-easy-heldout31.md). The rejected prompt candidate
scored 5/10 versus the supplied 6/10, and its smoke run scored 26/30. Rebuilt
62ad4e5 also used 26 calls, so the prompt edits did not demonstrate a call benefit
and are reverted. These are tuning/regression sets, not held-out accuracy evidence.

## Ranked baseline causes

Source: supplied `bench/results/omw-easy-main-today.jsonl`, copied with its judged
companion to `bench/results/omw-easy-provided-baseline*.jsonl` for review. All 10
per-task programs and deopts were inspected.

```
uv run bench/profile.py bench/results/omw-easy-provided-baseline.jsonl
```

Literal taxonomy: format 19, other 12, action 4, expect-text 3, no-match 2;
expect-url, expect-target, stale-ref, parse, navigate: zero. There are 40 deopts.
The profile's `0/10 ok` is deterministic harness `success`, not judge accuracy:
OMW tasks have no expected substrings. Use the judged records for pass counts.

Ranked by actual mechanism (the taxonomy hides six action errors in `other`):

| Rank | Cause | Count | Example |
|---|---|---:|---|
| 1 | Program ends without return | 19 | DOJ stops seven times; Apple navigates/guards, then reads/returns in call 2 |
| 2 | Actionability | 10 | Six DOM.getNodeForLocation errors (BBB once, UPS five); four intercepted actions (DOJ form twice, Thumbtack div, UPS heading) |
| 3 | Text guards | 4 | BoardGameGeek Hotness absent three times; verification text present once |
| 4 | Missing run_program | 3 | BBB, BoardGameGeek, Thumbtack emit a non-tool response |
| 5 | No match | 2 | Drugs searchbox role absent; UPS textbox Search absent |
| 6 | Answer validation | 2 | BBB newly detected block; Thumbtack raw page dump |

Eight format deopts occurred before any read: DOJ call 1, BoardGameGeek call 3,
Thumbtack calls 2–3, Drugs calls 2–3, Best Buy call 1, Apple call 1. Eleven occurred
after reads; some involve discovery or computation that DSL cannot express. Forcing
all of those reads to return immediately made task completion worse.

The JSONL has an empty bdu `trace` and no `tool_results` field. Saved per-task
result.json files also contain only action_history/final answer. Tool results
cannot be read or reconstructed as observed evidence. This matters for judging:
the judge sees attempted programs and final answer, and can reject handwritten
summaries as unsupported even when prior programs contained reads. No judge or
pass criteria were relaxed.

## Retained changes

The fresh 62ad4e5 control also used **26 calls**, identical to the tuned v3 candidate.
Prompt and re-entry edits therefore have no demonstrated call benefit and are reverted.
The PR does not retain the rejected prompt tuning. Main's parallel speed thread has
already merged the equivalent coordinate correction; integration preserves that fix
and retains a pure coordinate helper with unit tests plus the new two-axis acceptance.

- Scrolled hit-test regression coverage: add visual viewport CSS page offsets for DOM.getNodeForLocation,
  while leaving trusted mouse input coordinates viewport-relative. Do not suppress
  real overlay interception. Headless acceptance includes a target at (2200, 4000),
  requiring scrolling on both axes. Unit tests cover offsets, rounding, CSS versus
  device units and missing metrics.
- Run JSON records the executable's resolved `prompt_variant` for future model runs.
  Model-free program execution and registry replay omit it.
- Brief budget stays **1500**; no Python default/interpreter change.

## Results and rejected iterations

Sonnet 5.5 agent, Opus 5.5 judges, user's Chrome 19222, one repeat, registry disabled.
Judge A is the supplied 6/10 gate; judge B is reported separately.

| Revision | Judge A | Judge B | Calls | Calls/task | Median calls | Median wall |
|---|---:|---:|---:|---:|---:|---:|
| Supplied baseline | 6/10 | 4/10 | 49 | 4.9 | 4 | 23.7 s |
| Rebuilt 62ad4e5, whole/dsl control | 4/10 | 2/10 | 26 | 2.6 | 1.5 | 17.9 s |
| 72178d8, rejected | 4/10 | 4/10 | 21 | 2.1 | 1 | 13.2 s |
| 0375ec8, rejected | 5/10 | 4/10 | 21 | 2.1 | 1 | 15.1 s |
| 2110c75, rejected final tuning | 5/10 | 2/10 | 26 | 2.6 | 2.5 | 17.6 s |

The first two prompts encouraged premature returns: DOJ returned unfiltered forms
or navigation, Drugs returned general interactions, UPS returned a shipping menu.
The last tested prompt was narrower, but still failed the gate: DOJ returns navigation;
BBB, BoardGameGeek, Drugs, and UPS fail judge A. Final taxonomy: format 3,
other 9, expect-text 3, action 1. Four tasks take one call, five take <= 2 calls.

Final smoke: **26/30**, 46 calls, median wall **4.96 s** (historical main: 30/30,
42 calls, 5.4 s). Failures: checkbox final-state formatting (both tasks), Wikipedia
contents returning the collapsed toggle, Wikipedia table missing 1991. This is
not a clean regression result. The exploratory first smoke overlapped a rebuild
and is discarded; v2 and v3 use immutable binary copies.

## Baseline provenance caveat and control

The main release binary has mtime `2026-11-03 02:55:37 UTC`, preceding `5306403`
(`Make the whole-program prompt the default`, `03:08:53 UTC`). At `16d19f5`,
`variant()` fell back to explore; current source falls back to whole. The supplied
run started at `03:40:08 UTC`, but records neither binary identity nor prompt.
The stale binary/default is a likely confound, not proof of the original command
or environment. The 49-to-26 reduction cannot all be attributed to this patch.

A fresh-main control uses the Easy infrastructure worker's immutable
`/tmp/bdu-easy83-main-62ad4e5` (mtime `04:10:14 UTC`, SHA-256
`bf93137bf29112a82c35f6230a7b0a7d42c2779ed8d54e622b33e8a741827fbb`),
explicit whole/dsl and the same 10 tasks. It finished at **4/10 judge A, 2/10 judge B, 26 calls, median wall 17.93 s** in
`bench/results/omw-easy-fresh-main.jsonl` and its judged companion. Fresh-main
median calls are 1.5 versus the rejected candidate's 2.5. No new call benefit was
measured. The original 6/10 accuracy was not reproduced by rebuilding the supplied
base either; that does not relax the requested merge gate.

A four-task fresh-main smoke control failed both checkbox formats, passed normal
dependency count, and could not execute wiki-table because Chrome's version
endpoint timed out. The supplied historical 30/30 is therefore not reproducible
on all checked cases today; the transport error does not establish parity.

## Verification and exact commands

Passed: 70 unit tests, 93 executor tests, 47 parser tests, and headless actionability
acceptance. Final metadata change reran all nine CLI unit tests. Release builds and
format check passed. The test Chrome was terminated with the bracket-safe pattern
`pkill -f '[c]hromium.*--user-data-dir=/tmp/bdu-oneshot-easy-chrome'`.

Rejected behavioral trial binary v3: `2110c75`, SHA-256
`e578913aca9f143cf539487234bcb23582aa09bcdf0c8ff84027bcfd1866a9a3`,
`target/release/bdu-oneshot-v3`. Later `0fa1c22` only adds prompt result metadata;
its CLI unit tests and release build pass, with no behavioral benchmark rerun.

Commands from `.worktrees/oneshot-easy`; gateway credentials inherited from env:

```sh
cargo test --workspace --lib --bins
cargo test -p bdu-program --test executor --test parser
BDU_CDP=http://127.0.0.1:19327 cargo test -p bdu --test actionability -- --ignored --nocapture
cargo build --release -p bdu
cargo test -p bdu --bin bdu
cargo fmt --all --check
ANTHROPIC_MODEL=claude-sonnet-5-5 BDU_MODEL=claude-sonnet-5-5 BDU_NO_REGISTRY=1 BDU_PROMPT=whole BDU_LANG=dsl BDU_SESSION=oneshot-easy-v3 BDU_CDP=http://127.0.0.1:19222 flock /tmp/bdu-chrome-19222.lock uv run bench/harness.py --tasks-file bench/oneshot-easy-tasks.json --arms bdu --repeats 1 --bdu target/release/bdu-oneshot-v3 --results bench/results/omw-easy-oneshot-easy-v3.jsonl
uv run bench/judge.py bench/results/omw-easy-oneshot-easy-v3.jsonl
uv run bench/judge.py bench/results/omw-easy-fresh-main.jsonl
ANTHROPIC_MODEL=claude-sonnet-5-5 BDU_MODEL=claude-sonnet-5-5 BDU_NO_REGISTRY=1 BDU_PROMPT=whole BDU_LANG=dsl BDU_SESSION=oneshot-easy-smoke-v3 BDU_CDP=http://127.0.0.1:19222 flock /tmp/bdu-chrome-19222.lock uv run bench/harness.py --tasks-file bench/tasks.json --arms bdu --repeats 1 --bdu target/release/bdu-oneshot-v3 --results bench/results/smoke-oneshot-easy-v3.jsonl
ANTHROPIC_MODEL=claude-sonnet-5-5 BDU_MODEL=claude-sonnet-5-5 BDU_NO_REGISTRY=1 BDU_PROMPT=whole BDU_LANG=dsl BDU_SESSION=oneshot-easy-fresh-main BDU_CDP=http://127.0.0.1:19222 flock /tmp/bdu-chrome-19222.lock uv run bench/harness.py --tasks-file bench/oneshot-easy-tasks.json --arms bdu --repeats 1 --bdu /tmp/bdu-easy83-main-62ad4e5 --results bench/results/omw-easy-fresh-main.jsonl
```

All harness invocations on 19222, including controls and rejected iterations,
held `/tmp/bdu-chrome-19222.lock` for the entire invocation. No VM was created.


## Integration state

The original tuning was held unmerged; the later user-authorized follow-up supersedes
that merge hold for retained diagnostics and trace changes. The parallel speed thread landed the same
coordinate fix on main while these runs were in progress. The branch integrates
`ae8b17b` without changing its speed policy, caching, phase accounting or answer
validation. Before the follow-up, only prompt provenance metadata, coordinate refactoring/test
coverage and this investigation remained relative to main. Prompt tuning is reverted because
it failed the historical accuracy gate and did not reduce calls against rebuilt
62ad4e5. The tables describe pinned experimental binaries, not an accuracy run of
the integrated PR head. After integration, 71 workspace unit tests and the headless actionability test
(including the two-axis target) pass; the release build passes. `git diff --check
origin/main...HEAD` passes. A merge-range check also surfaced existing CRLF CSV
whitespace from upstream speed evidence; those upstream files are unchanged by
this PR. No model accuracy run is claimed for this diagnostic-only integrated head.
