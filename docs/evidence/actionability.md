# Write actionability and effects

Branch `actionability`, baseline `5e2eaeb`, integrated main `13e2ec8`, Chrome at `http://127.0.0.1:19222`, 2026-11-02.
All work took place in `.worktrees/actionability`; main was not changed by this branch. Main advanced independently during implementation;
its executor changes were merged into this branch and all checks were rerun. Serialized
outcomes without the new effects field remain readable.

## Design and files

- `cli/src/surface.rs`: enable focus emulation on session attach. Before click/fill/select,
  reject lifted disabled state (also check native/ARIA disabled live), scroll, sample
  `DOM.getContentQuads` on consecutive animation frames until equal, choose a nonzero-area
  content quad centre, and hit-test with `includeUserAgentShadowDOM: true`. A resolved-node
  walk follows parent nodes, slots and shadow hosts to accept descendants. Occluders are
  identified by cached accessible role/name or their DOM tag. Retry with a 60 ms backoff
  under one one-second deadline, including CDP calls and frame waits.
- `crates/core/src/lib.rs`: add serializable `Effect` with six boolean fields and `any()`;
  click/fill/select/key now return settled effects. Scroll/navigation retain explicit settle.
- `crates/settle/src/lib.rs`: count mutations and fetch/XHR starts from `mark_action`, retain
  actual focus and target nodes and their pre-action values, compare focus/value/URL after
  settle, and retain CDP request/navigation counters across document replacement. Checkbox
  state counts as a value change. Same-document navigations are counted too.
- `crates/program/src/executor.rs` and `src/lib.rs`: record `StepEffect {step, effect}` in
  outcomes, including streamed step offsets and helper executors. Strict effects default
  true and propagate to helpers; `with_strict_effects(false)` opts out. A silent click
  deopts at its own step with `click had no effect on <target>`, without retrying the input.
  Writes settle individually so consequences are attributed to their own step. Existing
  batch target pre-resolution and trailing settle remain; a quiet trailing settle returns
  immediately.
- `cli/src/ops.rs` and `cli/src/run.rs`: one-shot JSON includes `effect`; program/run JSON
  includes `effects`. Direct one-shot commands accept an all-false report.
- Fill selects the existing contents and clears through Backspace rather than a tracked
  `.value` setter, tries `Input.insertText`, reads back with `Runtime.callFunctionOn`, and
  retries with per-character keyDown/keyUp events on mismatch. A second mismatch fails.
- `cli/tests/actionability.rs`: ignored, fixture-free data-URL integration test; closes the
  `actionability` session even on failure. Covers overlay naming, disabled state, 300 ms
  animation, a mask rejecting non-keyboard input, descendant hits, checkbox/select/key
  effects, fetch, cross-document navigation, permissive one-shot versus strict program,
  and static background input.
- `crates/program/tests/executor.rs`: update the mock contract and test strict/non-strict
  effects and the failing click's step after a preceding fill.

## Verification

Commits were pushed before test execution.

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --release
BDU_CDP=http://127.0.0.1:19222 cargo test --release -p bdu --test actionability -- --ignored --nocapture
```

Formatting and clippy pass. The release suite passes 163 tests, with three integration/report
cases ignored by default. Explicit Chrome acceptance passes: the moving click landed at
353.3 ms (300 ms animation); keyboard fallback produced `1234` with at least four keydowns;
request, navigation and URL flags were observed; the static `--background` click reported
`dom_mutated: true` and `focus_moved: true`.

## Six live tasks

Each invocation used:

```sh
BDU_CDP=http://127.0.0.1:19222 BDU_NO_REGISTRY=1 ANTHROPIC_MODEL=claude-sonnet-5-5 \
  target/release/bdu --session actionability --json run '<goal from bench/tasks.json>'
```

The equivalent loop is checked in as `bench/actionability_bench.py`; run with
`uv run bench/actionability_bench.py <before|after> <binary>` from the worktree.
The baseline and earlier post-change measurements used the same script from
`/tmp/bdu-action-bench.py`; the final run used the checked-in script. It checks both
`success` and every case-insensitive expected substring, and closes the tab after each run.
Full results are in `bench/results/actionability-{before,after}.jsonl`.

| Task | Before wall s | After wall s | Before | After |
|---|---:|---:|---|---|
| dropdown | 8.957 | 5.151 | pass | pass |
| checkboxes | 8.015 | 4.962 | pass | pass |
| form-multi | 6.532 | 6.810 | pass | pass |
| add-remove | 5.879 | 4.100 | pass | pass |
| httpbin-form | 2.943 | 3.399 | pass | pass |
| dynamic-loading | 7.727 | 7.437 | pass | pass |
| Total | 40.053 | 31.859 | 6/6 | 6/6 |

These are single runs, not a causal speedup measurement: model generation, generated programs
and remote sites vary. Environment time was 7,007 ms before and 6,273 ms after, across 14 generated write steps
in each run. Independent main changes merged during this work added variable targets,
native-select rewriting and stricter program-answer handling; they are included in the final
branch. The earlier complete 6/6 run before merging main took 35.718 s and remains in
`bench/results/actionability-after-pre-main-integration.jsonl`. The controlled click test below
avoids model-generation and site-timing variation.

The initial post-change run was 5/6 by the answer substring judge. Both checkboxes were
successfully changed and had `value_changed: true`, but the model returned the checkbox
labels without their requested states. That complete run is preserved separately in
`bench/results/actionability-after-initial.jsonl`; the table uses the subsequent complete
6/6 run. No task expectations or model instructions were changed for the rerun.

## Controlled write overhead

A model-free data page increments a DOM attribute on each of 20 identical clicks. Baseline
and new binaries execute the same program in fresh tabs, serially. Script:
`uv run bench/actionability_latency.py <baseline-binary> target/release/bdu`
(the final execution used this checked-in script).
The baseline binary was rebuilt from a git archive of the unchanged baseline inside this
worktree's ignored `target` directory and copied to `/tmp/bdu-before-actionability`.

| Version | Clicks | Wall s | Environment ms |
|---|---:|---:|---:|
| Before | 20 | 4.6658 | 4630 |
| After | 20 | 5.4560 | 5421 |

Added environment cost: **39.55 ms/click**, below 150 ms. This measures ordinary static clicks;
animated targets, overlays and keyboard fallback deliberately cost more. Individual fill
settles also replace the previous amortized fill-batch wait. Raw numbers:
`bench/results/actionability-latency.json`.

## Background-tab limits

Static `bdu --background open` followed by `bdu --background click` succeeds with focus
emulation, both manually and in the ignored integration test. The tab is never brought to
front on those commands. A separate raw CDP check also changed button text to `Clicked`.

A moving background target still timed out at the one-second stability bound on this Chrome.
Direct observation showed its rectangle paused mid-animation even while `document.hidden`
was false and `document.hasFocus()` true under emulation. Its x position stayed 145.76 from
about 163 to 816 ms, then reached its final 207 position at about 898 ms; no consecutive
stable animation frames were obtained before the deadline. The same animation passes in a
foreground tab. We retain the deadline and fail rather than weakening the frame check or
bringing background tabs forward. Background animation scheduling remains unresolved.
