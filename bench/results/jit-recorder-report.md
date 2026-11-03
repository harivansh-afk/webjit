# Recorder acceptance — 2026-11-03

The merge gate failed: judge A fell from 50% to 46.7%, and judge B from 60% to 53.3%. [PR #30](https://git.harivan.sh/harivansh-afk/browser-dom-use/pulls/30) remains open. Ten header-redacted recordings are ready for the compiler.

Benchmarked runtime source: `eaca57d`; upstream integration `145d653` adds the opt-in verifier (disabled in this comparison) and compiler updates. Browser: owned build 3 at `http://127.0.0.1:19223`; native engine, registry disabled, Sonnet 5.5. Three repeats of each of the ten easy tasks. Judges: `bench/judge.py` (Opus 5.5).

Baseline: `easy83-owned-main-native-r2.judged.jsonl`, restricted to the same task IDs (two repeats each). Task fingerprints match. These are historical, unpaired runs on live sites; host load and site state vary. Raw load averages are retained in every row.

| Metric | Baseline (20 runs) | Recorder (30 runs) |
|---|---:|---:|
| Judge A | 10/20 (50%) | 14/30 (46.7%) |
| Judge B | 12/20 (60%) | 16/30 (53.3%) |
| Median wall | 19.26 s | 18.81 s |
| Median browser/executor time | 2100 ms | 5060 ms |
| Model calls/run | 5.15 | 4.87 |
| Input tokens/run | 62130 | 58790 |
| Output tokens/run | 1274 | 1202 |

Recorder persistence: median 4.65 ms, maximum 73.33 ms. The CDP body reply deadline is three seconds; final flushing is bounded to four seconds. This span measures flushing and file writing, not all asynchronous capture work.

## Per-task comparison

| Site | Baseline A/B (of 2) | Recorder A/B (of 3) |
|---|---:|---:|
| www.justice.gov | 2/2 | 3/3 |
| www.bbb.org | 0/0 | 0/0 |
| boardgamegeek.com | 0/0 | 0/0 |
| www.theweathernetwork.com | 2/2 | 2/3 |
| www.thumbtack.com | 1/2 | 2/2 |
| www.drugs.com | 2/2 | 3/3 |
| www.bestbuy.com | 1/1 | 2/3 |
| www.ups.com | 0/1 | 0/0 |
| www.apple.com | 0/0 | 0/0 |
| www.mayoclinic.org | 2/2 | 2/2 |

## Recordings

The first repeat of every task is copied to `recordings/jit-recorder/<host>.jsonl`; selection is independent of judge outcome. All 30 original recording paths are retained in the raw run results. Each file has one JIT-format request per LF-delimited JSON line. Cookie/authorization headers are redacted, JSON/HTML bodies are retained below 1 MiB, and unavailable/late/oversized bodies are explicitly truncated. Initial requests have null actions; later requests carry action index, kind, target and mark time. Failed/unanswered requests use status 0. Unicode separators are escaped without changing decoded content.

| Site | Requests | JSON responses | Retained JSON bodies | JSON endpoints |
|---|---:|---:|---:|---:|
| www.justice.gov | 159 | 2 | 2 | 2 |
| www.bbb.org | 116 | 4 | 4 | 3 |
| boardgamegeek.com | 27 | 0 | 0 | 0 |
| www.theweathernetwork.com | 499 | 112 | 110 | 57 |
| www.thumbtack.com | 305 | 73 | 67 | 17 |
| www.drugs.com | 704 | 139 | 122 | 22 |
| www.bestbuy.com | 860 | 156 | 146 | 40 |
| www.ups.com | 574 | 115 | 89 | 29 |
| www.apple.com | 129 | 10 | 10 | 7 |
| www.mayoclinic.org | 304 | 69 | 66 | 26 |

Endpoint counts deduplicate host/path and GraphQL operation name, ignoring query values. They include telemetry and configuration endpoints; classification belongs to the compiler. Exact endpoint lists and counts for all repeats are in `jit-recorder-easy10.summary.json`.

## Validation and reproduction

250 Rust tests passed after integration with upstream, with nine existing opt-in tests ignored. The always-run headless Chromium test covers click/XHR attribution, redaction, Python/DSL host calls, same-origin and method refusal, redirects, typed JS values, oversized responses and JSONL persistence. A mock CDP test proves unavailable bodies do not wait for the general 30-second command timeout. Strict Clippy and formatting pass.

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
CARGO_TARGET_DIR=target-final cargo build --release
mv target-final target/final
BDU_CDP=http://127.0.0.1:19223 BDU_SESSION=jit-recorder BDU_ENGINE=agent BDU_NO_REGISTRY=1 ANTHROPIC_MODEL=claude-sonnet-5-5 uv run bench/harness.py --tasks-file bench/omw-tasks.json --levels easy --arms bdu --bdu target/final/release/bdu --results bench/results/jit-recorder-easy10.jsonl
uv run bench/judge.py bench/results/jit-recorder-easy10.jsonl
target/final/release/bdu requests --session jit-recorder
```

A separate pre-budget run is retained under `jit-recorder-easy10-before-body-budget*`. Its partial judging is diagnostic only and is excluded from the acceptance comparison. The final run used one binary throughout.

The compiler can read the recordings. Loading generated SDKs into the executor is outside this recorder change; its adapter must respect `fetch` returning `{status, body}` and the explicit write opt-in.

## Failed tasks

- BBB: all three attempts were marked ineligible by captcha/block flags, including attempts where accreditation content was visibly rendered. Both historical baseline attempts were also ineligible.
- BoardGameGeek: all three failed to get usable game/rating/player-count evidence through the security challenge.
- Thumbtack: one attempt filled the form without submitting it or finding electricians.
- UPS: all three failed to obtain the medium-box price and compare other parcel services.
- Apple: all three exhausted the call budget without returning an answer.
- Mayo Clinic: one attempt read the wrong section and omitted fever causes.

The failed gate is retained as measured; no additional repeats were selected to improve the score. The raw judged rows contain the complete evidence and failure reasons.

Gate checks: judge A false; judge B false; median wall true.
