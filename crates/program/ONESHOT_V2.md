# One-shot follow-up: evidence and URL domains

Rebased `oneshot` onto main `c8a54f8` (merge `37900b2` plus test alignment). Measured code: `47451550e6d1aa7fcbc091c6132efcf3cea01d84`. Nothing pushed or merged.

## Behavior

CLI and MCP `do()` results end with an `evidence:` trailer, newest first, bounded to 1,200 Unicode characters. The answer remains first. Actions show the resolved target, observed effect kinds, and fresh post-action states/value; unavailable state is explicit. Reads show their target, completeness, and a whitespace-compacted excerpt of at most 120 characters. Older entries are omitted explicitly when the budget is exhausted. No full tree is appended to the trailer. Failed executions also retain the trailer.

Navigation permits HTTP(S) URLs on the task host and observed hosts, including subdomains sharing their registrable domain. The embedded public suffix list keeps different `co.uk` and `github.io` sites separate; IP addresses match exactly. Observations include surfaced links, URLs in read/brief text, and visited documents. Hosts persist across repair continuations and `do()` calls for the same task/session. A new task starts a separate allowlist. Unobserved cross-site URLs still fail before dispatch; validation states the rejected rule and lists allowed hosts.

`crates/program/src/write_contract.rs` and `python.rs` are unchanged from main. Browser lifecycle code, the benchmark harness, JIT and CDP were not edited.

## Verification

```text
cargo build --release                                          PASS
cargo test --workspace --release                               286 passed, 0 failed, 84 ignored
cargo clippy --workspace --all-targets -- -D warnings            PASS
cargo fmt --all                                                PASS
cargo fmt --all -- --check                                      PASS
cargo test --release --test conformance -- --ignored --test-threads=4
                                                               55 passed, 0 failed (73.52 s)
git diff --check                                               PASS
```

Conformance ran separately from the benchmarks. Its `i2_select_xhr_rerender_has_real_content` case recorded a real `combobox "Region"` select with `dom_mutated=true`, `value_changed=true`, and post-action `value="West"`. Hermetic tests cover domain boundaries, observed-host continuation, actual rather than requested values, trailer ordering, Unicode truncation, and deopt trailers.

All 147 recorded `do()` results contain trailers: smoke 108 (largest 837 characters), OMW 39 (largest 519). No trailer exceeded the cap.

## Measurement

One cold attempt per task, webjit only; smoke uses four workers and OMW two. Both use the same binary; host and judge model is `claude-opus-5-5`. All attempts count, including blocked sites. No reruns or exclusions. Agent metrics exclude judging. These samples do not establish causal latency or pass-rate changes.

Binary SHA256: `564aff06f49d3d8e6c2d39e2e0c9f13c62011e88151644a7815b6293c9ce376f`.

Each task had isolated XDG directories and a disposable profile. A listening guard on 127.0.0.1:19223 forced ephemeral browser ports: 30 distinct smoke ports and 6 distinct OMW ports. No run used port 19222. The harness called `webjit browser stop` after each attempt; no cleanup errors occurred. The guard was released afterward.

```sh
uv run --script bench/measure.py run --suite smoke --tasks all --arms webjit --phase cold --label oneshot-v2-smoke --parallel 4
uv run --script bench/measure.py run --suite omw-easy --tasks 271b36efd4346721b5542488ff997042,828c2d98616a9478d5864d847d5a1b28,4f903626f632586fe4728d6664947bab,180ed2ec377ef3a4af9035a21522091a,1fc28d91d25ccd1c6ba268101326a654,005be9dd91c95669d6ddde9ae667125c --arms webjit --phase cold --label oneshot-v2-omw --parallel 2
```

## Smoke report

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit | cold | 29/30 (97%) | 11.492 | 4.000 | 17021.500 | 0.044 | — |

Errors: 0. Medians include failures; unavailable metrics are omitted.

Failure: `wiki-table` omitted the expected substring `1991`; the agent reported that the General table lacked an initial release-year column. The harness marked it failed. No harness errors occurred.

## Judged OMW report

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit | cold | 2/6 (33%) | 47.311 | 7.500 | 50672.000 | 0.088 | — |

Errors: 0. Medians include failures; unavailable metrics are omitted.
All recorded attempts count; no CAPTCHA, blocked or impossible-task exclusions. Agent metrics exclude judging.

