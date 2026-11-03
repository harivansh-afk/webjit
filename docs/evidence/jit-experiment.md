# JIT experiment: typed site SDK arm

This is an exploratory, single-repeat experiment, as requested. It does **not** satisfy
`docs/JIT.md`'s two-repeat reporting minimum or three-repeat default-brief gate. The PR
adds opt-in harness arms; it does not enable an SDK in the default bdu brief.

## Method

`jit-cold` and `jit-warm` use Sonnet 5.5, CPython, and a private build-3 Chromium on
19227. The initial page is opened before planning. The planner receives the goal,
`bdu snapshot -i`, and synchronous host signatures. It returns a complete program
through `run_program`; an exception supplies a traceback, host observations, and a new
brief for at most three re-entries. Program execution has a 60-second wall deadline;
the harness retains its 180-second task deadline. Model generation is outside the
program deadline. The runtime is a guarded CPython prototype, **not a hostile-code
security sandbox**; browser `js` is intentionally powerful.

Clicks/fills/select/key/scroll/read use the existing bdu binary on the private session.
`read_all` and `exists` use its model-free Python program executor. Fetch and JS use
CDP Runtime.evaluate; request capture uses Network events, including available JSON
and HTML bodies up to 1 MiB. Fetch includes page credentials, rejects cross-origin
requests and redirects, permits GET/HEAD and GraphQL queries, and requires a compiler
safety probability above 0.9 for other POSTs. Generated SDK code supplies schema
validation and raises a deopt on mismatch. The planner cannot import networking or
filesystem modules. No benchmark model is used by the host-layer tests.

Warm loads the available host's `sdk.py`, exposes only public typed signatures and
class fields, and counts public SDK function invocations. Missing SDKs produce
`atlas: false`. The atlas was produced concurrently by the compiler job; its coverage
is observational, not proof of the protocol's prior-UI-run provenance requirement.

Judge A uses programs and answers; Judge B additionally uses the same bounded host
observation whitelist as bdu, extended to the two named JIT arms. Full host results
are retained separately in `trace[].host_results`; the judge's existing 4,000-character
per-program bound remains. `jit_judge_stream.py` calls `bench/judge.py:judge_row`
unchanged with four independent clients, appending each result once.

All tasks remain in the denominator, including blocks, startup failures and ungraded
judgments. Calls and tokens below are means over all rows; browser seconds are the
median recorded `env_ms`. Wall includes initial load/planning/execution and excludes
session cleanup. Zero-navigation means a nonempty completed answer and no main-frame
navigation (including same-document navigation) after the initial settled load. It is
not itself a correctness measure; judge-B-passing zero-navigation counts are reported
separately. Historical UI timing is not a simultaneous paired control, and other jobs
were active on this host.

## Pilot and repairs

The ten Easy tasks in `bench/omw-tasks.json` were run and judged first: Judge A **4/10**,
Judge B **0/10**, with one B judgment ungraded. The original text-only planner sometimes
returned prose or pseudo-tool markup. Repair: declare a `run_program` tool and retain
host observations even when the initial brief is large. A live fixture exercised UI
host functions, typed reads, fetch, request capture, and a typed SDK call.

The first full-run launch was stopped after nine HTTP 400 setup failures: this endpoint
rejects forced tool selection for Sonnet 5.5. Those raw and judged rows are preserved
in `jit-api-rejected*`, outside the comparison. Automatic tool selection fixed it.
A separate repaired BBB smoke completed in **8.18 s**, one model call, and passed both
judges. The measured full run was then started from scratch; task outcomes were not
rerun to improve scores.

## Full Easy-83 comparison

| Arm | N | Judge A | Judge B | Median wall s | Median browser s | Mean calls | Mean tokens | Answered, zero navigation |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ui historical repeat 1 | 83 | 42/83 (50.6%) | 40/83 (48.2%) | 26.36 | 4.98 | 6.00 | 79974 | not recorded |
| jit-cold | 83 | 19/83 (22.9%) | 12/83 (14.5%) | 18.92 | 6.67 | 1.47 | 10967 | 14/83 (16.9%) |

Cold median wall was **28.2% lower**, but Judge B fell from 40/83 to 12/83. This does not support replacing UI with this arm. Cold used 122 model calls and 910,267 planner tokens in total. Of 41 one-call runs, only 4 passed Judge B. All 14 completed zero-navigation answers failed Judge B.

## Warm: fixed 32-task subset

The cutoff inventory contains 12 hosts and 32 matching Easy tasks; see `bench/results/jit-atlas-cutoff.json` and `jit-warm-tasks.json`. Host selection was fixed when cold completed. SDK files remained external and could evolve; every warm row preserves the exact SDK source it executed.

| Arm | N | Judge A | Judge B | Median wall s | Median browser s | Mean calls | Mean tokens | Answered, zero navigation |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ui historical matched subset | 32 | 19/32 (59.4%) | 18/32 (56.2%) | 23.43 | 5.17 | 5.66 | 68502 | not recorded |
| jit-cold matched subset | 32 | 8/32 (25.0%) | 4/32 (12.5%) | 17.73 | 6.86 | 1.47 | 11469 | 4/32 (12.5%) |
| jit-warm | 32 | 11/32 (34.4%) | 5/32 (15.6%) | 15.91 | 6.23 | 1.38 | 24913 | 5/32 (15.6%) |

