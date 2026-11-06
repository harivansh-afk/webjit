Fixed false readiness waits caused by permanent CSS placeholders and pixel-resource traffic. On the eight requested hard tasks, the judged serial verification changed median wall from **45.438 s to 41.325 s (9.1% lower)**, median turns from **7.5 to 6.0**, and pass count from **4/8 to 5/8**. The 30% wall / nondecreasing-pass target is **not met**. All attempts, including failures and impossible tasks, remain in the denominator.

| Cohort | Pass | Median wall (s) | Median turns |
|---|---:|---:|---:|
| omw-real-v1, selected eight | 4/8 | 45.438 | 7.5 |
| hardspeed-v1, same eight | 5/8 | 41.325 | 6.0 |

The selection includes Qatar Airways, StubHub, Shein, AccuWeather, NBA and Merriam-Webster, plus previously passing UMich and Mayo Clinic. Every ID comes from the saved 35-task omw-real-v1 cohort.

| Task | ID | Original wall / turns / verdict | Verification wall / turns / verdict |
|---|---|---:|---:|
| Qatar Airways | `005be9dd91c95669d6ddde9ae667125c` | 84.410 / 13 / FAIL | 25.770 / 4 / PASS |
| StubHub | `20a460a8fe1971b84411c5b1e6ac4186` | 48.081 / 8 / FAIL | 94.433 / 12 / PASS |
| Shein | `3dca7cbe7d086619d837ff9f5312cebc` | 63.658 / 9 / FAIL | 89.525 / 11 / FAIL |
| AccuWeather | `26810ed9c123a62992e3eed31db3c5ee` | 42.794 / 5 / PASS | 20.097 / 3 / PASS |
| NBA | `627f7a18d85f29a687234f1ade4585c2` | 11.681 / 3 / PASS | 22.888 / 3 / PASS |
| Merriam-Webster | `96afb3c51146b0c2a9c55f039a5ea6d6` | 164.655 / 16 / FAIL | 98.424 / 13 / FAIL |
| UMich | `180ed2ec377ef3a4af9035a21522091a` | 29.652 / 7 / PASS | 56.879 / 8 / FAIL |
| Mayo Clinic | `23204728192da9f73197a613d9681c18` | 22.609 / 3 / PASS | 15.294 / 2 / PASS |

The requested 30% wall target was missed. The serial verification API/tool split explains the limit of this sample: UMich consumed 46.039 s of model API time, including a missing `re` import and an invalid `wait(timeout=5)` repair. Its browser tools consumed 9.453 s. The median reported model API time across all eight runs was 32.563 s; even zero tool time would exceed the 31.806 s target. No task was rerun to replace a slow or failed observation.

| Verification task | Model API s | Tool envelope s |
|---|---:|---:|
| Qatar Airways | 19.087 | 5.557 |
| StubHub | 51.272 | 42.131 |
| Shein | 66.180 | 22.184 |
| AccuWeather | 9.762 | 8.463 |
| NBA | 13.427 | 7.451 |
| Merriam-Webster | 49.221 | 48.152 |
| UMich | 46.039 | 9.453 |
| Mayo Clinic | 8.950 | 5.270 |

Separate before/after profiling runs use the same eight IDs in the same order, one worker, cold task data and a fresh persistent per-arm Chrome profile per label. These are separate samples from the judged hardspeed-v1 verification. Model time below is the streamed arrival interval outside tools; its first interval includes Claude/MCP startup and scheduling. Claude's own aggregate API timer is also retained as `model_api_seconds`. Tool time runs from each tool-use event to its matching result. Native spans are exclusive wall time: nested readiness/lift work is subtracted from program time. Process-lifetime spans and detached helper processes are excluded. Per-turn intervals, per-call category splits, raw native spans, transcript event indexes, full transcripts and binary hashes are retained beside `hardspeed-before.jsonl` and `hardspeed-after.jsonl`.

