# Named functions: wiring acceptance

The five-tool path is implemented. The requested benchmark gate remains red:
final cold **7/8**, warm **6/8**. Warm offered **2** functions and called **2**,
but pooled median tokens increased from **20,300** to **27,339.5**
(**34.7% higher**). This run does not establish a token improvement.

`done(answer, save="name")` publishes grounded named programs; unsaved successes
remain candidates. Answer-linked recorded rows promote endpoint functions. One
bounded hint follows URL/title; full discovery and guarded execution use the same
catalog in MCP, CLI and Python. Endpoint tier memory survives failed HTTP shapes.
Read-only navigation contracts survive a repaired program's final save. Writes
retain task authorization, shared dispatch fencing and effect checks.

The hook was deleted entirely: prefetch alone did not justify a separate session
handoff lifecycle. Existing capabilities migrate non-destructively on first
memory use. The registry crate and CLI were removed. Browser maintenance and
low-level CLI commands remain for diagnosis and conformance.

## Verification

| Command | Result |
|---|---|
| `cargo build --release` | Passed |
| `RUST_TEST_THREADS=1 cargo test --workspace --release` | 471 passed, 0 failed, 132 ignored |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| `cargo fmt --all -- --check`; `git diff --check` | Passed |
| `uv run --no-project python -m unittest discover -s bench -p 'test_*.py'` | 30 passed |
| `WEBJIT_CHROMIUM=/run/current-system/sw/bin/chromium cargo test --workspace --release --test functions --test write_replay -- --ignored --test-threads=1` | Both live cases passed |
| Isolated MCP initialize + tools/list probe | Exactly look, do, functions, run, screenshot; 2,954/4,000 discovery bytes; skill 4,670/6,000 bytes |
| Isolated named and repaired-program smoke | Save, hint, run, site call, full repaired navigation and checked contract passed |

The default parallel workspace run intermittently fails the pre-existing
`screenshot::retention_tests::managed_age_rotation_preserves_explicit_files_even_in_same_directory`
lock test. The complete serialized suite passes; the screenshot implementation
was not changed to hide this failure.

The final full serial run completed **67/70 baseline** and **24/24 audit**.
Three huge-DOM cases reached the navigation deadline under shared host load:
`i1_huge_dom_tail_can_be_found`, `i3_partial_tree_cannot_pass_absent_guard`, and
`i3_partial_tree_cannot_prove_absence`. Each passed a subsequent serial exact-case
recheck (**3/3**). Latest per-case results are therefore **94/94**, with no
regressions against the historical 67/70 and 13/24 snapshot. The broad run remains
timing-sensitive; no assertion or product deadline was loosened.

Full command: `WEBJIT_CHROMIUM=/run/current-system/sw/bin/chromium uv run --no-project python tests/conformance.py --binary target/release/deps/conformance-48603d55bf0ad431 --artifacts .local/acceptance-wiring-complete`.
Each recheck ran that test executable with `--exact CASE --ignored --test-threads=1 --nocapture`.
[Exact full results and rechecks](../bench/results/2026-11-07-wiring-conformance.json)
preserve the failed full-run statuses as well as the latest passing checks.

## Final measured pair

```sh
uv run --script bench/reliability.py run --tasks pypi-history,books-next,docs-buffer,hn-comment --arms webjit --repeats 2 --model sonnet --parallel 1 --label wiring-v3 --keep-data
uv run --script bench/reliability.py run --tasks pypi-history,books-next,docs-buffer,hn-comment --arms webjit --repeats 2 --model sonnet --parallel 1 --phase warm --warm-from wiring-v3 --keep-data --label wiring-v3-warm
```

Cold:

| Task | Pass | Wall median / p90 s | Tokens median | Offered | Called | Save |
|---|---:|---:|---:|---:|---:|---:|
| pypi-history | 1/2 | 24.0 / 31.5 | 35,633 | 0 | 0 | 1 |
| books-next | 2/2 | 13.2 / 14.7 | 19,724 | 0 | 0 | 2 |
| hn-comment | 2/2 | 15.8 / 18.8 | 30,216 | 0 | 0 | 0 |
| docs-buffer | 2/2 | 12.7 / 13.0 | 16,547 | 0 | 0 | 1 |

Warm:

| Task | Pass | Wall median / p90 s | Tokens median | Offered | Called | Save |
|---|---:|---:|---:|---:|---:|---:|
| pypi-history | 0/2 | 23.6 / 26.7 | 36,023 | 0 | 0 | 1 |
| books-next | 2/2 | 11.3 / 11.9 | 16,257 | 1 | 1 | 1 |
| hn-comment | 2/2 | 15.9 / 17.2 | 38,094 | 0 | 0 | 0 |
| docs-buffer | 2/2 | 21.5 / 31.0 | 20,105 | 1 | 1 | 2 |

Offered counts come from delivered look hints. Called counts are issued run
invocations and syntactic site calls in submitted programs; save counts are
submitted done(save=...) calls, including failed attempts. Both advertised warm
functions were called successfully. Medians include failures and every planned
repeat. Cold/warm prompts, guidance, model and frozen executable are identical;
warm retains learned data while resetting HOME, state, runtime and browser
profile. Binary SHA-256: `9e739d0f084a41ab92704e919777ed1c6cd1899b58df8f3445dc5a3a16da737f`.

The paired Books function call used 15,958 tokens versus 16,011 cold; the paired
Buffer call used 15,854 versus 15,930. Those small savings do not offset the
whole-cohort regression. PyPI challenged one cold and both warm runs. Even some
substring-harness passes obtained the date from live release history while the
pinned release page remained challenged; they are not stronger evidence of
complete page traversal. No challenge was bypassed and no failed row was replaced.

Raw final results and transcripts: [cold](../bench/results/2026-11-07-wiring-v3.jsonl),
[warm](../bench/results/2026-11-07-wiring-v3-warm.jsonl). These cohorts are small
and are not an agent-browser comparison.

## Retained diagnostic cohorts

- `wiring-v1`: requested original label; cold 7/8, warm 6/8, no functions offered
  or called. Predates the tier and repair handling fixes.
- `wiring-v2`: cold 8/8 by the substring harness, but no named functions persisted.
  Exposed discarded read-only click prefixes. No warm acceptance claim is made.
- `wiring-v3`: final product binary, both complete cohorts retained above.

All manifests, executed runner snapshots, guidance and transcripts remain beside
their JSONL results. A new label was used after each implementation change;
terminal paid results were never overwritten. The remaining gate requires
reliable PyPI access and an actual whole-cohort token reduction.
