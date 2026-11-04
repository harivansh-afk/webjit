# First-contact exploration and second-visit performance

Warm-first remains opt-in. Exploration uses owned background tabs, no planner, a 25-load budget and a 90-second crawl deadline. It runs in the detached post-run compiler worker; the task does not wait for crawling or labelling. `BDU_EXPLORE=0` disables automatic exploration. `bdu explore <origin>` runs it explicitly and reports the cached first-contact result on later invocations.

The reader atlas is frozen at each repeat boundary. Repeat 1 starts empty; detached workers accumulate recordings and labels in a separate writer atlas. The driver waits for worker completion before freezing the next repeat. Each phase uses a fresh browser profile, the incremental-tree Chromium with Agent.fetch, port 19234, and the unchanged harness and observation-aware judges. Sonnet 5.5, Opus 5.5 A/B, and the 12-planner-call cap are unchanged.

This measures accumulated site coverage, not exactly one previous task per site: multiple Easy tasks share sites. First-contact exploration runs once per atlas host. Task order and live-site/model variability remain possible confounds.

| Phase | Rows / assigned | Fire rate | Accepted B | Judge A | Judge B | Median wall | Mean calls / planner | Mean tokens | Decisions tokens |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| repeat-2 | 83/83 | 17/83 (20.5%) | 17/17 | 29/83 | 44/83 (53.0%) | 32.56 s | 5.55 / 5.34 | 89,139 | 8,833,074 |
| repeat-3 | 43/83 | 14/43 (32.6%) | 14/14 | 13/43 | 25/43 (58.1%) | 30.62 s | 4.44 / 4.12 | 75,743 | 4,980,662 |
| repeat-1 | 83/83 | 0/83 (0.0%) | 0/0 | 47/83 | 45/83 (54.2%) | 32.05 s | 6.51 / 6.51 | 99,925 | 0 |
| heldout-1 | 12/12 | 0/12 (0.0%) | 0/0 | 2/12 | 2/12 (16.7%) | 78.42 s | 9.00 / 9.00 | 183,389 | 0 |
| heldout-2 | 12/12 | 2/12 (16.7%) | 2/2 | 1/12 | 2/12 (16.7%) | 63.48 s | 9.00 / 8.83 | 210,340 | 1,058,699 |
| novel-1 | 8/8 | 0/8 (0.0%) | 0/0 | 4/8 | 5/8 (62.5%) | 25.11 s | 4.12 / 4.12 | 41,979 | 0 |
| novel-2 | 8/8 | 6/8 (75.0%) | 6/6 | 0/8 | 7/8 (87.5%) | 10.14 s | 1.62 / 0.88 | 20,014 | 1,252,167 |

Rates and latency/call/token summaries use retained completed task rows. The rows/assigned column exposes unrun tasks. Incomplete phases are explicitly partial, describe a task-order prefix, and cannot satisfy the full-83-task gate or be treated as full-repeat estimates. Missing or failed judgments count as failures, including accepted precision. Calls are shown as total planner/phrasing calls followed by planner-only calls (from per-call planner usage records). Tokens are planner/phrasing usage including cached input; runtime Decisions tokens are separate. Interrupted tasks can lack usage, so calls and tokens are lower bounds; a timeout row with zero reported calls does not prove that no model work occurred.

## Exploration cost and coverage

