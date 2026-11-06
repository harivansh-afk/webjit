# One-shot validation and repair: oneshot-v1

Programs parse in full before execution. Literal targets and navigation URLs are checked together before writes in each fresh tree segment. Navigation, tree-changing actions, guards and fresh observations delimit segments. Only entered control-flow bodies are checked; Python exception handlers still work. Dynamic target expressions resolve at execution. Queries that permit absence and guards that wait keep those semantics.

Writes repair unique normalized names, substrings, changing count/price suffixes, and single-role candidates. Ambiguous repair tiers stop execution. Observed stale refs retain identity checks. Offscreen and pre-dispatch hit-test failures can scroll and retry once; ineffective or possibly dispatched writes do not repeat. Pending targets and read snapshots retry within the readiness budget. Repairs appear in step/action results and canonical saved source. Singular reads also recover unique missing labels.

Deopts carry the failed line, reason, suggestions, URL, and nearby candidate context. Reason and tree context each have a 2,400-character bound. `look` adds the registry section, whose existing implementation stays below 300 characters. MCP accepts optional `program`, `reuse`, string `args`, and `base`; the CLI already supported those fields.

## Verification

All commands ran in this worktree:

```text
cargo build --release                                          PASS
cargo test --workspace --release                               210 passed, 0 failed, 78 ignored
cargo clippy --workspace --all-targets -- -D warnings            PASS
cargo fmt --all                                                PASS
cargo fmt --all -- --check                                      PASS
cargo test --release --test conformance -- --ignored --test-threads=4
                                                               55 passed, 0 failed (75.19 s)
```

The first conformance attempt had a pre-dispatch hit-test failure; the repair now handles that category. An attempt alongside the benchmark load had three 18-second harness timeouts on huge documents and one premature skeleton read (51/55). The final run after the benchmark browsers stopped passed 55/55. The loaded-run readiness failure remains a known limitation, rather than a claim of universal readiness correctness.

## Measurement setup

Baseline: merge-base `71cbdce10f747cc73c2c13caf59e165fab14d390`, extracted and built under `.local/baseline-src`. Both comparison arms use the same unmodified harness, one repeat, cold state, webjit only, and four workers. OMW uses two workers and all six attempts are independently judged. Host and judge model: `claude-opus-5-5`. Webjit itself has no model call.

Commands (the baseline ran from the extracted source directory):

```sh
uv run --script bench/measure.py run --tasks all --arms webjit --phase cold --label oneshot-v1-before-isolated --parallel 4
uv run --script bench/measure.py run --tasks all --arms webjit --phase cold --label oneshot-v1 --parallel 4
uv run --script bench/measure.py run --suite omw-easy --tasks 271b36efd4346721b5542488ff997042,828c2d98616a9478d5864d847d5a1b28,4f903626f632586fe4728d6664947bab,180ed2ec377ef3a4af9035a21522091a,1fc28d91d25ccd1c6ba268101326a654,005be9dd91c95669d6ddde9ae667125c --arms webjit --phase cold --label oneshot-v1-omw --parallel 2
```

The initial baseline pilot (`oneshot-v1-before`) had two browser-stop errors after a preferred-port collision. Its raw results are retained, but the comparison uses a complete 30-task rerun. The preferred port was occupied/reserved during the comparison; browser logs verify 30 distinct ephemeral ports before, 30 after, and 6 for OMW, with no use of port 19222. All owned browsers and the port guard stopped. No browser lifecycle or harness source was edited.

Binary SHA256:

- Before: `4b960326d67931e437a8f24697f33360a13a103274395e2230f4cbd3e2e7aa9e`
- After and OMW: `937e0b51212f8d57fa6f1543224eede117d4aef0397a1aa29f64850dc2042806`

## Smoke reports

| Run | Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---|---:|---:|---:|---:|---:|---:|
| Before | webjit | cold | 30/30 (100%) | 10.268 | 2.000 | 6385.500 | 0.020 | — |
| After | webjit | cold | 30/30 (100%) | 10.609 | 2.000 | 6449.000 | 0.020 | — |