| Task | Sample | Wall s | Model s | Tool s | Top three exclusive tool categories (s) |
|---|---|---:|---:|---:|---|
| Qatar Airways | before | 75.72 | 41.07 | 33.84 | settle+readiness 17.629; program execution 10.925; navigate 2.426 |
| Qatar Airways | after | 52.63 | 28.83 | 22.97 | settle+readiness 18.771; navigate 3.176; lift 0.496 |
| StubHub | before | 37.32 | 23.05 | 13.45 | settle+readiness 6.932; program execution 5.207; lift 0.653 |
| StubHub | after | 47.95 | 24.87 | 22.16 | settle+readiness 11.589; program execution 6.902; lift 2.481 |
| Shein | before | 87.99 | 50.14 | 37.06 | settle+readiness 28.852; program execution 3.053; lift 2.517 |
| Shein | after | 35.46 | 21.15 | 13.48 | settle+readiness 7.108; screenshot 2.380; lift 1.311 |
| AccuWeather | before | 116.25 | 22.55 | 92.61 | settle+readiness 89.667; program execution 1.156; navigate 0.747 |
| AccuWeather | after | 17.57 | 10.07 | 6.72 | settle+readiness 5.456; navigate 0.735; lift 0.235 |
| NBA | before | 13.22 | 6.05 | 6.28 | settle+readiness 4.506; lift 0.794; navigate 0.503 |
| NBA | after | 17.18 | 10.24 | 6.15 | settle+readiness 4.325; lift 1.066; navigate 0.378 |
| Merriam-Webster | before | 107.28 | 47.40 | 58.96 | settle+readiness 54.784; lift 2.042; program execution 0.701 |
| Merriam-Webster | after | 60.61 | 27.64 | 32.11 | settle+readiness 24.758; lift 5.997; program execution 0.590 |
| UMich | before | 47.48 | 36.86 | 9.76 | settle+readiness 7.041; navigate 1.971; lift 0.415 |
| UMich | after | 27.22 | 20.02 | 6.30 | settle+readiness 3.701; navigate 1.199; program execution 0.729 |
| Mayo Clinic | before | 19.70 | 13.35 | 5.55 | settle+readiness 5.002; lift 0.176; navigate 0.172 |
| Mayo Clinic | after | 36.98 | 20.14 | 15.96 | settle+readiness 14.957; lift 0.358; navigate 0.225 |

| Exclusive native category, summed over eight tasks | Before s | After s |
|---|---:|---:|
| navigate | 8.582 | 7.236 |
| settle+readiness | 214.413 | 90.665 |
| lift | 9.566 | 12.419 |
| program execution | 21.161 | 9.598 |
| evidence+grounding | 0.128 | 0.216 |
| trailer composition | 0.970 | 0.906 |
| screenshot | 0.000 | 2.380 |
| other | 2.099 | 1.717 |

Profile median wall: 61.597 → 36.221 s; median tool time: 23.645 → 14.724 s. The readiness total fell 57.7%. Valid saved judgments for these separate profiles are 6/8 before and 7/8 after, with zero missing judges. Native-span coverage is 99.77% of tool-envelope time before and 99.42% after. Tool-envelope minus attributed-native time is MCP/client transport overhead; `other` covers connection and result persistence outside the named spans. Generation, network, site content and model-selected routes vary between runs, so the individual span changes do not establish a controlled causal estimate for every task.

The live diagnostic found AccuWeather's `header-placeholder` blocking readiness with no in-page fetch pending and over 23 seconds of DOM quiet. Merriam-Webster's permanent `header-placeholder` and Shein's decorative placeholder images/icons produced the same false busy signal. The old detector waited its entire five-second budget, and read/guard retries paid that budget repeatedly. `readiness-before.json` retains representative renderer observations.

