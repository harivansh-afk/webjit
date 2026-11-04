# Warm-first live measurement

One repeat per arm, as requested. Sonnet 5.5; unchanged bench/judge.py; build-3 browser isolated to port 19232. The full-split off/on arms retain one scratch profile and run serially, off then on; browser cache and task-order effects are not controlled. Final answerability is rerun on a fresh scratch profile after the SDK JSON-header correction. Registry replay is disabled in both full-split arms. The planner uses the default whole DSL prompt.

Live answerability coverage at p >= 0.90: **5/38 (13.2%) before → 6/38 (15.8%) after**. Accepted Judge B: **5/5 before → 6/6 after**. All-task median wall: 7.80s → 7.06s; accepted-only median: 12.80s → 10.94s.

Completed accepted answers after fixes: 6/38, Judge B 6/6. Threshold-clearing runs without a completed answer: 0; these remain in the threshold subset and count as incomplete in the offline judge.

| Arm | n | Judge A | Judge B | Median wall s | Mean calls | Mean tokens |
|---|---:|---:|---:|---:|---:|---:|
| Warm-first off | 83 | 37/83 | 37/83 | 37.17 | 6.60 | 96,866 |
| Warm-first on | 83 | 40/83 | 46/83 | 23.14 | 6.14 | 82,389 |

| Arm | n | Judge A | Judge B | Median wall s | Mean calls | Mean tokens |
|---|---:|---:|---:|---:|---:|---:|
| Warm accepted | 3 | 2/3 | 3/3 | 13.33 | 1.00 | 11,200 |
| Off, same tasks | 3 | 2/3 | 2/3 | 20.02 | 6.33 | 73,239 |

| Arm | n | Judge A | Judge B | Median wall s | Mean calls | Mean tokens |
|---|---:|---:|---:|---:|---:|---:|
| Off, no warm attempt | 55 | 20/55 | 23/55 | 42.30 | 7.11 | 104,705 |
| On, no warm attempt | 55 | 21/55 | 26/55 | 28.52 | 6.69 | 92,427 |

Calls and tokens in these tables are planner/phrasing usage; Decisions API requests and usage are separate below. Timeouts can prevent a child from returning usage, so these counters are lower bounds for interrupted requests. Warm attempts include the bounded candidate/decision/phrasing subprocess; accepted runs use one phrasing call and zero planner calls. The candidate subprocess is capped at 12 seconds; accepted rows receive one separate phrasing call capped at 30 seconds. warm_ms includes both phases, with warm_candidate_ms and warm_phrase_ms recorded separately.

Warm attempted: 28/83; accepted: 3/83. Flag-off rows all report false/false/zero for warm_attempted/warm_accepted/warm_ms.

The flag-off control uses the pre-header-correction binary. Subsequent runtime changes restore Content-Type: application/json for serialized SDK bodies and separate candidate/phrasing budgets inside the opt-in path; all 83 control traces show zero SDK invocations and zero warm attempts, so neither changed path was executed in the control. The corrected candidate is compared with both main and this control binary using the token-free local regression fixture (normalizing only DOM reference IDs). Each arm retains its binary hash.

## Failures and limits

- answer: run errors {'No eligible SDK candidates': 5, 'navigation: RuntimeError: DEOPT at step 1: line 1: Traceback (most recent call last):': 1, 'ValueError: Phrasing response incomplete: max_tokens': 1}; judge statuses {'incomplete': 32, 'graded': 43, 'ungraded': 1}; SDK outcomes {'fetch_or_origin': 36, 'success': 152, 'http': 2}; Decisions requests 100, usage {"input_tokens": 1636845, "output_tokens": 0}.
- off: run errors {}; judge statuses {'incomplete': 30, 'graded': 134, 'ungraded': 2}; SDK outcomes {}; Decisions requests 0, usage {"input_tokens": 0, "output_tokens": 0}.
- on: run errors {}; judge statuses {'graded': 142, 'incomplete': 24}; SDK outcomes {'success': 17}; Decisions requests 84, usage {"input_tokens": 1476583, "output_tokens": 0}.

The answer arm has five tasks without eligible SDK candidates, one Weather Network redirect loop, and one AccuWeather phrasing max_tokens failure (p=0.87, below acceptance). ESPN and Allrecipes now complete and pass Judge B. Two remaining HTTP errors are StubHub 403s. The 36 fetch_or_origin events are generic fetch failures, versus 28 before; neither count identifies explicit origin-policy refusals, so this experiment does not show those errors were eliminated. Browser CORS and upstream restrictions remain in force.