The first six warm rows exposed a newer compiler contract requiring `lift_html`, absent from the original spec. They are retained in `jit-warm-adapter-missing*` (six raw rows, five completed judgments), excluded from the final warm table. A matching server-rendered HTML adapter was added and tested against the compiler's actual Qatar SDK before restarting this same subset. This is an implementation repair, not a favorable-outcome rerun. The runtime continues rejecting cross-origin SDK fetches even where the compiler admitted an origin seen in traffic.

Cold: 14/83 completed answers without further navigation; 0/83 also passed Judge B. 41/83 used one model call; 4/83 both used one call and passed B. SDK loaded on 0/83 tasks; SDK invoked on 0/83, with 0 SDK calls.

Warm: 5/32 completed answers without further navigation; 0/32 also passed Judge B. 20/32 used one model call; 2/32 both used one call and passed B. SDK loaded on 31/32 tasks; SDK invoked on 6/32, with 8 SDK calls.

## What the model did

| Arm | Tasks calling fetch | Tasks calling requests | Tasks calling js | SDK calls |
|---|---:|---:|---:|---:|
| cold | 19/83 | 3/83 | 50/83 | 0 |
| warm | 10/32 | 0/32 | 18/32 | 8 |

Cold used direct DOM JavaScript far more often than request discovery. Fetch often probed guessed page/API URLs or downloaded HTML; the successful AccuWeather example used a real autocomplete API, then navigated to satisfy a UI-oriented goal. Fetch and SDK availability alone did not make these tasks reliably one-call or navigation-free.

## Failures and limits

- cold: 6 execution/setup failures; 8 rows marked blocked/ineligible. Judge states: `{"judge_a": {"graded": 76, "incomplete": 6, "ungraded": 1}, "judge_b": {"graded": 75, "incomplete": 6, "ungraded": 2}}`.
- cold recovery errors: 29 × `NameError: name 're' is not defined. Did you forget to import 're'`; 7 × `NameError: name 'json' is not defined. Did you forget to import 'json'`; 2 × `RuntimeError: Error: action failed: actor kTargetNodeInteractionPointObscured: The element's interaction point is obscured by other elements.`; 2 × `subprocess.TimeoutExpired: Command '['/home/rathi/Documents/Git/browser-dom-use/target/release/bdu', 'get', 'text', 'document']' timed out after 30 seconds`; 1 × `NameError: name 'next' is not defined`; 1 × `ValueError: catch Exception explicitly; bare except is forbidden`; 1 × `ValueError: only json, re, math imports allowed`; 1 × `    action failed: actor kTargetNodeInteractionPointObscured: The element's interaction point is obscured by other elements.`; 1 × `ValueError: private attributes forbidden`.
- warm: 1 execution/setup failures; 2 rows marked blocked/ineligible. Judge states: `{"judge_a": {"graded": 31, "incomplete": 1}, "judge_b": {"graded": 31, "incomplete": 1}}`.
- warm recovery errors: 5 × `NameError: name 're' is not defined. Did you forget to import 're'`; 3 × `NameError: name 'json' is not defined. Did you mean: '_json'? Or did you forget to import 'json'`; 3 × `ValueError: fetch must be same-origin`; 1 × `RuntimeError: Error: action failed: actor kTargetNodeInteractionPointObscured: The element's interaction point is obscured by other elements.`; 1 × `subprocess.TimeoutExpired: Command '['/home/rathi/Documents/Git/browser-dom-use/target/release/bdu', '--json', 'program', '--lang', 'py']' timed out after 30 seconds`.

Cold failures include CDP connection failures and snapshot timeouts, guessed/irrelevant links, incomplete constraint checks, and blocks. Missing `re`/`json` imports generated many avoidable re-entries; the runtime correctly requires the model to import them. The restricted builtin set also caused one `next` failure; safe iteration builtins were added and regression-tested after both measured processes had loaded their code. Those rows were not rerun. Only bounded excerpts reach Judge B; full raw host results remain available for audit. No scores were recomputed from a more generous evidence window.

## Three actual programs

### A useful fetch: AccuWeather autocomplete

Task `4e0f5561a76478da87995dee00b09572`. Judge A: True; B: True.

```python
import json, re
loc = None
try:
    r = fetch("https://www.accuweather.com/web-api/autocomplete?query=Florida%20City&language=en-us")
    if isinstance(r, str):
        r = json.loads(r)
    for it in r:
        if "Florida City" in json.dumps(it):
            loc = it
            break
except Exception as e:
    loc = None

url = None
if loc:
    key = loc.get("key")
    url = "https://www.accuweather.com/web-api/three-day-redirect?key=%s&target=" % key
else:
    fill('textbox "Search"', "Florida City", submit=True)
    links = js("Array.from(document.querySelectorAll('a')).filter(a=>/Florida City/i.test(a.innerText)).map(a=>a.href)")
    if links:
        url = links[0]

if url:
    navigate(url)
cur = js("location.href")
m = re.search(r"/en/([a-z]{2})/([^/]+)/([^/]+)/[^/]+/(\d+)", cur)
if m:
    cc, city, zp, key = m.groups()
    navigate("https://www.accuweather.com/en/%s/%s/%s/november-weather/%s" % (cc, city, zp, key))
text = read()
done("URL: " + js("location.href") + "\n" + text[:4000])
```

