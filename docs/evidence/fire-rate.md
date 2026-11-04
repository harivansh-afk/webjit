# Warm-first fire rate audit

## Baseline reconciliation

The actual repeat-3 task rows, summary, and archive contain **71 attempts, 15 accepts, 56 rejections** (not 58/15/43). All 56 are audited below. The 31 plain p=0 rejections and three `untargeted` failures match the request; another 22 rejections account for the difference.

Original atlas `/tmp/bdu-atlas-every-run/atlas` exists and was reused; baseline metadata was checked against `/tmp/bdu-atlas-every-run/repeat-3-atlas`. No rebuild was needed.

## Hand audit

Buckets: **a** wrong/missing argument; **b** sufficient rows wrongly rejected; **c** missing page-type coverage; **d** missing sequence; **e** unsafe/auth/bot-walled; **f** runtime failure.

Buckets identify the primary blocker; secondary errors are stated explicitly. Missing coverage means missing from the frozen task-host SDK, including cross-host partition gaps, not necessarily absent from every raw recording.

| Bucket | Count |
|---|---:|
| a | 8 |
| b | 2 |
| c | 23 |
| d | 14 |
| e | 5 |
| f | 4 |

The [per-function argument and row-sample tables](../../bench/results/fire-rate/audit-samples.md) accompany this hand classification. The [complete audit](../../bench/results/fire-rate/audit.json.gz) contains each goal, every attempted function with exact arguments and returned rows/errors, and complete argument/grade/best decision requests and responses. The Decisions API returns probabilities/choices, not prose reasoning; none is invented here. The original [archive](../../bench/results/atlas-every-run/warm-audits.tar.gz) also retains programs and runtime events, indexed by [task and hash](../../bench/results/atlas-every-run/warm-audit-index.json).

