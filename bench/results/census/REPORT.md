# Start-page data-source census

Measured 2026-11-06T19:42:28+00:00; stock **Chrome/149.0.7827.114**, 14.9.207.27 JavaScript. **113/113 task visits completed**: 83 OMW easy and 30 local-suite tasks, representing **75 exact start URLs on 62 hosts**. Fresh incognito context/cache per task; at most four site tabs, no logins, clicks, submissions, models, or task execution. All work and context disposal bounded to 20 seconds per visit.

Load outcomes: **78 loaded normally**, **22 challenge**, **9 failed**, **4 http_error**. A completed visit is an attempted measurement, not successful access to the site's intended content. Every outcome and source error is retained in `sites.jsonl`.

## Presence and sizes

Presence means observed, parseable/useful content of that source, except hydration bootstrap scripts (which may be executable serialization rather than JSON), linked feeds (advertised URLs only), and JS hints (at least one matching literal). Empty JSON-LD or malformed blocks are retained with validity flags. Denominators include blocked/failed visits; absence is a lower bound when access or collection failed. Unique-URL presence is an OR across repeated visits, so it is also affected by repeat opportunities. Medians are bytes **conditional on presence**, not zeros for absent sources.

| Source | OMW presence (83) | Tasks presence (30) | All visits (113) | Unique URLs | Median bytes OMW / Tasks |
|---|---:|---:|---:|---:|---:|
| network | 34/83 (41.0%) | 8/30 (26.7%) | 42/113 (37.2%) | 30/75 (40.0%) | 157,364 / 9,580 |
| hydration | 24/83 (28.9%) | 6/30 (20.0%) | 30/113 (26.5%) | 22/75 (29.3%) | 52,330 / 57,560 |
| json_ld | 27/83 (32.5%) | 3/30 (10.0%) | 30/113 (26.5%) | 19/75 (25.3%) | 1,683 / 717 |
| microdata_rdfa | 0/83 (0.0%) | 10/30 (33.3%) | 10/113 (8.8%) | 8/75 (10.7%) | — / 3,337 |
| meta | 56/83 (67.5%) | 27/30 (90.0%) | 83/113 (73.5%) | 58/75 (77.3%) | 1,157 / 182 |
| robots | 63/83 (75.9%) | 24/30 (80.0%) | 87/113 (77.0%) | 59/75 (78.7%) | 1,394 / 243 |
| sitemap | 45/83 (54.2%) | 18/30 (60.0%) | 63/113 (55.8%) | 44/75 (58.7%) | 22,084 / 1,282 |
| feeds | 1/83 (1.2%) | 8/30 (26.7%) | 9/113 (8.0%) | 7/75 (9.3%) | 160 / 144 |
| api_specs | 4/83 (4.8%) | 0/30 (0.0%) | 4/113 (3.5%) | 3/75 (4.0%) | 822 / — |
| well_known | 49/83 (59.0%) | 9/30 (30.0%) | 58/113 (51.3%) | 37/75 (49.3%) | 1,168 / 1,119 |
| forms | 31/83 (37.3%) | 17/30 (56.7%) | 48/113 (42.5%) | 32/75 (42.7%) | 461 / 875 |
| dom | 74/83 (89.2%) | 30/30 (100.0%) | 104/113 (92.0%) | 68/75 (90.7%) | 2,847 / 2,049 |
| accessibility | 78/83 (94.0%) | 30/30 (100.0%) | 108/113 (95.6%) | 71/75 (94.7%) | 260,155 / 504,119 |
| js_hints | 27/83 (32.5%) | 9/30 (30.0%) | 36/113 (31.9%) | 24/75 (32.0%) | 2,367,742 / 1,191,378 |

Size semantics: network = successfully decoded captured JSON body bytes, alongside separately recorded observed response counts/decoded event bytes; hydration/JSON-LD = serialized payload bytes; microdata/meta/forms/feeds = extracted JSON bytes; robots/sitemap/specs/well-known = bounded HTTP body bytes; DOM = UTF-8 `document.body.innerText`; accessibility = serialized full CDP AX reply, with semantic-text bytes separately recorded; JS = bytes scanned from up to three refetched bundles, not the endpoint-literal sample size. No cross-source byte sum is meaningful.

