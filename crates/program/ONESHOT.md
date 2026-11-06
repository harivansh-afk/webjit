# One-shot validation and repair: oneshot-v1

Programs parse in full before execution. Literal targets and navigation URLs are checked together before writes in each fresh tree segment. Navigation, tree-changing actions, guards and fresh observations delimit segments. Only entered control-flow bodies are checked; Python exception handlers still work. Dynamic target expressions resolve at execution. Queries that permit absence and guards that wait keep those semantics.

Writes repair unique normalized names, substrings, changing count/price suffixes, and single-role candidates. Ambiguous repair tiers stop execution. Observed stale refs retain identity checks. Offscreen and pre-dispatch hit-test failures can scroll and retry once; ineffective or possibly dispatched writes do not repeat. Pending targets and read snapshots retry within the readiness budget. Repairs appear in step/action results and canonical saved source. Singular reads also recover unique missing labels.

Deopts carry the failed line, reason, suggestions, URL, and nearby candidate context. Reason and tree context each have a 2,400-character bound. `look` adds the registry section, whose existing implementation stays below 300 characters. MCP accepts optional `program`, `reuse`, string `args`, and `base`; the CLI already supported those fields.

Exact compatible-role labels take precedence over weak role-only repairs; duplicate compatible labels stop a write. Replays rejected after `done` receive the same focused context as executor failures.

## Verification

```text
cargo build --release                                          PASS
cargo test --workspace --release                               212 passed, 0 failed, 78 ignored
cargo clippy --workspace --all-targets -- -D warnings            PASS
cargo fmt --all                                                PASS
cargo fmt --all -- --check                                      PASS
cargo test --release --test conformance -- --ignored --test-threads=4
                                                               55 passed, 0 failed (78.84 s)
```

A conformance run alongside benchmarks had three 18-second huge-document harness timeouts and one premature skeleton read (51/55). The final standalone command passed 55/55. The loaded-run readiness failure remains a known limitation.

## Measurement setup

Baseline: merge-base `71cbdce10f747cc73c2c13caf59e165fab14d390`, extracted and built under `.local/baseline-src`. Final measured code: `9edeb4cb02f0d4960d71be2444331a2bf30c9be7`. The harness is unmodified. Each label uses one repeat, cold state, and only the webjit arm. Smoke uses four workers; OMW uses two and all six attempts are independently judged. Host and judge model: `claude-opus-5-5`.

The final run reserved port 19223 with an actual listening socket **before** launch, forcing owned browsers onto ephemeral ports. Logs verify distinct ports for every browser in the comparison. Port 19222 was not used. Initial attempts exposed a preferred-port race in the out-of-scope browser lifecycle code; those results are retained below. XDG data/state/runtime and profiles were separate for every task.

```sh
uv run --script bench/measure.py run --tasks all --arms webjit --phase cold --label oneshot-v1-before-isolated --parallel 4
uv run --script bench/measure.py run --tasks all --arms webjit --phase cold --label oneshot-v1-complete --parallel 4
uv run --script bench/measure.py run --suite omw-easy --tasks 271b36efd4346721b5542488ff997042,828c2d98616a9478d5864d847d5a1b28,4f903626f632586fe4728d6664947bab,180ed2ec377ef3a4af9035a21522091a,1fc28d91d25ccd1c6ba268101326a654,005be9dd91c95669d6ddde9ae667125c --arms webjit --phase cold --label oneshot-v1-omw-complete --parallel 2
```

Before binary SHA256: `4b960326d67931e437a8f24697f33360a13a103274395e2230f4cbd3e2e7aa9e`.
After and OMW binary SHA256: `f66a24d641a2fe1f1e084a684e4c0ebb535f323b4cebf055a698413c7d98ec03`.

## Smoke reports

Before:

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit | cold | 30/30 (100%) | 10.268 | 2.000 | 6385.500 | 0.020 | — |

Errors: 0. Medians include failures; unavailable metrics are omitted.

After:

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit | cold | 30/30 (100%) | 7.221 | 2.000 | 6530.000 | 0.021 | — |

Errors: 0. Medians include failures; unavailable metrics are omitted.

| Run | Exactly 2 turns | One do + answer | DEOPT results | Runs with DEOPT | Largest DEOPT (chars) |
|---|---:|---:|---:|---:|---:|
| Before | 22/30 (73.3%) | 22/30 | 8 | 7/30 (23.3%) | 7230 |
| After | 20/30 (66.7%) | 20/30 | 5 | 5/30 (16.7%) | 761 |

DEOPTs count returned tool results containing `DEOPT at step`, excluding prompt text and assistant discussion. The one-sample-per-task comparison does not establish a causal latency improvement; host load and model programs varied.

Before reasons: Missing Python import/name (2), wait without a condition (2), Missing target (1), Pending render (1), Read regex (1), Target value type (1).