| # | Task | Goal | Bucket | Assessment |
|---:|---|---|---|---|
| 1 | `005be9dd91c95669d6ddde9ae667125c` | Go to https://www.qatarairways.com/ and Find the weight of baggage allowance for economy class on Qatar Airways. | c | Search returns baggage article links, but the allowance article route is absent from the frozen host atlas. |
| 2 | `0632e496d37badee0350dad358f047c5` | Go to https://cookpad.com/ and Browse recipes for gluten-free chocolate chip cookies that can be made without nuts. | b | The first gluten-free vegan cookie row lists oat/rice/tapioca flour and no nuts; sufficient for browsing recipes. Other recipes need individual screening. |
| 3 | `180ed2ec377ef3a4af9035a21522091a` | Go to https://umich.edu/ and Find the way to give a gift to UM-Dearborn. | c | Only the Michigan homepage is in this host atlas; Dearborn giving content is partitioned under another host. |
| 4 | `1fc28d91d25ccd1c6ba268101326a654` | Go to https://www.google.com/finance/ and Find the 5-day price chart for Bitcoin. | c | Only Google Shopping is compiled for google.com; no Finance chart endpoint. TrustedHTML also fails on the irrelevant call. |
| 5 | `20a460a8fe1971b84411c5b1e6ac4186` | Go to https://www.stubhub.com/ and Show theatre events for Las Vegas and select one. | c | Only unparameterized suggested searches exist; no Las Vegas theatre results endpoint. |
| 6 | `246d654fab7c31d9651007e39e75f74f` | Go to https://www.recreation.gov/ and Open the most helpful 5-star reviews of Alpine Ridge. | a | Correct Alpine Ridge reviews and five-star filter, but sort remains MOST_RECENT instead of helpfulness. |
| 7 | `2532fd402d3c741b79894e6ff2269f53` | Go to https://www.thumbtack.com/ and find electricians near 10203. | a | GraphQL input keeps the recorded service/category structure; no matching electrician results despite the postcode. Nested argument extraction is missing. |
| 8 | `26810ed9c123a62992e3eed31db3c5ee` | Go to https://www.accuweather.com/ and Show daily weather for New York City. | d | Location search returns NYC, but the detail template is hardcoded to Florida City and cannot bind the returned location URL. |
| 9 | `26a0e5c21c145dd8448aa92f35bec5ea` | Go to https://www.healthgrades.com/ and Browse optometrists who offer telehealth services in Columbus, OH. | e | Provider calls return HTTP 401 Unauthorized; browser cookies cannot supply the missing bearer authorization. |
| 10 | `271b36efd4346721b5542488ff997042` | Go to https://www.bestbuy.com/ and Browse 8K Samsung TVs that are open box. | a | Goal phrases are inserted into opaque parameters (including warranty slots); product refresh calls fail and suggestions do not prove open-box condition. |
| 11 | `29b7372d5a3884a2ba831af2d117af3c` | Go to https://www.google.com/finance/ and Browse the first top news of Microsoft stock on Google Finance. | c | No Finance news endpoint in google.com atlas; Shopping call also fails TrustedHTML parsing. |
| 12 | `34992feb69eb8e788faa06868b365c49` | Go to https://www.dmv.virginia.gov/ and Submit a request for vehicle registration renewal with title number X123456 and last 4 digits of VIN is 1234. | e | Read-only service links cannot submit registration renewal; the page says most transactions require login. |
| 13 | `3621b099326c7aebd2e2dac6be3b52d1` | Go to https://www.nvidia.com/ and Open the profile page of the leader of the Nvidia Learning and Perception Lab. | c | Research landing/blog endpoints exist, but no lab leader profile endpoint. |
| 14 | `3dca7cbe7d086619d837ff9f5312cebc` | Go to https://us.shein.com/ and Can you show me products under the category path 'Automotive' -> 'Car Jack', with an additional filter for the color pink? | a | Car Jack and pink are put in unrelated keyword/resource/tail-goods fields; category IDs and color filter are not resolved. |
| 15 | `461ab9b0c7b20ac5f912704480979c65` | Go to https://www.nyse.com/ and Find the NYSE Rule 605 Market Center Files data for July 2024. | c | Rule-605 download content is absent; market-mover category=605 is a wrong endpoint and returns HTTP 400. |
| 16 | `47186fac8e7c7277af01144644eb4e0b` | Go to https://www.parkers.co.uk/ and What is the ownership cost of the first car in the list "top buys 2025"? | c | Current top-buys page is for 2026, not requested 2025; historical list and ownership-cost detail are absent. p=.88 is not a false rejection. |
| 17 | `4c572a627b53b0f9a734ab37f21819b8` | Go to https://craigslist.org/ and Browse apartments with at least 2 bedrooms and 2 bathrooms and a max price of $4000 per month. | a | Correct search family, but cat=apartments replaces observed apa, yielding HTTP 400; bathroom filter also absent from selected calls. |
| 18 | `4e3f6a538cc1f7321cfc50260db9545d` | Go to https://www.theweathernetwork.com/ and Look up the current temperature for zip code 10019. | f | Candidate construction aborts on int('untargeted'); no function executes and no grading transcript exists. |
| 19 | `4f903626f632586fe4728d6664947bab` | Go to https://www.justice.gov/ and Find press releases by the antitrust division in 2022. | f | Seven relevant HTML routes lift to empty title/text/tables; mapping page still works. Cause of empty lifts is unproven, not evidence of a bot wall. |
| 20 | `5e1b8254c123c80178cc28e0afdb14f0` | Go to https://seatgeek.com/ and Find a help page about buying tickets on seatgeek. | e | All replayed SeatGeek endpoints return HTTP 403, including explicit captcha responses. |
| 21 | `662ae0f2d3ac851dbcdd245f908277e3` | Go to https://wanderlog.com/ and What is the second stop among the best stops along the road trip from Yellowstone National Park to Las Vegas? | c | Atlas has drives-from list but not the Yellowstone-to-Las-Vegas itinerary detail. |
| 22 | `6b5be1764692d1dc8f17dc4375b2daa8` | Go to https://finance.yahoo.com/ and Show me historical data for EUR/USD. | d | Search resolves EURUSD=X but no live join to the matching history page; quote APIs also have 401/crumb failures. |
| 23 | `6db4a0e346976f2729ba9afcd3208941` | Go to https://www.fedex.com/en-us/home.html and Look up tracking information for shipment #3023858502. | c | Atlas contains home/fonts only; tracking response is not recorded as a usable endpoint. |
| 24 | `73d08420706ae205a9c5be28b6d4e80f` | Go to https://www.recreation.gov/ and Show me the rules and cancellation for Alley Spring. | d | Search finds Alley Spring, but detail traversal spends its budget on unrelated amenity IDs and previously recorded campsites. |
| 25 | `75a1b5dcd2c28508a971d98d51fe5767` | Go to https://www.allrecipes.com/ and Open the reviews of a recipe with beef sirloin. | d | Recipe detail is fetched, but the reviews section/content is not obtained. Listing ratings alone do not satisfy opening reviews. |
| 26 | `82eb3bfedd78456a0230b389f4e7a938` | Go to https://coinmarketcap.com/ and Open the XRP yearly chart. | a | Correct XRP chart endpoint exists, but range/yearly and symbol text replace encoded arguments; returned rows are schema warnings with no chart data. |
| 27 | `853afd530c72f4b00ffc32ae854efaf8` | Go to https://www.accuweather.com/ and Show me the wind flow map for Belo Horizonte. | c | Wind map response is absent; the only forecast document template is fixed to Florida City. |
| 28 | `871e7771cecb989972f138ecc373107b` | Go to https://www.theweathernetwork.com/ and Find the weather for Vancouver, British Columbia for the next seven days. | f | Candidate construction aborts on int('untargeted'); no function executes and no grading transcript exists. |
| 29 | `8f80e64e44e1fada018997b2fe869683` | Go to https://www.reddit.com/ and What are the top posts of all time on Reddit? | c | Only search and one user profile are compiled; all-time top feed route is absent. |
| 30 | `92160852a6bbbc165cee4e14ab0b1d59` | Go to https://www.ups.com/ and Find the shipping cost of a Common medium-sized box in flat-rate shipping and compare it with other parcel services. | d | Rates pages return links to rate guides, not the medium-box price/comparison. Traversal follows generic support links instead of those guides. |
| 31 | `95cad96f2e43f3c0d8efad1331c77c8c` | Go to https://www.rottentomatoes.com/ and View the list of the Most Popular TV on rotten tomatoes. | c | Homepage has TV tiles and navigation, but no Most Popular TV listing endpoint; the lift loses category association. |
| 32 | `96afb3c51146b0c2a9c55f039a5ea6d6` | Go to https://www.merriam-webster.com/ and Find the most frequent word that rhymes with "thought" and has three syllables. | d | Rhyme list has syllable headings but no preserved frequency ranking evidence; must request frequency ordering or preserve its annotations. |
| 33 | `9bb63ad0e38d5691a618932a8b31c05a` | Go to https://www.google.com/shopping?udm=28 and Look for reviews of a Nest Hello Video Doorbell and filter by 1-star ratings. | c | Only Shopping homepage endpoint exists; no product reviews/filter endpoint. |
| 34 | `9c97bab9c2abfb90a426cbe9addae8d0` | Go to https://www.macys.com/ and Check the details of order 12345 with email 12345@gmail.com. | c | Product and store endpoints are present, but order lookup is absent. Product ID=12345 cannot answer an order question. |
| 35 | `a6f0434ce6aff5f9b03681241b03ad82` | Go to https://finance.yahoo.com/ and Find the closing stock price for Tesla on March 17, 2023. | a | Tesla symbol/date are not mapped to chart/history arguments; unrelated symbol recommendations and malformed timeseries calls are tried. |
| 36 | `a96fca87a17d792644e736d1d10d3cbe` | Go to https://mega.io/ and View the pricing plan for 'Business'. Specifically, we have 100 users. We need a 1PB storage quota and a 50 TB transfer quota. | d | Business page links the pricing calculator; live pricing call times out, and no computation supplies the requested quotas/users. |
| 37 | `ade4c09ad3fdb1607209750924cd232f` | Go to https://www.flightaware.com/ and Compare available plans for the AeroAPI on Flightaware. | c | Only HubSpot form metadata is generated; AeroAPI plans page is absent. |
| 38 | `bb314cb80f0f8489135cbf59074d11e2` | Go to https://iclr.cc/ and Open the page for the first Best Paper Award video recording of talks from ICLR 2016. | d | 2016 schedule identifies the first award talk, but its linked recording page is not fetched; unrelated conference route returns 404. |
| 39 | `bb518416a786fdb9b9bbf0c78515595e` | Go to https://www.osu.edu/ and Browse the class schedule of graduate-level computer science courses. | c | Only OSU homepage exists in this host atlas; class schedule belongs to another host. |
| 40 | `bd1e3770b7181f6fce9c35e18caa9785` | Go to https://craigslist.org/ and Browse service listings for a solar panel installer and hide duplicates. | a | Correct search family, but cat=service replaces observed bbb and returns HTTP 400; duplicate flag alone cannot fix it. |
| 41 | `bf3b311cc8dce16d3de844f4b5875dfd` | Go to https://www.apple.com/ and Compare Apple watches and  learn more about the ultra version on apple. | d | Comparison page is fetched, but dynamic comparison values/Ultra detail are missing; generic navigation and footnotes are insufficient. |
| 42 | `c09721cc937d4dcfb391a0bc2c574b28` | Go to https://www.recreation.gov/ and Find the next available date for Albion Basin. | d | Search retains recorded November date and Virginia coordinates; no availability traversal for the requested campground. |
| 43 | `c3307a70bb12ebf56cc9ec926b368f15` | Go to https://www.drugs.com/ and Find the interactions between Eulexin and hepatic dysfunction. | d | Eulexin interaction index is fetched, but the hepatic dysfunction disease detail is not followed. |
| 44 | `c521933dad9c0ef9f1dfa2f38b8e4405` | Go to https://www.accuweather.com/ and See the monthly forecast for Atlanta, GA. | d | Search finds Atlanta, but detail keeps Florida City identifiers; matching monthly-forecast URL is not traversed. |
| 45 | `c698ff3fc0f6cbce39947c597ab5749b` | Go to https://www.eventbrite.com/ and Browse the page with event planning tips on Eventbrite. | c | Only home and nearby-city endpoints exist; planning-tips page absent. Home replay also times out. |
| 46 | `cad62d2be0c53f08a416457486b3db23` | Go to https://www.adoptapet.com/ and Search for adoptable dogs near 21122 zip code. | c | Shelter search returns shelters near postcode, not adoptable dog listings; dog search endpoint absent. |
| 47 | `d5c34bf39eb6096ae5d439325cde4d32` | Go to https://www.dmv.virginia.gov/ and Find a DMV center in Richmond. | b | Richmond Central row explicitly contains 2300 West Broad Street, Richmond, VA 23269 and hours; p=.49 rejects sufficient evidence. |
| 48 | `d71be72aa25c3eab8eea47a0e60382e2` | Go to https://www.apple.com/ and Find technical specs for the latest Macbook Air on Apple. | c | MacBook Air overview exists, but technical-specs endpoint is absent; overview marketing text is incomplete specs. |
| 49 | `d7c955b47af68e01766fa86d0bee08a7` | Go to https://www.apartments.com/ and Add Elevate at Chicago, IL, to favorites and show a virtual tour. | e | Requested favorite mutation is outside safe replay; every property replay additionally returns HTTP 403 Access Denied. |
| 50 | `db1ffb5e60578597d1c3aa3c389ac7b1` | Go to https://www.google.com/shopping?udm=28 and Search for smart TVs with a screen size of 55 to 65 inches and filter the results to show only those that have an LED display. | c | Only Shopping homepage exists, without TV search or display/size filters. |
| 51 | `e24662008c3be5d56f986f232fcec447` | Go to https://www.google.com/finance/ and Find the stock price for WWE over the last month. | c | Only Shopping endpoint exists, no Finance monthly-price endpoint; irrelevant replay also fails TrustedHTML parsing. |
| 52 | `e3ab665e01e7632ce33ac1aeca14aff6` | Go to https://www.recreation.gov/ and Find the next available dates for Alley Creek Camp. | d | Search identifies Alley Creek Camp, but detail calls retrieve unrelated campgrounds and never query date availability. |
| 53 | `e7f6cca9a8875f98fee3b711ead3a444` | Go to https://www.reddit.com/ and Find the comments made by the user Separate-Camp7202. | c | Only user overview is compiled, not comments feed; visible rows show a removed post instead of comments. |
| 54 | `f00e7accfb4a5e09680bdb326e6274ad` | Go to https://www.accuweather.com/ and Check the hourly forecast for Boston. | d | Search finds several Bostons, but detail keeps Florida City IDs; hourly route is malformed and returns 404. |
| 55 | `f2097f92a10d42a842c14179f422311e` | Go to https://www.bestbuy.com/ and Add a $50 Uber gift card to the cart. | e | Adding a gift card is a write and cannot be established by read-only rows; product replay also fails Agent.fetch. |
| 56 | `f389398d2eeb29e5571e00439c57eb76` | Go to https://www.theweathernetwork.com/ and Find the latest climate news. | f | Candidate construction aborts on int('untargeted'); no function executes and no grading transcript exists. |

