# Python default: real-Chrome decision

Baseline: `62ad4e5`. Agent: `claude-sonnet-5-5`; judge: `bench/judge.py`
(`claude-opus-5-5`, both verdicts retained). Endpoint: user's Chrome at
`http://127.0.0.1:19222`. Registry disabled. One repeat per task and arm,
Initial tasks alternate arm order; subsequent pending trials run in suite/arm
batches (DSL then Python), because other workers queue full suites. Existing
trials are retained and skipped on resume. Every harness invocation holds
`flock /tmp/bdu-chrome-19222.lock`, including tab cleanup.

Run: `uv run --no-project bench/python_default.py` after `cargo build --release`.
Raw records: `bench/results/python-default/{smoke,omw}-{whole,whole-py}.jsonl`.
The 18 medium/hard tasks exclude Costco `2c8ef01a92c71ba9ef2e59bb17eea2b3`
and Macy's gift card `199be0b54a436daee74247971fc684ee`, the two cart writes.
All remaining tasks, including blocked sites and failures, stay in denominators.
Smoke uses the checked-in substring judge; OMW reports both fail-closed judges.
Calls and tokens are totals (input includes cache reads/creation); wall is the
median harness wall including failures, excluding lock waits and cleanup.

Decision pending execution. Flip only if Python passes are no lower on each
suite and calls are no higher. Any API/prompt fixes and failed-task reruns will
be recorded separately from the initial comparison.

## Initial smoke comparison

| Arm | Pass | Reported calls | Reported tokens | Median wall s |
|---|---:|---:|---:|---:|
| whole | 26/30 | 42 | 199,798 | 5.12 |
| whole-py | 27/30 | 35 | 169,098 | 4.76 |

DSL failures: `checkboxes` (returned control dump instead of required format),
`pypi` (description instead of release date), `wiki-table` (table lookup and
regex failed, answer omitted 1991), `docs-dependencies` (wrong count/format).
Python failures: `pypi` (read Dec 6, 2024 but returned debug output rather than
YYYY-MM-DD), `books-category` (CDP discovery timed out before execution),
`wiki-table` (WebSocket connection timeout). The last two have no usage JSON;
their zero calls/tokens are unreported usage, not evidence of zero consumption.
No prompt/API defect is established by the PyPI output-format failure.

Binary SHA-256: `bf93137bf29112a82c35f6230a7b0a7d42c2779ed8d54e622b33e8a741827fbb`.
Compiled from baseline Rust sources (runner/docs commit `9ea4e98`).
Verification after push: `cargo fmt --all -- --check`, `git diff --check`,
`cargo test --workspace` (215 passed, 6 ignored),
`cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --release`.

OMW decision convention (set before the Python arm): report judge A, judge B,
and their intersection. Require Python to be no lower under **each** judge,
with no more calls. This avoids choosing the favorable judge after seeing the
results. `367d843c640637745e8fafa741cca13b` (Houston condo) produced the first
DSL disagreement: A passed, B failed.

## Initial medium/hard comparison

| Arm | Judge A | Judge B | Both | Reported calls | Reported tokens | Median wall s |
|---|---:|---:|---:|---:|---:|---:|
| whole | 1/18 | 0/18 | 0/18 | 81 | 1,483,739 | 28.49 |
| whole-py | pending | pending | pending | pending | pending | pending |

### DSL task verdicts