| Site | Pages charged / 2xx documents / requests | Crawl s / compile s | Endpoints before → after | Label questions | Explore label USD | All site label USD | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| boardgamegeek.com | 1 / 0 / 1 | 1.29 / 0.00 | 0 → 0 | 0 | $0.000000 | $0.000000 | complete |
| coinmarketcap.com | 5 / 5 / 5 | 7.17 / 1.34 | 47 → 51 | 42 | $0.000961 | $0.061218 | complete |
| cookpad.com | 16 / 10 / 29 | 24.22 / 0.43 | 3 → 11 | 52 | $0.001293 | $0.003420 | complete |
| craigslist.org | 10 / 17 / 23 | 13.00 / 0.90 | 0 → 7 | 73 | $0.001542 | $0.001542 | complete |
| dblp.org | 21 / 21 / 22 | 28.49 / 1.75 | 5 → 14 | 102 | $0.002160 | $0.004456 | complete |
| developer.mozilla.org | 5 / 5 / 6 | 6.50 / 0.52 | 6 → 8 | 19 | $0.000447 | $0.014646 | complete |
| docs.python.org | 25 / 24 / 26 | 32.10 / 8.49 | 5 → 21 | 184 | $0.004949 | $0.016813 | complete |
| finance.yahoo.com | 19 / 25 / 38 | 25.63 / 16.70 | 55 → 71 | 2925 | $0.055722 | $0.339799 | complete |
| git-scm.com | 24 / 24 / 27 | 30.70 / 0.73 | 5 → 15 | 101 | $0.002229 | $0.005336 | complete |
| iclr.cc | 22 / 22 / 24 | 33.20 / 0.70 | 4 → 13 | 99 | $0.002490 | $0.003676 | complete |
| jobs.chronicle.com | 6 / 21 / 24 | 20.91 / 0.87 | 7 → 10 | 28 | $0.000606 | $0.007878 | complete |
| mega.io | 25 / 23 / 27 | 41.85 / 0.93 | 5 → 21 | 162 | $0.003780 | $0.004897 | complete |
| new.mta.info | 22 / 23 / 24 | 30.28 / 2.20 | 0 → 16 | 186 | $0.004090 | $0.004090 | complete |
| numpy.org | 18 / 17 / 28 | 23.57 / 10.74 | 6 → 25 | 1864 | $0.036084 | $0.037659 | complete |
| pandas.pydata.org | 12 / 15 / 15 | 16.01 / 0.56 | 4 → 10 | 62 | $0.001442 | $0.002877 | complete |
| phet.colorado.edu | 1 / 1 / 1 | 1.29 / 0.08 | 11 → 11 | 0 | $0.000000 | $0.015899 | complete |
| seatgeek.com | 1 / 1 / 2 | 1.32 / 23.08 | 0 → 30 | 4726 | $0.090353 | $0.254582 | complete |
| store.steampowered.com | 25 / 24 / 26 | 36.22 / 5.11 | 9 → 27 | 755 | $0.014135 | $0.017183 | complete |
| umich.edu | 23 / 25 / 32 | 29.18 / 0.91 | 4 → 16 | 163 | $0.003496 | $0.005999 | complete |
| us.megabus.com | 3 / 3 / 3 | 4.79 / 0.46 | 14 → 16 | 18 | $0.000375 | $0.007232 | complete |
| us.shein.com | 25 / 23 / 28 | 44.59 / 28.90 | 0 → 81 | 5573 | $0.111887 | $0.507942 | complete |
| wanderlog.com | 1 / 1 / 1 | 1.43 / 0.48 | 11 → 12 | 4 | $0.000088 | $0.003006 | complete |
| www.accuweather.com | 8 / 20 / 32 | 10.61 / 1.76 | 50 → 53 | 257 | $0.005748 | $0.247020 | complete |
| www.adoptapet.com | 5 / 20 / 27 | 7.40 / 0.88 | 15 → 21 | 83 | $0.001623 | $0.024727 | complete |
| www.allrecipes.com | 25 / 24 / 54 | 30.85 / 2.60 | 46 → 53 | 625 | $0.013385 | $0.061274 | complete |
| www.apartments.com | 5 / 20 / 27 | 6.80 / 0.53 | 18 → 22 | 39 | $0.000951 | $0.017085 | complete |
| www.apple.com | 25 / 22 / 29 | 32.75 / 4.78 | 11 → 39 | 353 | $0.007418 | $0.646738 | complete |
| www.bbb.org | 11 / 22 / 27 | 14.49 / 2.72 | 5 → 13 | 84 | $0.002030 | $0.003374 | complete |
| www.bestbuy.com | 13 / 22 / 32 | 18.88 / 12.31 | 36 → 60 | 2560 | $0.059446 | $0.273365 | complete |
| www.cars.com | 9 / 21 / 43 | 12.15 / 0.67 | 44 → 45 | 15 | $0.000380 | $0.047920 | complete |
| www.costco.com | 25 / 22 / 40 | 34.72 / 0.59 | 17 → 21 | 42 | $0.000924 | $0.020120 | complete |
| www.coursera.org | 25 / 25 / 29 | 40.59 / 1.07 | 21 → 30 | 114 | $0.002601 | $0.032937 | complete |
| www.discogs.com | 4 / 12 / 12 | 5.50 / 1.19 | 29 → 32 | 36 | $0.000815 | $0.024176 | complete |
| www.dmv.virginia.gov | 25 / 25 / 27 | 33.91 / 0.73 | 3 → 18 | 151 | $0.003510 | $0.005883 | complete |
| www.drugs.com | 25 / 25 / 50 | 31.83 / 0.84 | 42 → 49 | 104 | $0.002033 | $0.081540 | complete |
| www.eventbrite.com | 10 / 23 / 32 | 14.79 / 0.55 | 22 → 32 | 131 | $0.002576 | $0.020798 | complete |
| www.fedex.com | 1 / 3 / 4 | 1.52 / 1.50 | 35 → 36 | 8 | $0.000160 | $0.296381 | complete |
| www.flightaware.com | 11 / 24 / 25 | 90.13 / 2.95 | 42 → 57 | 371 | $0.008902 | $0.101364 | partial |
| www.foxsports.com | 4 / 25 / 29 | 5.14 / 77.88 | 43 → 49 | 15662 | $0.258003 | $0.401325 | complete |
| www.google.com | 11 / 16 / 24 | 15.45 / 0.87 | 3 → 12 | 115 | $0.002416 | $0.013514 | complete |
| www.healthgrades.com | 25 / 25 / 38 | 35.20 / 0.94 | 18 → 24 | 70 | $0.001545 | $0.140308 | complete |
| www.healthline.com | 8 / 24 / 30 | 12.50 / 0.92 | 69 → 76 | 132 | $0.002994 | $0.049848 | complete |
| www.ign.com | 13 / 24 / 39 | 16.41 / 1.85 | 56 → 70 | 202 | $0.004299 | $0.056556 | complete |
| www.irs.gov | 25 / 25 / 38 | 37.49 / 0.72 | 7 → 14 | 85 | $0.002038 | $0.009569 | complete |
| www.justice.gov | 9 / 12 / 59 | 13.48 / 0.05 | 7 → 7 | 0 | $0.000049 | $0.003662 | complete |
| www.kohls.com | 1 / 0 / 1 | 1.41 / 0.00 | 0 → 0 | 0 | $0.000000 | $0.000000 | complete |
| www.landwatch.com | 1 / 0 / 1 | 1.35 / 0.00 | 0 → 0 | 0 | $0.000000 | $0.000000 | complete |
| www.leagueoflegends.com | 5 / 18 / 28 | 7.17 / 1.04 | 5 → 11 | 56 | $0.001303 | $0.006043 | complete |
| www.macys.com | 25 / 21 / 52 | 31.42 / 6.09 | 38 → 41 | 33 | $0.000866 | $0.932226 | complete |
| www.marriott.com | 1 / 0 / 2 | 1.51 / 0.00 | 0 → 0 | 0 | $0.000000 | $0.000000 | complete |
| www.mayoclinic.org | 25 / 25 / 31 | 40.52 / 1.24 | 21 → 34 | 146 | $0.003275 | $0.032545 | complete |
| www.merriam-webster.com | 14 / 22 / 41 | 19.39 / 2.63 | 106 → 118 | 394 | $0.008727 | $0.128121 | complete |
| www.nba.com | 1 / 0 / 1 | 1.34 / 0.00 | 0 → 0 | 0 | $0.000000 | $0.048235 | complete |
| www.nfl.com | 22 / 23 / 43 | 27.13 / 2.55 | 41 → 45 | 41 | $0.001055 | $0.048969 | complete |
| www.nvidia.com | 23 / 23 / 24 | 37.87 / 1.93 | 13 → 26 | 162 | $0.004357 | $0.088161 | complete |
| www.nyse.com | 10 / 10 / 11 | 13.17 / 0.54 | 14 → 17 | 30 | $0.000824 | $0.024410 | complete |
| www.osu.edu | 18 / 12 / 33 | 23.66 / 1.99 | 8 → 21 | 254 | $0.005344 | $0.025321 | complete |
| www.parkers.co.uk | 16 / 24 / 34 | 21.88 / 15.92 | 0 → 38 | 3424 | $0.053753 | $0.073261 | complete |
| www.postgresql.org | 25 / 25 / 25 | 32.00 / 1.09 | 3 → 19 | 166 | $0.003844 | $0.004550 | complete |
| www.qatarairways.com | 6 / 14 / 28 | 10.01 / 0.92 | 40 → 45 | 89 | $0.001815 | $0.125170 | complete |
| www.recreation.gov | 14 / 25 / 27 | 19.11 / 3.06 | 28 → 41 | 281 | $0.006073 | $0.179240 | complete |
| www.reddit.com | 1 / 3 / 3 | 1.31 / 0.53 | 1 → 6 | 60 | $0.001119 | $0.004052 | complete |
| www.redfin.com | 8 / 15 / 32 | 12.56 / 0.68 | 31 → 32 | 15 | $0.000353 | $0.033144 | complete |
| www.rei.com | 15 / 11 / 26 | 25.20 / 1.82 | 35 → 37 | 212 | $0.004973 | $0.120635 | complete |
| www.rottentomatoes.com | 12 / 23 / 32 | 18.90 / 6.60 | 36 → 45 | 1078 | $0.021998 | $0.081228 | complete |
| www.sqlite.org | 4 / 4 / 4 | 5.04 / 0.44 | 3 → 6 | 30 | $0.000614 | $0.001722 | complete |
| www.stubhub.com | 15 / 18 / 21 | 20.78 / 0.50 | 28 → 39 | 117 | $0.002395 | $0.024558 | complete |
| www.theweathernetwork.com | 1 / 0 / 20 | 1.33 / 0.00 | 0 → 0 | 0 | $0.000000 | $0.047890 | complete |
| www.thumbtack.com | 4 / 11 / 26 | 6.12 / 0.46 | 17 → 19 | 15 | $0.000450 | $0.033839 | complete |
| www.ups.com | 4 / 20 / 25 | 5.43 / 0.70 | 39 → 41 | 21 | $0.000515 | $0.062479 | complete |