## Implementation

Coverage: UI fallbacks can record one unvisited detail in an owned background tab
when the goal names a detail-level fact. Capture completes before the caller may
close its browser; compilation remains detached. The detail and its requests are
assigned to the task origin, avoiding a new cross-host partition gap.

Sequences: fresh result links can be followed for two bounded rounds, including
literal detail URLs that the compiler did not parameterize. Only observed origins
are eligible. Document reads preserve PDF bytes through browser ArrayBuffer, lift
PDF text or HTML, and include that content in grading and final observations.
Failed/empty document fetches cannot accept. Explicit open goals additionally navigate to the fetched target; failed navigation rejects. Redirects are refused; authentication
and CORS failures remain failures. No acceptance threshold was lowered.

Arguments: labelled sorts/filters consider observed wire values and compatible
encoding conventions. Rating and sort choices are separated. Invalid numeric
recorded tuples (including `untargeted`) are skipped without aborting the site.

## Measurement protocol

All four final phases use one frozen copy of the existing final experiment atlas
at `/tmp/bdu-fire-rate/atlas`, with new learning written to
`/tmp/bdu-fire-rate/learned-atlas`. This is the saved accumulated atlas, not a claim
of exactly one prior visit per site. Inputs are not enriched from new fallback
runs between repeats. The original harness and observation-aware Opus 5.5 judges
are unchanged; the agent remains Sonnet 5.5. Each phase starts a fresh profile.