### A failed task: selecting Create a recipe

Task `16200f51d63f0a47a58fa17acd49e368`. Judge A: False; B: False. The agent navigated to the 'Create a recipe' page (cookpad.com/us/recipes/new) instead of an actual recipe. Its own check found neither eggplant nor mushroom on that page. No recipe containing both eggplant and mushrooms was identified or verified.

```python
click('e595')
links = js("Array.from(document.querySelectorAll('a[href*=\"/recipes/\"]')).map(a=>({h:a.href,t:(a.innerText||'').trim().slice(0,200)}))")
seen = set()
items = []
for l in links or []:
    if l['h'] in seen:
        continue
    seen.add(l['h'])
    items.append(l)
if not items:
    txt = read()
    done("No recipe links found. Page text: " + txt[:500])
else:
    first = items[0]
    navigate(first['h'])
    page = read()
    low = page.lower()
    has_e = 'eggplant' in low
    has_m = 'mushroom' in low
    title = js("document.title")
    done("Recipe: %s | URL: %s | eggplant in page: %s | mushroom in page: %s | Snippet: %s" % (title, first['h'], has_e, has_m, page[:400].replace("\n", " ")))
```

### Warm program using the SDK

Task `47b93b9e649eadeb8d96a6e3df715c2d`: Go to https://www.mayoclinic.org/ and Show me Diagnoses & Treatment for Female infertility. Judge A: True; B: True. SDK calls in the task: 1.

```python
rows = search_e_07abcf9e05fd("female infertility")
cands = []
for r in rows:
    for l in (r.links or []):
        if isinstance(l, dict):
            u = l.get("href") or l.get("url") or ""
        else:
            u = str(l)
        if "female-infertility" in u:
            cands.append(u)
target = None
for u in cands:
    if "diagnosis-treatment" in u:
        target = u
        break
if not target:
    for u in cands:
        m = re.search(r"(https?://[^/]+)?(/diseases-conditions/female-infertility)/", u)
        if m:
            target = "https://www.mayoclinic.org/diseases-conditions/female-infertility/diagnosis-treatment/drc-20354313"
            break
if not target:
    target = "https://www.mayoclinic.org/diseases-conditions/female-infertility/diagnosis-treatment/drc-20354313"
navigate(target)
txt = read("main")
done("URL: " + target + "\n\n" + txt[:4000])
```

## Reproduction and validation

Run from `.worktrees/jit-experiment`. Source starts at `069a1d8`; the measured cold
process loaded `3ef800a` (later commits add the warm SDK module/HTML compatibility adapters and a guard
for invalid browser configuration, without changing the measured cold execution path). The main-checkout bdu binary already existed and was not rebuilt;
each raw row records its SHA-256. `jit_commit` records HEAD at task start, not the
revision at Python module import. Warm rows additionally retain their exact SDK source.

Credentials were inherited through `ANTHROPIC_BASE_URL` and `ANTHROPIC_AUTH_TOKEN`;
no credential values are present in these commands. Start the browser in a separate
terminal/session so it survives the pilot process:

```sh
export WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000
/nix/store/xbxz077kh6zk5hkxi0qalnba3b2bv8zv-chromium-149.0.7827.114/bin/chromium \
  --user-data-dir=/tmp/bdu-jit-experiment/profile --remote-debugging-port=19227 \
  --enable-agent-protocol --ozone-platform=wayland --disable-gpu-compositing \
  --no-first-run --no-default-browser-check --disable-background-timer-throttling \
  --disable-renderer-backgrounding --disable-backgrounding-occluded-windows \
  --window-position=-5000,-5000 --window-size=1280,900 data:,jit-experiment
```

The profile was fresh at the start of the pilot and reused for cold/warm, so cache and
site-state effects are not isolated from the SDK effect. Neither 19222 nor 19223 was
used. The pilot launcher initially exited with its shell; the browser was restarted
in a dedicated session before the measured cold run.

```sh
export BDU_CDP=http://127.0.0.1:19227 BDU_SESSION=jit-experiment
export ANTHROPIC_MODEL=claude-sonnet-5-5
export JIT_BDU=/home/rathi/Documents/Git/browser-dom-use/target/release/bdu

uv run bench/harness.py --arms jit-cold --repeats 1 \
  --tasks-file bench/omw-tasks.json --levels easy --bdu "$JIT_BDU" \
  --results bench/results/jit-pilot.jsonl
uv run bench/judge.py bench/results/jit-pilot.jsonl

uv run bench/harness.py --arms jit-cold --repeats 1 \
  --tasks-file bench/omw-tasks.json --tasks 3ec0f6138d37fadcb989347a6088ec45 \
  --bdu "$JIT_BDU" --results bench/results/jit-repair-smoke.jsonl
uv run bench/judge.py bench/results/jit-repair-smoke.jsonl

uv run bench/harness.py --arms jit-cold --repeats 1 \
  --tasks-file bench/omw-easy.json --bdu "$JIT_BDU" \
  --results bench/results/jit-easy83-cold.jsonl
# Started in a separate session while rows arrived:
uv run bench/jit_judge_stream.py bench/results/jit-easy83-cold.jsonl --expected 83

uv run --no-project --with selectolax python -m unittest discover -s bench -p 'test_*.py'
JIT_BDU=/home/rathi/Documents/Git/browser-dom-use/target/release/bdu uv run bench/jit_smoke.py
git diff --check
```

