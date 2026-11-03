# Live SDK answerability arm

One fixed repeat per task; zero planner calls and at most one Sonnet 5.5 phrasing call. Up to eight candidate sequences, a 40-second total deadline. Decisions predicates grade actual live rows and a choice selects among the top three plus abstention. Threshold: p >= 0.90. Historical UI controls are unchanged; this is not an interleaved comparison.

| Scope | n | Judge A | Judge B | Median wall s | Accepted | Accepted passing B |
|---|---:|---:|---:|---:|---:|---:|
| Live / 32 Easy | 32 | 1/32 | 4/32 | 7.80 | 3 | 3 |
| UI / same 32, both repeats | 64 | 35/64 | 36/64 | 21.93 | — | — |
| UI / same 32, repeat 1 | 32 | 19/32 | 18/32 | 23.43 | — | — |
| Live / six arbitrary | 6 | 0/6 | 3/6 | 7.61 | 2 | 2 |
| Live / all 38 | 38 | 1/38 | 7/38 | 7.80 | 5 | 5 |

| Task | Best candidate | p | A | B | Wall s | UI B | UI median s |
|---|---|---:|---|---|---:|---:|---:|
| Go to https://www.qatarairways.com/ and Find the weight of baggage allowance for economy class on Qatar Airways. | detail_allowance | 1.000 | no (graded) | yes | 17.90 | 1/2 | 50.92 |
| Go to https://cookpad.com/ and Browse recipes for gluten-free chocolate chip cookies that can be made without nuts. | search_titles | 0.720 | no (graded) | yes | 12.07 | 0/2 | 18.58 |
| Go to https://cookpad.com/ and Find a recipe that includes eggplant and mushrooms. | list_content | 0.090 | no (graded) | no (graded) | 6.15 | 1/2 | 18.53 |
| Go to https://umich.edu/ and Find the way to give a gift to UM-Dearborn. | none | 0.000 | no (incomplete) | no (incomplete) | 8.62 | 1/2 | 55.66 |
| Go to https://www.google.com/finance/ and Find the 5-day price chart for Bitcoin. | none | 0.000 | no (incomplete) | no (incomplete) | 4.32 | 2/2 | 16.13 |
| Go to https://www.stubhub.com/ and Show theatre events for Las Vegas and select one. | none | 0.000 | no (incomplete) | no (incomplete) | 9.31 | 1/2 | 38.28 |
| Go to https://www.theweathernetwork.com/ and Check the current wind speed in Calgary, Alberta. | none | 0.000 | no (incomplete) | no (incomplete) | 2.33 | 2/2 | 5.25 |
| Go to https://www.mayoclinic.org/ and What are the Symptoms and causes of fever? | detail_symptoms_causes | 1.000 | no (graded) | yes | 5.60 | 2/2 | 17.38 |
| Go to https://www.recreation.gov/ and Open the most helpful 5-star reviews of Alpine Ridge. | search_public | 0.050 | no (graded) | no (graded) | 8.68 | 0/2 | 48.18 |
| Go to https://www.thumbtack.com/ and find electricians near 10203. | list_pro_response | 0.000 | no (graded) | no (graded) | 9.91 | 2/2 | 17.55 |
| Go to https://www.accuweather.com/ and Show daily weather for New York City. | detail_weather_forecast | 0.910 | yes | yes | 12.80 | 1/2 | 36.30 |
| Go to https://www.healthgrades.com/ and Browse optometrists who offer telehealth services in Columbus, OH. | none | 0.000 | no (incomplete) | no (incomplete) | 6.74 | 1/2 | 27.03 |
| Go to https://www.bestbuy.com/ and Browse 8K Samsung TVs that are open box. | search_products | 0.050 | no (graded) | no (graded) | 9.67 | 1/2 | 17.29 |
| Go to https://www.google.com/finance/ and Browse the first top news of Microsoft stock on Google Finance. | none | 0.000 | no (incomplete) | no (incomplete) | 2.04 | 0/2 | 41.81 |
| Go to https://www.mayoclinic.org/ and Show me Diagnoses & Treatment for Female infertility. | search_results | 0.000 | no (graded) | no (graded) | 12.93 | 2/2 | 24.83 |
| Go to https://www.accuweather.com/ and Show me the monthly weather forecast for Florida City. | none | 0.000 | no (incomplete) | no (incomplete) | 9.89 | 2/2 | 20.50 |
| Go to https://www.theweathernetwork.com/ and Look up the current temperature for zip code 10019. | list_content | 0.000 | no (graded) | no (graded) | 6.12 | 2/2 | 17.57 |
| Go to https://www.recreation.gov/ and Find the app for iOS. | other_content | 0.770 | no (graded) | no (graded) | 8.16 | 2/2 | 9.70 |
| Go to https://www.recreation.gov/ and Show me the rules and cancellation for Alley Spring. | search_campgrounds | 0.040 | no (graded) | no (graded) | 8.74 | 2/2 | 26.71 |
| Go to https://www.mayoclinic.org/ and Find Florida internship programs in the Mayo Clinic College of Medicine and Science. | none | 0.000 | no (incomplete) | no (incomplete) | 16.04 | 1/2 | 37.47 |
| Go to https://www.accuweather.com/ and Show me the wind flow map for Belo Horizonte. | none | 0.000 | no (incomplete) | no (incomplete) | 6.17 | 2/2 | 34.30 |
| Go to https://www.theweathernetwork.com/ and Find the weather for Vancouver, British Columbia for the next seven days. | list_content | 0.000 | no (graded) | no (graded) | 6.96 | 1/2 | 5.14 |
| Go to https://www.google.com/shopping?udm=28 and Look for reviews of a Nest Hello Video Doorbell and filter by 1-star ratings. | none | 0.000 | no (incomplete) | no (incomplete) | 6.18 | 0/2 | 75.10 |
| Go to https://www.recreation.gov/ and Find the next available date for Albion Basin. | search_campgrounds | 0.000 | no (graded) | no (graded) | 7.58 | 1/2 | 20.74 |
| Go to https://www.thumbtack.com/ and Find a house cleaning service in 10001 on a weekly basis. | other_content | 0.010 | no (graded) | no (graded) | 7.44 | 0/2 | 131.05 |
| Go to https://www.accuweather.com/ and See the monthly forecast for Atlanta, GA. | none | 0.000 | no (incomplete) | no (incomplete) | 6.81 | 2/2 | 29.00 |
| Go to https://www.google.com/shopping?udm=28 and Search for smart TVs with a screen size of 55 to 65 inches and filter the results to show only those that have an LED display. | none | 0.000 | no (incomplete) | no (incomplete) | 3.16 | 0/2 | 86.95 |
| Go to https://www.google.com/finance/ and Find the stock price for WWE over the last month. | none | 0.000 | no (incomplete) | no (incomplete) | 2.96 | 0/2 | 40.06 |
| Go to https://www.recreation.gov/ and Find the next available dates for Alley Creek Camp. | search_campgrounds | 0.000 | no (graded) | no (graded) | 8.03 | 0/2 | 21.07 |
| Go to https://www.accuweather.com/ and Check the hourly forecast for Boston. | list_content | 0.000 | no (graded) | no (graded) | 13.50 | 2/2 | 10.28 |
| Go to https://www.bestbuy.com/ and Add a $50 Uber gift card to the cart. | none | 0.000 | no (incomplete) | no (incomplete) | 10.62 | 0/2 | 62.70 |
| Go to https://www.theweathernetwork.com/ and Find the latest climate news. | none | 0.000 | no (incomplete) | no (incomplete) | 6.29 | 2/2 | 12.15 |
| Go to https://news.ycombinator.com/ and report the title and points of the current top story. | list_content | 1.000 | no (graded) | yes | 6.27 | — | — |
| Go to https://www.espn.com/ and find the current NBA standings; report the team in first place in the Eastern Conference. | none | 0.000 | no (incomplete) | no (incomplete) | 5.22 | — | — |
| Go to https://www.allrecipes.com/ and search for banana bread; report the name and star rating of the first recipe result. | none | 0.000 | no (incomplete) | no (incomplete) | 5.80 | — | — |
| Go to https://www.imdb.com/ and find the IMDb rating of the film Heat (1995). | search_titles | 1.000 | no (graded) | yes | 15.15 | — | — |
| Go to https://www.npr.org/ and report the headline of the top story on the homepage. | other_content | 0.560 | no (graded) | yes | 8.94 | — | — |
| Go to https://www.wikipedia.org/ and find the population of Lisbon from its English Wikipedia article. | other_content | 0.000 | no (graded) | no (graded) | 16.01 | — | — |

