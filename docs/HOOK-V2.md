# Hook v2 verification — 2026-11-06

Cold prompts now start detached `webjit prefetch URL`. The helper acknowledges ownership of the default session lock before the hook returns, then opens and settles the page under that lock. Immediate MCP do calls wait for it. The hook waits at most 80 ms for this handshake; on a busy session it cancels the helper and emits nothing, avoiding a delayed navigation overwriting model work. Only registry-matched live replay remains synchronous, bounded at four seconds. MCP prewarm starts the owned browser independently of the session lock. Both paths use existing browser-start locking.

## Results

The cold median target was met by 0.352 s (4.7%). The warm one-turn median target was **not met**: 1.5 turns. All 24 benchmark attempts passed the harness's expected-string checks; this is not independent validation of every reported fact. There was one severe cold latency outlier, described below. This is one repeat per task, not a statistically established speedup.

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit | cold | 6/6 (100%) | 7.510 | 2.000 | 5868.500 | 0.017 | — |
| webjit | warm | 6/6 (100%) | 6.931 | 2.000 | 5762.500 | 0.016 | — |
| webjit-hook | cold | 6/6 (100%) | 7.158 | 2.000 | 14158.500 | 0.042 | — |
| webjit-hook | warm | 6/6 (100%) | 6.848 | 1.500 | 10700.000 | 0.038 | — |

Errors: 0. Medians include failures; unavailable metrics are omitted.

| Task | Plain cold s / turns | Hook cold s / turns | Plain warm s / turns | Hook warm s / turns |
|---|---:|---:|---:|---:|
| dropdown | 4.274 / 2 | 148.057 / 3 | 11.580 / 3 | 4.038 / 1 |
| checkboxes | 5.550 / 2 | 5.238 / 2 | 4.641 / 2 | 3.886 / 1 |
| books-price | 7.889 / 2 | 3.931 / 2 | 4.344 / 2 | 5.316 / 1 |
| dynamic-loading | 9.550 / 2 | 8.533 / 2 | 8.988 / 2 | 14.054 / 3 |
| form-multi | 13.394 / 3 | 8.081 / 3 | 4.875 / 2 | 8.381 / 3 |
| wiki-table | 7.131 / 2 | 6.235 / 2 | 10.136 / 3 | 13.179 / 2 |

Warm fallbacks and remaining limitations:

- Dynamic-loading requires waiting for the site's delayed result. It did not provide a hook answer within the four-second bound; the model used look then do. The transcript does not record the hook's suppressed internal error, so timeout is the likely explanation, not a directly captured error.
- Form-multi's cold do omitted the benchmark's leading instructions from `task`, despite the hook instruction to preserve them. The hook's exact registry lookup consequently could not reuse that program for the full prompt (`cli/src/program.rs:50`). Both cold and warm also hit `find('#flash', by='css')` returning a ref that `read` rejected as no longer on the page. `cli/src/surface.rs:360` returns DOM backend IDs; `crates/core/src/lib.rs:672` rejects refs absent from the lifted tree. The captured failure is consistent with a DOM node omitted from that tree; node-level lifetime was not traced. The model recovered with `read('region "Messages"')`. This separate DOM/accessibility ref issue belongs outside hook ownership; no surface/program changes were made.
- Wiki-table's cold program returned the purpose but not the release year. Its final model answer supplied 1991; warm used another do rather than accepting the incomplete replay. Thus passing the string check does not prove the year was observed live.
- Dropdown cold's first do took about 136 s and returned a deopt on `about:blank`; explicit navigation on the next do succeeded. The detached helper's stderr was suppressed, so the precise failing startup/attachment/navigation step is unproven. This outlier remains in the report. The deterministic local concurrent-start tests passed; that does not explain away the live failure.
- Other benchmark jobs were active on the host during this run. Our browser profiles/state were isolated; we did not alter those jobs.

## Books deopt diagnosis

In v1 `profile-cold.json`, the 3,769-character first do result was:

```text
DEOPT at step 3
 title = read('heading @1') if False else read('main heading')
LookupError: no element matches main "heading"; main on page: (none)
```

Click and expect_url had succeeded and the deopt brief showed the correct book detail URL. This was wrong target syntax, not a session mismatch or an unloaded page. `crates/program/src/target.rs:60-63` parses the first unquoted token as role and the next as accessible name: `main heading` is not a CSS descendant selector. The hook and skill now specify single-role targets such as `heading @1`, CSS through find, and indexing find's returned list before read/click. Live reproduction returned the same error; the corrected read on the same session/page returned `{"title":"A Light in the Attic","price":"£51.77"}`.