Across 70 sites: 1347 → 2000 labelled endpoints; 903 charged pages; 1361.94 crawl seconds; $0.845631 reported exploration labels (lower bound), $6.025431 all retained site label usage.

| Cohort | Explored / sites | Endpoints before → after |
|---|---:|---:|
| Easy | 51/51 | 1090 → 1604 |
| Held-out | 12/12 | 225 → 292 |
| Novel | 7/8 | 32 → 104 |

Endpoint counts include labelled non-data/configuration endpoints; they are not all eligible warm functions. Endpoint deltas compare the atlas immediately before exploration with the post-exploration incremental compile. Concurrent task compilation can also contribute to that delta. Charged pages conservatively count same-document control actions and restores; the 2xx-document column counts successful document responses (including frames); the request count also includes redirects and blocked attempts. Successful retained-record retries are included in the endpoint-after column and their separate reports are in exploration-repairs.json. Explore cost is a lower bound when a failed compilation completed some batches before failing; all-site cost sums every retained API usage record, including task compilations, partial exploration batches and retries. Diagnostic probe usage is separate in label-batch-probe.json. Labelling time is outside the 90-second crawl budget and outside task latency. Label costs use the compiler estimate, not billing data; failed calls without usage are unpriced. Queries come from visible suggestions/navigation labels or goal terms; when needed one Decisions choice selects a query bundle. Its usage and estimated cost are retained per site and included in the cost column.

