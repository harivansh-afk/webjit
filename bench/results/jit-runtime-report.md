# JIT runtime: product integration and paired Easy-split comparison

PR: https://git.harivan.sh/harivansh-afk/browser-dom-use/pulls/34

Python programs can use the local compiled `site` SDK. SDK hints and one-question Decisions routing are opt-in with `BDU_BRIEF_SDK=1`; schema checks, host-recorded SDK proofs, the shared guessed-URL policy, and Python return verification are integrated. The default DSL prompt and disabled-hint bytes remain unchanged. No feature flag was enabled by default.

## Monty compatibility and verification

Monty 1.4.0 executes dataclasses and annotations, but rejects exception inheritance and yield expressions. Thumbtack's schema also exceeded the Python-literal nesting limit. The new `--target monty` generator emits ordinary site methods returning lists of dicts, uses ValueError for schema deopts, and decodes metadata with json.loads. All 12 atlases were regenerated as `sdk.monty.py`, preserving `sdk.py`. Normal compilation now publishes both targets. Pagination generators are not exposed in the Monty target.

All 12 installed preludes compile in Monty. Workspace tests: 260 passed; 10 intentionally ignored. The installed-atlas compatibility acceptance was run separately. Strict Clippy and formatting pass. Compiler tests: 27 passed. Judge tests: 4 passed. Tests cover prelude loading, schema mismatch, forged SDK evidence, routing text/threshold, unknown-URL rejection, read/SDK-provided URL acceptance, current-run requirement proofs, and absence of an SDK on non-HTTP pages.

## Measurement protocol

- Exactly 32 tasks were selected by matching `bench/omw-easy.json` website hosts to installed atlases. The eight compiler-answerable tasks are the exact goals marked yes in the pre-measurement `jit/report.md`, frozen in `bench/jit-runtime-answerable.json`, not every task on those hosts.
- Two repeats per arm, with arm order alternating by task and reversed for repeat two. Every result, including incomplete runs and rejected answers, stays in the denominator. No task-specific runtime or prompt tuning was made during measurement.
- Both arms: `BDU_PROMPT=whole-py BDU_VERIFY=1 BDU_NO_REGISTRY=1`, planner `claude-sonnet-5-5`, 12 planner calls maximum, 180-second harness timeout.
- SDK arm: `BDU_BRIEF_SDK=1 BDU_BRIEF_DATA=1 BDU_SDK=1`. Control: both brief flags unset and `BDU_SDK=0`, explicitly disabling the otherwise automatic Python prelude.
- Only the private build-3 browser at port 19230 was used, with `/tmp/bdu-jit-runtime/profile`, Wayland display `wayland-1`, runtime directory `/run/user/1000`, and the flags from `/tmp/bdu-agent-b3/launch.sh`. The persistent profile was fresh at the start and reused across runs.
- Judging uses `bench/judge.py` through its existing streaming wrapper. A uses programs/answer; B also sees bounded host observations. Both are text judges using `claude-opus-5-5`, not the official visual WebJudge. The arm whitelist was extended so B receives the product-runtime observations.
- The measured runtime is `f8e9fdd`, SHA-256 `bfbe018179507fd13593d212d66f9ce6affdc2cc672e60688670463fa886942c`, preserved at `/tmp/bdu-jit-runtime/bdu-measured`. All runs used that binary. Initial atlas fingerprints are in `jit-runtime-atlas-manifest.json`; final fingerprints are in `jit-runtime-atlas-final-manifest.json`. See the late metadata mutation limitation below.
- A later narrowly scoped fix makes non-HTTP/no-host sessions such as `about:blank` skip SDK lookup, preserving standalone Python navigation. It is covered by the final tests. It does not change the HTTPS goal path exercised by these tasks; the benchmark was not switched to a different binary mid-run.

Wall time is the harness measurement, excluding its final tab cleanup. Calls and tokens count the planner only; tokens include cached input plus output. Decisions routing/verifier usage is not included in those token totals, while their elapsed time is included in wall time. SDK attempts count authorized SDK fetch attempts, including failed fetches. Routing selections count winners above p=0.6; parenthesized references count planner programs containing the selected function name, not independently proven execution or correct routing.