The candidate cap increases from 12 to 20 seconds to permit link traversal;
latency numbers therefore include that changed budget. Phrasing retains its
30-second cap. Failed tasks remain in the denominator. Calls and mean tokens use the original
harness planner/phrasing metrics, including cached input tokens; they are not
all-provider totals. Runtime Decisions tokens are listed separately. Compiler,
background-detail choice, and judge usage are excluded from those totals. Warm
argument/grade/link decisions use `gpt-6-luna`; phrasing uses Sonnet 5.5.

Three preliminary partial runs were excluded in full while fixing enum encoding
and separating rating from sort. They remain under `/tmp/bdu-fire-rate/preliminary`
, `/tmp/bdu-fire-rate/preliminary-2`, and `/tmp/bdu-fire-rate/preliminary-3`; no rows from them enter the reported tables.

The third preliminary run exposed a BBB false accept: fetched accreditation HTML
did not prove opening the page. It also exposed a Parkers category-link selection.
The final implementation requires successful navigation for open goals and asks a
bounded Decisions choice to identify the first actual result detail using page
headings and DOM order. Those preliminary failures are retained, not counted as
successes of the final implementation.

## Limits and interpretation

Default remains off. The first final repeat already misses both the 35% fire-rate
and 95% accepted-precision gates. Historical comparisons are descriptive: the
atlas input is accumulated, live sites can change, and the candidate budget is
longer. This is not a controlled attribution of gains to individual changes.

