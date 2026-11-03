# Frozen pass-three SDK runtime rerun

Follow-up PR: https://git.harivan.sh/harivansh-afk/browser-dom-use/pulls/37

## Changes and acceptance

The runtime binds the frozen endpoint metadata to a Monty-compatible `site` namespace, without changing the atlas. This accepts pass-three `sdk_monty.py` artifacts, whose pagination generators are not executable in Monty. Semantic names, signatures, docstrings, and recorded parameter examples are preserved.

Behind BDU_BRIEF_SDK=1, up to 400 characters of recording-backed worked examples follow the signatures. Examples require endpoint answerable.p >= 0.9 and a matching successfully replayed candidate in answerability.json. These are recording evidence, not current-run proofs. Routing is unchanged.

Schema mismatches return the host-projected rows with `_schema_warning` on each row and a run-JSON sdk_warnings entry. Empty results stay empty. Host proof provenance is retained; claimed rows cannot replace the fetched response. Non-JSON/non-HTML bodies fail. Missing-argument errors show the signature and parameter examples. HTTP errors include status and the first 200 body characters. When the browser withholds a response, status and body are reported unavailable, together with the site's allowed observed origins; the runtime does not pretend to know the CORS/network cause.

Workspace tests: 262 passed, 10 intentionally ignored. Strict Clippy and fmt pass. All 12 frozen-atlas preludes compile. Three JavaScript unit tests cover HTTP error bodies, JSON/HTML parsing, invalid formats, and browser refusal. Rust tests cover warning rows/provenance, missing-argument repair, and bounded example thresholds. Credential-free flags-off Python/default-DSL browser smoke passes, with zero SDK or model calls. The measured release binary was built after these checks.

## Protocol

- The same 32 tasks, exact task definitions from bench/jit-runtime-tasks.json, two SDK repeats, claude-sonnet-5-5, 12 calls, 180-second task timeout. The eight compiler-answerable IDs are frozen in bench/jit-runtime-answerable.json.
- SDK flags: BDU_PROMPT=whole-py BDU_VERIFY=1 BDU_BRIEF_SDK=1 BDU_BRIEF_DATA=1 BDU_SDK=1 BDU_NO_REGISTRY=1. BDU_ATLAS_DIR points to bench/results/atlas-runtime.
- The 12 current local atlases were copied without regeneration into bench/results/atlas-runtime. The manifest fingerprints all 84 files, checked before every task and at the end. Other processes modifying the user's live atlas cannot change these inputs.
- Browser: private build-3 Chromium, port 19230, fresh /tmp/bdu-jit-runtime/profile at run start; Wayland wayland-1, XDG_RUNTIME_DIR=/run/user/1000. Same launch flags as the prior comparison. Profile reused across this SDK-only run.
- Controls are the original 64 UI rows and original A/B judgments, unchanged. This is a historical-control comparison, not newly interleaved controls; site state and temporal drift remain possible confounders.
- Judge: bench/judge.py through bench/jit_judge_stream.py, Opus 5.5 A and B. All incomplete runs/timeouts remain in denominators. No tuning or selective reruns during measurement.
- Calls/tokens are planner-only (cached input included); Decisions usage is excluded, while its latency is included in wall. The historical control timeout still makes control usage a lower bound.
- SDK attempts count authorized fetch attempts. Routing selected/referenced counts probability >0.6 selections and source-level call references, not proven correctness. Per-task SDK success means returned rows, separately from goal/verifier/judge success.

Measured runtime source: 7aef7f6 (later commits before measurement only added reporting/docs). Binary SHA256: 571743c02aadad3ab42700181303c4af26fa1af436c8327966f05749c394e218. Preserved binary: /tmp/bdu-jit-runtime/bdu-pass2-measured.