## Answer-coverage proxy

Strip all URLs from each goal, lowercase ASCII words and digit/version tokens, drop the fixed stopword/instruction list in `terms()` in the Rust example, then deduplicate/sort. This is a reproducible noun/number approximation, **not a POS tagger**: adjectives/remaining verbs can survive, inflections are not stemmed, and number words in the instruction list are dropped. Match exact tokens in the saved source sample, never substrings. No expected-answer fields or task keywords influence collection/sampling. Each source stores matched terms, denominator, fraction, and any/half/all booleans per task. Mean fraction is macro-averaged over all tasks in that suite (unavailable samples count zero). An empty term set counts zero, never full coverage.

Samples: first 16 KiB per content item, first 64 KiB total per source; DOM and AX semantic text use first 64 KiB directly. Order is DOM order or stable request-ID order where possible; async probe completion order may vary. JS samples contain matched endpoint literals, so their lexical coverage measures routing hints rather than answers. AX samples omit role/ID/property boilerplate. Samples are deliberately task-independent and can miss relevant tail content.

### omw-easy (83 tasks)

| Source | Mean matched-term fraction | Any term | At least half | All terms |
|---|---:|---:|---:|---:|
| network | 16.2% | 26/83 (31.3%) | 13/83 (15.7%) | 4/83 (4.8%) |
| hydration | 8.7% | 18/83 (21.7%) | 8/83 (9.6%) | 0/83 (0.0%) |
| json_ld | 6.3% | 15/83 (18.1%) | 5/83 (6.0%) | 0/83 (0.0%) |
| microdata_rdfa | 0.0% | 0/83 (0.0%) | 0/83 (0.0%) | 0/83 (0.0%) |
| meta | 10.3% | 29/83 (34.9%) | 7/83 (8.4%) | 0/83 (0.0%) |
| robots | 7.9% | 27/83 (32.5%) | 4/83 (4.8%) | 0/83 (0.0%) |
| sitemap | 10.0% | 20/83 (24.1%) | 10/83 (12.0%) | 0/83 (0.0%) |
| feeds | 0.0% | 0/83 (0.0%) | 0/83 (0.0%) | 0/83 (0.0%) |
| api_specs | 0.5% | 2/83 (2.4%) | 0/83 (0.0%) | 0/83 (0.0%) |
| well_known | 5.3% | 21/83 (25.3%) | 1/83 (1.2%) | 0/83 (0.0%) |
| forms | 2.4% | 9/83 (10.8%) | 0/83 (0.0%) | 0/83 (0.0%) |
| dom | 29.7% | 49/83 (59.0%) | 26/83 (31.3%) | 5/83 (6.0%) |
| accessibility | 31.6% | 51/83 (61.4%) | 26/83 (31.3%) | 6/83 (7.2%) |
| js_hints | 1.1% | 5/83 (6.0%) | 0/83 (0.0%) | 0/83 (0.0%) |

### tasks (30 tasks)

| Source | Mean matched-term fraction | Any term | At least half | All terms |
|---|---:|---:|---:|---:|
| network | 3.2% | 2/30 (6.7%) | 1/30 (3.3%) | 0/30 (0.0%) |
| hydration | 7.0% | 5/30 (16.7%) | 2/30 (6.7%) | 0/30 (0.0%) |
| json_ld | 2.0% | 3/30 (10.0%) | 0/30 (0.0%) | 0/30 (0.0%) |
| microdata_rdfa | 4.0% | 3/30 (10.0%) | 1/30 (3.3%) | 0/30 (0.0%) |
| meta | 13.9% | 8/30 (26.7%) | 3/30 (10.0%) | 2/30 (6.7%) |
| robots | 1.9% | 2/30 (6.7%) | 0/30 (0.0%) | 0/30 (0.0%) |
| sitemap | 5.3% | 7/30 (23.3%) | 0/30 (0.0%) | 0/30 (0.0%) |
| feeds | 0.0% | 0/30 (0.0%) | 0/30 (0.0%) | 0/30 (0.0%) |
| api_specs | 0.0% | 0/30 (0.0%) | 0/30 (0.0%) | 0/30 (0.0%) |
| well_known | 0.0% | 0/30 (0.0%) | 0/30 (0.0%) | 0/30 (0.0%) |
| forms | 4.5% | 5/30 (16.7%) | 0/30 (0.0%) | 0/30 (0.0%) |
| dom | 49.3% | 27/30 (90.0%) | 16/30 (53.3%) | 4/30 (13.3%) |
| accessibility | 53.8% | 27/30 (90.0%) | 19/30 (63.3%) | 5/30 (16.7%) |
| js_hints | 0.7% | 1/30 (3.3%) | 0/30 (0.0%) | 0/30 (0.0%) |

