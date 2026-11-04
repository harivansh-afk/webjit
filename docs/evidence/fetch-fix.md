# Fetch replay correction

Based on `warm-first` at `3110746` (PR #40); this branch targets main as requested.
The default warm-first flag remains off. The frozen tasks, endpoint metadata,
answerability rules and judge are unchanged.

## Diagnosis

All 36 historical generic fetch failures were replayed without a model. Each
owned tab enabled Network, Runtime and Log. `causes.json` correlates request IDs
with `Network.loadingFailed`, console CORS messages, original recording URLs,
methods and header names. It links every call to an original JSONL line. Unrelated
advertising/network failures are excluded from classification.

The first current reproduction had 20 Weather Network calls on a Chrome error
page, 8 missing-ACAO errors, 7 credential/wildcard errors, and one IMDb success.
The original historical run did not preserve Network errors, so current failures
cannot be claimed to identify every historical cause with certainty. Opening the
recorded `/en` first-party document fixes the Weather Network page-origin issue.
One intermediate IMDb recording-page attempt redirected through Amazon SSO; it
was correctly classified as a wrong-origin page, not as a CORS failure.

With recorded headers and valid first-party pages (step 2), 35/36 still failed:
16 `PreflightWildcardOriginNotAllowed`, 11 `WildcardOriginNotAllowed`, and 8
`MissingAllowOriginHeader`. Replaying Pelmorex headers changes its failures from
simple-request CORS checks to preflight checks, without resolving them. There is
no evidence that a missing app header alone explains those failures. All SDK
requests use `credentials: include`; the recordings do not store the original
Fetch/XHR credentials mode, so its exact historical value is unknown. A wildcard
ACAO response works for an uncredentialed page request but fails with `include`.

This measured majority triggered the requested conditional `Agent.fetch` work.
The first native replay succeeded for 31/36. Three Healthgrades calls returned
401 (the recordings have redacted Authorization); two ESPN message calls returned
404. Browser cookies do not recreate JavaScript-supplied bearer authorization.
No auth values, fingerprints or bot-wall evasion were added.

A supplementary final replay on a new profile, navigating directly to recorded
canonical pages, was less reliable: 9/36 succeeded, 20 Weather Network calls had
no valid first-party page, two UM-Dearborn native commands failed without a
preserved underlying error, and the same three 401/two 404 responses remained.
This cold canonical-page probe differs from the answer harness, which first
attempts the site root before its recorded-page fallback. The earlier diagnostic
profile had already been initialized by root navigation.

A subsequent direct CDP probe returned HTTP 200 for both UM-Dearborn endpoints
(96,531 and 79,058 bytes) and successfully navigated to Weather Network `/en`.
The two native-command failures could not be reproduced or precisely classified;
the Rust error wrapper retained only `Agent.fetch`. They remain unresolved, not
silently attributed to CORS or counted as successes. Both diagnostic runs and the
follow-up are retained. These supplementary probes do not replace any benchmark
rows. All returned SDK events in the requested answer repeats and full-split warm
audits were successes or explicit HTTP errors; the 26 full-split warm audits
contain 154 successes and five HTTP errors.


The complete per-task/function cause table follows. Detailed URL/method/header
and console evidence is in `bench/results/fetch-fix/causes.json`.

| Task | Function | Page origin (before → valid) / request origin | Before cause | Step 2 cause | Dropped app headers | Native, initialized profile | Native, cold final profile |
|---|---|---|---|---|---|---|---|
| 180ed2ec377ef3a4af9035a21522091a | detail_giving | https://umich.edu / https://umdearborn.edu | CORS no-header | CORS no-header | none | success | other: no correlated loadingFailed |
| 180ed2ec377ef3a4af9035a21522091a | other_content | https://umich.edu / https://umdearborn.edu | CORS no-header | CORS no-header | none | success | other: no correlated loadingFailed |
| 26a0e5c21c145dd8448aa92f35bec5ea | search_usearch | https://www.healthgrades.com / https://provider-search-api-east-blue.healthgrades.com | CORS no-header | CORS no-header | none | HTTP 401 | HTTP 401 |
| 26a0e5c21c145dd8448aa92f35bec5ea | search_usearch_2 | https://www.healthgrades.com / https://provider-search-api-east-blue.healthgrades.com | CORS no-header | CORS no-header | none | HTTP 401 | HTTP 401 |
| 26a0e5c21c145dd8448aa92f35bec5ea | list_providers | https://www.healthgrades.com / https://zocdoc-api.healthgrades.com | CORS no-header | CORS no-header | none | HTTP 401 | HTTP 401 |
| 4e3f6a538cc1f7321cfc50260db9545d | list_shortterm | chrome-error://chromewebdata → https://www.theweathernetwork.com / https://weatherapi.pelmorex.com | page not on origin | CORS preflight | pelmorex-client, pelmorex-client-version, accept | success | page not on origin |
| 4e3f6a538cc1f7321cfc50260db9545d | list_national | chrome-error://chromewebdata → https://www.theweathernetwork.com / https://contentapi.twnmm.com | page not on origin | CORS preflight | pelmorex-client, pelmorex-client-version | success | page not on origin |
| 4e3f6a538cc1f7321cfc50260db9545d | list_longterm | chrome-error://chromewebdata → https://www.theweathernetwork.com / https://weatherapi.pelmorex.com | page not on origin | CORS preflight | pelmorex-client, pelmorex-client-version | success | page not on origin |
| 4e3f6a538cc1f7321cfc50260db9545d | detail_observation_2 | chrome-error://chromewebdata → https://www.theweathernetwork.com / https://weatherapi.pelmorex.com | page not on origin | CORS preflight | pelmorex-client, pelmorex-client-version | success | page not on origin |
| 4e3f6a538cc1f7321cfc50260db9545d | detail_temperature | chrome-error://chromewebdata → https://www.theweathernetwork.com / https://weatherapi.pelmorex.com | page not on origin | CORS preflight | pelmorex-client, pelmorex-client-version | success | page not on origin |
| 4e3f6a538cc1f7321cfc50260db9545d | list_daily | chrome-error://chromewebdata → https://www.theweathernetwork.com / https://weatherapi.pelmorex.com | page not on origin | CORS preflight | pelmorex-client, pelmorex-client-version | success | page not on origin |
| 4e3f6a538cc1f7321cfc50260db9545d | list_playlists | chrome-error://chromewebdata → https://www.theweathernetwork.com / https://cdn.jwplayer.com | page not on origin | other: CORS wildcard with credentials | none | success | page not on origin |
| 871e7771cecb989972f138ecc373107b | list_shortterm | chrome-error://chromewebdata → https://www.theweathernetwork.com / https://weatherapi.pelmorex.com | page not on origin | CORS preflight | pelmorex-client, pelmorex-client-version, accept | success | page not on origin |
| 871e7771cecb989972f138ecc373107b | detail_temperature | chrome-error://chromewebdata → https://www.theweathernetwork.com / https://weatherapi.pelmorex.com | page not on origin | CORS preflight | pelmorex-client, pelmorex-client-version | success | page not on origin |
| 871e7771cecb989972f138ecc373107b | list_daily | chrome-error://chromewebdata → https://www.theweathernetwork.com / https://weatherapi.pelmorex.com | page not on origin | CORS preflight | pelmorex-client, pelmorex-client-version | success | page not on origin |
| 871e7771cecb989972f138ecc373107b | detail_rating | chrome-error://chromewebdata → https://www.theweathernetwork.com / https://trust.bitsighttech.com | page not on origin | other: CORS wildcard with credentials | none | success | page not on origin |
| 871e7771cecb989972f138ecc373107b | detail_observation | chrome-error://chromewebdata → https://www.theweathernetwork.com / https://weatherapi.pelmorex.com | page not on origin | CORS preflight | pelmorex-client, pelmorex-client-version | success | page not on origin |
| 871e7771cecb989972f138ecc373107b | list_national | chrome-error://chromewebdata → https://www.theweathernetwork.com / https://contentapi.twnmm.com | page not on origin | CORS preflight | pelmorex-client, pelmorex-client-version | success | page not on origin |
| f389398d2eeb29e5571e00439c57eb76 | list_national | chrome-error://chromewebdata → https://www.theweathernetwork.com / https://contentapi.twnmm.com | page not on origin | CORS preflight | pelmorex-client, pelmorex-client-version | success | page not on origin |
| f389398d2eeb29e5571e00439c57eb76 | list_shortterm | chrome-error://chromewebdata → https://www.theweathernetwork.com / https://weatherapi.pelmorex.com | page not on origin | CORS preflight | pelmorex-client, pelmorex-client-version, accept | success | page not on origin |
| f389398d2eeb29e5571e00439c57eb76 | detail_temperature | chrome-error://chromewebdata → https://www.theweathernetwork.com / https://weatherapi.pelmorex.com | page not on origin | CORS preflight | pelmorex-client, pelmorex-client-version | success | page not on origin |
| f389398d2eeb29e5571e00439c57eb76 | list_playlists | chrome-error://chromewebdata → https://www.theweathernetwork.com / https://cdn.jwplayer.com | page not on origin | other: CORS wildcard with credentials | none | success | page not on origin |
| f389398d2eeb29e5571e00439c57eb76 | list_daily | chrome-error://chromewebdata → https://www.theweathernetwork.com / https://weatherapi.pelmorex.com | page not on origin | CORS preflight | pelmorex-client, pelmorex-client-version | success | page not on origin |
| f389398d2eeb29e5571e00439c57eb76 | detail_rating | chrome-error://chromewebdata → https://www.theweathernetwork.com / https://trust.bitsighttech.com | page not on origin | other: CORS wildcard with credentials | none | success | page not on origin |
| f389398d2eeb29e5571e00439c57eb76 | detail_observation | chrome-error://chromewebdata → https://www.theweathernetwork.com / https://weatherapi.pelmorex.com | page not on origin | CORS preflight | pelmorex-client, pelmorex-client-version | success | page not on origin |
| arb-espn | list_content_2 | https://www.espn.com / https://site.web.api.espn.com | other: CORS wildcard with credentials | other: CORS wildcard with credentials | accept | success | success |
| arb-espn | search_result_types | https://www.espn.com / https://site.web.api.espn.com | other: CORS wildcard with credentials | other: CORS wildcard with credentials | none | success | success |
| arb-espn | list_message | https://www.espn.com / https://fcast.espncdn.com | other: CORS wildcard with credentials | other: CORS wildcard with credentials | accept | HTTP 404 | HTTP 404 |
| arb-espn | list_message | https://www.espn.com / https://fcast.espncdn.com | other: CORS wildcard with credentials | other: CORS wildcard with credentials | accept | HTTP 404 | HTTP 404 |
| arb-allrecipes | detail_media | https://www.allrecipes.com / https://cdn.jwplayer.com | other: CORS wildcard with credentials | other: CORS wildcard with credentials | none | success | success |
| arb-allrecipes | list_playlists | https://www.allrecipes.com / https://cdn.jwplayer.com | other: CORS wildcard with credentials | other: CORS wildcard with credentials | none | success | success |
| arb-allrecipes | other_content | https://www.allrecipes.com / https://image6.pubmatic.com | CORS no-header | CORS no-header | none | success | success |
| arb-allrecipes | other_content | https://www.allrecipes.com / https://image6.pubmatic.com | CORS no-header | CORS no-header | none | success | success |
| arb-imdb | search_titles | https://www.imdb.com / https://www.imdb.com | success | success | none | success | success |
| arb-npr | list_playlists | https://www.npr.org / https://cdn.jwplayer.com | other: CORS wildcard with credentials | other: CORS wildcard with credentials | none | success | success |
| arb-wikipedia | detail_wiki | https://www.wikipedia.org / https://en.wikipedia.org | CORS no-header | CORS no-header | none | success | success |

## Runtime behavior and validation

SDK requests restore recorded app headers, dropping cookie, authorization,
redacted values, browser-managed headers and token/secret fields. The page must
match the recorded first-party origin. In-page fallback retains browser CORS,
credentials and referrer policy. The browser-owned path uses the same storage
partition, cookies and isolation context; it validates initial and redirect
origins before transmission, bounds response bodies to 4 MiB and requests to
10 seconds, and refuses results after a page-origin change. Native errors are
not retried through fallback. The runtime's observed-origin and write policies
remain in place. An approved POST is still authorized by the existing SDK checks.

`cargo test` and `cd jit && uv run pytest` pass. The full Rust suite exposed three
old executor fixtures still mocking `js` instead of `fetch`; those fixtures now
exercise the actual fetch response envelope. The headless old-browser fixture
checks recorded custom headers and JSON bodies through capability fallback.
Native acceptance checks CORS contrast, browser cookies, custom headers, Origin
and referrer behavior, secret header filtering, HEAD/POST, the body bound, allowed
redirects, and **zero requests sent** to denied initial/redirect destinations.

The incremental Chromium rebuild required one compile correction (`GURL` for
`ResourceRequest.referrer`). The final 37-step rebuild completed in 74.86 seconds.
The persistent tree includes the existing Agent.act patch as documented in
`chromium/incremental.md`; the versioned change is patch 0003 and its Nix wiring.

## Measurements

<!-- MEASUREMENTS -->

| 38-task answer set | p ≥ 0.90 | Completed accepted | Accepted Judge B | Median wall | Accepted median wall |
|---|---:|---:|---:|---:|---:|
| Historical warm-first | 6/38 | 6/38 | 6/6 | 7.06s | 10.94s |
| answer-1 | 8/38 | 8/38 | 8/8 | 6.64s | 7.33s |
| answer-2 | 10/38 | 10/38 | 10/10 | 7.16s | 9.16s |

Full 83-task split: **26/83 attempted**, **3/83 fired (3.6%)**; accepted Judge B **2/3**, overall Judge B **42/83**, median wall **29.30s**.

The historical warm-first full-split comparator fired 3/83 (3.6%), with accepted Judge B 3/3 and overall Judge B 46/83. This is not a contemporaneous control.

Both final answer repeats and the full split use one fixed binary hash. Each phase starts with a fresh browser profile. The full-split judge, planner and candidate budgets are unchanged. p ≥ 0.90 with failed phrasing is retained in the threshold count and excluded from completed acceptance. Failed/missing judgments count as false.

A preliminary answer run was stopped after the old-browser regression test exposed an error-chain handling defect in capability fallback. Its rows are excluded as a whole; both final repeats were restarted on the corrected binary. No individual task was selectively retried.

Run errors and judge status counts are preserved in `bench/results/fetch-fix/summary.json`.

| SDK outcomes on 38 tasks | Success | Fetch/origin | HTTP errors |
|---|---:|---:|---|
| Historical warm-first | 152 | 36 | {'403': 2} |
| answer-1 | 191 | 0 | {'403': 2, '401': 3, '404': 2} |
| answer-2 | 190 | 0 | {'502': 1, '403': 2, '401': 3, '404': 2} |

<!-- END_MEASUREMENTS -->



## Commands

All edits and measurement drivers were committed and pushed before execution.
Stage revisions and binary hashes are in `build-provenance.json`; the baseline
and step-2 commands below used their corresponding stage builds.
No shared browser was used. All live work used `http://127.0.0.1:19233` with an
owned Wayland profile under `/tmp/bdu-fetch-fix/profile`. The launch script was
copied from `/tmp/bdu-agent-b3/launch.sh`; the native script changes only the binary
and supplies its Nix sandbox path. The OpenAI key is loaded from the requested
file by the measurement driver and is never printed or stored in artifacts.

```sh
git worktree add .worktrees/fetch-fix -b fetch-fix warm-first
cd .worktrees/fetch-fix
sh bench/results/fetch-fix/launch.sh
uv run --project jit python bench/fetch_diagnose.py --binary /home/rathi/Documents/Git/browser-dom-use/.worktrees/warm-first/target/release/bdu --output bench/results/fetch-fix/before.jsonl
uv run --project jit python bench/fetch_diagnose.py --binary /home/rathi/Documents/Git/browser-dom-use/.worktrees/warm-first/target/release/bdu --recorded-page --output bench/results/fetch-fix/before-recorded-page.jsonl
cargo build --release
uv run --project jit python bench/fetch_diagnose.py --binary "$PWD/target/release/bdu" --recorded-page --output bench/results/fetch-fix/step2.jsonl
# After committing/pushing patch 0003 and applying it to the persistent tree:
bash -c 'time -p ./chromium/dev-build.sh'
cargo build --release
# Close the owned browser, then launch the native build on the same owned port.
sh bench/results/fetch-fix/launch-native.sh
uv run --project jit python chromium/verify-fetch.py
uv run --project jit python bench/fetch_diagnose.py --binary "$PWD/target/release/bdu" --recorded-page --output bench/results/fetch-fix/native-initial.jsonl
uv run --project jit python bench/fetch_causes.py
# Restart the owned browser with a fresh profile before each phase:
uv run --project jit python bench/fetch_measure.py --phase answer-1
uv run --project jit python bench/fetch_measure.py --phase answer-2
uv run --project jit python bench/fetch_measure.py --phase on
# Supplementary cold-profile replay and direct follow-up (no model):
uv run --project jit python bench/fetch_diagnose.py --binary "$PWD/target/release/bdu" --recorded-page --output bench/results/fetch-fix/native-final.jsonl
uv run --project jit python bench/fetch_transport_probe.py
uv run --project jit python bench/fetch_archive.py
uv run --project jit python bench/fetch_causes.py
uv run --project jit python bench/fetch_report.py
BDU_TEST_CHROME=/nix/store/xbxz077kh6zk5hkxi0qalnba3b2bv8zv-chromium-149.0.7827.114/bin/chromium cargo test
(cd jit && uv run pytest)
git diff --check
```

The answer phases use the same `LiveAnswer` path as `jit answer`, one session per
site, timeout 40 seconds, Sonnet 5.5 phrasing, and the unchanged `jit_judge_stream.py`
/ `bench/judge.py`. The full split invokes the original harness with `--arms bdu
--repeats 1 --tasks-file bench/omw-easy.json`, `BDU_WARM_FIRST=1`, registry disabled,
verification disabled, whole DSL prompt, and the fixed binary. Each phase freezes
its binary hash; answer manifests also freeze every atlas file. No task-specific
retry or selection is performed.

## Remaining limits

- StubHub bot walls and the five tasks without candidates are unchanged.
- Healthgrades authorization and stale ESPN endpoints remain unresolved. The
  second answer repeat also encountered one transient Cookpad HTTP 502.
- Only the persistent incremental Chromium build was run, not a fresh Nix realization.
- No live flag-off control was requested; comparisons with warm-first are historical.
- Two answer repeats and one full split do not establish the three-repeat merge gate.
- The full split fired 3/83, unchanged from the historical run; accepted Judge B
  was 2/3. The UM-Dearborn warm answer lacked proof of the requested path from the
  starting page. This is not evidence for enabling warm-first by default.
- Two full-split tasks failed before warm evaluation: Weather Network returned
  `ERR_TOO_MANY_REDIRECTS`, and another task timed out during the three-second CDP
  connection probe. The next tasks connected without a restart. Both count as
  failures; neither was retried. Borrowed sessions still do not navigate.
- Recorded navigation mode cannot be used by JavaScript Fetch; fallback uses CORS
  for those documents, while native replay can read them. Absent recording fields
  cannot reconstruct an unknown original credentials or referrer-policy setting.

## Cleanup

The owned browser on port 19233 was stopped; the port is closed and no owned
Chrome processes remain. All six scratch profiles were removed. Shutdown
evidence is recorded in `bench/results/fetch-fix/verification.json`.