| Arm | Phase | CAPTCHA / blocked | Impossible | Missing / errored judge |
|---|---|---:|---:|---:|
| webjit | cold | 3/6 | 0/6 | 0/6 |

| Task | ID | Judged | Turns | DEOPTs |
|---|---|---|---:|---:|
| Justice Civil Division forms | `828c2d98616a9478d5864d847d5a1b28` | PASS | 10 | 3 |
| Justice Antitrust releases, 2022 | `4f903626f632586fe4728d6664947bab` | FAIL | 18 | 8 |
| Best Buy open-box Samsung 8K TVs | `271b36efd4346721b5542488ff997042` | FAIL | 9 | 3 |
| UM-Dearborn giving | `180ed2ec377ef3a4af9035a21522091a` | FAIL | 5 | 3 |
| Qatar baggage allowance | `005be9dd91c95669d6ddde9ae667125c` | FAIL | 3 | 1 |
| Bitcoin 5D chart | `1fc28d91d25ccd1c6ba268101326a654` | PASS | 6 | 3 |

Judged failure reasons:

- **Justice Antitrust releases, 2022:** No 2022 Antitrust Division press releases were found or shown. Every attempt to filter by 2022 hit an 'Access Denied' anti-bot block, and the /atr/press-releases page showed an 'I am not a robot' CAPTCHA.
- **Best Buy open-box Samsung 8K TVs:** The open-box constraint was never applied. The Samsung plus Open-Box filter combination returned 'No results found' (step 7). The open-box filtered search showed only 4K models (step 4). The agent fell back to an unfiltered Samsung 8K list and noted open-box price snippets on individual tiles, but never opened the 'Shop Open-Box' listings. No page browsing open-box 8K Samsung TVs was reached, and the evidence about open-box availability conflicts.
- **UM-Dearborn giving:** A Cloudflare bot-verification page blocked access to both umich.edu and giving.umich.edu. The agent never reached the site's content and never found the UM-Dearborn giving page. The final answer admits failure and relies only on unverified general knowledge.
- **Qatar baggage allowance:** The site returned Access Denied (an anti-bot or access block) for both the homepage and the baggage allowance page, so no economy baggage weight was observed on qatarairways.com. The answer's figures come from unverified prior knowledge, and step 2 ended in an execution error.

## Deopts and turns

| Suite | Exactly 2 turns (one do + answer) | DEOPTs | Runs with DEOPT | Largest DEOPT (characters) |
|---|---:|---:|---:|---:|
| Smoke | 10/30 (33.3%) | 68 | 18/30 (60.0%) | 1474 |
| OMW | 0/6 (0.0%) | 21 | 6/6 (100.0%) | 1265 |

DEOPTs count returned tool results containing `DEOPT at step`, excluding assistant discussion and prompt text. Reasons are classified from the failed-step error before the statement/context, so words in tree excerpts do not affect classification.

Smoke: Write contract missing/target changed (57), Missing ref (4), Regex miss (2), Wait without a condition (2), Write target unresolved (2), RuntimeError: action failed: evaluate: SyntaxError: Unexpected token ';' (1). URL-policy deopts: **0**.

OMW: Error landing (6), Wait without a condition (4), Write contract missing/target changed (4), Pending rendering (3), Wait timeout (2), Missing ref (1), Write target unresolved (1). URL-policy deopts: **0**.

## Remaining blocker

The inherited write-contract gate rejects first-visit browser writes in task mode: `before_write` treats any executor with a navigation policy as replay, then rejects an absent expected contract. This caused **57 smoke** and **4 OMW** deopts with “write contract missing or target changed.” The file and Python instrumentation were kept intact as requested. Cold smoke passes can include agent workarounds after those rejections; they do not establish that ordinary first-visit click/fill/select paths work. Removing URL-policy deopts did not demonstrate a turn-count improvement.

## Raw evidence

- [2026-11-06-oneshot-v2-smoke rows](../../bench/results/2026-11-06-oneshot-v2-smoke.jsonl) and [manifest/transcripts/judgments](../../bench/results/2026-11-06-oneshot-v2-smoke/manifest.json).
- [2026-11-06-oneshot-v2-omw rows](../../bench/results/2026-11-06-oneshot-v2-omw.jsonl) and [manifest/transcripts/judgments](../../bench/results/2026-11-06-oneshot-v2-omw/manifest.json).