The three-repeat accuracy/speed gate for making SDK hints the default was not attempted. The flags remain off.

## Commands

```sh
uv run --project jit python -m jit.generate --target monty
cargo test -p bdu-program --test monty_compat -- --include-ignored
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
uv run --project jit python -m unittest discover -s jit/tests -v
uv run --project jit python -m unittest discover -s bench -p test_judge.py
cargo build --release -p bdu
/tmp/bdu-jit-runtime/launch.sh
uv run bench/jit_runtime.py
uv run bench/jit_judge_stream.py bench/results/jit-runtime.jsonl --expected 64
BDU_JIT_REPEATS=2 uv run bench/jit_runtime.py
uv run bench/jit_judge_stream.py bench/results/jit-runtime.jsonl --expected 128
uv run bench/jit_runtime_report.py
```

The benchmark runner reads OPENAI_API_KEY from the user-specified key file without printing it. Raw programs, observations, routing, verifier responses, per-call usage and failure reasons are retained in `jit-runtime.jsonl` and `jit-runtime.judged.jsonl`.

## Results

| Scope | Arm | n | Judge A | Judge B | Median wall s | Calls | Tokens | SDK attempts (runs) | Routing selected (referenced) |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 32 atlas tasks | bdu-ui | 64 | 29/64 | 42/64 | 34.09 | ≥398 | ≥6,279,695 | 0 (0) | 0 (0) |
| 32 atlas tasks | bdu-sdk | 64 | 28/64 | 34/64 | 29.69 | 399 | 6,373,833 | 40 (28) | 37 (30) |
| 8 compiler-answerable | bdu-ui | 16 | 6/16 | 11/16 | 34.32 | 103 | 1,968,799 | 0 (0) | 0 (0) |
| 8 compiler-answerable | bdu-sdk | 16 | 5/16 | 9/16 | 22.60 | 82 | 1,189,827 | 22 (14) | 16 (14) |

Failures:
bdu-ui records 64 errors {'TimeoutError': 1} incomplete 14 missing final metrics 1
deopts {'Unproven requirements': 56, 'verifier:': 72}
bdu-sdk records 64 errors {} incomplete 17 missing final metrics 0
deopts {'verifier:': 78, 'Failed to fetch': 8, 'Unproven requirements': 37, 'SDK schema mismatch': 4}

Per-task outcomes (Judge B passes / repeats):