Unit tests cover replay origin/method restrictions, GraphQL mutation rejection,
program deadlines, source restrictions, host argument dispatch, top-frame navigation
counts, SDK annotations/signatures, and the judge whitelist. The model-free live CDP
fixture covers real actions, reads, guards, fetch, captured requests, and typed SDK use.

Warm and report commands:

```sh
uv run bench/harness.py --arms jit-warm --repeats 1 \
  --tasks-file bench/results/jit-warm-tasks.json --bdu "$JIT_BDU" \
  --results bench/results/jit-easy83-warm.jsonl
uv run bench/jit_judge_stream.py bench/results/jit-easy83-warm.jsonl --expected 32
uv run --no-project python bench/jit_report.py bench/results/jit-easy83-cold.judged.jsonl \
  --warm bench/results/jit-easy83-warm.judged.jsonl
```

Warm loaded `acf6e80`. Subsequent iteration-builtin and GraphQL mutation-policy hardening was unit-tested but is not reflected in these measured rows.

Raw and judged data are in `bench/results/jit-{pilot,repair-smoke,easy83-cold,easy83-warm}*`; rejected setup attempts are retained separately. No default-brief SDK rollout or repeat-based acceptance claim is made.

## Final integration

Merged current main into the experiment branch in `7d79909`, preserving the verifier metrics addition. All **54 bench unit tests** and the **model-free live CDP host smoke** passed after integration. The private browser was stopped and port **19227** was verified closed. No VM or snapshot was created.

The single-repeat comparison is complete; the protocol's repeat-based default-SDK gate remains untested and is not met by the observed accuracy.




## Pass two: SDK plus independent verification

Two warm repeats on the fixed 32 tasks / 12 atlas hosts, compared with both historical UI repeats. The answerable subset is the **eight exact task goals** marked yes in `jit/report.md`, not every task on those sites.

### All 32 tasks (64 runs per arm)

| Arm | Runs | Judge A | Judge B | Median wall s | Mean calls (all models) | Mean tokens (all models) | SDK runs / calls | Routes selected / followed | Zero-navigation returns |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| ui historical | 64 | 35/64 (54.7%) | 36/64 (56.2%) | 21.93 | 5.38 | 64,187 | not recorded | not recorded | not recorded |
| jit-warm + verifier | 64 | 16/64 (25.0%) | 16/64 (25.0%) | 49.62 | 5.53 | 113,966 | 33/64 / 95 | 30 / 24 | 1/64 (1.6%) |

### Eight compiler-answerable tasks (16 runs per arm)

| Arm | Runs | Judge A | Judge B | Median wall s | Mean calls (all models) | Mean tokens (all models) | SDK runs / calls | Routes selected / followed | Zero-navigation returns |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| ui historical, answerable | 16 | 10/16 (62.5%) | 10/16 (62.5%) | 20.48 | 4.81 | 63,223 | not recorded | not recorded | not recorded |
| jit-warm + verifier, answerable | 16 | 3/16 (18.8%) | 4/16 (25.0%) | 44.01 | 5.62 | 84,888 | 14/16 / 31 | 14 / 12 | 1/16 (6.2%) |

Against historical UI, warm changes Judge B by -31.2 percentage points and median wall time is 2.26× UI. This is experimental harness evidence, not approval to enable SDKs in the default brief; the protocol’s three-repeat rollout gate is not evaluated here.

Calls and tokens include Sonnet planning **and** Decisions routing/verifying, including transport retries. Judge costs are separate. Historical UI SDK/routing/navigation counters were not recorded and are not assumed zero. A routing hit means the selected >0.6-probability function was actually invoked, even if the call failed. Zero-navigation returns require local proof checks and independent acceptance, but may still fail Judge B.

Warm planner calls: 230; Decisions calls: 124; Decisions input/output tokens: 450,171/0. Zero-navigation AND Judge B passes: 0/64.

Verifier-accepted returns: 23/64; accepted returns failing Judge B: 7/23. Median recorded browser/host time: UI 5.17s; warm 7.39s (host wrappers may include nested SDK/fetch work).

Measured runtime source: `8c29da1`; the batch started at `03505e0`. Later measured-row commit labels reflect report-only commits, not runtime changes. Recorded binary SHA-256 values: `f51cfa5767aac0883935eca84de9399b29ffd10703bec66f7f3df0e7db31b81c`.

Verifier-rejected requirement/answer candidates subsequently repaired into Judge B passes: 4/64 runs.

### Routing choices