### Sensitivity: normally loaded visits only

This removes detected challenge pages, HTTP failures, and navigation/snapshot failures. It does not prove the remaining pages are complete or genuine. Challenge detection is a title/first-1,500-character heuristic and can miss blocks or flag ordinary mentions of CAPTCHA.

| Source | Present / normally loaded | Mean matched-term fraction | Visits adding terms beyond network | Visits adding terms beyond DOM |
|---|---:|---:|---:|---:|
| network | 40/78 (51.3%) | 17.9% | 0 | 16 |
| hydration | 30/78 (38.5%) | 11.9% | 13 | 5 |
| json_ld | 30/78 (38.5%) | 7.4% | 11 | 5 |
| microdata_rdfa | 10/78 (12.8%) | 1.5% | 2 | 2 |
| meta | 75/78 (96.2%) | 16.3% | 24 | 8 |
| robots | 70/78 (89.7%) | 6.9% | 14 | 4 |
| sitemap | 51/78 (65.4%) | 10.2% | 14 | 9 |
| feeds | 9/78 (11.5%) | 0.0% | 0 | 0 |
| api_specs | 3/78 (3.8%) | 0.5% | 2 | 1 |
| well_known | 44/78 (56.4%) | 4.5% | 10 | 4 |
| forms | 48/78 (61.5%) | 4.3% | 10 | 1 |
| dom | 78/78 (100.0%) | 49.4% | 65 | 0 |
| accessibility | 78/78 (100.0%) | 52.3% | 65 | 10 |
| js_hints | 33/78 (42.3%) | 1.2% | 1 | 0 |

## Compiler priorities

The current compiler reads recorded JSON and `html-lift` documents/XHR/fetches (`recording.rs`, `template::response_value`, `ssr::lift_html`), infers schemas/row shapes, and gates generated GET/GraphQL-query replay. HTML lift already extracts title/headings/links/tables/text blocks and suppresses scripts. The DOM sample here is rendered visible text, so it is only an approximate baseline for that existing static HTML lift. Source presence does not establish replay safety, endpoint parameter semantics, or answer correctness.

Ranked additions and provisional relative weights follow below. Weights are engineering priors on candidate answer-bearing evidence, not calibrated probabilities, and never override provenance or existing replay guards.

1. **Hydration payloads first; initial content weight 1.0 when parsed and tied to the page entity.** OMW 24/83 (28.9%), Tasks 6/30 (20.0%); mean term coverage 8.7% / 7.0%; adds terms beyond rendered DOM on 5/78 normally loaded visits. They contain typed, page-local records that the current HTML lift deliberately skips. Start with JSON script/global payloads, then framework-specific streaming decoders; do not treat arbitrary bootstrap program text as a parsed data record. Hidden payload fields are a concrete incremental signal, although lexical matches do not prove answers.

2. **JSON-LD, then microdata/RDFa; weight 0.9 for an entity matching the task.** JSON-LD: OMW 27/83 (32.5%), Tasks 3/30 (10.0%); mean term coverage 6.3% / 2.0%; adds terms beyond rendered DOM on 5/78 normally loaded visits. Microdata/RDFa: OMW 0/83 (0.0%), Tasks 10/30 (33.3%); mean term coverage 0.0% / 4.0%; adds terms beyond rendered DOM on 2/78 normally loaded visits. These are cheap, explicit schemas with compact entities. The latter is sparse and concentrated in the toy book/quote tasks, so ship the JSON-LD extractor first. Preserve entity type, scope and relation to the current page; organization/website boilerplate deserves less weight than a matching Product/Recipe/Event/Article.