| Task | Compiler proof | UI B | SDK B | UI median s | SDK median s |
|---|---|---:|---:|---:|---:|
| Go to https://www.qatarairways.com/ and Find the weight of baggage allowance for economy class on Qatar Airways. | yes | 0/2 | 2/2 | 99.48 | 16.37 |
| Go to https://cookpad.com/ and Browse recipes for gluten-free chocolate chip cookies that can be made without nuts. | yes | 1/2 | 0/2 | 69.12 | 7.04 |
| Go to https://cookpad.com/ and Find a recipe that includes eggplant and mushrooms. |  | 1/2 | 2/2 | 14.56 | 10.26 |
| Go to https://umich.edu/ and Find the way to give a gift to UM-Dearborn. | yes | 2/2 | 1/2 | 46.52 | 55.03 |
| Go to https://www.google.com/finance/ and Find the 5-day price chart for Bitcoin. |  | 2/2 | 1/2 | 21.33 | 29.28 |
| Go to https://www.stubhub.com/ and Show theatre events for Las Vegas and select one. |  | 2/2 | 1/2 | 18.93 | 16.41 |
| Go to https://www.theweathernetwork.com/ and Check the current wind speed in Calgary, Alberta. | yes | 2/2 | 2/2 | 10.03 | 15.45 |
| Go to https://www.mayoclinic.org/ and What are the Symptoms and causes of fever? | yes | 1/2 | 0/2 | 17.49 | 18.58 |
| Go to https://www.recreation.gov/ and Open the most helpful 5-star reviews of Alpine Ridge. |  | 0/2 | 0/2 | 101.16 | 66.62 |
| Go to https://www.thumbtack.com/ and find electricians near 10203. | yes | 2/2 | 2/2 | 21.87 | 25.62 |
| Go to https://www.accuweather.com/ and Show daily weather for New York City. | yes | 2/2 | 2/2 | 32.17 | 26.93 |
| Go to https://www.healthgrades.com/ and Browse optometrists who offer telehealth services in Columbus, OH. | yes | 1/2 | 0/2 | 53.57 | 55.77 |
| Go to https://www.bestbuy.com/ and Browse 8K Samsung TVs that are open box. |  | 1/2 | 0/2 | 38.95 | 41.53 |
| Go to https://www.google.com/finance/ and Browse the first top news of Microsoft stock on Google Finance. |  | 0/2 | 0/2 | 56.73 | 57.89 |
| Go to https://www.mayoclinic.org/ and Show me Diagnoses & Treatment for Female infertility. |  | 2/2 | 2/2 | 36.79 | 44.20 |
| Go to https://www.accuweather.com/ and Show me the monthly weather forecast for Florida City. |  | 2/2 | 2/2 | 31.60 | 24.62 |
| Go to https://www.theweathernetwork.com/ and Look up the current temperature for zip code 10019. |  | 2/2 | 2/2 | 35.07 | 24.97 |
| Go to https://www.recreation.gov/ and Find the app for iOS. |  | 2/2 | 2/2 | 8.83 | 5.96 |
| Go to https://www.recreation.gov/ and Show me the rules and cancellation for Alley Spring. |  | 2/2 | 2/2 | 20.09 | 33.93 |
| Go to https://www.mayoclinic.org/ and Find Florida internship programs in the Mayo Clinic College of Medicine and Science. |  | 2/2 | 2/2 | 28.57 | 29.47 |
| Go to https://www.accuweather.com/ and Show me the wind flow map for Belo Horizonte. |  | 2/2 | 0/2 | 26.86 | 65.10 |
| Go to https://www.theweathernetwork.com/ and Find the weather for Vancouver, British Columbia for the next seven days. |  | 2/2 | 1/2 | 23.25 | 24.07 |
| Go to https://www.google.com/shopping?udm=28 and Look for reviews of a Nest Hello Video Doorbell and filter by 1-star ratings. |  | 0/2 | 0/2 | 66.56 | 74.47 |
| Go to https://www.recreation.gov/ and Find the next available date for Albion Basin. |  | 1/2 | 2/2 | 33.20 | 26.43 |
| Go to https://www.thumbtack.com/ and Find a house cleaning service in 10001 on a weekly basis. |  | 0/2 | 0/2 | 135.46 | 65.22 |
| Go to https://www.accuweather.com/ and See the monthly forecast for Atlanta, GA. |  | 2/2 | 2/2 | 40.31 | 30.96 |
| Go to https://www.google.com/shopping?udm=28 and Search for smart TVs with a screen size of 55 to 65 inches and filter the results to show only those that have an LED display. |  | 0/2 | 0/2 | 78.37 | 38.46 |
| Go to https://www.google.com/finance/ and Find the stock price for WWE over the last month. |  | 0/2 | 0/2 | 45.45 | 60.21 |
| Go to https://www.recreation.gov/ and Find the next available dates for Alley Creek Camp. |  | 2/2 | 1/2 | 23.54 | 58.03 |
| Go to https://www.accuweather.com/ and Check the hourly forecast for Boston. |  | 2/2 | 1/2 | 34.66 | 8.68 |
| Go to https://www.bestbuy.com/ and Add a $50 Uber gift card to the cart. |  | 1/2 | 1/2 | 65.01 | 63.41 |
| Go to https://www.theweathernetwork.com/ and Find the latest climate news. |  | 1/2 | 1/2 | 5.87 | 23.61 |

Each repeat (all 32 tasks):

| Repeat | Arm | n | Judge A | Judge B | Median wall s | Planner calls | Planner tokens |
|---:|---|---:|---:|---:|---:|---:|---:|
| 1 | bdu-ui | 32 | 12/32 | 21/32 | 34.41 | 213 | 3,165,800 |
| 1 | bdu-sdk | 32 | 17/32 | 20/32 | 24.54 | 175 | 2,617,410 |
| 2 | bdu-ui | 32 | 17/32 | 21/32 | 29.51 | ≥185 | ≥3,113,895 |
| 2 | bdu-sdk | 32 | 11/32 | 14/32 | 31.15 | 224 | 3,756,423 |