## Held-out and novel tasks

### Original held-out

- d730f4ff450da1bd60a836163736ef6a: Go to https://www.rei.com/ and Find the best-selling GORE-TEX men's hiking shoe priced between $100.00 and $199.99 with a rating of 4 stars or higher, and show its most helpful comment.
- 5d542a7ec1fa142ba73cc87d970caf39: Go to https://dblp.org/ and Find the most cited publication at the 2022 CVPR main conference.
- 2c20d87a046fadcb6ff07ee877bfbf37: Go to https://www.irs.gov/ and Open the form 8843 for tax year 2022.
- b922508886ded315c9835457a6eb43ea: Go to https://jobs.chronicle.com and Browse tenured/tenure-track faculty positions in Computer Sciences & Technology in California.
- b320c68bffc1f3c7f2a8dc9d5478fb27: Go to https://www.ign.com/ and Find a walkthrough for the game "The Legend of Zelda: Breath of the Wild" on ign.
- 2c8ef01a92c71ba9ef2e59bb17eea2b3: Go to https://www.costco.com/ and If there are any discounts on the Apple Mac Studio, add the one with the largest absolute discount to my cart; otherwise, add the cheapest one.
- fb7b4f784cfde003e2548fdf4e8d6b4f: Go to https://www.discogs.com/ and Open the page with an overview of the submission of releases on Discogs.
- c801d1c951f59297f526bab84fa86c6e: Go to https://store.steampowered.com/ and Browse the latest negative reviews from players with over 100 hours of playtime for the game that won the 2023 VR Game of the Year Award.
- 1ab384fb3a791edfb410213cc6b82151: Go to https://phet.colorado.edu/ and Show me the result of a proton emission decay for a Beryllium nucleus with 6 protons and 4 neutrons in the simulation.
- 824eb7bb0ef1ce40bfd49c12182d9428: Go to https://www.kohls.com/ and Get the lowest priced women's plus size one piece swimsuit in color black with a customer rating of at least 5 on Kohls.
- fcf4952d2a1d80ea505c555c3c3b54e7: Go to https://www.cars.com/ and Find the cheapest used  8-cylinder bmw made between 2005-2015 and priced from 25,000 to  50,000 dollars with mileage less than 50,000 miles or less.
- c39d6c245f8243993e707d54d2f4acec: Go to https://www.leagueoflegends.com/ and Browse the final skin in the list for the champion Ahri.
### Novel