| Site | Routing outcome | Runs | Followed |
|---|---|---:|---:|
| cookpad.com | `none` | 2 | 0 |
| cookpad.com | `search_e_f1d036c9d0a5` | 2 | 2 |
| umich.edu | `detail_e_d7841b692513 (not above 0.6)` | 2 | 0 |
| www.accuweather.com | `detail_e_a87f0d742f08` | 2 | 2 |
| www.accuweather.com | `none` | 8 | 0 |
| www.bestbuy.com | `none` | 2 | 0 |
| www.bestbuy.com | `search_e_2cdc5e8b9539` | 2 | 2 |
| www.google.com | `unavailable` | 10 | 0 |
| www.healthgrades.com | `search_e_7ecb486593a2` | 2 | 2 |
| www.mayoclinic.org | `detail_e_43133c418a91` | 2 | 2 |
| www.mayoclinic.org | `search_e_07abcf9e05fd` | 2 | 2 |
| www.mayoclinic.org | `search_e_07abcf9e05fd (not above 0.6)` | 2 | 0 |
| www.qatarairways.com | `detail_e_e1755a27e3c2` | 2 | 2 |
| www.recreation.gov | `detail_e_16b3f922fbf5` | 2 | 0 |
| www.recreation.gov | `detail_e_16b3f922fbf5 (not above 0.6)` | 2 | 0 |
| www.recreation.gov | `none` | 4 | 0 |
| www.recreation.gov | `search_e_a7758fd2ce84` | 2 | 2 |
| www.stubhub.com | `other_e_a42a15a90d93 (not above 0.6)` | 2 | 0 |
| www.theweathernetwork.com | `detail_e_cf57a686d5d4` | 2 | 2 |
| www.theweathernetwork.com | `detail_e_d6035b1cbaff` | 2 | 2 |
| www.theweathernetwork.com | `list_e_04b62e29e053` | 2 | 2 |
| www.theweathernetwork.com | `list_e_ce6a583e3dd6` | 2 | 2 |
| www.thumbtack.com | `search_e_33567e97db52` | 4 | 0 |

### Per-task matrix

Each A/B pair is Judge A then Judge B (1=pass, 0=fail), shown for repeat 1 and repeat 2. `*` marks a compiler-answerable task. Full IDs, goals, and row counters are retained in `bench/results/jit-pass2-matrix.json`.

| Task | UI A/B r1; r2 | Warm A/B r1; r2 | Warm wall s r1/r2 | SDK calls r1/r2 | Route hit r1/r2 | Verified zero-nav r1/r2 | Verifier rejects r1/r2 |
|---|---|---|---:|---:|---|---|---:|
| 005be9dd* Find the weight of baggage allowance for economy class on Qatar Airways. | 0/0; 1/1 | 0/0; 0/0 | 40.25 / 60.23 | 3 / 4 | 1 / 1 | 0 / 0 | 0 / 2 |
| 0632e496* Browse recipes for gluten-free chocolate chip cookies that can be made without nuts. | 0/0; 0/0 | 0/0; 0/0 | 56.64 / 81.34 | 4 / 1 | 1 / 1 | 1 / 0 | 1 / 1 |
| 16200f51 Find a recipe that includes eggplant and mushrooms. | 1/1; 1/0 | 1/0; 1/1 | 23.26 / 13.45 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| 180ed2ec* Find the way to give a gift to UM-Dearborn. | 1/0; 1/1 | 0/0; 0/0 | 35.43 / 47.74 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 0 |
| 1fc28d91 Find the 5-day price chart for Bitcoin. | 1/1; 1/1 | 0/1; 1/1 | 35.39 / 68.14 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| 20a460a8 Show theatre events for Las Vegas and select one. | 0/0; 1/1 | 0/0; 0/0 | 32.56 / 41.93 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| 2207bb4f* Check the current wind speed in Calgary, Alberta. | 1/1; 1/1 | 1/1; 1/1 | 38.88 / 30.94 | 3 / 3 | 1 / 1 | 0 / 0 | 0 / 0 |
| 23204728* What are the Symptoms and causes of fever? | 1/1; 1/1 | 0/0; 0/0 | 59.63 / 49.32 | 3 / 3 | 1 / 1 | 0 / 0 | 1 / 1 |
| 246d654f Open the most helpful 5-star reviews of Alpine Ridge. | 0/0; 0/0 | 0/0; 0/0 | 50.54 / 95.93 | 12 / 15 | 1 / 1 | 0 / 0 | 1 / 1 |
| 2532fd40* find electricians near 10203. | 1/1; 0/1 | 0/1; 1/1 | 46.99 / 38.07 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| 26810ed9* Show daily weather for New York City. | 0/1; 1/0 | 0/0; 0/0 | 16.59 / 18.91 | 1 / 2 | 1 / 1 | 0 / 0 | 0 / 0 |
| 26a0e5c2* Browse optometrists who offer telehealth services in Columbus, OH. | 1/1; 0/0 | 0/0; 0/0 | 49.41 / 41.04 | 1 / 1 | 1 / 1 | 0 / 0 | 0 / 0 |
| 271b36ef Browse 8K Samsung TVs that are open box. | 1/0; 0/1 | 0/0; 0/0 | 53.99 / 49.39 | 1 / 2 | 1 / 1 | 0 / 0 | 2 / 0 |
| 29b7372d Browse the first top news of Microsoft stock on Google Finance. | 0/0; 0/0 | 0/0; 0/0 | 95.71 / 56.43 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| 47b93b9e Show me Diagnoses & Treatment for Female infertility. | 1/1; 1/1 | 0/0; 0/0 | 89.67 / 56.28 | 3 / 3 | 1 / 1 | 0 / 0 | 0 / 1 |
| 4e0f5561 Show me the monthly weather forecast for Florida City. | 1/1; 1/1 | 1/1; 1/1 | 26.52 / 47.79 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| 4e3f6a53 Look up the current temperature for zip code 10019. | 1/1; 0/1 | 0/1; 0/0 | 52.13 / 54.74 | 1 / 1 | 1 / 1 | 0 / 0 | 0 / 0 |
| 52efbab5 Find the app for iOS. | 1/1; 1/1 | 1/1; 1/1 | 8.26 / 14.40 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| 73d08420 Show me the rules and cancellation for Alley Spring. | 1/1; 1/1 | 0/0; 0/0 | 58.23 / 70.65 | 7 / 4 | 0 / 0 | 0 / 0 | 0 / 0 |
| 783ce6a3 Find Florida internship programs in the Mayo Clinic College of Medicine and Science. | 1/1; 0/0 | 0/0; 0/0 | 63.66 / 68.40 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 0 |
| 853afd53 Show me the wind flow map for Belo Horizonte. | 1/1; 0/1 | 0/0; 0/0 | 66.96 / 57.75 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| 871e7771 Find the weather for Vancouver, British Columbia for the next seven days. | 0/0; 1/1 | 1/1; 1/1 | 57.06 / 36.67 | 1 / 1 | 1 / 1 | 0 / 0 | 1 / 0 |
| 9bb63ad0 Look for reviews of a Nest Hello Video Doorbell and filter by 1-star ratings. | 0/0; 0/0 | 0/0; 0/0 | 47.51 / 47.08 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| c09721cc Find the next available date for Albion Basin. | 1/1; 0/0 | 0/0; 0/0 | 73.66 / 66.62 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| c2153fc0 Find a house cleaning service in 10001 on a weekly basis. | 0/0; 0/0 | 0/0; 0/0 | 47.22 / 61.02 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| c521933d See the monthly forecast for Atlanta, GA. | 1/1; 1/1 | 0/0; 1/1 | 42.18 / 51.08 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| db1ffb5e Search for smart TVs with a screen size of 55 to 65 inches and filter the results to show only those that have an LED display. | 0/0; 0/0 | 0/0; 0/0 | 46.89 / 51.74 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| e2466200 Find the stock price for WWE over the last month. | 0/0; 0/0 | 0/0; 0/0 | 81.14 / 49.83 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 1 |
| e3ab665e Find the next available dates for Alley Creek Camp. | 0/0; 0/0 | 0/0; 0/0 | 67.24 / 68.34 | 4 / 4 | 0 / 0 | 0 / 0 | 1 / 1 |
| f00e7acc Check the hourly forecast for Boston. | 1/1; 1/1 | 0/0; 1/0 | 28.96 / 8.62 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| f2097f92 Add a $50 Uber gift card to the cart. | 0/0; 0/0 | 0/0; 0/0 | 72.71 / 74.66 | 1 / 0 | 0 / 0 | 0 / 0 | 1 / 0 |
| f389398d Find the latest climate news. | 1/1; 1/1 | 1/0; 1/1 | 27.52 / 46.02 | 1 / 1 | 1 / 1 | 0 / 0 | 0 / 1 |