## Profiles

```sh
uv run --script bench/profile.py books-price --arm webjit-hook --phase cold
uv run --script bench/profile.py books-price --arm webjit-hook --phase warm
```

| Hook books profile | Wall s | Setup + model s | Tool s | Turns | Pass |
|---|---:|---:|---:|---:|---|
| cold | 5.729 | 5.25 | 0.26 | 2 | yes |
| warm | 3.626 | 3.22 | 0.00 | 1 | yes |

Cold's first do returned 128 characters, with the correct heading target and no deopt. Warm answered without a tool call. Setup + model includes hook preparation and MCP startup; it is not pure inference time. Both raw transcripts and timelines are in [the result directory](../bench/results/2026-11-06-hook-v2/).

## Verification

On branch `hook`, rebased onto `main` at `ed83dfa`, all of these completed successfully:

```sh
cargo build --release
cargo test --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
cargo fmt --all -- --check
git diff --check
uv run --python 3.12 python -m py_compile bench/measure.py bench/profile.py
uv run --script bench/measure.py run --tasks dropdown,checkboxes,books-price,dynamic-loading,form-multi,wiki-table --arms webjit,webjit-hook --label hook-v2
```

Tests: 192 passed, 0 failed, 72 ignored, counting duplicate webjit/wj CLI targets. The existing shared-main.rs Cargo warning remains. The hermetic suite did not enable ignored live tests.

Additional isolated live checks:

- Three cold hook latencies: **8.039, 7.137, 7.073 ms**, exit 0, while a local HTTP response deliberately took two seconds. Immediate MCP do waited and read `Ready v2`; each trial had one URL fetch and one default session using the same browser as MCP prewarm.
- Busy session: 87.174 ms, empty context, canceled helper; no queued navigation after releasing the lock.
- Matching live replay: 2.096 s parent wall; deliberately slow replay: 4.006 s, empty stdout, exit 0.
- MCP EOF before initialize returned in 0.010 s with exit 1 (`connection closed: initialize request`); detached prewarm still produced a ready blank tab. A second MCP process preserved PID 3572720 and port 19223. The owned browser was stopped afterward. Early protocol EOF is safe but is not a successful MCP handshake.
- Correct single-role heading reads and CSS list indexing both worked against the book detail page.

All validation browsers were stopped. Full local-check output is preserved as `live-final.txt` and `lifecycle.txt` in the result directory.

## Hook transcripts

Actual cold prompt/output (local response deliberately delayed two seconds):

```text
stdin: {"prompt":"Read the heading at http://127.0.0.1:44265/page."}
stdout: webjit is opening http://127.0.0.1:44265/page in session default; use do() directly on that page without navigate. Prefetch settles under the session lock. Inspect unknown targets with read_lines('main'). Use single-role targets such as heading @1. CSS find(..., by='css') returns a list; pass one result to read/click, e.g. read(refs[0]). Pass the complete user prompt unchanged as task.
wall: 8.039 ms; exit: 0
```

After learning `done(read('heading @1'))` with the same task:

```text
stdin: {"prompt":"Read the heading at http://127.0.0.1:44265/page."}
stdout: webjit replayed this task: Ready v2 (http://127.0.0.1:44265/page, 2.092s). Reply with this answer unless the user asked for something else.
wall: 2.096 s; exit: 0
```

## Reproducibility

Claude Code 2.1.319, model `claude-opus-5-5`, Chromium 149.0.7827.114. Frozen release SHA256: `116007ef274e99dbce20417147d3d0d5fb31ae9e8a1d38adcf2c29c26b12d730`. The manifest records base commit ed83dfa plus hashes of the uncommitted implementation/guidance used in this run. Frozen and current release binaries matched after profiling.

Benchmark code/flags were unchanged from v1. Only the hook arm omits `--bare` and supplies its isolated hook settings with `--settings`; `--setting-sources ''` still excludes ambient project/user settings. Plain webjit retains its original flags.

An earlier v2 run is retained under `2026-11-06-hook-v2-initial`, before adding the explicit instruction that find returns a list. It measured plain/hook cold medians 6.555/7.488 s and hook warm median 1 turn, with three browser-stop errors (`cli/src/browser.rs:623`: `Chromium did not stop after SIGTERM; state retained`). It is diagnostic evidence, not silently replaced favorable data. The final run above includes all attempts with the final instructions and had no harness errors.