Judge JSON parsing failed on one nonaccepted answer-arm row and two flag-off rows; they are counted as false, never dropped or retried. All accepted answer-arm and warm-first judgments completed.

All 18 installed atlases already contained observed_origins; their hashes remained fixed. No regeneration or relabeling was required. The runtime also supports endpoint origins and a top-level origins list.

Warm fallback: 25 tasks; median attempted-phase overhead 3.42s.
Warm outcomes: {"candidate not accepted (p=0.7): []": 1, "candidate not accepted (p=0.07): []": 1, "candidate not accepted (p=0.0): []": 17, "candidate not accepted (p=0.04): []": 2, "candidate not accepted (p=0.08): []": 1, "candidate not accepted (p=0.77): []": 1, "candidate not accepted (p=0.28): []": 1, "candidate not accepted (p=0.02): []": 1}

The before comparison is historical, not interleaved. Single repeats do not establish statistical equivalence or a default-rollout win. Page CORS, HTTP errors, missing endpoint coverage, and task constraints still apply. Early preliminary answer runs were discarded for a redirect-test defect and a build/link overlap. The first complete answer run also exposed a JSON Content-Type compatibility issue; final coverage uses the full corrected rerun. A preliminary warm trial was also discarded when it exposed a combined candidate/phrasing deadline; the final warm trial uses separate budgets. No task was selectively retried.

## Rollout and merge gate

Keep warm-first off by default. Only three of 83 tasks accepted the fast path in this repeat. They all passed Judge B and used one phrasing call, but rejected attempts add latency. The aggregate on/off improvement also appears on tasks that never attempted warm-first; this serial single-repeat experiment cannot attribute the whole gain to the feature.

Tests and the default-off setting pass. Token-free fixtures produce identical planner requests and answers against main and the measured control with the flag unset or zero, normalizing only DOM reference IDs. Live flag-off non-regression is not established: its Judge B is 37/83 and median wall is 37.17s versus historical main repeats at 40/83 and 26.36s, then 42/83 and 30.06s. These controls are not contemporaneous, so this neither proves a code regression nor satisfies an empirical no-regression gate. Leave the PR unmerged under the requested condition.

## Reproduction

```sh
sh bench/results/warm-first/launch.sh > /tmp/bdu-warm-first/browser.log 2>&1
uv run --no-project python bench/warm_first_measure.py --phase off
uv run --no-project python bench/warm_first_measure.py --phase on
# Restart the owned scratch browser with a fresh profile before answerability.
uv run --no-project python bench/warm_first_measure.py --phase answer
uv run --no-project python bench/warm_first_report.py
cargo test --workspace --lib
export BDU_TEST_CHROME=/nix/store/xbxz077kh6zk5hkxi0qalnba3b2bv8zv-chromium-149.0.7827.114/bin/chromium
cargo test -p bdu --bin bdu
uv run --project jit python -m unittest discover -s jit/tests -q
uv run --no-project --with anthropic --with selectolax python -m unittest discover -s bench -p 'test_harness.py'
node --test crates/program/tests/sdk_fetch.test.cjs
BDU_BASELINE_BIN=/home/rathi/Documents/Git/browser-dom-use/target/release/bdu BDU_CANDIDATE_BIN=$PWD/target/release/bdu uv run --no-project python bench/test_warm_off.py
BDU_BASELINE_BIN=/tmp/bdu-warm-first/control-bdu BDU_CANDIDATE_BIN=$PWD/target/release/bdu uv run --no-project python bench/test_warm_off.py
git diff --check
```

Validation: 88 workspace library tests, 22 CLI tests (one pre-existing explicit-navigation fixture ignored), 40 JIT tests, 34 harness tests, three JavaScript tests, and both local flag-off equivalence fixtures passed. The CLI suite includes the owned headless browser fixture for allowed redirects, no network transmission to denied redirects, newly observed page origins, and SDK JSON POST compatibility. Release build passed.

The measurement driver records the exact answer and full-split harness commands, supplies the OpenAI key from the requested file without printing it, and runs the unchanged judge stream after each row. answer-manifest.json freezes atlas and answer binary hashes; full-split rows retain binary hashes and prompt provenance.