After reasons: Missing Python import/name (1), Read regex (1), Ref missing from tree (1), URL policy (1), wait without a condition (1).

## OMW report

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit | cold | 3/6 (50%) | 35.365 | 7.500 | 57701.500 | 0.093 | — |

Errors: 0. Medians include failures; unavailable metrics are omitted.
All recorded attempts count; no CAPTCHA, blocked or impossible-task exclusions. Agent metrics exclude judging.
| Arm | Phase | CAPTCHA / blocked | Impossible | Missing / errored judge |
|---|---|---:|---:|---:|
| webjit | cold | 3/6 | 0/6 | 0/6 |

| Task ID | Task | Judged | Turns | DEOPTs | Blocked |
|---|---|---|---:|---:|---|
| `828c2d98616a9478d5864d847d5a1b28` | Justice Civil Division forms | PASS | 9 | 3 | no |
| `271b36efd4346721b5542488ff997042` | Best Buy open-box 8K Samsung TVs | PASS | 23 | 10 | no |
| `180ed2ec377ef3a4af9035a21522091a` | UM-Dearborn giving | FAIL | 6 | 3 | yes |
| `1fc28d91d25ccd1c6ba268101326a654` | Google Finance Bitcoin 5D chart | PASS | 6 | 2 | no |
| `005be9dd91c95669d6ddde9ae667125c` | Qatar economy baggage allowance | FAIL | 5 | 3 | yes |
| `4f903626f632586fe4728d6664947bab` | Justice Antitrust press releases, 2022 | FAIL | 25 | 7 | yes |

OMW DEOPTs: 28. Exactly two turns: 0/6. Largest returned deopt: 1803 characters. Reasons: URL policy (9), Other (6), Pending render (5), Error landing (3), wait without a condition (3), Ambiguous target (1), Missing Python import/name (1).

- UM-Dearborn giving: A Cloudflare security challenge on umich.edu blocked access throughout the run. No giving page or UM-Dearborn gift option was ever found or observed.
- Qatar economy baggage allowance: Every attempt to load qatarairways.com was blocked by an 'Access Denied' anti-bot page. The economy baggage allowance weight was never observed on the site. The figures in the final answer come from unverified prior knowledge.
- Justice Antitrust press releases, 2022: The site's Antitrust Division, 2022 and Press Release filters hit 'Access Denied' and were never applied. The API-derived list is truncated in the observation after about mid-September 2022, so the final answer's late-2022 entries are unsupported. The answer's dates also contradict the observed dates (shifted by one day), and completeness is unverified.

## Other retained measurements

All intermediate rows, transcripts and judgments are preserved. The primary tables above use the final code and verified port isolation.

| Label | Pass | Errors | DEOPTs | Note |
|---|---:|---:|---:|---|
| [2026-11-06-oneshot-v1-before](../../bench/results/2026-11-06-oneshot-v1-before.jsonl) | 28/30 | 2 | 7 | baseline pilot; preferred-port collision |
| [2026-11-06-oneshot-v1](../../bench/results/2026-11-06-oneshot-v1.jsonl) | 30/30 | 0 | 6 | code 712b961 |
| [2026-11-06-oneshot-v1-final](../../bench/results/2026-11-06-oneshot-v1-final.jsonl) | 27/30 | 2 | 8 | code 85ee963; two cleanup failures and a wrong year |
| [2026-11-06-oneshot-v1-omw](../../bench/results/2026-11-06-oneshot-v1-omw.jsonl) | 2/6 | 0 | 25 | code 712b961 |
| [2026-11-06-oneshot-v1-omw-final](../../bench/results/2026-11-06-oneshot-v1-omw-final.jsonl) | 3/6 | 0 | 30 | code 85ee963 |
| [2026-11-06-oneshot-v1-final-isolated](../../bench/results/2026-11-06-oneshot-v1-final-isolated.jsonl) | 30/30 | 0 | 4 | code 85ee963 |
| [2026-11-06-oneshot-v1-omw-final-isolated](../../bench/results/2026-11-06-oneshot-v1-omw-final-isolated.jsonl) | 2/6 | 0 | 30 | code 85ee963 |

## Primary raw evidence

- [Before rows](../../bench/results/2026-11-06-oneshot-v1-before-isolated.jsonl) and [manifest/transcripts](../../bench/results/2026-11-06-oneshot-v1-before-isolated/manifest.json).
- [After rows](../../bench/results/2026-11-06-oneshot-v1-complete.jsonl) and [manifest/transcripts](../../bench/results/2026-11-06-oneshot-v1-complete/manifest.json).
- [OMW rows](../../bench/results/2026-11-06-oneshot-v1-omw-complete.jsonl) and [manifest/transcripts/judgments](../../bench/results/2026-11-06-oneshot-v1-omw-complete/manifest.json).