The background capture mechanism passes a local Chromium fixture, including
recording the detail HTML and API response and closing only its owned tab. Real
selection remains imperfect: repeat 1 chose a Recreation.gov gateway from an
already-open campground detail and UPS “Ship Now” from a flat-rate page. Repeat 2 repeated both selections; UPS capture then timed out. Reliable
first-result detail learning is not established. Newly learned endpoints are
isolated from the measured input, so these repeats do not measure their future
coverage benefit.

Opaque IDs and nested GraphQL arguments, availability and playback sequences,
SDK row projection, bounded evidence truncation, and sufficiency-grader errors
remain. The `untargeted` crash is fixed; this does not create missing weather
endpoints or location-code chaining.

## Results

| Warm split | Fire | Accepted Judge B | Judge A / B | Median wall | Mean calls | Mean tokens | Decisions tokens |
|---|---:|---:|---:|---:|---:|---:|---:|
| Before repeat 2 | 14/83 (16.9%) | 14/14 (100%) | 29 / 42 | 28.11 s | 5.61 | 84,217 | 3,365,394 |
| Before repeat 3 | 15/83 (18.1%) | 15/15 (100%) | 27 / 39 | 27.96 s | 5.71 | 86,109 | 3,734,333 |
| After repeat 1 | 18/83 (21.7%) | 16/18 (88.9%) | 31 / 46 | 28.40 s | 5.04 | 73,739 | 6,769,580 |
| After repeat 2 | 21/83 (25.3%) | 21/21 (100%) | 28 / 49 | 29.32 s | 5.37 | 75,342 | 6,719,388 |