## Interpretation and limitations

Across two repeats SDK Judge A was 28/64 versus UI 29/64, and Judge B was 34/64 versus UI 42/64 (12.5 percentage points lower). Median wall was 29.69s versus 34.09s (12.9% lower). The eight compiler-answerable tasks likewise lost accuracy: B 9/16 versus 11/16, despite lower wall time. This does not support enabling hints/routing by default.

One control run timed out at 180 seconds and lost final CLI usage. Its failure and wall time remain included; affected planner calls/tokens are lower bounds, marked ≥. There were no judge transport errors or unavailable final verifier results. SDK runs had eight Failed to fetch deopts and four schema mismatch deopts; missing required SDK arguments, unproven requirements, and return-verifier rejections also prevented completion. Browser fetch failures were not isolated to a specific CORS/network cause. Return-verifier acceptance did not ensure judge success: incomplete review sorting was among the false positives.

**Late atlas metadata mutation:** the final hash audit found all 12 endpoints.json files and 11 CPython sdk.py files rewritten at 20:21:57–20:22:00 UTC by another writer. Every sdk.monty.py hash remained unchanged. The repeat-two Best Buy SDK run (f2097f92a10d42a842c14179f422311e) overlapped this interval after starting at 20:21:28; the final Weather Network SDK run (f389398d2eeb29e5571e00439c57eb76) started afterward at 20:22:34 and loaded changed metadata. Its UI counterpart also started afterward, with SDK disabled. The runtime loads metadata once per run, so the Best Buy run is expected to have used its initial metadata, but per-run atlas fingerprints were not captured. The Weather Network run cannot be claimed to have fixed atlas inputs. All results are retained; no rerun was selected to improve the scores. This limits the comparison, which already shows no case for default promotion.

Routing references (30/37 selections overall; 14/16 for compiler-answerable runs) are source-level use indicators, not proof the selected function executed successfully. Authorized fetch attempts are separately reported. Decisions tokens are excluded from planner token totals.

The merge gate is green tests and preserved flags-off behavior, not improved feature-on benchmark accuracy. Hints, routing, data briefs and verification remain off by default; automatic SDK loading is limited to explicitly selected Python mode and can be disabled with BDU_SDK=0.

## Final integration acceptance

Integrated main at 34772ed, then reran cargo test --workspace (260 passed, 10 ignored), strict Clippy, fmt, and 22 benchmark unit tests. The final release build passed. `uv run bench/jit_runtime_smoke.py` cleared all feature flags and model credentials, navigated from about:blank with Python, read the page with default DSL, and returned ready in both cases with zero model calls and SDK invocations. The owned session was closed. The exact final binary hash and outputs are in `jit-runtime-final-smoke.json`. This is a local release build; the globally installed bdu was not updated.

Additional exact commands:

```sh
uv run --project jit python -m unittest discover -s bench -p 'test_jit*.py'
uv run bench/jit_runtime_smoke.py
git diff --check
```


### Compiler integration after measurement

Main subsequently merged compiler PR #36 (b7fbe8f), which introduced semantic function names and richer docstrings and rewrote the local atlases near the end of measurement. Integrated those changes with the tested Monty `site` namespace, host proof hooks, and JSON metadata loading. Compilation and automatic answerability replay now use the same `sdk.monty.py` convention; the replay adapter supports the host hooks without live network. Both targets and matching metadata were regenerated for the 12 measured hosts after measurement. The historical benchmark records were not rerun or rewritten.

After this integration, all 32 compiler tests, 22 benchmark tests, workspace tests, strict Clippy/fmt, and all 12 installed-prelude compatibility checks passed. Rust runtime code and the final release binary did not change in this compiler merge. The final flags-off browser smoke was repeated successfully. The original eight-task subset is frozen in `bench/jit-runtime-answerable.json`, and the report script reproduces the exact same results after the upstream report replacement.