- explore-novel-python: Go to https://docs.python.org/ and find what pathlib.Path.read_text returns and its default encoding behavior.
- explore-novel-rust: Go to https://doc.rust-lang.org/ and find the difference between Vec::len and Vec::capacity.
- explore-novel-mdn: Go to https://developer.mozilla.org/ and find the return value and exceptions of JSON.parse.
- explore-novel-sqlite: Go to https://www.sqlite.org/ and find the default maximum length of a string or BLOB in SQLite.
- explore-novel-git: Go to https://git-scm.com/ and find what git restore --staged does and its default restore source.
- explore-novel-postgres: Go to https://www.postgresql.org/ and find the difference between timestamp with time zone and timestamp without time zone.
- explore-novel-numpy: Go to https://numpy.org/ and find the default axis and return value of numpy.sort.
- explore-novel-pandas: Go to https://pandas.pydata.org/ and find how DataFrame.drop handles missing labels by default and how to ignore them.

The driver asserts no compiled endpoints for each held-out/novel hostname before its first visit and retains the per-host novelty map. These assertions concern this experiment atlas, not every historical atlas on disk.

## False accepts

No false accepts among currently judged accepted rows. Unrun or incomplete held-out phases do not establish a zero-false-accept gate.

Accepted rows without a successful judgment count against precision; only an explicit false verdict with judge status `graded` is a confirmed false accept. Ungraded or incomplete accepted rows remain precision failures and are labelled unverified.

