# Compiler third pass: automatic recorded answerability

A yes requires p >= 0.9. These are Decisions judgments of exact recorded rows, not live task success. Candidates are single calls or listing/detail sequences connected by returned links; all distinct observed argument tuples plus a goal-term search are tried. Replay misses receive p=0. Full rows, rejected candidates, term choices, and exact API exchanges are saved per host. Evidence is capped at 900,000 characters per candidate and truncation is recorded.

Answerable: 11/18.

| Site | Requests | Endpoints | SDK | Old hand | Automatic p | Best call |
|---|---:|---:|---:|---|---|---|
| www.qatarairways.com | 695 | 291 | 7 | True | yes (1.0000) | `detail_allowance()` |
| cookpad.com | 153 | 38 | 2 | True | no (0.7200) | `search_titles('search.trending_keywords', 1, 'search_top')` |
| umich.edu | 321 | 140 | 3 | True | yes (0.9900) | `detail_giving()` |
| www.google.com | 177 | 53 | 0 | False | no (0.0000) | `None()` |
| www.stubhub.com | 484 | 84 | 2 | False | no (0.0000) | `detail_grouping(405121)` |
| www.theweathernetwork.com | 526 | 215 | 11 | True | yes (1.0000) | `detail_observation_2(51.028, 'en-CA', -114.05, 'metric')` |
| www.mayoclinic.org | 359 | 121 | 3 | True | yes (1.0000) | `detail_symptoms_causes()` |
| www.recreation.gov | 590 | 107 | 16 | False | no (0.6500) | `search_public(10, 233415, 'Campground', '', 'MOST_RECENT', '')` |
| www.thumbtack.com | 297 | 108 | 3 | True | yes (0.9600) | `list_pro_response({'searchFormAnswers': [], 'keywordPk': '102906937284094959', 'zipCode': '10203', 'projectPk': None, 'supportedSections': ['PRO_GROUP', 'MARKET_AVERAGES', 'PRICE_HIDING_UPSELL', 'HEADER', 'ERROR', 'NO_MORE_PROS', 'CATEGORY_NOT_SUPPORTED', 'PROJECT_PRICING', 'GUARANTEE', 'PRO_CURATION', 'NEAR_MATCH_PROS', 'INVALID_ZIP_CODE', 'QUICK_CONNECT'], 'supportedIntroTypes': ['CONTACT', 'FULFILLMENT', 'CALL', 'AVAILABILITY', 'ESTIMATION', 'INSTANT_BOOK_UPSELL', 'CONNECT_TO_BOOK'], 'searchBarQueryPk': '594583553105223681', 'userQueryPk': '594583572254040065', 'isNearMePage': False, 'sourcePage': 'FILTER_VIEW', 'sourceEvent': 'INITIAL_LOAD', 'proListReferrer': 'HOME_PAGE_SEARCH', 'isFromImproveSpMismatch': False})` |
| www.accuweather.com | 229 | 96 | 4 | True | yes (0.9900) | `detail_weather_forecast(10021, 349727, 'locality')` |
| www.healthgrades.com | 302 | 93 | 5 | True | no (0.8500) | `search_usearch_2('telehealth', 'provider', 'PS609', 10, 'PS609', False, 'Optometrist', False, False, False, '', 1, '39.961960,-83.002983', 'R5177ec6b4b55c76dae', 'PracticingSpecialty', 'S96e3', 'bestmatch', '18:06', 'Optometrist', 'Columbus, OH')` |
| www.bestbuy.com | 955 | 144 | 7 | False | no (0.0200) | `search_products('6613450,6613463,6613456,6613490,6613505,10786954,13084510,13085278,6613458')` |
| news.ycombinator.com | 13 | 6 | 1 | — | yes (1.0000) | `list_content()` |
| www.espn.com | 1231 | 512 | 6 | — | yes (1.0000) | `list_standings()` |
| www.allrecipes.com | 2408 | 1120 | 6 | — | no (0.8400) | `search_recipes -> detail_recipe(['banana bread'], [17066])` |
| www.imdb.com | 976 | 396 | 5 | — | yes (1.0000) | `search_titles('Heat 1995', 'hm_nv_srb_sm')` |
| www.npr.org | 843 | 363 | 6 | — | yes (1.0000) | `other_content()` |
| www.wikipedia.org | 70 | 42 | 2 | — | yes (1.0000) | `detail_wiki()` |

Cursor/size pagination retains fixture coverage. Both Python and dictionary variants are replayed for each successful candidate; Rust/Monty execution is a separate integration check.

Previous report: [report-second-pass.md](report-second-pass.md).