## Audit and limitations

Measured 38/38 runs; judged 38/38. Planner calls: 0; phrasing attempts: 38. Maximum wall: 17.898s.

Candidate construction shares the offline builder: recorded argument tuples, a goal noun choice, and recorded listing/detail links. A fixed lexical rank selects at most eight sequences, preferring function coverage; no old answerability probability ranks candidates. Calls execute through the current main bdu Python runtime and site prelude. Atlas and binary hashes are checked before each task. Programs, done() rows, SDK telemetry, API exchanges and phrase requests/responses are retained in jit-answer-audit/.

Judge prompts are unchanged. The new arm is added to the observation whitelist. Chosen host rows are serialized with main text before navigation links and capped at 60,000 characters (the same observation given to phrasing); mechanical 3,400-character fragments fit the existing per-entry judge bound. All candidate rows remain in raw artifacts. This richer selected-row observation differs from the historical UI control observation budget. Decisions/phrasing truncation is explicit; no omitted facts are inferred. Wall includes navigation, candidate execution, grading, selection, phrasing and tab cleanup; offline atlas compilation and judging are excluded.

Errors:

- 5: No eligible SDK candidates
- 1: navigation: RuntimeError: DEOPT at step 1: line 1: Traceback (most recent call last):
  File "<python-input-0>", line 1, in <module>
    navigate('https://www.theweathernetwork.com/')
    ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