## Rejection buckets after exploration

| Phase | Arguments | Grader | Coverage | Sequences | Unsafe / blocked | Runtime | Unclassified | Not attempted |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| repeat-2 | 16 | 0 | 10 | 20 | 5 | 7 | 0 | 8 |
| repeat-3 | 4 | 0 | 6 | 7 | 4 | 6 | 0 | 2 |
| heldout-2 | 1 | 0 | 2 | 4 | 1 | 0 | 0 | 2 |
| novel-2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 |

Not-attempted rows are separate from the rejected-attempt buckets. These are evidence-bound Decisions classifications of rejected warm attempts, not independent human ground truth. Current candidate evidence and frozen endpoint signatures are retained under rejection-audits. The prior 56-rejection audit used different runs; the counts are descriptive, not a controlled comparison.

Full accepted failures and transcripts: `bench/results/explore/false-accepts.json`, `warm-audits.tar.gz`, and its SHA-256 index.

## Gate and recommendation

**Keep warm-first default off.** The required two warm-repeat and held-out gates have not all passed.

## Exact commands

```sh
git push origin explore
cargo build --release
uv run --project jit python bench/explore_smoke.py
uv run --no-project python bench/explore_measure.py
uv run --no-project python bench/explore_reset_warm.py
BDU_EXPERIMENT_DEADLINE=1793827200 uv run --no-project python bench/explore_measure.py --start repeat-2
uv run --no-project python bench/explore_repair.py
uv run bench/jit_judge_stream.py bench/results/explore/repeat-3.jsonl --expected 43
uv run --project jit python bench/explore_audit.py repeat-2
uv run --project jit python bench/explore_audit.py heldout-2
uv run --project jit python bench/explore_audit.py novel-2
uv run --project jit python bench/explore_audit.py repeat-3
uv run --no-project python bench/explore_cleanup.py
uv run --no-project python bench/explore_archive.py
uv run --no-project python bench/explore_report.py
uv run --no-project python bench/explore_verify.py
cargo test
(cd jit && uv run pytest)
git diff --check
```

The driver invokes `uv run bench/harness.py --arms bdu --repeats 1 --tasks-file <file> --bdu target/release/bdu --results <phase>.jsonl` and `uv run bench/jit_judge_stream.py <phase>.jsonl --expected <83|12|8>`. Expanded commands, revisions, binary hashes, Python hashes and frozen-atlas hashes are in each phase manifest. The key is loaded from the requested local key file without printing it.

Environment: `BDU_CDP=http://127.0.0.1:19234 BDU_SESSION=explore BDU_ENGINE=agent BDU_NO_REGISTRY=1 BDU_VERIFY=0 BDU_PROMPT=whole BDU_LANG=dsl BDU_WARM_FIRST=1 BDU_ATLAS=1 BDU_EXPLORE=1`; writer atlas `/tmp/bdu-explore/atlas`, per-repeat reader snapshots, profile `/tmp/bdu-explore/profile`; `WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000`.

## Failures and limits

- Repeat 3 was interrupted by the fixed 21:20 UTC measurement deadline on 2026-11-04, reserving time for archive, validation, cleanup and PR within the 3.5-hour wall budget. Only completed task rows are retained; the in-flight task was not fabricated or retried. Missing task IDs and cutoff details are in repeat-3-stop.json.
- repeat-2 bb314cb80f0f8489135cbf59074d11e2 judge_b: judge error: JSONDecodeError
- repeat-2 2207bb4f21786690cfed20b37253fb8b: ValueError: bdu returned non-JSON (exit 1):     at ms     dur ms  span
      0.0      193.6  total
      0.0       33.4    connect
     33.5      159.6    first navigate
     33.5      159.6      navigate
    193.1        0.2    recording
Error: navigate

Caused by:
    action failed: navigate https://www.theweathernetwork.com/: net::ERR_TOO_MANY_REDIRECTS

