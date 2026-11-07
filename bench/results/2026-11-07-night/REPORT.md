# Night of 2026-11-07: measured state of main 68d8f417

All timings on Spark under heavy concurrent build load, stock Chromium headless, isolated XDG dirs, `target/release/webjit` at 68d8f417. Replays are five sequential `look URL --task` calls after one cold `do`.

## Replay head-to-head (same tasks as bench/results/ab-flows/REPORT.md)

| Task | agent-browser flow replay (main d44f6989) | webjit cold `do` | webjit replay median / p90 | webjit replays correct |
|---|---|---:|---:|---|
| Discourse: five newest topics | 0.48 s, 5/5 exact | 2.66 s | 0.34 / 0.44 s (http, no page load) | 5/5 exact |
| GitHub rust-lang/rust newest tags | 0.12 s raw 66 KB HTML fragment, no answer | 1.89 s | 1.14 / 1.22 s (browser) | 5/5 exact tag+date |
| Wikipedia Aardvark first paragraph | 0.13 s JSON-LD metadata, not the paragraph | 4.30 s | 4.17 / 4.34 s (browser, search+read) | 5/5 full paragraph; Platypus slot 4.77 s |

Earlier tonight (round 2, binary 92e3087f): Discourse replay 0/5 at 10.6 s; GitHub 5/5 at 10.8 s; Wikipedia 1/5.

## Real Claude Code, realistic prompts (bench/real-tasks.json, `--suite real`)

Ten tasks, cold and warm, binary 4cd02c21 (before replay-fidelity and fetch-budget): 9/10 pass both phases; the miss was a keyword-judge format mismatch (fixed in the task text). Warm visits replayed in 7/10; two warm runs re-derived after a replay because the saved program's answer was stale (GitHub tags replayed with empty names: fixed by replay-fidelity, which rewrites saved refs to structural selectors and deopts on target drift).

## Per host call (docs/READ-PERF.md, docs/SUBMIT-SETTLE.md, docs/DISCOURSE-SETTLE.md)

| Call | before | after |
|---|---:|---:|
| Wikipedia paragraph read | 794 ms | 27 ms |
| GitHub tags heading read | 202 ms | 10 ms |
| Wikipedia search submit settle | 10.5 s | 0.68 s (fixture), 1.7 s live |
| Discourse navigate | 10.4 s | 3.4 s |
| MDN flatMap look | 1.7 s | 0.97 s |

## WASM spike (docs/WASM-SPIKE.md, branch wasm-spike, unmerged)

Runtime registered once per session: 40 reads 1.42 s native vs 0.73 s in-page; one read 0.64 vs 0.57 s. 8 MB wasm, 2.8 MB gzipped. Recommendation: in-page read batching, native executor for writes. Implementation stalled on Codex quota; not merged.