Judge A/B cells are successful tasks out of 83, not agreement rates. Fire rate is
accepted tasks divided by all tasks. Precision counts ungraded accepted tasks as
failures, matching the unchanged harness protocol. Attempts were 75 and 76 in
the two new split repeats.

| Held-out sites | Fire | Accepted Judge B | Judge A / B | Median wall | Mean calls | Mean tokens | Decisions tokens |
|---|---:|---:|---:|---:|---:|---:|---:|
| Before cold | 0/12 (0.0%) | n/a | 1 / 4 | 69.88 s | 9.08 | 140,490 | 0 |
| Before warm | 2/12 (16.7%) | 1/2 (50.0%) | 0 / 2 | 67.10 s | 8.92 | 178,522 | 725,575 |
| After repeat 1 | 3/12 (25.0%) | 2/3 (66.7%) | 0 / 2 | 76.20 s | 7.83 | 146,188 | 1,281,148 |
| After repeat 2 | 1/12 (8.3%) | 1/1 (100.0%) | 0 / 1 | 75.38 s | 10.33 | 192,680 | 1,191,974 |

IRS Form 8843 (2022) is fetched as a four-page PDF, included in sufficiency
evidence, and opened by navigation in both new repeats; Judge B passes both.
Held-out repeat 1 falsely accepts Chronicle jobs: the filtered HTML is correct,
but the browser never displays it. Judge B also flags that the single reported
program does not account for every accumulated fetched observation. Repeat 2
rejects Chronicle at p=.86. These trace/display limitations are unresolved.
Held-out rejection counts (a/b/c/d/e/f) are **1/0/4/3/1/0** and
**1/0/4/4/1/1**. All 12 tasks attempted the warm path in both repeats.


| Rejection bucket | Before repeat 3 | After repeat 1 | After repeat 2 |
|---|---:|---:|---:|
| a: arguments | 8 | 5 | 6 |
| b: grader false negatives | 2 | 2 | 3 |
| c: coverage | 23 | 18 | 19 |
| d: sequences | 14 | 19 | 17 |
| e: unsafe/blocked | 5 | 5 | 5 |
| f: runtime | 4 | 8 | 5 |
| Total | 56 | 57 | 55 |

These are primary diagnoses of rejected attempts, not mutually comparable
cohorts: attempted tasks and acceptance outcomes differ. Runtime interruptions
take precedence over the underlying missing endpoint/sequence. Full after-run
per-task diagnoses are in `bench/results/fire-rate/rejection-buckets.json`.

**Recommendation: keep default off.** Both repeats miss 35% fire rate; repeat 1
also misses 95% accepted Judge-B precision. Held-out repeat 1 contains a false
accept, so the held-out gate fails independently.


The Redfin Premier-agent case (`9f1cba613830ca1c6a58f9498c06e679`) exposes judge
variance: repeat 1 Judge B rejects substituting principal/luxury status and sales
volume for a verified Premier designation; repeat 2 Judge B accepts that same
interpretation. Both answers explicitly admit no Premier label was observed.
Reported precision preserves each original judgment; the unsupported designation
remains a manual concern in both runs. Repeat 1 Adoptapet
(`7b182a5087347d494b48a29dbc0f1d3e`) has an ungraded Judge B JSON parse error,
counted as a failed accepted task without calling it a proven incorrect answer.