Errors: 0 before, 0 after. Medians include failures. One sample per task; these results do not demonstrate a turn-count or latency improvement.

| Run | Exactly 2 turns | Exactly one do + answer | DEOPT results | Runs with DEOPT | Largest DEOPT (chars) |
|---|---:|---:|---:|---:|---:|
| Before | 22/30 (73.3%) | 22/30 (73.3%) | 8 | 7/30 (23.3%) | 7230 |
| After | 21/30 (70.0%) | 20/30 (66.7%) | 6 | 6/30 (20.0%) | 1004 |

One after-run answered from a single `look`, accounting for the difference between the two-turn columns. DEOPTs are counted in returned tool results containing `DEOPT at step`, excluding prompt text and assistant discussion.

Before reasons: missing wait condition (2), missing Python imports (2), regex miss (1), list passed as a target (1), CSS `body` used as an accessibility role (1), pending render (1).

After reasons: missing wait condition (2), constructed unobserved HN comments URL rejected by policy (1), list passed as a target (1), unmatched optional regex capture (1), missing `re` import (1). No target-repair claim is inferred from aggregate pass rate; the hermetic tests exercise each repair tier, ambiguity, post-navigation validation, entered branches, offscreen retry, and pending rendering.

Pilot retained for audit: 28/30 passed, median wall 9.044 s, median turns 2, 23/30 exactly two turns, 7 DEOPT results, 2 cleanup errors.

## OMW report

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit | cold | 2/6 (33%) | 24.231 | 6.500 | 46376.500 | 0.094 | — |

Errors: 0. All attempts count; no blocked or impossible-task exclusions. Agent metrics exclude judging.

| Arm | Phase | CAPTCHA / blocked | Impossible | Missing / errored judge |
|---|---|---:|---:|---:|
| webjit | cold | 3/6 | 0/6 | 0/6 |

| Task ID | Task | Judged | Turns | DEOPTs | Blocked |
|---|---|---|---:|---:|---|
| `828c2d98616a9478d5864d847d5a1b28` | Justice Civil Division forms | PASS | 7 | 2 | no |
| `4f903626f632586fe4728d6664947bab` | Justice Antitrust press releases, 2022 | FAIL | 18 | 9 | yes |
| `180ed2ec377ef3a4af9035a21522091a` | UM-Dearborn giving | FAIL | 5 | 2 | yes |
| `271b36efd4346721b5542488ff997042` | Best Buy open-box 8K Samsung TVs | FAIL | 25 | 8 | no |
| `005be9dd91c95669d6ddde9ae667125c` | Qatar economy baggage allowance | FAIL | 4 | 2 | yes |
| `1fc28d91d25ccd1c6ba268101326a654` | Google Finance Bitcoin 5D chart | PASS | 6 | 2 | no |

OMW returned 25 DEOPTs: URL policy (8), pending render (7), missing wait condition (5), target lookup/ambiguity (2), access-denied landing (2), disabled target (1). The largest was 1,130 characters, well below approximately 1,500 tokens. Exactly two turns: 0/6.

The Civil Division forms and Bitcoin chart tasks passed. Justice press releases, UM-Dearborn, and Qatar were blocked by site challenges/access denial. Best Buy failed to apply the requested Open-Box, 8K, and Samsung filters; the judge rejected the attempt. Site blocks and remaining model program errors are not repaired by these target changes.

## Raw evidence

- [Before comparison rows](../../bench/results/2026-11-06-oneshot-v1-before-isolated.jsonl) and [transcripts/manifest](../../bench/results/2026-11-06-oneshot-v1-before-isolated/manifest.json).
- [After rows](../../bench/results/2026-11-06-oneshot-v1.jsonl) and [transcripts/manifest](../../bench/results/2026-11-06-oneshot-v1/manifest.json).
- [OMW rows](../../bench/results/2026-11-06-oneshot-v1-omw.jsonl) and [transcripts/judgments/manifest](../../bench/results/2026-11-06-oneshot-v1-omw/manifest.json).
- [Initial pilot rows](../../bench/results/2026-11-06-oneshot-v1-before.jsonl).