### Verification and failure audit

- Independent rejections: 27.
- Read-to-brief fallbacks: 1.
- Terminal execution failures: 41.
- Rows flagged ineligible (not all site blocks): 0.

Successful SDK returns (not just attempts): 23/64 runs.

Most frequent program/re-entry failures (full traces retained):

- 77: `Cite nonempty recorded values or passed gN guards from this program.`
- 9: `ValueError: fetch must be same-origin`
- 8: `RuntimeError: Error: action failed: actor kTargetNodeInteractionPointObscured: The element's interaction point is obscured by other elements.`
- 6: `TimeoutError: expectation not met`
- 6: `ValueError: private attributes forbidden`
- 4: `RuntimeError: program ended without done(answer)`
- 4: `    action failed: actor kTargetNodeInteractionPointObscured: The element's interaction point is obscured by other elements.`
- 3: `answer_support (answer_support): not demonstrated by recorded observations; p=0.000`
- 3: `SyntaxError: unterminated string literal (detected at line 1)`
- 2: `answer_support (answer_support): not demonstrated by recorded observations; p=0.150`
- 2: `answer_support (answer_support): not demonstrated by recorded observations; p=0.060`
- 2: `__jit_sdk__.Deopt: $.results[8]: missing city`
- 2: `__jit_sdk__.Deopt: $.results[1]: missing city`
- 2: `RuntimeError: {"exceptionId": 1, "text": "Uncaught (in promise) Error: HTTP 400", "lineNumber": 1, "columnNumber": 225, "scriptId": "38", "stackTrace": {"callFrames": [{"functionNa`
- 1: `r2 (Recipes can be made without nuts (no nuts)): not demonstrated by recorded observations; p=0.250`
- 1: `r3 (Recipes can be made without nuts): not demonstrated by recorded observations; p=0.260`
- 1: `answer_support (answer_support): not demonstrated by recorded observations; p=0.190`
- 1: `subprocess.TimeoutExpired: Command '['/home/rathi/Documents/Git/browser-dom-use/target/release/bdu', 'click', 'button "Crypto"']' timed out after 30 seconds`
- 1: `RuntimeError: Error: action failed: actor kElementOffscreen: [Element INPUT id="input-:rr:" class="bway-giNklt bway-bcQZHO"]`
- 1: `RuntimeError: Error: no element matches button "Theater & Comedy"; button on page: "Close dialog"`

### Method and limitations