- repeat-2 3dca7cbe7d086619d837ff9f5312cebc: ValueError: bdu returned non-JSON (exit 1):     at ms     dur ms  span
      0.0     3002.2  total
      0.0     3002.2    connect
Error: no Chrome at http://127.0.0.1:19234; start it with --remote-debugging-port

Caused by:
    0: error sending request for url (http://127.0.0.1:19234/json/version)
    1: operation timed out

- repeat-3 4e3f6a538cc1f7321cfc50260db9545d judge_b: judge error: JSONDecodeError
- repeat-3 2207bb4f21786690cfed20b37253fb8b: ValueError: bdu returned non-JSON (exit 1):     at ms     dur ms  span
      0.0      212.4  total
      0.0       21.9    connect
     22.0      189.7    first navigate
     22.0      189.7      navigate
    211.7        0.3    recording
Error: navigate

Caused by:
    action failed: navigate https://www.theweathernetwork.com/: net::ERR_TOO_MANY_REDIRECTS

- repeat-3: 43/83 executed, 43/83 judged; incomplete.
- repeat-1 2207bb4f21786690cfed20b37253fb8b: ValueError: bdu returned non-JSON (exit 1):     at ms     dur ms  span
      0.0      169.7  total
      0.0       26.6    connect
     26.7      142.0    first navigate
     26.7      142.0      navigate
    168.8        0.3    recording
Error: navigate

Caused by:
    action failed: navigate https://www.theweathernetwork.com/: net::ERR_TOO_MANY_REDIRECTS

- heldout-1 5d542a7ec1fa142ba73cc87d970caf39: TimeoutError: task exceeded wall-clock limit
- novel-1 explore-novel-rust: TimeoutError: task exceeded wall-clock limit
- novel-2 explore-novel-rust: TimeoutError: task exceeded wall-clock limit
- Search submission supports observed GET forms and a conservative Enter event for form-less search; unknown POST searches are blocked. Custom filter widgets are not generalized: exploration currently recognizes native select filters/sorts and link pagination.
- Navigation/details are bounded structural heuristics. No planner picks result links; first-link selection can still choose a category instead of a detail. The page budget can exhaust before all navigation sections or all sample queries are visited.
- The existing document-content rule, successful navigation requirement for open/browse/view goals, p >= 0.90 sufficiency grade and decision choice remain in force. Entity matching improves candidate order; it does not guarantee that arbitrary multi-step availability/playback or opaque GraphQL chains will be solved.
- Per-site errors, blocked requests and recording/compile failures remain in exploration-per-site.json. Unit tests and the local Chromium fixture verify mechanisms, not live-site quality.
- Four preliminary cold task rows were excluded in full after correcting query/link selection; their raw and judged rows are retained under preliminary. The final cold repeat restarted from an empty atlas. Candidate-only URL preservation, date encoding and HTML display-proof fixes landed during the cold repeat, which made zero warm attempts. An additional login/account alias exclusion and bounded transient label-batch retries landed during the cold repeat. All warm repeats use the final candidate and exploration code, with hashes retained in manifests.
- A complete 10-task serial warm pilot was excluded before introducing two concurrent read-only candidates. Its rows and baseline manifest are retained under preliminary-warm. The writer atlas, retained recordings and label caches were restored to the original cold boundary; reset.json verifies every frozen atlas file hash and records the removed pilot runs. No pilot learning feeds the final repeats. A local Chromium fixture verified two overlapping reads with distinct results and no leaked target.
- No merge or warm-first default-on configuration change is performed.

## Verification

`cargo test`: 273 passed, 10 ignored. `(cd jit && uv run pytest)`: 77 passed. The local Chromium fixture passed search, detail, native filter/sort, pagination, write blocking, owned-target cleanup, and two overlapping read programs with distinct results.

The provenance check in verification.json compares task hashes, duplicate rows, raw/judged answers, binary hashes and warm-runtime hashes, and records final port/worker cleanup. It reports incomplete phases explicitly. Main remains untouched.
