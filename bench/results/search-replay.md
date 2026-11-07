# Recorded GET-search replay

Follow-up to [the original replay-gate verification](replay-gates.md), on branch
`replay-gates` after `dc0c8ff0`. The earlier report is historical; the Wikipedia
write-classification and automatic replay deadline limitations are resolved here.

## Behavior

A recorded form interaction is a search navigation only when its observed requests
prove a GET document navigation to the resulting URL. Declared POST forms,
non-GET submit overrides, POST redirect hops, and non-GET requests from the
submitting document prevent certification. POST telemetry from the destination
document does not change the verdict. Missing request evidence fails closed.

This covers explicit/default GET forms and search widgets without a form that
navigate to a query URL. Separate fill/select calls in the same form become local
search edits after a certified submission. Standalone edits remain writes.
Program-issued non-GET fetch classification is unchanged.

The verdict is persisted in capability proof metadata and the effect contract.
Briefs show `[writes: none; search: wikipedia.org]`. Search actions retain identity
and effect guards; a changed form association still fails before dispatch.
Automatic slot binding now updates those contracts as explicit binding already
did. Existing recordings need to be recorded again to acquire the new verdict.

Automatic `look` replay uses the program's 60-second budget instead of the
15-second observation budget. Ordinary observation and browser setup remain
bounded. No settle code was changed.

Program JSON now includes per-host-call `wall_ms`, `validation_ms`, and
`settle_ms` for timing diagnosis; validation and settle are included in wall time.

## Verification

From the worktree, with `CARGO_TARGET_DIR=$PWD/.local/build-cache`:

```sh
cargo build --release
cargo test --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
git diff --check
```

All passed: **502 tests passed, 0 failed, 152 ignored**. The ignored browser cases
were exercised separately using the workspace-built test executables:

```sh
.local/build-cache/release/deps/conformance-d68cb0e9a52685f8 replay_get_search replay_search_post automatic_replay_uses --ignored --test-threads=1
.local/build-cache/release/deps/conformance-d68cb0e9a52685f8 replay_gate --ignored --test-threads=1
.local/build-cache/release/deps/write_replay-ae1e101ebcd21178 --ignored --test-threads=1
```

Results: **4/4 new browser regressions**, **4/4 original gate regressions**,
**1/1 changed-form refusal test**. Fixtures use loopback only and isolated stock
Chromium. The new pure request-evidence test covers absent evidence, POST forms,
submit overrides, POST-to-GET redirects, hidden POST requests and destination
telemetry. Browser cases cover GET/default forms, search widgets, separate
fill/submit, new slots on both replay paths, actual POST handlers, and a replay
longer than 15 seconds.

Red checks used the saved pre-change binary:

```sh
WEBJIT_TEST_BINARY=$PWD/.local/search-baseline-webjit .local/build-cache/release/deps/conformance-d68cb0e9a52685f8 replay_get_search_automatic_and_new_slot --ignored --exact --nocapture
WEBJIT_TEST_BINARY=$PWD/.local/search-baseline-webjit .local/build-cache/release/deps/conformance-d68cb0e9a52685f8 automatic_replay_uses_program_deadline --ignored --exact
```

Both failed for the expected reasons: GET search was labelled `fill, submit`;
automatic replay returned `reason=budget` at 15 seconds. The same tests passed
against the fixed binary. Logs: `.local/search-red.log`,
`.local/search-deadline-red.log`, `.local/search-green.log`,
`.local/search-tests.log`, `.local/search-clippy.log`,
`.local/search-original-gates.log`, and `.local/search-write-contract.log`.
Some harness CLI-stop calls hit their five-second cleanup allowance; their
existing fallback successfully stopped the owned browser.

## Live Wikipedia verification

Fresh XDG data/state/runtime directories under `.local/search-live/`.
Stock Chrome 149.0.7827.114, headless, owned port **45181**; port 19222 untouched.
Network recording enabled with `WEBJIT_JIT=1`. The program was recorded once:

```python
navigate('https://www.wikipedia.org/')
fill('searchbox "Search Wikipedia"', 'Aardvark', submit=True)
p = find('#mw-content-text section[data-mw-section-id="0"] > p:not(.mw-empty-elt)', by='css')
done(read(p[0]))
```

Task: `first paragraph of the Aardvark article from the portal search`.
Recorded capability: `bd427ba9`, default `p1=Aardvark`, writes empty.

Each row has five invocations; neither explicit row uses confirmation:

```sh
webjit --json --session wiki do --reuse bd427ba9 --task 'first paragraph of the Aardvark article from the portal search'
webjit --json --session wiki do --reuse bd427ba9 --args '{"p1":"Platypus"}' --task 'first paragraph of the Platypus article from the portal search'
webjit --json --session wiki look https://www.wikipedia.org/ --task 'first paragraph of the Aardvark article from the portal search'
webjit --json --session wiki look https://www.wikipedia.org/ --task 'first paragraph of the Platypus article from the portal search'
```

| Article | Automatic passes | Median `wall_s` | Explicit passes | Median `wall_s` |
|---|---:|---:|---:|---:|
| Aardvark | 5/5 | 18.137084 | 5/5 | 19.561709 |
| Platypus | 5/5 | 15.844526 | 5/5 | 22.312207 |

All were successful actual replays, with empty unverified lists and writes,
correct article URLs, and the search marker. Exact argv, stdout, stderr,
subprocess elapsed time and result JSON are saved in
`.local/search-live/*-{record,explicit-*,auto-*}.json`; the runner is
`.local/search-live.py` (`uv run python .local/search-live.py`).
The final `browser stop` returned `running: false`.

## Where the time goes

Per-call medians from the five **automatic** result JSON files, seconds.
Settle is a subset of call wall time. Independent medians do not add exactly.

| Host call | Aardvark wall | Aardvark settle | Platypus wall | Platypus settle |
|---|---:|---:|---:|---:|
| navigate | 2.370 | 1.286 | 1.775 | 1.221 |
| fill/submit | 10.980 | 10.004 | 10.640 | 10.004 |
| find | 0.677 | 0 | 0.407 | 0 |
| read | 1.838 | 0 | 0.992 | 0 |
| done | 0.068 | 0 | 0.033 | 0 |

The median residual inside `wall_s` but outside these host calls is 2.023 seconds
for Aardvark and 1.492 seconds for Platypus. It includes runtime work outside the
instrumented calls; this measurement does not attribute it further. Median
subprocess overhead outside `wall_s` is 0.240 and 0.195 seconds respectively.
Literal validation is below 5 ms per call at the median.

The clearest settle target is the approximately **10-second fill/submit settle**
on the article transition. This branch measures it without changing it.
The shared host was also compiling during these runs, so these are acceptance
timings, not controlled performance comparisons.

No requested Wikipedia verification remains undone. No push, merge or PR.