3. **Form structure; weight 0.5 as navigation/parameter evidence, zero as evidence of a submitted result.** OMW 31/83 (37.3%), Tasks 17/30 (56.7%); mean term coverage 2.4% / 4.5%; adds terms beyond rendered DOM on 1/78 normally loaded visits. Field names/types and methods can expose search/filter parameters without interpreting bundles, especially in the local suite. Retain read/write method and action provenance; discovery of a form does not authorize submission, establish final state, or prove the resulting endpoint replayable.

4. **Meta/OpenGraph as a cheap supplement; weight 0.25, raise only for a precise matching title/entity.** OMW 56/83 (67.5%), Tasks 27/30 (90.0%); mean term coverage 10.3% / 13.9%; adds terms beyond rendered DOM on 8/78 normally loaded visits. Reach is broad and extraction cost tiny, but repeated brand/SEO/social descriptions produce easy false positives. Use it to identify the page and propose candidates, then confirm against primary payload/visible content; its reach alone should not outrank data records.

5. **Sitemaps and robots as bounded route discovery; answer weight 0, discovery priority 0.5 for sitemaps and 0.1 for robots.** Sitemaps: OMW 45/83 (54.2%), Tasks 18/30 (60.0%); mean term coverage 10.0% / 5.3%; adds terms beyond rendered DOM on 9/78 normally loaded visits. Robots: OMW 63/83 (75.9%), Tasks 24/30 (80.0%); mean term coverage 7.9% / 1.9%; adds terms beyond rendered DOM on 4/78 normally loaded visits. They expose vocabulary/routes beyond the start page; sitemap indexes are often maps of other maps. Do not compile URL strings or robots directives as answer rows. Expand selected task-related URLs in a later measurement to test whether route discovery actually improves task success.

6. **Published API specs/plugin manifests and feed discovery: opportunistic rather than universal probing; answer weight 0, discovery priority 0.3.** API artifacts: OMW 4/83 (4.8%), Tasks 0/30 (0.0%); mean term coverage 0.5% / 0.0%; adds terms beyond rendered DOM on 1/78 normally loaded visits. Feeds: OMW 1/83 (1.2%), Tasks 8/30 (26.7%); mean term coverage 0.0% / 0.0%; adds terms beyond rendered DOM on 0/78 normally loaded visits. Distinguish a plugin descriptor from a fetched schema and a feed URL from fetched entries. Resolve advertised schemas/feeds only within a separately bounded, provenance-preserving follow-up. Spec existence does not establish anonymous access, auth availability, or replay safety. Security.txt/assetlinks are controls, not task APIs.

7. **JS bundle hints last; answer weight 0, discovery priority 0.05.** OMW 27/83 (32.5%), Tasks 9/30 (30.0%); mean term coverage 1.1% / 0.7%; adds terms beyond rendered DOM on 0/78 normally loaded visits. Expensive bundle reads and heuristic literal matches can find endpoints, but this run's samples add little task vocabulary. Do not synthesize requests from a string match; require an observed call or a validated published contract first.

**Preserve the current JSON/HTML path as the baseline.** A successful observed, relevant JSON response keeps weight 1.0; HTML/visible content stays high (0.85), rather than being displaced by indirect artifacts. AX names can supplement visible text when available, but the serialized AX byte count includes large protocol overhead. Weights need later calibration against ground-truth answer extraction and measured task completion; this census cannot supply calibrated ranking probabilities.

## Supporting measurements