The program pre-imports re/json/math and declares stable requirements before any host call. Empty, unrecorded, or stale proof citations fail locally. The independent verifier receives the goal, requirements, actual host reads (including typed SDK results), passed guards, final brief, and final answer; only already-grounded proof excerpts are added to its read context. It never receives the planner's unsupported proof claims as observed facts. Request shape and name/probability validation follow `crates/verify/src/lib.rs`. Requirement/support probabilities below 0.5 reject; the positive loading predicate is inverted, so loading probability above 0.5 rejects. Transport/schema failures fail closed after one retry. At most three planner re-entries remain.

The router makes one choice for each task/site before planning, with SDK signatures/docstrings as evidence. A choice above 0.6 is prioritized as site.<fn>. `require` declarations and verifier acceptance do not replace the existing independent benchmark judges. Navigation is limited to the task root or URLs observed in briefs/reads; direct JS navigation/actions are rejected. Existing same-origin replay restrictions remain, so the compiler's external-origin answerability claims are not all executable by this arm. The UM-Dearborn, Weather Network, Thumbtack and Healthgrades proof sequences need external-origin access; this measures the restricted arm, not full compatibility with the compiler's revised observed-origin policy.

Atlas SDKs and the policy fields consumed by the runtime were frozen from the user atlas before either repeat. Pass two reused the private browser profile from pass one without per-task cookie/cache resets. Historical UI is not a simultaneous control; browser/site state and other host jobs remain confounders. Two repeats satisfy the requested measurement, not the three-repeat default rollout gate.

