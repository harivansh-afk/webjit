# Lenient runtime: lenient-v1

Measured implementation: `030ce07` on branch `lenient`. No push, merge or PR.

Cold Python programs preload `re`, `json` and `math`; explicit and aliased imports
still work. `wait` accepts bare readiness waits, numeric seconds, `timeout=`,
`ms=`, text/URL conditions and positional accessibility/CSS targets. Durations
are readiness deadlines capped by the existing readiness budget, rather than
unconditional sleeps. Key aliases normalize before dispatch; alphabet shortcuts
now send real CDP key codes. String scroll directions use 600 pixels per step.

Fill resolves labels through the DOM's actual associated control. Select by
visible text/value and punctuation-tolerant link clicks are covered by tests.
Write contracts use the resolved identity. Stored contracts, duplicate-write
refusal, pending/partial evidence, effect checking and grounding remain enforced.

Session ref memory records full role/name identities and survives CLI processes,
fenced to the browser endpoint and tab. Stale reads/actions recover only a unique
compatible role with the same normalized name; repairs appear in effects.
CSS refs omitted by a complete accessibility overview now materialize their
physical subtree for reads. This addresses the actual five baseline missing-ref
failures, which were not all navigation races.

`read_re` misses and absent literal DOM attribute reads return `None`, without
guessed data. Regex misses are logged; subsequent answers still undergo grounding.
The null-safe JavaScript rule is restricted to literal
`document.querySelector(...).getAttribute(...)` reads; arbitrary exceptions and
writes retain their errors. Missing `read`/`read_all` targets fail with candidate
names in both the error and deopt brief. `find` misses return `[]`. Empty/None
`done` answers always deopt with a one-line reason.

The skill and MCP instructions are smaller than before (5,307 → 5,298 and
11,030 → 11,024 bytes respectively; the latter measures the containing MCP file).

## Verification

```text
cargo build --release                                             PASS
cargo test --workspace --release                                  300 passed, 0 failed, 86 ignored
cargo clippy --workspace --all-targets -- -D warnings               PASS
cargo fmt --all                                                   PASS
cargo fmt --all --check                                           PASS
cargo test --release --test conformance -- --ignored --test-threads=2
                                                                 57 passed, 0 failed
```

Conformance includes **55/55 original invariants**, the existing decorative
placeholder case and the new lenient browser regression. Hermetic coverage
includes every new rule, stale-ref ambiguity refusal and post-miss grounding.
The browser regression checks actual label associations, Ctrl+A, option
text/value selection, CSS subtree reads, null attributes and session ref memory
across separate CLI processes. All browsers use isolated XDG profiles; the daily
browser on port 19222 was not used.

## Cold smoke measurement

```sh
uv run --script bench/measure.py run --tasks all --arms webjit --phase cold --label lenient-v1 --parallel 1
```

One attempt per task, no reruns, exclusions or harness changes. All 30 attempts
count. These are the harness's existing smoke substring checks, not an independent
semantic judge. The host was shared with other work, including the concurrently
scheduled 83-task run; timing comparisons are noisy and do not establish causality.

| Metric | writes-fix-v1 | lenient-v1 |
|---|---:|---:|
| Pass | 30/30 | 30/30 |
| Median wall (s) | 8.047 | 6.859 |
| Median turns | 2.0 | 2.0 |
| Exactly 2 turns | 17/30 (56.7%) | 24/30 (80.0%) |
| DEOPTs | 11 | 3 |
| Tasks with DEOPT | 10/30 | 3/30 |

Count returned tool-result messages containing `DEOPT at step`, excluding assistant
text and prompts. Classify only the error before `statement:` or the page-context
`url` line. This counter reproduces all 11 baseline deopts in WRITES_FIX_V1.md.

| Reason | writes-fix-v1 | lenient-v1 |
|---|---:|---:|
| Missing re import | 0 | 0 |
| Wait argument rejection | 2 | 0 |
| Missing ref/target | 5 | 0 |
| Regex miss | 1 | 0 |
| Action evaluation TypeError (getAttribute) | 1 | 0 |
| Empty done answer | 1 | 1 |
| Idempotency guard (identical write) | 1 | 1 |
| Other JavaScript evaluation TypeError | 0 | 1 |
| Total | 11 | 3 |

The zero-deopt target is **not fully met**. Empty answers deliberately still
deopt as requested, and the duplicate-write refusal remains a protection.
Arbitrary JavaScript evaluation errors are not suppressed: wiki-search indexed
an empty result list and dereferenced `textContent`; recovering that selector
requires the agent to choose a different query. No action was blindly retried.

- `checkboxes`: Idempotency guard (identical write).
- `gh-repo`: Empty done answer.
- `wiki-search`: Other JavaScript evaluation TypeError.

Model: `claude-opus-5-5`;
Chromium: `Chromium 149.0.7827.114`. Manifest source commit: `030ce07cd37f16e8adb812c4b2c335e8f00ff41f`.
Frozen benchmark binary SHA256:
`9a7597241a69c38258714ae05e3fd17a57558033a29e0462b597aff992fdb356`.

Raw evidence: [rows](../../bench/results/2026-11-06-lenient-v1.jsonl),
[manifest](../../bench/results/2026-11-06-lenient-v1/manifest.json),
[transcripts and guidance](../../bench/results/2026-11-06-lenient-v1/),
[baseline comparison](WRITES_FIX_V1.md).
Validation logs remain under `.local/`: `build.log`, `workspace.log`,
`clippy-final.log`, `conformance-final.log` and `benchmark.log`.

Cleanup verification found zero remaining browser/display/runtime processes owned
by this worktree and zero harness cleanup warnings. The current release binary
still matches the frozen measurement binary. See
[cleanup](../../bench/results/2026-11-06-lenient-v1/cleanup.json) and
[counted deopts](../../bench/results/2026-11-06-lenient-v1/summary.json).
No requested implementation or verification remains undone; the residual deopts
and unmet zero-deopt target are reported above.