## Exact commands

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
BDU_ATLAS_DIR="$PWD/bench/results/atlas-runtime" cargo test -p bdu-program --test monty_compat -- --include-ignored
node --test crates/program/tests/sdk_fetch.test.cjs
cargo build --release -p bdu
/tmp/bdu-jit-runtime/launch.sh
uv run bench/jit_runtime_smoke.py
uv run bench/jit_runtime_pass2.py
uv run bench/jit_judge_stream.py bench/results/jit-runtime-pass2.jsonl --expected 64
uv run bench/jit_runtime_pass2_report.py
```

The runner loads OPENAI_API_KEY from the authorized key file without printing it. Hints/routing/verification remain off by default. The global bdu installation was not changed.

## Results

| Scope | Arm | n | Judge A | Judge B | Median wall s | Calls | Tokens | SDK attempts (runs) | Routing selected (referenced) |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 32 atlas tasks | bdu-ui | 64 | 29/64 | 42/64 | 34.09 | ≥398 | ≥6,279,695 | 0 (0) | 0 (0) |
| 32 atlas tasks | bdu-sdk | 64 | 26/64 | 29/64 | 27.46 | ≥410 | ≥7,100,747 | ≥43 (≥33) | ≥35 (≥29) |
| 8 compiler-answerable | bdu-ui | 16 | 6/16 | 11/16 | 34.32 | 103 | 1,968,799 | 0 (0) | 0 (0) |
| 8 compiler-answerable | bdu-sdk | 16 | 5/16 | 5/16 | 23.19 | ≥74 | ≥1,357,070 | ≥14 (≥13) | ≥13 (≥13) |

Failures:
bdu-ui records 64 errors {'TimeoutError': 1} incomplete 14 missing final metrics 1
deopts {'Unproven requirements': 56, 'verifier:': 72}
bdu-sdk records 64 errors {'ValueError': 1, 'TimeoutError': 1} incomplete 18 missing final metrics 2
deopts {'verifier:': 70, 'Unproven requirements': 52, 'Failed to fetch': 7}

Per-task outcomes (Judge B passes / repeats):

| Task | Compiler proof | UI B | SDK B | UI median s | SDK median s |
|---|---|---:|---:|---:|---:|
| Go to https://www.qatarairways.com/ and Find the weight of baggage allowance for economy class on Qatar Airways. | yes | 0/2 | 0/2 | 99.48 | 11.05 |
| Go to https://cookpad.com/ and Browse recipes for gluten-free chocolate chip cookies that can be made without nuts. | yes | 1/2 | 0/2 | 69.12 | 36.03 |
| Go to https://cookpad.com/ and Find a recipe that includes eggplant and mushrooms. |  | 1/2 | 2/2 | 14.56 | 20.23 |
| Go to https://umich.edu/ and Find the way to give a gift to UM-Dearborn. | yes | 2/2 | 2/2 | 46.52 | 57.86 |
| Go to https://www.google.com/finance/ and Find the 5-day price chart for Bitcoin. |  | 2/2 | 2/2 | 21.33 | 28.14 |
| Go to https://www.stubhub.com/ and Show theatre events for Las Vegas and select one. |  | 2/2 | 0/2 | 18.93 | 35.07 |
| Go to https://www.theweathernetwork.com/ and Check the current wind speed in Calgary, Alberta. | yes | 2/2 | 1/2 | 10.03 | 12.72 |
| Go to https://www.mayoclinic.org/ and What are the Symptoms and causes of fever? | yes | 1/2 | 0/2 | 17.49 | 24.23 |
| Go to https://www.recreation.gov/ and Open the most helpful 5-star reviews of Alpine Ridge. |  | 0/2 | 0/2 | 101.16 | 93.46 |
| Go to https://www.thumbtack.com/ and find electricians near 10203. | yes | 2/2 | 2/2 | 21.87 | 22.45 |
| Go to https://www.accuweather.com/ and Show daily weather for New York City. | yes | 2/2 | 0/2 | 32.17 | 8.40 |
| Go to https://www.healthgrades.com/ and Browse optometrists who offer telehealth services in Columbus, OH. | yes | 1/2 | 0/2 | 53.57 | 74.14 |
| Go to https://www.bestbuy.com/ and Browse 8K Samsung TVs that are open box. |  | 1/2 | 0/2 | 38.95 | 26.63 |
| Go to https://www.google.com/finance/ and Browse the first top news of Microsoft stock on Google Finance. |  | 0/2 | 0/2 | 56.73 | 58.51 |
| Go to https://www.mayoclinic.org/ and Show me Diagnoses & Treatment for Female infertility. |  | 2/2 | 1/2 | 36.79 | 33.79 |
| Go to https://www.accuweather.com/ and Show me the monthly weather forecast for Florida City. |  | 2/2 | 2/2 | 31.60 | 23.66 |
| Go to https://www.theweathernetwork.com/ and Look up the current temperature for zip code 10019. |  | 2/2 | 2/2 | 35.07 | 14.45 |
| Go to https://www.recreation.gov/ and Find the app for iOS. |  | 2/2 | 2/2 | 8.83 | 16.97 |
| Go to https://www.recreation.gov/ and Show me the rules and cancellation for Alley Spring. |  | 2/2 | 2/2 | 20.09 | 25.61 |
| Go to https://www.mayoclinic.org/ and Find Florida internship programs in the Mayo Clinic College of Medicine and Science. |  | 2/2 | 0/2 | 28.57 | 23.84 |
| Go to https://www.accuweather.com/ and Show me the wind flow map for Belo Horizonte. |  | 2/2 | 2/2 | 26.86 | 49.95 |
| Go to https://www.theweathernetwork.com/ and Find the weather for Vancouver, British Columbia for the next seven days. |  | 2/2 | 2/2 | 23.25 | 23.59 |
| Go to https://www.google.com/shopping?udm=28 and Look for reviews of a Nest Hello Video Doorbell and filter by 1-star ratings. |  | 0/2 | 0/2 | 66.56 | 86.52 |
| Go to https://www.recreation.gov/ and Find the next available date for Albion Basin. |  | 1/2 | 2/2 | 33.20 | 60.80 |
| Go to https://www.thumbtack.com/ and Find a house cleaning service in 10001 on a weekly basis. |  | 0/2 | 0/2 | 135.46 | 127.08 |
| Go to https://www.accuweather.com/ and See the monthly forecast for Atlanta, GA. |  | 2/2 | 2/2 | 40.31 | 31.77 |
| Go to https://www.google.com/shopping?udm=28 and Search for smart TVs with a screen size of 55 to 65 inches and filter the results to show only those that have an LED display. |  | 0/2 | 0/2 | 78.37 | 79.90 |
| Go to https://www.google.com/finance/ and Find the stock price for WWE over the last month. |  | 0/2 | 0/2 | 45.45 | 74.68 |
| Go to https://www.recreation.gov/ and Find the next available dates for Alley Creek Camp. |  | 2/2 | 0/2 | 23.54 | 57.85 |
| Go to https://www.accuweather.com/ and Check the hourly forecast for Boston. |  | 2/2 | 1/2 | 34.66 | 39.88 |
| Go to https://www.bestbuy.com/ and Add a $50 Uber gift card to the cart. |  | 1/2 | 1/2 | 65.01 | 74.76 |
| Go to https://www.theweathernetwork.com/ and Find the latest climate news. |  | 1/2 | 1/2 | 5.87 | 15.11 |

Each repeat (all 32 tasks):

| Repeat | Arm | n | Judge A | Judge B | Median wall s | Planner calls | Planner tokens |
|---:|---|---:|---:|---:|---:|---:|---:|
| 1 | bdu-ui | 32 | 12/32 | 21/32 | 34.41 | 213 | 3,165,800 |
| 1 | bdu-sdk | 32 | 11/32 | 15/32 | 37.06 | ≥201 | ≥3,592,996 |
| 2 | bdu-ui | 32 | 17/32 | 21/32 | 29.51 | ≥185 | ≥3,113,895 |
| 2 | bdu-sdk | 32 | 15/32 | 14/32 | 25.34 | 209 | 3,507,751 |

## Per-task SDK outcomes

Returned rows are separate from judged goal success.

| Task | Repeat 1 SDK calls | Repeat 2 SDK calls |
|---|---|---|
| Go to https://www.qatarairways.com/ and Find the weight of baggage allowance for economy class on Qatar Airways. | detail_allowance: returned 1 row | detail_allowance: returned 1 row |
| Go to https://cookpad.com/ and Browse recipes for gluten-free chocolate chip cookies that can be made without nuts. | search_titles: returned 1 row | search_titles: returned 1 row |
| Go to https://cookpad.com/ and Find a recipe that includes eggplant and mushrooms. | search_titles: returned 1 row | search_titles: returned 1 row |
| Go to https://umich.edu/ and Find the way to give a gift to UM-Dearborn. | detail_giving: failed: fetch_or_origin | detail_giving: failed: fetch_or_origin |
| Go to https://www.google.com/finance/ and Find the 5-day price chart for Bitcoin. | none (planner did not invoke SDK) | none (planner did not invoke SDK) |
| Go to https://www.stubhub.com/ and Show theatre events for Las Vegas and select one. | other_content: failed: http | other_content: returned 1 row |
| Go to https://www.theweathernetwork.com/ and Check the current wind speed in Calgary, Alberta. | none (navigation: redirect loop) | detail_current: returned 1 row; detail_observation_2: failed: fetch_or_origin |
| Go to https://www.mayoclinic.org/ and What are the Symptoms and causes of fever? | detail_symptoms_causes: returned 1 row | detail_symptoms_causes: returned 1 row |
| Go to https://www.recreation.gov/ and Open the most helpful 5-star reviews of Alpine Ridge. | search_public: returned 1 row with schema warning ×2 | search_public: returned 1 row with schema warning ×2 |
| Go to https://www.thumbtack.com/ and find electricians near 10203. | none (planner did not invoke SDK) | none (planner did not invoke SDK) |
| Go to https://www.accuweather.com/ and Show daily weather for New York City. | detail_weather_forecast: returned 1 row | detail_weather_forecast: returned 1 row |
| Go to https://www.healthgrades.com/ and Browse optometrists who offer telehealth services in Columbus, OH. | search_usearch_2: failed: arguments; search_usearch_2: failed: fetch_or_origin | search_usearch_2: failed: arguments; search_usearch_2: failed: fetch_or_origin |
| Go to https://www.bestbuy.com/ and Browse 8K Samsung TVs that are open box. | search_searchpage_jsp: returned 1 row | search_searchpage_jsp: returned 1 row |
| Go to https://www.google.com/finance/ and Browse the first top news of Microsoft stock on Google Finance. | none (planner did not invoke SDK) | none (planner did not invoke SDK) |
| Go to https://www.mayoclinic.org/ and Show me Diagnoses & Treatment for Female infertility. | search_results: returned 1 row | search_results: returned 1 row |
| Go to https://www.accuweather.com/ and Show me the monthly weather forecast for Florida City. | none (planner did not invoke SDK) | none (planner did not invoke SDK) |
| Go to https://www.theweathernetwork.com/ and Look up the current temperature for zip code 10019. | none (planner did not invoke SDK) | none (planner did not invoke SDK) |
| Go to https://www.recreation.gov/ and Find the app for iOS. | none (planner did not invoke SDK) | none (planner did not invoke SDK) |
| Go to https://www.recreation.gov/ and Show me the rules and cancellation for Alley Spring. | none (planner did not invoke SDK) | none (planner did not invoke SDK) |
| Go to https://www.mayoclinic.org/ and Find Florida internship programs in the Mayo Clinic College of Medicine and Science. | none (planner did not invoke SDK) | none (planner did not invoke SDK) |
| Go to https://www.accuweather.com/ and Show me the wind flow map for Belo Horizonte. | none (planner did not invoke SDK) | none (planner did not invoke SDK) |
| Go to https://www.theweathernetwork.com/ and Find the weather for Vancouver, British Columbia for the next seven days. | list_longterm: failed: fetch_or_origin | list_longterm: failed: fetch_or_origin |
| Go to https://www.google.com/shopping?udm=28 and Look for reviews of a Nest Hello Video Doorbell and filter by 1-star ratings. | none (planner did not invoke SDK) | none (planner did not invoke SDK) |
| Go to https://www.recreation.gov/ and Find the next available date for Albion Basin. | detail_campground: returned 1 row with schema warning | detail_campground: returned 1 row with schema warning |
| Go to https://www.thumbtack.com/ and Find a house cleaning service in 10001 on a weekly basis. | unknown (harness timeout) | none (planner did not invoke SDK) |
| Go to https://www.accuweather.com/ and See the monthly forecast for Atlanta, GA. | none (planner did not invoke SDK) | none (planner did not invoke SDK) |
| Go to https://www.google.com/shopping?udm=28 and Search for smart TVs with a screen size of 55 to 65 inches and filter the results to show only those that have an LED display. | none (planner did not invoke SDK) | none (planner did not invoke SDK) |
| Go to https://www.google.com/finance/ and Find the stock price for WWE over the last month. | none (planner did not invoke SDK) | none (planner did not invoke SDK) |
| Go to https://www.recreation.gov/ and Find the next available dates for Alley Creek Camp. | detail_campground: returned 1 row with schema warning ×7 | detail_campground: returned 1 row with schema warning ×2 |
| Go to https://www.accuweather.com/ and Check the hourly forecast for Boston. | none (planner did not invoke SDK) | none (planner did not invoke SDK) |
| Go to https://www.bestbuy.com/ and Add a $50 Uber gift card to the cart. | search_searchpage_jsp: returned 1 row | search_searchpage_jsp: returned 1 row |
| Go to https://www.theweathernetwork.com/ and Find the latest climate news. | list_content: returned 1 row | list_content: returned 1 row |

## Interpretation and failures

Across two repeats, SDK Judge A was 26/64 versus control 29/64; Judge B was 29/64 versus 42/64 (20.3 percentage points lower). Median wall was 27.46s versus 34.09s (19.4% lower). For the eight compiler-answerable tasks, SDK B was 5/16 versus 11/16; median wall was 23.19s versus 34.32s. These results do not support default promotion. Recorded planner usage is higher overall, but the usage totals on both sides are lower bounds and should not be treated as exact cost comparisons.

Observed SDK telemetry contains 45 started calls, 35 successful returns, 7 browser network/origin failures, 1 HTTP 403, and 2 missing-argument errors. Both missing-argument calls were followed by a call that reached fetch, confirming one-step argument repair; those fetches failed at the browser network/origin boundary. Fifteen calls returned rows with schema warnings, and none aborted because of schema validation. These counts are lower bounds because the timed-out run lost final telemetry.

One SDK run hit the 180-second harness timeout (Thumbtack weekly cleaning, repeat one). One Weather Network run failed during initial navigation with ERR_TOO_MANY_REDIRECTS, before a final JSON result was available. Both remain in the denominator; repeat two was retained normally. One historical control timeout also lacks final usage. The eight-task SDK usage lower-bound marker comes from the missing navigation-result telemetry. No final verifier result reported unavailable.

Three initial Judge B outputs were malformed/ungraded. Each was retried exactly once using bench/judge.py and the same saved run, with no task rerun or prompt changes. All three retries were graded. Original judgments are preserved in jit-runtime-pass2.judged.jsonl; retries, usage, and the explicit retry_only mask are in jit-runtime-pass2.rejudged.jsonl. The table substitutes only initially ungraded scores; valid A/B judgments are never replaced.

Returned SDK data was not sufficient for task success. Examples from the judged evidence include a Qatar baggage answer submitted as truncated raw JSON rather than complete allowances, Best Buy open-box constraints left unapplied, and recreation review ordering left incomplete. Some Judge B rejections also reflect the judge's bounded observations: Mayo causes and daily weather details were truncated out of visible evidence. Successful SDK return, verifier acceptance, and judged task success must remain distinct.

All 84 frozen atlas files matched their initial hashes after all 64 runs. Every run has the same measured binary and atlas-manifest hashes. The historical controls were not modified. The complete audit is jit-runtime-pass2-audit.json.

## Final integration acceptance

After measurement, added one defensive type guard: when an endpoint recorded as HTML returns valid JSON, skip HTML lifting and return projected rows with a schema warning. A dedicated unit test covers this case; no recorded SDK call exhibited it (the timed-out run lacks final telemetry). This guard is not in the frozen measured binary. The measured binary is preserved and its hash recorded above; the final binary hash is in jit-runtime-pass2-final-smoke.json. No atlas or binary changed during measurement.

Final cargo test --workspace: 263 passed, 10 intentionally ignored. Strict Clippy, fmt, and release build pass. The final credential-free flags-off browser smoke passed for both standalone Python from about:blank and default DSL, returning ready with zero model calls and SDK invocations. Main's intervening change was documentation only and was integrated. Flags remain off by default; the globally installed bdu was not changed.

Additional command:

```sh
uv run bench/jit_runtime_rejudge.py
```