Empty SDK catalogs caused 20 failed routing attempts across 10 measured runs. The [Decisions choice schema](https://developers.openai.com/api/reference/resources/decisions/methods/create) requires at least two unique choices. A post-measurement fix resolves an empty catalog deterministically to `none` without a request; these measured rows and costs remain unchanged.

### Actual program examples

### SDK one-planner-call pass

No run met this category.

For diagnosis only, the following is an SDK-returning program from a multi-call pass. It did **not** finish the task in one call; later programs were needed.

Task `2207bb4f21786690cfed20b37253fb8b`, repeat 2: Go to https://www.theweathernetwork.com/ and Check the current wind speed in Calgary, Alberta.

Judge A/B: True/True; planner calls 4, total calls 6, SDK calls 3.

```python
r1 = require("Check the current wind speed in Calgary, Alberta on theweathernetwork.com")

rows = site.detail_e_cf57a686d5d4()
parts = []
for r in rows:
    parts.append(json.dumps([r.title, r.headings, r.links, r.tables, r.text_blocks], default=str))
blob = " ".join(parts)
snippets = re.findall(r'.{0,60}[Ww]ind.{0,100}', blob)

obs = None
try:
    obs = site.detail_e_d6035b1cbaff(lat=51.028, locale='en-CA', long=-114.05, unit='metric')
except Exception as e:
    obs = None

if obs:
    o = obs[0]
    proof = "observation wind: direction=%s speed=%s gust=%s unit=%s time=%s" % (o.observation_wind_direction, o.observation_wind_speed, o.observation_wind_gust, o.display_unit_wind, o.date)
    answer = "Current wind in Calgary, AB: %s %s %s (gusts %s). Observation: %s" % (o.observation_wind_direction, o.observation_wind_speed, o.display_unit_wind, o.observation_wind_gust, o.description)
elif snippets:
    proof = snippets[:3]
    answer = "Page wind info: " + " | ".join(snippets[:3])
else:
    raise Exception("No wind data found: " + blob[:500])
done(answer, proved={"r1": proof})
```

### Verifier rejection repaired on re-entry

Task `c521933dad9c0ef9f1dfa2f38b8e4405`, repeat 2: Go to https://www.accuweather.com/ and See the monthly forecast for Atlanta, GA.

Judge A/B: True/True; planner calls 4, total calls 7, SDK calls 0.

Rejected candidate: {"answers": {"r1": {"type": "predicate", "name": "r1", "probability": 1.0}, "r2": {"type": "predicate", "name": "r2", "probability": 1.0}, "answer_support": {"type": "predicate", "name": "answer_support", "probability": 0.32}, "loading": {"type": "predicate", "name": "loading", "probability": 0.02}}, "failures": ["answer_support (answer_support): not demonstrated by recorded observations; p=0.320"], "accepted": false, "candidate": {"answer": "Opened the AccuWeather monthly forecast for Atlanta, GA (Atlanta, GA Monthly Weather | AccuWeather) at https://www.accuweather.com/en/us/atlanta/30303/november-weather/348181. Early November days: ", "proved": {"r1": "https://www.accuweather.com/en/us/atlanta/30303/november-weather/348181", "r2": "g1"}}, "final_brief": "url https://www.accuweather.com/en/us/atlanta/30303/november-weather/348181\ntitle \"Atlanta, GA Monthly Weather | AccuWeather\"\nstructure: lists: 1 (3 items) | forms: 1 (textbox \"Search\") | headings: 20\n\ne3846 document \"Atlanta, GA Monthly Weather | AccuWeather\" -> https://www.accuweather.com/en/us/atlanta/30303/november-weather/348181 [focused]\n  e3901 link \"Rain to wash away lengthy dry spell in the Northeast. Click for the forecast. Chevron right\" -> https://www.accuweather.com/en/weather-forecasts/northeast-rain-to-end-weeks-long-dry-spell-bring-t…\n  e4011 link \"Severe weather to rumble through central US this week. Click for details. Chevron right\" -> https://www.accuweather.com/en/severe-weather/severe-thunderstorms-to-threaten-plains-bring-an-end-…\n  e4020 link -> https://www.accuweather.com/\n  e4030 link \"Atlanta, GA 69°F\" -> https://www.accuweather.com/en/us/atlanta/30303/weather-forecast/348181\n    e4031 heading \"Atlanta, GA\"\n  e3649 form\n    e3650 textbox \"Search\"\n  e4111 link \"

```python
r1 = require("Go to https://www.accuweather.com/ (AccuWeather site)")
r2 = require("See the monthly forecast for Atlanta, GA")

cur = js("location.href")
print(cur)
if "november-weather" not in cur:
    if "atlanta" not in cur:
        click('e451')
    click('link "MONTHLY"')

g = expect_url("*november-weather*")
loc = js("location.href")
title = js("document.title")
body = read()
print(title, loc)
print(body[:1500])
days = js("Array.from(document.querySelectorAll('a')).map(a=>a.textContent.trim()).filter(t=>/^\\d+\\s.*\\d+°\\s*\\d+°$/.test(t)).slice(0,10)")
print(days)
done("Opened the AccuWeather monthly forecast for Atlanta, GA (" + title + ") at " + loc + ". Early November days: " + "; ".join(days), proved={"r1": loc, "r2": g})
```

```python
r1 = require("Go to https://www.accuweather.com/ (AccuWeather site)")
r2 = require("See the monthly forecast for Atlanta, GA")

cur = js("location.href")
if "november-weather" not in cur:
    if "atlanta" not in cur:
        click('e451')
    click('link "MONTHLY"')
g = expect_url("*november-weather*")
loc = js("location.href")
title = js("document.title")
body = read()

m = re.search(r'text "(Atlanta\'s November 2026 forecast[^"]*)"', body)
summary = m.group(1) if m else ""
days = re.findall(r'link "(\d+) ([^"]*?) (\d+)\u00b0 (\d+)\u00b0"', body)
if not days:
    raise ValueError("no daily forecast entries read")

first = days[:5]
day_txt = "; ".join("Nov %s: %s, high %s\u00b0 / low %s\u00b0" % (d, c, h, l) for d, c, h, l in first)
answer = ("Opened the AccuWeather monthly forecast for Atlanta, GA (page title: %s) at %s. %s First days listed: %s."
          % (title, loc, summary, day_txt))
done(answer, proved={"r1": loc, "r2": g})
```

### Failure

Task `f00e7accfb4a5e09680bdb326e6274ad`, repeat 2: Go to https://www.accuweather.com/ and Check the hourly forecast for Boston.

Judge A/B: True/False; planner calls 1, total calls 3, SDK calls 0.

Failure: The agent reached the Boston hourly forecast page but never read or reported any hourly forecast data. The final answer contains only page header and navigation text, truncated before any forecast entries. Checking the hourly forecast is therefore not supported by the evidence.

```python
require("Go to https://www.accuweather.com/")
require("Check the hourly forecast for Boston")

click("e449")
g1 = expect_url("*accuweather.com*")
txt0 = read()
hourly_clicked = False
for t in ['link "Hourly"', 'link "HOURLY"', 'link "Hourly Weather"']:
    try:
        if exists(t):
            click(t)
            hourly_clicked = True
            break
    except Exception:
        pass
url = js("location.href")
txt = read()
g2 = expect_text("Boston")
g3 = expect_text("Hourly")
snippet = txt[:1500]
done("Opened Boston hourly forecast page (" + str(url) + "). Content: " + snippet,
     proved={"r1": url, "r2": snippet})
```

### Commands

The browser was started with `sh /tmp/bdu-jit-experiment/launch.sh > /tmp/bdu-jit-experiment/browser-pass2.log 2>&1`; the script uses the build-3 Chromium binary, private profile `/tmp/bdu-jit-experiment/profile`, port 19227 and the Wayland flags recorded in pass one.

```sh
export OPENAI_API_KEY=$(cat /home/rathi/Documents/Git/computer-use/.openai-api-key)
export BDU_CDP=http://127.0.0.1:19227 BDU_SESSION=jit-experiment
export ANTHROPIC_MODEL=claude-sonnet-5-5
export JIT_ATLAS=bench/results/jit-pass2-atlas
uv run --no-project python bench/jit_pass2_setup.py
uv run --no-project --with selectolax python -m unittest discover -s bench -p 'test_*.py'
uv run --no-project python bench/jit_decisions_smoke.py
JIT_BDU=/home/rathi/Documents/Git/browser-dom-use/target/release/bdu uv run bench/jit_smoke.py
uv run bench/harness.py --arms jit-warm --repeats 2 --tasks-file bench/results/jit-warm-tasks.json --bdu /home/rathi/Documents/Git/browser-dom-use/target/release/bdu --results bench/results/jit-pass2-warm.jsonl
uv run bench/jit_judge_stream.py bench/results/jit-pass2-warm.jsonl --expected 64
uv run --no-project python bench/jit_pass2_report.py
git diff --check
```

Final validation after merging current main into the experiment branch: 63 unit tests passed; live CDP host smoke passed; live Decisions routing and wrong-answer rejection smoke passed; `git diff --check` passed. The private Chromium was stopped and `ss` confirmed no listener on TCP port 19227. All 64 measured rows and judgments are preserved unchanged.