## Reproduction and checks

Run from `.worktrees/fire-rate` on branch `fire-rate`. Runtime measurements use
revision `27073e0`; per-phase manifests pin the binary, Python modules and atlas
files. The driver reads the key file without printing it, sets
`WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000`, launches the
incremental-tree Chromium on **19234** with `/tmp/bdu-fire-rate/profile`, and stops
its own browser after each phase. It refuses an occupied port or changed runtime
revision. No forbidden port is used.

```sh
git push origin fire-rate
cargo build --release
uv run --no-project python bench/fire_measure.py > /tmp/bdu-fire-rate/measurement.log 2>&1
uv run --no-project python bench/fire_report.py
uv run --no-project python bench/fire_rejections.py
# Commit and push the reporting/evidence changes before the final tests.
git push origin fire-rate
cargo test
(cd jit && uv run pytest)
git diff --check
```

`fire_measure.py` runs these original commands for each phase (exact expanded
arguments are also in the manifests):

```sh
uv run bench/harness.py --arms bdu --repeats 1 --tasks-file bench/omw-easy.json --bdu target/release/bdu --results bench/results/fire-rate/repeat-1.jsonl
uv run bench/jit_judge_stream.py bench/results/fire-rate/repeat-1.jsonl --expected 83
```

Repeat 2 changes the output name; held-out phases use
`bench/results/atlas-every-run/heldout-tasks.json` and `--expected 12`. The driver
sets `ANTHROPIC_MODEL=claude-sonnet-5-5`, `BDU_WARM_FIRST=1`, `BDU_ATLAS=1`,
`BDU_ATLAS_DIR=/tmp/bdu-fire-rate/atlas`, and
`BDU_ATLAS_WRITE_DIR=/tmp/bdu-fire-rate/learned-atlas`. Judges remain Opus 5.5 A/B
through the original streaming judge and `bench/judge.py` observation protocol.

The local Chromium smoke was run before measurement against the owned scratch
browser with `uv run --project jit python bench/fire_smoke.py`. It passed PDF byte
extraction and hidden-detail recording/tab cleanup without model calls; see
[smoke.json](../../bench/results/fire-rate/smoke.json). It is a mechanism check,
not a live-site or end-to-end accuracy claim.


## Failures and retained evidence

Repeat 1 has two execution errors: Weather Network redirects and the Thumbtack
weekly-house-cleaning task's 180-second timeout. Repeat 2 repeats the Weather
Network redirect error. Held-out runs have no top-level execution errors, but
many UI fallbacks stop without completing their goals. The unchanged judge marks
7, 8, 7 and 7 tasks respectively incomplete in both A and B. Judge B additionally
has JSON parse errors on one accepted repeat-1 task (Adoptapet) and two rejected
repeat-2 tasks (`3621b099326c7aebd2e2dac6be3b52d1`,
`783ce6a3499fa7cf25bc12f8f0ecbbbb`). None was rerun or removed.

[Summary](../../bench/results/fire-rate/summary.json), per-phase raw and judged
JSONL, and manifests retain all final rows. The
[warm audit archive](../../bench/results/fire-rate/warm-audits.tar.gz) contains
all attempted candidates and decision exchanges, with a
[SHA-256 index](../../bench/results/fire-rate/warm-audit-index.json).
[Detail captures](../../bench/results/fire-rate/detail-captures.json) retain the
background choices and their results. The original atlas was reused, not rebuilt.

Final checks at `6042299`: `cargo test` passes (272 passed,
10 ignored; live CDP suites retain their existing ignores),
`(cd jit && uv run pytest)` passes **65 tests**, and `git diff --check` passes.
The local Chromium smoke passed earlier. These are local checks; remote CI and
merge are not claimed. The scratch browser is stopped, no profile process or
19234 listener remains, and the Chromium binary hash is unchanged; see
[validation](../../bench/results/fire-rate/validation.json).

Not done: reliable cold first-result detail selection, a demonstration that cold
learning improves the next visit, general filter encoding/nested-argument
extraction, arbitrary search-to-detail/availability/playback chains, complete
multi-fetch action traces, and eliminating grader false accepts/false negatives.
Default-on and merging are not recommended or performed.
