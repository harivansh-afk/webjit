Typed program reads preserve `raw` text and add `typed` values for dates (ISO plus source format), times, numbers, money, percentages, durations, ratings, counts with units, and ranges. Numeric dates and separators follow the document locale; bare dollar/yen symbols retain the symbol without guessing an ISO currency. Unknown text remains `typed: null`.

`table(target)` returns dictionaries keyed by merged header paths, such as `2025–26 / Assists`. Native tables, ARIA grids, and repeated DOM rows share span expansion. Missing cells remain null, duplicate headers get numbered suffixes, and headerless repeated rows retain positional column names instead of dropping the first record. Multiple candidate tables require a narrower target.

Pure Monty helpers sort and filter typed cell values. `latest`/`earliest` reject untyped cells rather than deciding recency from raw display text. Control lines retain explicit false/mixed states; existing effect reports retain their post-action `state` and add `before`/`after` evidence. The first brief fingerprints current document headers, generator metadata and script sources before loading platform functions; the SDK section retains its 500-character limit.

The selected judged comparison uses webjit-real, cold, one repeat, `--parallel 1`, and private Xvfb from PATH. The six requested failure IDs plus two baseline passes (NBA total blocks and UM-Dearborn gifting) are recorded in [the selection](../typed-v1-selection.json). All eight attempts count, including blocked/impossible tasks. This is a small live-site comparison; the baseline used parallelism two and sites/model responses can change.

Validation (all commands run in the typed worktree):

```text
cargo build --release                                      PASS
cargo test --workspace --release                           PASS: 311 passed, 0 failed, 90 ignored
cargo clippy --workspace --all-targets -- -D warnings        PASS
cargo fmt --all                                            PASS
cargo fmt --all -- --check                                 PASS
cargo test --release --test conformance -- --ignored --test-threads=1
  PASS: 61/61 (original 55/55, new typed 4/4, existing extras 2/2)
git diff --check                                           PASS
```

The first release workspace attempt caught a 4,007-byte MCP contract (limit 4,000); the help text was shortened and the unchanged budget test passes. The initial two-thread live conformance run, while release compilation was active, had 53/61 passes: four harness timeouts, three hit-testing/downstream failures, and a stale hydration read. The same suite then passed all 61 serially without changing fixtures, timeouts, or runtime logic. The initial failed run is not treated as a passing check; this remains evidence of timing sensitivity under concurrent work.

Benchmark command (the run automatically judges and reports every attempt):

```sh
PATH=/nix/store/axv9b538bhvs2mi14i3k0b1g6xcci6js-xvfb-21.1.22/bin:$PATH uv run --script bench/measure.py run --suite omw-easy --tasks bbbc243b4f18a7a897f0bc84e11d293f,9829f3087ab1f9c8eba6b6dd2b831d25,005be9dd91c95669d6ddde9ae667125c,96afb3c51146b0c2a9c55f039a5ea6d6,20a460a8fe1971b84411c5b1e6ac4186,3dca7cbe7d086619d837ff9f5312cebc,627f7a18d85f29a687234f1ade4585c2,180ed2ec377ef3a4af9035a21522091a --arms webjit-real --phase cold --repeats 1 --parallel 1 --label typed-v1
uv run --script bench/measure.py report bench/results/2026-11-06-typed-v1.jsonl
```


The judged result is **5/8 versus 2/8**. Median wall time is 49.074s versus 55.870s. There are zero execution errors, cleanup warnings, blocked flags, impossible flags or missing/errored judges in typed-v1. The baseline SHEIN attempt was marked impossible; it remains in the denominator.

| Task ID | Task | omw-real-v1 | typed-v1 | Baseline seconds | Typed seconds |
|---|---|---|---|---:|---:|
| bbbc243b4f18a7a897f0bc84e11d293f | NBA assists / season | FAIL | PASS | 16.253 | 38.028 |
| 9829f3087ab1f9c8eba6b6dd2b831d25 | NBA latest video | FAIL | FAIL | 71.706 | 74.238 |
| 005be9dd91c95669d6ddde9ae667125c | Qatar baggage | FAIL | PASS | 84.410 | 43.575 |
| 96afb3c51146b0c2a9c55f039a5ea6d6 | Merriam-Webster rhyme | FAIL | FAIL | 164.655 | 74.330 |
| 20a460a8fe1971b84411c5b1e6ac4186 | StubHub theatre filter | FAIL | PASS | 48.081 | 54.573 |
| 3dca7cbe7d086619d837ff9f5312cebc | SHEIN Pink filter | IMPOSSIBLE | FAIL | 63.658 | 71.978 |
| 627f7a18d85f29a687234f1ade4585c2 | NBA total blocks | PASS | PASS | 11.681 | 17.049 |
| 180ed2ec377ef3a4af9035a21522091a | UM-Dearborn gifting | PASS | PASS | 29.652 | 33.020 |

The remaining judged failures are NBA latest video (no observed date comparison and only ad playback confirmed), Merriam-Webster (no single unambiguous answer), and SHEIN (filter/category state and product count/prices insufficiently grounded). No attempt was replaced or excluded.

These passes do not establish that the new APIs caused the improvement. The NBA total-blocks program successfully called `table('table')`, returning header-keyed typed rows with BLK values 36, 24 and 22. No program used the pure helpers. Seven submitted `read_lines` references receive typed values automatically. The NBA assists judge accepted retirement context while noting that the APG header still lacked an explicit season label. The StubHub judge accepted result content and the chosen Las Vegas show while noting no explicit selected state. SHEIN gained a Pink URL parameter but still lacked UI state evidence. These are limits of the observed site/task outcomes, despite the passing local state/table fixtures.

Program references to new APIs: `{"earliest": 0, "latest": 0, "parse_date": 0, "parse_money": 0, "pick": 0, "read_lines": 7, "sort_by": 0, "table": 1, "where": 0}`. These are submitted-program references, not a count of successfully executed calls.

Frozen benchmark binary SHA-256: `f5978d175b5965e758dba5dae4d0d571923a20d7974c05f0d18eb811da9d1d4b`. Full invocations, headed Chromium flags, display choice, prompts, versions, transcript hashes and judgments are retained beside this report.