RuntimeError: action failed: navigate https://www.theweathernetwork.com/: net::ERR_TOO_MANY_REDIRECTS
statement:
navigate('https://www.theweathernetwork.com/')

url chrome-error://chromewebdata/
title "www.theweathernetwork.com"
structure: lists: 1 (1 items) | headings: 1

e1 document "www.theweathernetwork.com" -> chrome-error://chromewebdata/ [focused]
  e20 heading "This page isn’t working"
    e43 text "This page isn’t working"
  e23 strong
    e44 text "www.theweathernetwork.com"
  e45 text "redirected you too many times."
  e26 list
    e27 listitem
      e28 link "Try deleting your cookies" -> https://support.google.com/chrome?p=rl_error&hl=en-US
        e46 text "Try deleting your cookies"
      e47 text "."
  e48 text "ERR_TOO_MANY_REDIRECTS"
  e32 button "Reload"
    e49 text "Reload"
- 2: navigation: TimeoutError: 

Recorded SDK events: {"success": 142, "fetch_or_origin": 28, "http": 2}. Events are a lower bound when a candidate process times out before final JSON.

Decisions: 96 requests; median latency 0.399s. Phrasing input/output tokens: 256,941/12,110.

Accepted subset median wall: 12.80s.

Phase limits are fixed: session open 3s, root navigation 9s, noun choice 5s (parallel with opening), each candidate 4s, grade 6s, best choice 3s; candidate execution reserves 15s for grading/phrasing. The outer deadline is 39s plus at most 1s for cleanup. ESPN and Allrecipes failed during the 3s session-open phase, before any candidate ran; neither reached the 40s task limit. No task was selectively rerun.

The live arm does not beat the UI control on accuracy. The lower aggregate wall includes quick abstentions and failures, so it is not a like-for-like successful-task speedup. Five high-probability decisions all pass B in this sample, but they cover only 5/38 tasks. Cookpad cookies and NPR pass B below the decision threshold; constraints and missing coverage remain the main recall limitation.

Candidate execution failures: {"RuntimeError": 31, "TimeoutError": 2}

Commands:

```sh
uv run --project jit python -m unittest discover -s jit/tests -q
uv run --project jit python bench/jit_answer.py
uv run bench/jit_judge_stream.py bench/results/jit-answer.jsonl --expected 38
uv run --project jit python bench/jit_answer_report.py
```