The fix removes the generic `placeholder` class substring from loading detection. Literal loading/redirect text, explicit ARIA busy/progress indicators, skeletons, spinners, hydration checks and positive-result headers paired with empty collections still block reads. Expensive loading scans now run after the 50 ms quiet window, rather than on each mutation callback. CDP image/media/font traffic no longer blocks text readiness or restarts its quiet window; document, stylesheet, script, fetch and XHR requests retain their fences. Input still checks geometry stability. Grounding and trailer formatting together consumed less than two seconds across either eight-task profile; the changes therefore focus on readiness.

The binary writes opt-in spans to `WEBJIT_PROFILE_JSON` as each span completes, including MCP look/do envelopes, navigation, renderer/network readiness, lift, program execution, grounding, brief/data/source composition and result trailer formatting. The profiler freezes the binary, uses measure.py's real headed-arm launcher and exact run_one, supplies the real-arm guidance, and retains event timestamps without duplicating transcript bodies.

Regressions are retained: StubHub and Mayo Clinic were slower in the fixed profile. Mayo's read hit its readiness budget and deoptimized before the agent repaired with another observation. Remaining loading uncertainty still fails closed. The baseline profile used no screenshot tool; the fixed Shein sample used one, taking 2.38 s in its native span. Image-related inference time cannot be isolated from the subsequent model interval. Screenshot attachment time does not explain the slow baseline.

Validation:

```text
cargo build --release                                      PASS
cargo test --workspace --release                           PASS: 290 passed, 0 failed, 85 ignored
cargo clippy --workspace --all-targets -- -D warnings        PASS
cargo fmt --all                                            PASS
cargo fmt --all -- --check                                 PASS
cargo test --release --test conformance -- --ignored --test-threads=2 --skip hardspeed_
                                                          PASS: 55/55
cargo test --release --test conformance hardspeed_ -- --ignored --test-threads=1
                                                          PASS: 1/1 new placeholder regression
uv run --script bench/test_measure.py                      PASS: 13 tests
uv run --script bench/test_profile.py                      PASS: 3 tests
git diff --check                                           PASS
```

The 85 ignored cases are not covered by the hermetic workspace command. The explicit live commands above cover the 55 original conformance cases and the new placeholder regression. All conformance browsers use isolated XDG directories and stock headless Chromium; benchmark agents use private headed stock Chromium on Xvfb. Port 19222 is refused. The full omw-real-v2 matrix was running concurrently with parallelism three; this task used parallelism one. These single-attempt results establish this selected cohort only.

The workspace test build regenerated the release executable after the profile binary was frozen. Profile and verification binary hashes are recorded separately; both contain the same readiness changes. All three runs used byte-identical browser guidance. Commands (all from this worktree, with Xvfb on PATH):

```sh
export PATH=/nix/store/axv9b538bhvs2mi14i3k0b1g6xcci6js-xvfb-21.1.22/bin:$PATH
ids=005be9dd91c95669d6ddde9ae667125c,20a460a8fe1971b84411c5b1e6ac4186,3dca7cbe7d086619d837ff9f5312cebc,26810ed9c123a62992e3eed31db3c5ee,627f7a18d85f29a687234f1ade4585c2,96afb3c51146b0c2a9c55f039a5ea6d6,180ed2ec377ef3a4af9035a21522091a,23204728192da9f73197a613d9681c18
uv run --script bench/profile.py "$ids" --suite omw-easy --arm webjit-real --phase cold --label hardspeed-before
uv run --script bench/profile.py "$ids" --suite omw-easy --arm webjit-real --phase cold --label hardspeed-after
uv run --script bench/measure.py run --suite omw-easy --tasks "$ids" --arms webjit-real --phase cold --label hardspeed-v1 --parallel 1
uv run --script bench/measure.py report bench/results/2026-11-06-hardspeed-v1.jsonl
```

Cleanup: `cleanup.json` records zero remaining browser/display/runtime processes associated with this worktree and zero cleanup warnings. The concurrently running omw-real-v2 run and daily browser were left alone.
