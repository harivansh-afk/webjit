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