- Network: 792 JSON-MIME/GraphQL candidates observed; 722 complete parseable JSON bodies retained, containing 3,165 root/immediate-child arrays (19,199 elements; nested arrays are not counted). 38 rejected-body diagnostics across 19 visits retain the first 2 KiB, size and parser error. Rejected bodies do not enter network answer coverage.
- **Existing-source decoder gap:** 7 OMW visits on 3 hosts returned bodies beginning with the XSSI prefix `)]}'`. Google Finance samples additionally show decimal length frames and nested `wrb.fr` payload strings. These are not absent network data; ordinary JSON parsing rejects them. A follow-up framed-JSON decoder measurement should precede speculative bundle endpoint execution. This run did not decode them or validate any answer from them.
- Hydration item kinds: {'bootstrap_script': 186, 'global': 10, 'inline_json': 39}. Counts are serialized artifacts and can duplicate one logical payload. Some inline JSON is configuration, not task data. Framework flags/markers prove detection, not full decoding.
- Sitemap bodies: 80 valid bounded XML documents, 44,258 `<url>` entries and 14,453 child-sitemap references. Counts include duplicate observations across tasks and are lower bounds for truncated/indexed/compressed maps.
- API artifact breakdown: **0 fetched schemas/introspection results; 4 plugin-manifest observations** across 3 start URLs (Thumbtack, CoinMarketCap, Coursera). The `api_specs` table includes manifest discovery; these are pointers to YAML specs, which were not fetched. No result demonstrates usable schema coverage. Generic well-known reach largely reflects security.txt/assetlinks.
- GraphQL introspection: 3 failed GET-query attempts: `https://gqlr.flightaware.com/v1/graphql` → 403; `https://www.coursera.org/graphql-gateway` → error sending request for url (https://www.coursera.org/graphql-gateway?query=query+CensusIntrospection+%7B+__schema+%7B+queryType+%7B+name+%7D+types+%7B+name+kind+fields+%7B+name+%7D+%7D+%7D+%7D): operation timed out; `https://app.thumbtack.com/graphql` → 405. GET-only probing cannot conclude that POST introspection is unavailable; the 405 endpoint specifically needs a query-only POST follow-up. No mutations were issued.
- Forms: 141 form observations ({'GET': 130, 'POST': 11}); the 30-task suite repeats toy form pages, so task-weighted reach overstates general-site reach.
- Bundles: 233 successfully refetched/scanned bodies, 119,727,812 scanned bytes, 200 matching quoted literals; category totals `/api/`=146, `graphql`=29, `.json?`=25 (categories may overlap). Bundles with zero hints still contribute scan bytes but do not make `js_hints` present.
- AX semantic text median: 6,726 bytes across 112 successful snapshots. Compare this with the much larger serialized AX medians above before budgeting model context; the raw AX/DOM byte ratio mostly measures serialization overhead, not information gain.

## Collection bounds and caveats

- Main-frame CDP session plus same-process frames; out-of-process iframe/worker traffic is not auto-attached. Fetch/XHR JSON MIME and observed GraphQL URLs count as network candidates. Up to 64 complete bodies ≤1 MiB are decoded per visit; non-JSON, base64, missing, oversized, or still-pending bodies are explicit partial results. No response headers, cookies, POST bodies, or form values are saved.
- Navigation command gets 6 seconds; observation stops after at least 3 seconds and 900 ms without a relevant request start, or 9 seconds total, then `Page.stopLoading`. This is a bounded loading window, not proof of network idle or full hydration. DOM and AX snapshots each get 2 seconds. Combined work gets 19 seconds plus up to 900 ms context cleanup; cancellations and unavailable sources remain explicit.
- Hydration checks named globals (`__NEXT_DATA__`, `__NUXT__`, `__INITIAL_STATE__`, `__APOLLO_STATE__`, `__RELAY`/store, Remix/React Router contexts, SvelteKit-prefixed globals), inline application/json, framework bootstrap markers including Next flight, and Astro island props. This does not execute embedded code or decode every framework's streamed/encoded wire format. Serialized globals and inline representations can duplicate the same logical data. Page code could already have deleted state.
- JSON-LD is sampled verbatim with a JSON-validity flag; microdata/RDFa uses typed scopes and descendant properties plus standalone RDFa properties, capped at 100 properties/scope. It is a shallow census, not a standards-complete semantic parser. Meta includes named/property metadata, not just OpenGraph. Forms include method/action and field names/types/labels, never entered values.
- Independent anonymous host GET probes use the task's original origin (redirects up to three hops), a census User-Agent, four-second timeout, and 1 MiB streaming body cap. These can differ from Chrome in cookies, TLS fingerprint, compression handling, bot gating, and redirect behavior. Robots and sitemap content is not used as a grant to crawl anything else. `/sitemap.xml` plus up to two sorted `Sitemap:` URLs from robots are fetched, no recursive sitemap-index expansion; URL versus child-sitemap counts are separate. Counts from truncated XML are lower bounds. Compressed sitemap bodies are not decompressed by this build.
- API probes: `/openapi.json`, `/swagger.json`, `/.well-known/openapi.json`, `/.well-known/ai-plugin.json`; also `/.well-known/security.txt` and `/.well-known/assetlinks.json` as discovery controls, and up to four observed well-known links. A directory wildcard cannot be enumerated; other well-known resources remain untested. API presence requires an OpenAPI/Swagger/plugin JSON marker or a successful schema-introspection result; security/assetlinks content belongs to `well_known`, not API specs. HTML fallbacks are rejected. Up to six sorted observed GraphQL/extra well-known targets get bounded GET **query-only** introspection (`__schema` type/field names). Missing or disabled introspection does not mean no API exists. GraphQL endpoints without `graphql` in their path can be missed.
- Feeds are advertised RSS/Atom link tags and samples of their URL/title/type; feed bodies are not fetched. JS URLs come from observed Script requests plus live script tags. The largest three are ranked by observed decoded `Network.dataReceived` bytes (zero/missing estimates sort by URL), anonymously refetched, and scanned over at most 1 MiB each. Case-sensitive quote-delimited string heuristics search `/api/`, `graphql`, and `.json?` with ≤240 surrounding characters on either side; counts can include non-endpoints and miss templates, computed/escaped/minified/split strings. Largest-by-observed-size can differ from largest true bundle. This is discovery evidence, not an API invocation contract.
- Homepage coverage is not task completion: many tasks require navigating, filtering, logging in, or mutating form state. A query term appearing in menus, consent copy, metadata, a sitemap URL, or a telemetry response is a false positive for answer availability. Dynamic counts and dates are not validated. Repeated URLs and the toy form-heavy local suite skew task-weighted rates. Anti-bot/location/network conditions and fixed-time/sample caps lower detection. No conclusion of absence applies beyond this run, origin, and probe set.

## Failures, incomplete collection, and raw evidence

| Suite | ID | Start URL | Load outcome | Cause/evidence |
|---|---|---|---|---|
| omw-easy | 180ed2ec377ef3a4af9035a21522091a | https://umich.edu/ | challenge | challenge/block text detected; title: Just a moment...; HTTP 403 |
| omw-easy | 005be9dd91c95669d6ddde9ae667125c | https://www.qatarairways.com/ | challenge | challenge/block text detected; title: Access Denied; HTTP 403 |
| omw-easy | 20a460a8fe1971b84411c5b1e6ac4186 | https://www.stubhub.com/ | failed | empty DOM text after bounded load; title: stubhub.com; HTTP 403 |
| omw-easy | 23204728192da9f73197a613d9681c18 | https://www.mayoclinic.org/ | challenge | challenge/block text detected; title: Access Denied; HTTP 403 |
| omw-easy | 2532fd402d3c741b79894e6ff2269f53 | https://www.thumbtack.com/ | failed | empty DOM text after bounded load; title: Thumbtack / Care for Your Home / Find Local Pros & Reviews; HTTP 200 |
| omw-easy | 26810ed9c123a62992e3eed31db3c5ee | https://www.accuweather.com/ | challenge | challenge/block text detected; title: Access Denied; HTTP 403 |
| omw-easy | 29526b17a32485742b5ab63507e99417 | https://www.drugs.com/ | challenge | challenge/block text detected; title: Access Denied; HTTP 403 |
| omw-easy | 271b36efd4346721b5542488ff997042 | https://www.bestbuy.com/ | failed | empty DOM text after bounded load; title: ; HTTP 0 |
| omw-easy | 3621b099326c7aebd2e2dac6be3b52d1 | https://www.nvidia.com/ | failed | DOM snapshot unavailable (2 s limit): Err(Elapsed(())) |
| omw-easy | 4091bdd3fa64a5b0d912bc08eaf9c824 | https://new.mta.info/ | challenge | challenge/block text detected; title: Access Denied; HTTP 403 |
| omw-easy | 47b93b9e649eadeb8d96a6e3df715c2d | https://www.mayoclinic.org/ | challenge | challenge/block text detected; title: Access Denied; HTTP 403 |
| omw-easy | 4e0f5561a76478da87995dee00b09572 | https://www.accuweather.com/ | challenge | challenge/block text detected; title: Access Denied; HTTP 403 |
| omw-easy | 561693d6eec7bbfba3fefe9e4b26decb | https://www.marriott.com/ | challenge | challenge/block text detected; title: Access Denied; HTTP 403 |
| omw-easy | 5e1b8254c123c80178cc28e0afdb14f0 | https://seatgeek.com/ | failed | empty DOM text after bounded load; title: seatgeek.com; HTTP 403 |
| omw-easy | 627f7a18d85f29a687234f1ade4585c2 | https://www.nba.com/ | challenge | challenge/block text detected; title: Access Denied; HTTP 403 |
| omw-easy | 75a1b5dcd2c28508a971d98d51fe5767 | https://www.allrecipes.com/ | failed | empty DOM text after bounded load; title: Just a moment...; HTTP 403 |
| omw-easy | 783ce6a3499fa7cf25bc12f8f0ecbbbb | https://www.mayoclinic.org/ | challenge | challenge/block text detected; title: Access Denied; HTTP 403 |
| omw-easy | 7b182a5087347d494b48a29dbc0f1d3e | https://www.adoptapet.com/ | http_error | HTTP 403; title: ERROR: The request could not be satisfied |
| omw-easy | 6db4a0e346976f2729ba9afcd3208941 | https://www.fedex.com/en-us/home.html | failed | empty DOM text after bounded load; title: ; HTTP 0 |
| omw-easy | 853afd530c72f4b00ffc32ae854efaf8 | https://www.accuweather.com/ | challenge | challenge/block text detected; title: Access Denied; HTTP 403 |
| omw-easy | 92160852a6bbbc165cee4e14ab0b1d59 | https://www.ups.com/ | failed | navigation error: net::ERR_ABORTED |
| omw-easy | 96afb3c51146b0c2a9c55f039a5ea6d6 | https://www.merriam-webster.com/ | challenge | challenge/block text detected; title: Just a moment...; HTTP 403 |
| omw-easy | 9829f3087ab1f9c8eba6b6dd2b831d25 | https://www.nba.com/ | challenge | challenge/block text detected; title: Access Denied; HTTP 403 |
| omw-easy | 99daaed9a83c266341d28aa40067d376 | https://boardgamegeek.com/ | http_error | HTTP 403; title: Attention Required! / Cloudflare |
| omw-easy | 9c97bab9c2abfb90a426cbe9addae8d0 | https://www.macys.com/ | challenge | challenge/block text detected; title: Access Denied - Macy's; HTTP 403 |
| omw-easy | 9ef1a8972f375db59c0e6329e11b7939 | https://www.landwatch.com/ | challenge | challenge/block text detected; title: Access Denied; HTTP 403 |
| omw-easy | 9f1cba613830ca1c6a58f9498c06e679 | https://www.redfin.com/ | http_error | HTTP 429; title: Are You a Robot? / Redfin |
| omw-easy | a172a5d9ffaf5ef02bd550ec4fe24e6d | https://www.drugs.com/ | challenge | challenge/block text detected; title: Access Denied; HTTP 403 |
| omw-easy | bbbc243b4f18a7a897f0bc84e11d293f | https://www.nba.com/ | challenge | challenge/block text detected; title: Access Denied; HTTP 403 |
| omw-easy | c3307a70bb12ebf56cc9ec926b368f15 | https://www.drugs.com/ | challenge | challenge/block text detected; title: Access Denied; HTTP 403 |
| omw-easy | c521933dad9c0ef9f1dfa2f38b8e4405 | https://www.accuweather.com/ | challenge | challenge/block text detected; title: Access Denied; HTTP 403 |
| omw-easy | cad62d2be0c53f08a416457486b3db23 | https://www.adoptapet.com/ | http_error | HTTP 403; title: ERROR: The request could not be satisfied |
| omw-easy | d7c955b47af68e01766fa86d0bee08a7 | https://www.apartments.com/ | challenge | challenge/block text detected; title: Access Denied; HTTP 403 |
| omw-easy | f00e7accfb4a5e09680bdb326e6274ad | https://www.accuweather.com/ | challenge | challenge/block text detected; title: Access Denied; HTTP 403 |
| omw-easy | f2097f92a10d42a842c14179f422311e | https://www.bestbuy.com/ | failed | empty DOM text after bounded load; title: ; HTTP 0 |

Per-source completeness (partial includes any bounded probe failure, even when some content was found):

| Source | Measured | Partial | Unmeasured | Sample at 64 KiB cap |
|---|---:|---:|---:|---:|
| network | 88 | 25 | 0 | 16 |
| hydration | 112 | 0 | 1 | 2 |
| json_ld | 112 | 0 | 1 | 0 |
| microdata_rdfa | 112 | 0 | 1 | 0 |
| meta | 112 | 0 | 1 | 0 |
| robots | 95 | 18 | 0 | 0 |
| sitemap | 76 | 37 | 0 | 0 |
| feeds | 112 | 0 | 1 | 0 |
| api_specs | 72 | 41 | 0 | 0 |
| well_known | 79 | 34 | 0 | 0 |
| forms | 112 | 0 | 1 | 0 |
| dom | 112 | 0 | 1 | 0 |
| accessibility | 112 | 1 | 0 | 3 |
| js_hints | 108 | 5 | 0 | 0 |

Elapsed maximum: 12,136 ms. Lost CDP events: 0. Context-cleanup failures: 0. Work-deadline errors: 0.

Raw files: `sites.jsonl` (one row/task visit, all source samples, sizes, task terms, per-source matches, HTTP/probe errors, network arrays, scripts, forms), `run.json` (browser/version/limits/base revision), `summary.json` (recomputed aggregates). No provider keys or authenticated profile were used. Public content may still contain site-generated identifiers; snapshots are measurements, not vetted datasets.

## Reproduce

From the census worktree:

```sh
mkdir -p .local/data .local/state .local/run
export XDG_DATA_HOME="$PWD/.local/data" XDG_STATE_HOME="$PWD/.local/state" XDG_RUNTIME_DIR="$PWD/.local/run"
export WEBJIT_CHROMIUM="$(command -v chromium)" WEBJIT_JIT=0
cargo build --release
cargo build --release -p webjit-jit --example census
target/release/webjit browser start --headless
# Set WEBJIT_CDP to the explicit loopback endpoint printed by browser status.
# The tool refuses 19222 and browsers containing existing nonblank pages.
export WEBJIT_CDP=http://127.0.0.1:PORT
target/release/examples/census
target/release/webjit browser stop
uv run bench/census-report.py
```

Optional `CENSUS_LIMIT=4` and an output-directory argument run a pilot; they are not used for the final 113-row dataset. The report generator is offline and rejects missing/duplicate tasks, over-budget visits, oversized samples, or unconfirmed context cleanup. Stop the owned browser even if a run fails.

## Validation

- `cargo build --release` — passed; product source/manifests/lockfile unchanged.
- `cargo build --release -p webjit-jit --example census` — passed.
- `cargo test --workspace --release` — 197 passed, 0 failed, 78 ignored (live/provider-dependent tests remain opt-in).
- `cargo test --release -p webjit-jit --example census` — 3 passed: URL/instruction removal and exact-token matching; root/immediate array and sitemap counts; task-independent UTF-8 sample bounds.
- `cargo clippy --workspace --all-targets -- -D warnings` — passed. Cargo still emits the existing manifest warning that `webjit` and `wj` share `cli/src/main.rs`.
- `cargo fmt --all --check`; `git diff --check` — passed.
- `WEBJIT_JIT=0 WEBJIT_CDP=http://127.0.0.1:35817 target/release/examples/census` — 113 rows, no work deadlines, no event loss, all context disposals confirmed. Final dataset uses the diagnostic-complete run; an earlier pilot/run under `.local/` is excluded.
- `uv run bench/census-report.py` — passed dataset invariants and rebuilt both report and summary offline.
- With isolated XDG paths, `target/release/webjit browser stop` and `target/release/webjit browser status` both confirmed `owned browser stopped`. Daily browser port 19222 was never accessed.

Remaining measurement limits are above; no product changes, pushes, merges or PRs were made.