| Task | A/B | Cause (judge B or transport error) |
|---|---|---|
| `d730f4ff450da1bd60a836163736ef6a` | 0/0 | No product was identified and no most-helpful comment was shown. REI's bot check ('Press & Hold to confirm you are a human' / access denied) blocked the category and search pages. None of the price, rating, best-seller or review requirements was verified. |
| `5d542a7ec1fa142ba73cc87d970caf39` | 0/0 | ValueError: bdu returned non-JSON (exit 1): Error: action failed: CDP Accessibility.getFullAXTree did not answer within 30s |
| `0e42c3a73f2aece1f854e0ba55b7c8b0` | 0/0 | The history has no recorded observations confirming that the chosen station is in Manhattan or rated above 4.0. Nothing confirms that its reviews were actually sorted by lowest rating. The station details and sorted review list rest entirely on the agent's unsupported final cl... |
| `2c20d87a046fadcb6ff07ee877bfbf37` | 0/0 | There is no evidence that the navigation ran or that the Form 8843 PDF for tax year 2022 actually loaded. The history contains only commands and the agent's self-reported success, with no page state or result confirming the outcome. |
| `b922508886ded315c9835457a6eb43ea` | 0/0 | The agent only reached the unfiltered Faculty Positions page (20,027 jobs). It never applied the tenured/tenure-track filter, the Computer Sciences & Technology filter, or the California location filter. The jobs shown are mostly outside California and outside computer science. |
| `b320c68bffc1f3c7f2a8dc9d5478fb27` | 0/0 | No step captured any page content: the search results were never shown, and the Guides and wiki steps returned only placeholders. The walkthrough URL in the final answer was never navigated to or verified. The listed guide sections are unsupported by any observation, so findin... |
| `207e933d1bba815bcb58664b5d82c085` | 0/0 | Nothing in the history shows that the Parking, Fitness Center and Elevator filters were actually applied. The agent abandoned the filter dialog without confirming it and switched to a URL it built itself with no proof that it applies those filters. The reported count (294) and... |
| `636b07af4dd97c1793733db1fd1b90b8` | 0/0 | Incomplete run, execution error, empty final answer, or no browser actions |
| `fb7b4f784cfde003e2548fdf4e8d6b4f` | 0/0 | There is no observed evidence that the agent opened a page giving an overview of submitting releases on Discogs. The success claims are pre-written return strings, not confirmed observations. The repeated click attempts and the final answer, which only echoes a menu item label... |
| `c801d1c951f59297f526bab84fa86c6e` | 0/0 | The agent only read the 2023 Steam Awards page and never identified the VR Game of the Year winner, since the captured text shows 'WINNER' with no game name. It never opened the game's reviews or applied the negative, most-recent and over-100-hours playtime filters. The final ... |
| `1ab384fb3a791edfb410213cc6b82151` | 0/0 | The agent never showed a nucleus with 6 protons and 4 neutrons, never triggered a proton emission, and never showed a decay result in the simulation. Its final answer admits failure and reports an empty readable state. The B-9 product it mentions comes from outside knowledge, ... |
| `367d843c640637745e8fafa741cca13b` | 1/0 | The move-in date requirement (December 1, 2026) was never specified in the search or confirmed on the listing. The listing shows 'Available Now' alongside an outdated 'Move In Ready 10/1/2026' note, so December 1 availability is ambiguous. Rent, condo type, location, and size ... |
| `824eb7bb0ef1ce40bfd49c12182d9428` | 0/0 | The agent returned a raw page dump instead of identifying a specific product. It never applied filters for plus size, one-piece, black color, or a 5-star rating, and never sorted by price. Only page 1 of 23 was viewed, and no product's attributes were checked on a product page. |
| `fcf4952d2a1d80ea505c555c3c3b54e7` | 0/0 | The final answer is a set of debug result counts, not a specific vehicle with price, mileage and engine details. There is no evidence the 8-cylinder filter was applied, since identical counts across three different parameter names suggest they were ignored. No observed listing... |
| `c39d6c245f8243993e707d54d2f4acec` | 0/0 | The agent reached Ahri's champion page but never browsed to the final skin. The returned skins section shows only the default 'AHRI' skin and the carousel arrows. No action advanced the carousel or selected the last skin, and no final skin name appears. |
| `f707d765bca668830745d20807d7bee6` | 0/0 | The final results show 105 rabbits of mixed breeds, ages and genders, and none is an English Spot. The breed, age and gender filters were never confirmed as applied. The agent returned an unfiltered Chicago rabbit list instead of young female English Spot rabbits. |
| `1223b07536a87e0170ff87cbbebd1d3c` | 0/0 | The agent only opened the multiplication quiz page and read its text. It never chose the 11-12 facts, set 10 questions or unlimited time, started the quiz, or answered any questions. There is no evidence of a finished quiz or a 10/10 score. |
| `442a450e696a96085257db6297891a4d` | 0/0 | The agent never opened or used a 401(k) calculator and entered none of the required inputs. The final answer is navigation menu text rather than a retirement balance. The task was not completed. |

DBLP has no usage JSON after an AX-tree transport timeout. Judge failures and
blocked sites remain failures; these are text-only, fail-closed judges, not
official visual WebJudge or a leaderboard score.

## Transport-only smoke retry

Only `books-category` and `wiki-table` were retried once, without source/prompt
changes, to replace missing usage with complete diagnostic records. Originals
remain in the initial table. Command (under the same environment as the driver):

```sh
BDU_PROMPT=whole-py flock /tmp/bdu-chrome-19222.lock uv run --script bench/harness.py --arms bdu --repeats 1 --tasks books-category,wiki-table --results bench/results/python-default/smoke-transport-retry-whole-py.jsonl
```

`books-category` passed in one call (2.80 s). `wiki-table` completed in one call
(4.29 s) but omitted 1991: it returned the general-comparison table's Python row,
which lists purpose but no release year, without looking up the missing year.
No API error/deopt occurred. This is an incomplete answer, not a demonstrated
Python API defect. PyPI's model-output failure was not retried.

Replacing only the two transport-failed rows yields Python **28/30, 37 calls,
178,584 tokens, 4.63 s median wall** versus DSL **26/30, 42 calls**. This is a
retry-assisted diagnostic result, distinct from the untouched initial trial.

Python medium/hard: **68 reported calls, 838,933 tokens, 16.93 s median wall**.
DBLP is the only row without usage JSON. Even assigning its entire configured
12-call maximum to Python yields **at most 80 calls**, below DSL's **81 reported
calls**; thus the call non-regression is robust to this missing usage. Tokens
remain reported totals, without an inferred upper bound.
