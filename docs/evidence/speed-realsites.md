# Speed on real sites (2026-11-03)

The fresh-profile headless Chromium 149 on 19230 is not a valid measurement environment for this slice: Cloudflare/Akamai denied BoardGameGeek, Drugs.com, Mayo Clinic, Macy's, cars.com and apartments.com (Houston), while Weather Network and UPS failed on transport. The same sites passed access checks on the user's real Chrome profile at 19222 in the baseline/diagnosis: Macy's, cars.com and Houston reached filters/listings; Drugs.com and Mayo passed their baseline tasks; real-profile BoardGameGeek runs exposed the Hotness list, although that task itself did not pass the baseline judge. The valid comparison environment is therefore the real profile at 19222 with serialized, exclusive browser use, rather than a fresh headless profile or a shared real browser.

## Bounded DOM-ready navigation handoff (latest, model-free)

The default navigation handoff now waits for a committed document's
**DOMContentLoaded + one 300 ms content-stable window**, with a **hard 2 s settle
budget**. It never waits for `load` or network drain. An interactive document can
be lifted even while ads/images keep `load` pending. Explicit `open` uses this
handoff even when attachment happens after the document is already complete.
Same-document SPA routing uses the same bounded content window without waiting
for a new DOMContentLoaded event that will never fire. A minimum response window
prevents accepting the old stable tree immediately after dispatch.

`BDU_SETTLE_STRICT=1` retains the previous load-event/30 s navigation barrier,
then global/network/frame quiet. Ordinary non-navigation actions retain the
conservative 5 s global/network quiet policy; FAST remains opt-in for those.
Requests are never ignored by host. Outside strict mode, `BDU_NAVIGATE_MAX_MS`
can shorten, but cannot extend, the 2 s handoff. A cap returns **quiet=false**,
including when commit is still pending; it does not assert navigation completion.
Subsequent lifts and URL/element guards inspect actual current state. The cap
bounds the settle barrier, not all CDP work before/after it or process connection.

### Paired three-site profiles

No model calls and **no easy-slice rerun**. Commands are `bdu --profile --json open`
and `bdu --profile --json click <fresh-snapshot-ref>`, on the real profile at 19222,
session `speed`, default settings, focus emulation retained. Third site: Macy's.
Three trials per site/binary. Before is the saved `6299edd` binary (runtime
`e592b35`, the regressed load barrier/global wait); final after is runtime
`5a2cb55`. Hashes are in
[navigation-handoff-binaries.json](speed-realsites/navigation-handoff-binaries.json).
These are paired branch profiles, **not today's main baseline**; Hari's separately
running main baseline remains the accuracy gate.

| Site | Open settle ms before → after | Link-click settle ms before → after | After clicks completed | After quiet=true |
|---|---:|---:|---:|---:|
| Justice | 633.2 → 317.6 | 5243.9 → 464.7 | 3/3 | 3/3 |
| BoardGameGeek browse | 5956.6 → 1039.1 | 5012.4 → 622.5 | 3/3 | 3/3 |
| Macy's | 5009.9 → 652.6 | 5007.4 → 2001.2 | 2/3 | 0/2 |

Medians include successful commands only; all failed attempts and denominators
are retained. Macy's one failed click had **no settle span**: its target did not
become stable/visible within the existing geometry deadline. Its other two clicks
reached `/shop/sale?id=3536` and returned **quiet=false at 2 s**. They are bounded
handoffs, not proven quiescent pages. Justice and BoardGameGeek returned quiet=true
on all three final clicks. All measured final navigation-settle medians are below
3.3 s, with the important Macy's cap/actionability limits above.

Per-click settle sub-spans (ms, medians of per-action sums):

| Site / version | document | network | mutation | frames | Whole click span |
|---|---:|---:|---:|---:|---:|
| Justice, before | 634.0 | 4000.5 | 628.5 | 0.0 | 5333.3 |
| Justice, after | 184.4 | 0.0 | 287.2 | 0.0 | 562.6 |
| BoardGameGeek browse, before | 698.9 | 3829.3 | 471.9 | 0.0 | 5098.6 |
| BoardGameGeek browse, after | 202.9 | 0.0 | 442.5 | 0.0 | 707.2 |
| Macy's, before | 3668.1 | 0.0 | 1358.7 | 0.0 | 5156.4 |
| Macy's, after | 2001.2 | 0.0 | 0.0 | 0.0 | 2436.6 |

Component medians are not additive. The earlier five-second tail was often
**network/global quiet**, rather than load alone: for example Justice spent a
median 4000.5 ms in network waits, BoardGameGeek 3829.3 ms. The bounded navigation
handoff avoids that drain as well as waiting for load. The first DOM-ready change
missed BoardGameGeek's SPA route, which still cost ~5 s; the final SPA handling
reduces that click median to 622.5 ms. The full click spans above retain work
outside settle, including actionability and effect reads.

Justice clicked **Our Offices**, reaching `/agencies/chart/grid`. BoardGameGeek's
homepage returned **Just a moment... / Performing security verification** with
only Cloudflare links, so no homepage click was counted. Its public
`/browse/boardgame` route exposed actual site links; all paired click trials used
**Greenwood Published 2026 −**, reaching `/boardgame/469383/greenwood`. This is a
real site navigation/SPA measurement, not a click on the challenge footer.
Macy's clicked **Sale** in both versions.

### Audit, raw data and verification

The runner waited for the existing baseline harness to exit before opening tabs.
[The audit](speed-realsites/navigation-handoff-audit.jsonl) retains that wait,
phase arguments, one short conservative foreign-harness match during an
intermediate final batch, and its pause/resume. That whole overlapping batch was
archived under `*-contaminated-*` and rerun; accepted final batches have zero
pauses. The initial batch hit a transient 3 s CDP connect timeout at Macy's; it
remains under `navigation-handoff-transport-interrupted`. Two BGG closes timed out after 30 s: the before browse batch (after all three
click/destination records were saved), and final homepage trial 2. Later cleanup
attempts completed without further errors; only the owned speed session was
closed, and the user's Chrome stayed up.
Raw intermediate failures are retained, not promoted to final results.

Final inputs: before records in `navigation-handoff/summary.json` and
`navigation-handoff-bgg-browse/summary.json`; after records in
`navigation-handoff-final-spa/summary.json` and
`navigation-handoff-bgg-browse-final-spa/summary.json`. Raw stdout, profile spans,
fresh source/destination snapshots and selected target URLs sit beside each
summary. [The aggregate](speed-realsites/navigation-handoff-summary.json) records
success/quiet counts, failed trials, targets and all median sub-spans.

```sh
uv run bench/navigation_profiles.py
uv run bench/navigation_profiles.py --bgg-browse
uv run bench/navigation_profiles.py --after-only --spa
uv run bench/navigation_profiles.py --bgg-browse --after-only --spa
uv run bench/navigation_profile_report.py
```

Before probes require the preserved `/tmp/bdu-speed-pre-domcontent` binary; its
hash/source are recorded above. `--spa` labels the final output directory; it is
not a runtime feature flag. No Anthropic call is made by these commands.

Fmt/clippy/workspace tests pass (**213 Rust tests, 9 opt-in ignored**) and Python
checks pass (**26 tests**). All **4 dedicated local headless CDP tests** pass,
including an interactive document with a 2.8 s ad image, strict load waiting,
continuous content churn, commit delayed beyond 2 s returning non-quiet, an SPA
route with a still-pending fetch, the y=3000 click, and deferred-script/navigation
regressions. The [fixture log](speed-realsites/navigation-handoff-fixture.txt)
records them; its disposable browser/profile were removed. Main baseline/task
accuracy was **not re-measured** here; the previous 6/10 easy result below remains
historical and does not establish the accuracy of this new handoff. PR stays open.

## Conservative default / experimental FAST split (previous load-barrier sample)

Merged `origin/main` at **fd2c169** first (`044552f` merge), including the new
whole-program default prompt. Runtime change **e592b35** restores global quiet
by default: document complete, no pending non-ignored requests, and 200 ms global
DOM/network quiet, with a 5 s in-page cap. Requests are excluded **only** by type
(beacon/ping/WebSocket/EventSource/media), never by hostname; pending requests no
longer stop blocking merely because they are two seconds old. Default quiet does
not require rAF delivery. Quad stability, conditional foregrounding, redundant
settle reuse, document-coordinate hit testing, navigation commit/load tracking,
sub-span instrumentation and phase accounting remain enabled.

`BDU_SETTLE_FAST=1` explicitly enables the experimental content-scoped mutation
rule and 1.5 s in-page cap, with 300 ms content stability permitted to return
while network activity continues. `BDU_SETTLE_STRICT=1` overrides FAST and retains
the extra frame check. `BDU_SETTLE_MAX_MS` overrides either in-page cap. The
navigation commit/load barrier retains its separate 30 s bound, then applies the
selected quiet policy and its own in-page budget. See the README's settle policy.

### Clean default-settings acceptance sample

Command: `uv run bench/serialized_speed.py --safe-default`. This runs the ten easy
tasks once and then cars.com/Houston once, judging each batch with unchanged
`bench/judge.py`. Environment: real Chrome at **19222**, session **speed**,
`ANTHROPIC_MODEL=claude-sonnet-5-5`, `BDU_NO_REGISTRY=1`; prompt/language/settle
and navigation overrides removed. No other listed prompt/screenshot/provider
options were inherited. Whole-program is therefore the actual default, rather
than an explicitly selected alternate prompt. All phases and the supplemental
input probe ran with **zero detected contention pauses**. Idle MCP remained exempt.
The [audit](speed-realsites/safe-default-audit.jsonl) records phase arguments and
configuration. Earlier measurements below used different prompts/policies and
are historical, not a controlled causal comparison of settle alone.

| Easy metric | Historical baseline | Conservative default, whole prompt |
|---|---:|---:|
| Judge-a passes | 8/10 | **6/10** |
| Median wall s | 15.757 | **15.907** |
| Median executor env / observed action-navigation attempt ms | unavailable | **5314.0** |
| Median executor env / authored action-navigation ms (estimate) | 3301.3 | **5314.0** |
| Median browser ms / attempt including initial navigation/settle | unavailable | **5340.3** |
| Transport/execution-error rows | 0 | 0 |

**The requested >=7/10 gate is not met; leave the PR unmerged.** The safer default
intentionally spends more time waiting. Ratios are medians of per-task ratios;
executor env excludes initial navigation, while the inclusive row adds it and
its settle. Observed attempts include failed attempts, not reads/guards. The
authored estimate can count unexecuted suffixes. No judge failures were weakened,
excluded or converted into passes.

Six passes: BBB, Weather, Drugs.com, Best Buy, Apple and Mayo. Four failures:

| Task | Current deopts and judge finding | Baseline comparison |
|---|---|---|
| Justice | Civil guard absent; exploration; Resources button absent; intercepted form. Returned the unfiltered first 50 DOJ forms rather than Civil Division forms. | Baseline passed. Current failure is a filtering/completion miss; no observed lookup recovery establishes early settle here. |
| BoardGameGeek | Security-verification assertion and missing Hotness link; then navigated to invalid `/curated/hotness` and returned a 404 page. | Baseline also failed, with security verification. Access/route/completion failure; no valid game selection. |
| Thumbtack | Intercepted div, followed by raw-dump validation. Final answer contains named electricians for 10203, but judge finds no observed page output supporting them. | Baseline passed after the same interception. This run did not expose the earlier Loading container; its unchanged judge evidence requirement still fails. |
| UPS | No deopts. Returned Shipping navigation menu text without medium-box price or carrier comparison. | Baseline also failed the comparison. Current failure is incomplete task execution, without an observed early lookup/read recovery. |

BBB's runtime block flag was `captcha`, but it subsequently reached accreditation
content and passed judge-a; do not equate that intermediate flag with a blocked
final workflow. Raw accepted/judged rows are
`bench/results/omw-easy-speed-safe-default{,.judged}.jsonl`. Full failed programs,
deopts, final answers and baseline deopts are preserved in the
[machine-readable summary](speed-realsites/safe-default-summary.json).

Pooled easy profile medians: click **5132.4 ms** (6 attempts), including quad
stability **43.8 ms**, foreground check **0.9 ms**, and hit test **3.4 ms**. Active
settle median is **5016.5 ms** (38 spans); per-span component medians are document
**543.1 ms**, network **3863.3 ms**, mutation **595.4 ms**, frames **0 ms**.
Component medians are not additive. Conservative network/global quiet now
accounts for the dominant latency; the safe actionability work itself remains
small. This change does not claim to solve stock-Chrome renderer settle latency.

### Cars.com and Houston input coverage

| Task | Judge-a | Wall s | Benchmark nonempty input effects | Coordinate/interception deopts | Blocked |
|---|---:|---:|---:|---:|---|
| cars.com V8 BMW | pass | 68.947 | **2** | **0** | no |
| Houston condos | fail | 27.035 | **0** | **0** | no |

Cars.com still had two stability/visibility deadlines, but two later input actions
recorded real effects and judge-a passed. Houston used direct URLs and reads; it
failed to verify the first-of-next-month move-in date and did not establish the
area/type requirements from observed page values. Its benchmark row remains at
zero input effects and failed judge-a.

To cover the requested Houston interaction, a **separate deterministic probe**
(`uv run bench/houston_input_probe.py`) opened the Houston condo results under
$2400, took a fresh snapshot, and clicked the observed Price-menu target. The
click returned `dom_mutated=true`, `focus_moved=true`, `request_started=true`,
`quiet=true`; a fresh snapshot exposed `minimum Rent Input` and `maximum Rent
Input = "$2,400"`. No access block or coordinate/interception error occurred.
See [the actual input and snapshots](speed-realsites/safe-default-houston-input.json).
This supplies an input effect on Houston, **not a replacement task result or proof
that all requested filters were applied**. The initial probe selector accidentally
matched “rent” inside “Current Location”; it was discarded, preserved separately,
and corrected to whole-word filter matching before the accepted Price-menu probe.
All owned speed tabs were closed; the user's Chrome remains running.

### Verification and reproducibility

`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`
and `cargo test --workspace` pass (**213 passed, 8 opt-in ignored**).
`uv run python -m unittest discover -s bench -p 'test_*.py'` passes (**26 tests**).
`uv run bench/headless_speed.py` also passes all **3 dedicated local CDP fixtures**:
FAST scoped quiet versus conservative global timeout, rAF-free stability/settle
reuse and delayed navigation; below-fold y=3000 click; deferred-load first action.
The [new fixture log](speed-realsites/safe-default-fixture.txt) is separate from
historical evidence. Its disposable headless browser/profile were removed.
Reproduce the current aggregate with `uv run bench/speed_safe_report.py`.
The renderer-side Chromium settle remains the future latency fix; FAST remains
experimental and off by default. No merge was performed.

## Serialized real-profile rerun (historical aggressive policy)

This is the current measurement; the isolated and shared runs below are historical.
Runtime source is `5fc90b5`, with the coordinate fix and navigation load barrier;
no runtime or judge changes were made during this rerun. Chrome used the user's
real profile at `http://127.0.0.1:19222`, session `speed`, Sonnet 5.5, registry
disabled, with focus emulation retained. The fresh-headless comparison above is
invalid for acceptance.

`uv run bench/serialized_speed.py` ran the ten easy tasks twice, judged both,
then the three diagnosis tasks once and judged them. It waited for no foreign
benchmark harness or `bdu run`/`bdu program`; idle MCP servers were explicitly
exempt. It paused on competing activity. One overlapping UPS repeat-2 trial and
one overlapping cars.com trial were archived in `*-contaminated.jsonl` and rerun;
neither enters these numbers. Pauses during judging do not enter browser timing.
The [audit](speed-realsites/real-serialized-audit.jsonl) records the guard,
pauses, exclusions and completion. The guard is observational, not an exclusive
lock respected by other worktrees, so detected overlap is excluded rather than
claimed never to have occurred.

| Metric | Original easy baseline | Real repeat 1 | Real repeat 2 |
|---|---:|---:|---:|
| Judge-a passes | 8/10 | **3/10** | **6/10** |
| Median wall s | 15.757 | 13.203 | 15.138 |
| Median executor env / observed action or navigation attempt ms | unavailable | 1242.2 | 1104.4 |
| Median executor env / authored action or navigation ms (estimate) | 3301.3 | 1242.2 | 1020.9 |
| Median browser ms / attempt including initial navigation and settle | unavailable | 1335.1 | 1070.1 |
| Transport/execution-error rows | 0 | 0 | 0 |

Ratios are medians of per-task ratios. Executor env excludes initial navigation;
the inclusive row adds `first_navigate` and `first_settle` and one initial attempt.
Authored statements can include unexecuted suffixes after a failed guard, so that
row is an estimate, retained for comparison with the old baseline. Observed
attempts include failures and are counted from profile spans. Reads and guards
contribute env time but are not action attempts. Neither accuracy (>=8/10 and
>=7/10) nor the <800 ms median latency gate is met. Judge code and verdicts are
unchanged; no failures were reclassified as passes.

### Failed easy tasks versus the 8/10 baseline

Full per-call reasons, programs, and baseline deopts are in
[real-serialized-deopts.md](speed-realsites/real-serialized-deopts.md); raw accepted
rows are `bench/results/omw-easy-speed-real-serialized{,.judged}.jsonl`.

| Failed task / repeat | Baseline deopts and result | Current evidence and classification |
|---|---|---|
| BoardGameGeek 1, 2 | Security-verification assertion; failed | Hotness/title assertions, raw-dump validation, security verification on detail pages. Returned list or could not obtain ratings/player counts. Access/completion failure in the baseline family; no demonstrated early read recovered on retry. |
| Weather 1 | None; passed | `program ended without return`; final wind values present but judge found no captured page observations. No observed empty-read/lookup recovery; not demonstrated settle-related. |
| Thumbtack 1 | Intercepted div; passed | Same interception, instant-results URL assertion, exploration. After the last Find-a-pro click, a main read returned **Loading** and generic marketing, without pros. **Readiness/early-read evidence**. |
| Thumbtack 2 | Intercepted div; passed | Same interception, exploration and raw-dump validation; final answer contains named pros for 10203. Judge rejected missing observed support. No demonstrated unfinished-results read in this repeat. |
| Drugs.com 1 | Two exploration deopts; passed | One exploration deopt; correct disease-interactions page and detailed answer, but judge rejected missing observed output. No observed settle failure. Repeat 2 passed. |
| Best Buy 1, 2 | None; passed | Repeat 1 stability/visibility deadline then exploration; repeat 2 exploration/raw-dump validation. Neither establishes the required Open-Box condition, and regular listings are mixed in. Completion/filter failure; repeat 1 also has an actionability timeout. No demonstrated early main read. |
| UPS 1, 2 | None; failed comparison | Both find $16.90 medium-box starting price but omit USPS/FedEx comparison. Repeat 1 has exploration deopts. Repeat 2 adds Simple Rate/Shipping/Search lookup failures: Search button absent in call 6, then expect/click succeeds in call 7 without another navigation, before textbox lookup fails. **Readiness/timing candidate**, while the final missing-comparison failure is also present in baseline. |
| Mayo 1 | None; passed | One exploration deopt, successful Symptoms guard/main read and full symptoms/causes answer; judge rejected missing observed page results. No observed settle failure. Repeat 2 passed. |

Thumbtack repeat 1's last click settled in **1507.726 ms**, including **1429.661 ms
document** and **77.988 ms mutation**. Its effect reports navigation started,
request started, URL changed and DOM mutated, yet the following read exposed the
unfinished result UI. Repeat 2 reached named pros after additional turns. This is
concrete readiness evidence despite the new-document load barrier; stored telemetry
does not establish whether routing was same-document or how that transition was
classified. No further runtime fix or rerun was made in this measurement-only
follow-up. The UPS recovery is another timing signal, not proof that it caused the
final comparison omission. Other failures above should not be attributed to settle
without corresponding evidence. The judge's observation/provenance limitation is
unchanged and does not excuse its failed verdicts.

### Diagnosis tasks: coordinate errors and actual action coverage

| Task | Before coordinate/interception deopts | After | Nonempty input effects | Judge-a |
|---|---:|---:|---:|---:|
| Macy's bags | 5 | **0** | **3** | fail |
| cars.com V8 BMW | 0 | **0** | **0** | fail |
| Houston condos | 0 | **0** | **0** | pass |

Before counts come from `omw-hard-tasks.judged.jsonl`; separate cars.com manual
coordinate proof is in [hard-task-diagnosis.md](hard-task-diagnosis.md), not those
baseline rows. All three accepted tasks accessed the real sites without an access
block. Macy's recorded three effects with at least one true effect flag, but could
not complete material/filter selection. Cars.com hit three stability/visibility
deadlines and missed the applied-filters list; its listing answer did not establish
the V8 requirement. Houston returned listing text and passed the task judge.
Cars.com and Houston produced no input effects, so **the required input-action
coverage gate fails for those two tasks**. Zero coordinate deopts alone does not
validate clicking below the fold on those workflows. The deterministic tall-page
regression above remains the direct coordinate-fix evidence. Diagnosis median wall
is **29.503 s**, median executor env/observed attempt **2165.0 ms**, judge-a **1/3**.

Reproduce the aggregates with `uv run bench/speed_real_report.py`. Machine-readable
results and effect coverage are in
[real-serialized-summary.json](speed-realsites/real-serialized-summary.json).
The user's Chrome was left running; the harness closes its owned `speed` tabs.
No additional model runs or supplemental probes were promoted into this sample.

### Verification of this follow-up

After committing/pushing the measurement evidence, `cargo fmt --all -- --check`,
`cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`
(**206 passed, 7 opt-in ignored**), and
`uv run python -m unittest discover -s bench -p 'test_*.py'` (**26 passed**) all
passed. `git diff origin/main --check` was clean. Browser regressions were not
rerun against the user's Chrome during reporting; the earlier dedicated local
CDP regression evidence remains above/below. Generated compatibility exports
were restored; accepted aggregate rows, excluded rows and audit are committed.

## Isolated follow-up: coordinate fix and navigation load barrier

This section supersedes the earlier shared-Chrome measurements below. Main was
fetched and merged first: it was already integrated through `b6c377e`. The
coordinate/routing fix is `cb286ad`; the post-navigation barrier is `5fc90b5`.
No browser actions in this follow-up used the user's Chrome at 19222.

### Fixes and deterministic evidence

`DOM.getContentQuads` provides viewport points on this Chrome, while
`DOM.getNodeForLocation` needs document points. Hit testing now adds
`Page.getLayoutMetrics.cssVisualViewport.pageX/pageY`; mouse dispatch retains the
original viewport point. The tall local-page regression places a button at y=3000,
asserts scrollY > 2000, and checks its actual click handler ran. Before the fix it
failed with `DOM.getNodeForLocation: No node found at given location`; after it
passes. See [before](speed-realsites/coordinate-before.txt) and
[after](speed-realsites/headless-fixture.txt) fixture logs.

The bdu harness arm also hardcoded 19222 for run/cleanup. Both now honor `BDU_CDP`, as does
page counting. An offline regression checks execution **and** cleanup routing.
Without that fix the requested environment variable would not isolate the run.

A first isolated two-repeat easy run exposed an early-document symptom on Best
Buy: navigation settled at its 1.5 s cap, entirely in `document` waits, and the next
`read main` returned only `samsung 8k tv open box - Best Buy`. Its other repeat
subsequently reached product rows. This supports early exposure of an unfinished
document; it does not establish that every Best Buy failure was caused by settle.

After observing that, new-document navigation now waits for commit, the main-frame
load event, and 300 ms content stability. Direct navigation arms the barrier before
`Page.navigate`; click-triggered navigation is tracked by frame/load events. A
separate 30 s navigation deadline (`BDU_NAVIGATE_MAX_MS`) fails explicitly rather
than exposing an incomplete document. Same-document navigation does not wait for
an impossible new load event. **In-page actions retain the 1.5 s cap** and strict
mode retains its in-page behavior. Attach subscribes before inspecting readyState
so a load event during attach is not lost.

A local deferred-script fixture takes 1.9 s to populate the new document. Navigation
must return quiet, and its immediately following button click must succeed with no
retry. That regression passes, along with the delayed-commit, frozen-rAF,
scoped-mutation, strict-timeout and below-fold cases. After the barrier, Best Buy's
later failures include real product-list lookups, missing Open-Box filters, a
detached node and `ERR_HTTP2_PROTOCOL_ERROR`, rather than the earlier title-only
successful return. Application data that changes after load remains a distinct
issue; this is not a general promise that every lazy widget is ready.

### Dedicated browser and reproducible runs

Used system Chromium 149.0.7827.114, a fresh owned profile at
`/tmp/bdu-speed-profile`, CDP `http://127.0.0.1:19230`, and a 1280x900 outer window.
The wrapper's Wayland/password flags were overridden by headless/basic flags.
Read-only CDP inspection confirmed a 1280-wide application viewport (813 high;
Chrome's virtual screen remains 800x600). Focus emulation stayed enabled.
The profile/browser were restarted fresh before the post-load rerun. The six
three-site runs then used that dedicated browser. No authentication state or
cookies were copied from the user's Chrome.

```sh
chromium --headless=new --remote-debugging-address=127.0.0.1 \
  --remote-debugging-port=19230 --user-data-dir=/tmp/bdu-speed-profile \
  --window-size=1280,900 --ozone-platform=headless --password-store=basic \
  --no-sandbox about:blank
# In another shell, for all harness invocations:
export BDU_CDP=http://127.0.0.1:19230 BDU_SESSION=speed
export ANTHROPIC_MODEL=claude-sonnet-5-5 BDU_NO_REGISTRY=1
uv run bench/harness.py --tasks-file bench/omw-tasks.json --levels easy --arms bdu \
  --repeats 2 --skip-write --results bench/results/omw-easy-speed-isolated-postload.jsonl
uv run bench/judge.py bench/results/omw-easy-speed-isolated-postload.jsonl
uv run bench/harness.py --tasks-file bench/omw-tasks.json \
  --tasks 636b07af4dd97c1793733db1fd1b90b8,fcf4952d2a1d80ea505c555c3c3b54e7,367d843c640637745e8fafa741cca13b \
  --arms bdu --repeats 2 --skip-write --results bench/results/omw-diagnosis-speed-isolated.jsonl
uv run bench/judge.py bench/results/omw-diagnosis-speed-isolated.jsonl
uv run bench/speed_isolated_report.py
```

The first isolated run before the load change is retained as
`omw-easy-speed-isolated.{jsonl,judged.jsonl}`. The final files use `-postload`;
all repeats are judged with the unchanged judge protocol. Browser metadata and
cleanup verification are in [isolated-environment.json](speed-realsites/isolated-environment.json).

### Easy slice: all twenty final attempts count

| Configuration | Judge-a repeat 1 | Judge-a repeat 2 | Env/observed-attempt median ms, R1 / R2 | Wall median s, R1 / R2 |
|---|---:|---:|---:|---:|
| Historical easy baseline | 8/10 | n/a | no observed-attempt telemetry | 15.757 / n/a |
| Dedicated, coordinate fix, old 1.5 s navigation cap | 2/10 | 3/10 | 699.1 / 671.9 | 14.878 / 14.849 |
| Dedicated, coordinate fix + load barrier | 1/10 | 4/10 | 606.6 / 604.5 | 21.890 / 9.884 |

The env ratio is per task: existing executor `env_ms` divided by instrumented
click/fill/select/key/scroll/navigation attempts, excluding the separately measured
initial navigation, then the median across tasks. Each repeat has eight JSON runs;
two pre-model errors have **no ratio**, not a fabricated zero. All ten still count
in accuracy and wall. Including initial navigation and its settle gives final
browser-time medians **1001.0 / 619.3 ms**. The comparable authored-statement estimates
are **511.8 / 566.8 ms**. Guard retry sleeps remain separately unattributed as before.
These latency values do not turn blocked or incomplete runs into task successes.

**Accuracy acceptance is not met: 1/10 and 4/10, rather than >=8/10 and >=7/10.**
The changed score split is not proof of a causal accuracy effect from the load
barrier: these are live single repeats under changing site responses/model choices.

### Failed tasks and baseline comparison

Full call-by-call deopts for **every failed task in each repeat**, including their
baseline judge result/deopts, are in [isolated-deopts.md](speed-realsites/isolated-deopts.md).
[isolated-summary.json](speed-realsites/isolated-summary.json) also retains the exact
programs, final answers, errors, denominator counts and coordinate-event lists.

| Final failed task / repeats | Observed cause and comparison with the 8/10 baseline |
|---|---|
| Justice.gov R1 | Judge rejected the unsupported claim that Civil Division filters/results were verified. Runtime deopts include form interception and attempting native select on a custom combobox. Baseline passed after a wrong Forms URL and a Forms-link lookup miss. This is not a passive lookup retry that proves load was late. R2's Resources miss was followed by opening the menu: a UI-state/name difference, not proof of early return. |
| BBB R1 | CAPTCHA/block conflict in the final answer; baseline passed with no deopts. R2 passed. |
| BoardGameGeek R1/R2 | Cloudflare "Sorry, you have been blocked"; no ratings/player-count results. Baseline also failed a security-verification guard. No evidence that waiting for load reveals the requested content. The runtime's blocked flag misses this phrase, but the page heading/programs identify it. |
| Weather R1/R2 | `ERR_TOO_MANY_REDIRECTS` on initial navigation, zero model calls/deopts. Baseline passed without deopts. This precedes settle, so it cannot be an early-settle failure. |
| Thumbtack R1 | Judge lacked observations supporting the electrician/10203 results. Both repeats had an intercepted `div` action; baseline passed after the same interception. R2 passed; no same-control passive retry proves a navigation-load race. |
| Drugs.com R1/R2 | Access Denied across attempted pages; R1 exhausted calls with missing-tool replies/denial guards, R2 reported the block. Baseline actually **passed**, with two exploration deopts. The earlier overview-only miss was a task-completion miss; these dedicated-run failures are denied content. |
| Best Buy R1/R2 | Before barrier: title-only read while document/loading wait hit 1.5 s. After barrier: product content is present, but runs exhaust calls on unsupported/absent Open-Box selection, stale/detached target, error page and HTTP/2 failure. Baseline passed without deopts. The navigation-load gap was real; the final task failures have additional causes. |
| UPS R1/R2 | `ERR_ABORTED` on initial navigation, zero model calls/deopts. Baseline also failed, but returned an inadequate comparison rather than this transport error. Not caused by settle. |
| Mayo Clinic R1/R2 | Access Denied; no symptoms/causes retrieved. Baseline passed with no deopts. The final dedicated run is blocked, not an empty read that later becomes available. |

Apple passed both final repeats. A successful `run` returning a block explanation
is not counted as task success. No judge prompt/input whitelist was weakened to
reach a threshold, and no block was bypassed.

### Three diagnosis tasks: coordinate deopts and coverage

The before column uses actual `getNodeForLocation` / `intercepted` deopts in
`omw-hard-tasks.judged.jsonl`. That judged cars.com run never reached the cylinder
control, so its count is zero; the diagnosis separately proves two manual cars.com
hit-test failures at nonzero scroll. Houston's document stayed at scrollY=0 in the
diagnosis. These are not invented before counts.

| Task | Before judged coordinate/interception deopts | After R1 | After R2 | After action effect records R1 / R2 | Judge-a R1 / R2 |
|---|---:|---:|---:|---:|---:|
| Macy's blue polyester evening bags | 5 | 0 | 0 | 0 / 0 | 0/1 / 0/1 |
| cars.com V8 BMW | 0 | 0 | 0 | 0 / 0 | 0/1 / 0/1 |
| Houston condos | 0 | 0 | 0 | 0 / 0 | 0/1 / 0/1 |

**All six runs were denied/Cloudflare-blocked before filter interaction; there were
zero click/fill/select effects.** Thus coordinate-deopt count is zero, but that is
not live confirmation that the three filter workflows now work. The below-fold
local regression is the positive coordinate-fix proof. Live workflow acceptance
remains unverified until those sites are reachable in the dedicated browser.

### Verification and cleanup

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`: **206 passed, 7 opt-in tests ignored**.
- `uv run python -m unittest discover -s bench -p 'test_*.py'`: **23 passed**.
- `uv run bench/headless_speed.py`: **3 CDP regressions passed**, including y=3000
  and the >1.5 s deferred-load/first-action case.
- `git diff origin/main --check`.

The owned Chromium process group on 19230 was terminated, its owned profile was
removed, and `ss` confirmed the port no longer listened. Its predecessor profile
was likewise removed before the post-load run. The user's Chrome/brief sweep on
19222 was not used or stopped. No VMs/snapshots were created.

Remaining: the easy accuracy threshold is missed, and the blocked medium sites
prevent positive live validation despite zero coordinate deopts. Post-load async
application readiness, interaction/controller mismatches and transport/block
failures remain distinct from the fixed coordinate-space and document-load bugs.

---

## Earlier shared-Chrome measurements (retained historical evidence)

Baseline is `0d51125` (instrumentation only, behavior from main `8efff0a`).
Chrome 149.0.7827.114 at `http://127.0.0.1:19222`, session `speed`,
`ANTHROPIC_MODEL=claude-sonnet-5-5 BDU_NO_REGISTRY=1`. All browser work is
read-only; owned tabs are closed after each run. No the-internet fixture is used.

## Baseline, captured before changing the executable

| Site | Wall s | Calls | Executor env ms | Click ms (median) | Settle ms (max) | Network waits ms (sum) | Frame waits ms (sum) |
|---|---:|---:|---:|---:|---:|---:|---:|
| justice.gov | 26.67 | 4 | 7085 | no clicks | 3284.5 | 3318.4 | 553.0 |
| macys.com | 42.90 | 4 | 27873 | 5345.9 | 5102.7 | 1645.9 | 3839.7 |
| rei.com | 67.33 | 7 | 22418 | no clicks | 5014.2 | 1762.6 | 6053.7 |

Raw JSON and profile trees are in [speed-realsites/](speed-realsites/).
The baseline Macy's clicks spent only 46.1 ms total in `stable`, 4.7 ms in
`scroll`, 8.6 ms in `hit`, 10.8 ms in `front`, 179.2 ms in `dispatch`, and
79.8 ms in `effect`. Most of their 10.69 seconds was therefore settle, not
quad geometry. The original 3.3-second rAF slowdown did not reproduce in these
two baseline clicks; this run does reproduce multi-second network and frame waits.
REI's category pages returned an access-denied challenge; its final answer reports
that limitation. A completed `run` is not proof of task accuracy.

## Changes

- `scroll`, `stable`, `hit`, `front`, `dispatch`, `effect` action spans and
  `document`, `network`, `mutation`, `frames` settle wait attribution. Settle
  `document` includes CDP check time as well as waiting for document/navigation.
- Two `DOM.getContentQuads` samples 40 ms apart, no rAF promise, bounded by a
  400 ms actionability deadline. Hit testing and intercepted-click errors remain.
- Skip foreground activation when target info reports attached and the document
  is visible. CDP's `attached` flag alone is **not** an active-tab flag; focus
  emulation also makes `document.hasFocus()` unsuitable. Background mode skips
  activation as before.
- Default settle ignores known analytics/advertising hosts and background request
  types. Main-content candidates are `main`, `[role=main]`, `article`, `form`,
  falling back to body; head, ad nodes/iframes and aria-live tickers do not reset
  content quiet. Global mutation counters remain available for action effects and
  strict mode. A complete document with 300 ms stable content may return despite
  network activity. Default soft cap is 1500 ms; `BDU_SETTLE_MAX_MS` overrides it.
  A single in-flight CDP call can overrun the soft cap, visible in the measurements.
- `BDU_SETTLE_STRICT=1` retains global DOM/network/frame checks and a 5000 ms
  default cap. Main-frame navigation start/commit/load/cancellation events gate
  quiet; reaching the cap before a known navigation commits returns an error.
- Reuse an action's settle result exactly once for its caller's immediate settle,
  including timeouts, eliminating consecutive 1.5-second waits.
- JSON exposes millisecond `phases` (`connect`, `first_navigate`, `first_settle`,
  cumulative non-executor `brief`, helper-tab `close`), `unattributed_ms`, per-call
  cache usage and, with `--profile`, structured span records. Wall includes connect.
  The session tab remains available to one-shot commands and is closed by the
  measurement/harness outside reported run wall; `close` covers helper tabs.
- Cache prefix is captured once per client, shared by streaming/non-streaming calls;
  verbose output logs its fingerprint and `cache_read_input_tokens` per call.
  A unit test compares serialized system/tool bytes across re-entries.
- A first easy pass exposed a pre-existing validation gap: prose beginning with
  `Breadcrumb` could bypass the raw-dump guard. Reject that page chrome and
  preserve chained CDP error causes in action failures. Judge prompts are unchanged.

## Three-site paired runs

Three-site samples use the speed implementation at `1c53222`; the later answer
validation and main integration do not change click/settle code. The final full
slice below was repeated after main integration, whose brief/validation changes can
change model behavior. These are single
model-driven runs, not identical programs: call counts and exploration vary.
Before `wall_s` excluded connect; after includes it (tens to hundreds of ms).

| Site | Wall before / after s | Calls before / after | Executor env before / after ms | Env / executed action or navigation before / after ms |
|---|---:|---:|---:|---:|
| justice.gov | 26.67 / 11.15 | 4 / 3 | 7085 / 1226 | 2362 / 613 |
| macys.com | 42.90 / 23.24 | 4 / 5 | 27873 / 8150 | 9291 / 4075 |
| rei.com | 67.33 / 32.12 | 7 / 4 | 22418 / 2979 | 7473 / 2979 |

The denominator here is actual top-level action/navigation spans, excluding the
initial navigation (which is accounted separately in `phases`); env also includes
reads, guard checks, etc. REI is a blocked-site timing sample, **not** successful
retail task completion. Its challenge stayed present after the changes.

## Matched click probes

Three fresh-tab trials each: justice.gov `link "Our Offices"`, Macy's `link "Sale"`,
REI `link "Shop boots"`. The REI target was unavailable on challenged pages; no
usable REI click median exists. Earlier rejected `link "Men"` probes are retained
separately under `before-rei-intercept-*` (hit interception was correctly rejected).

| Click subspan median ms | Justice before | Justice after | Macy's before | Macy's after |
|---|---:|---:|---:|---:|
| Successful clicks / trials | 3/3 | 3/3 | 3/3 | 2/3 |
| Whole click | 3603.1 | 765.0 | 5635.8 | 2548.0 |
| scroll | 0.5 | 1.8 | 0.6 | 6.8 |
| stable (all samples in a click summed) | 28.1 | 42.6 | 28.0 | 61.2 |
| hit | 0.7 | 1.3 | 4.8 | 141.9 |
| front | 10.8 | 1.3 | 0.9 | 71.3 |
| dispatch | 60.8 | 39.1 | 83.0 | 272.8 |
| effect | 0.9 | 0.9 | 310.5 | 259.3 |
| Active settle (>50 ms) | 3476.5 | 660.6 | 5020.0 | 1686.5 |

The third Macy's after click hit the 400 ms actionability deadline before dispatch;
its failure is retained, not counted as a successful latency improvement. Macy's
still spends time waiting for document completion and in renderer-bound CDP calls.
One REI open also failed the 3-second CDP connection deadline. The 1500 ms cap is a
poll-loop cap and was exceeded by in-flight renderer checks. Native input dispatch
can itself take ~1 second in hidden tabs even after the geometry wait is removed.
Another benchmark process used the same Chrome from a separate worktree during
these measurements; tabs were separate, but renderer/focus contention was not
controlled. All recorded failures remain in the evidence.

The successful-probe `settle` medians including redundant near-zero calls were
1710.5 -> 660.6 ms for justice.gov and 5020.0 -> 1686.5 ms for Macy's. Removing
redundant settles changes that population; the active-settle row makes this explicit.

Each settle category below is summed per active settle, with zero included when
that category did not block, then the median is taken across those settles:

| Active-settle subspan median ms | Justice before | Justice after | Macy's before | Macy's after |
|---|---:|---:|---:|---:|
| document | 753.8 | 450.7 | 3199.7 | 1686.5 |
| network | 2119.7 | 0.0 | 248.5 | 0.0 |
| mutation | 584.3 | 209.8 | 793.3 | 0.0 |
| frames | 0.0 | 0.0 | 0.0 | 0.0 |

The old global idle timer also resets on request completion, so baseline `mutation`
waits include that global idle window; they are not solely caused by DOM changes.

## Cache and accounting

The four-call REI run logs cache reads **0, 853, 2382, 2948 tokens**: 6183 / 10674
input tokens, **57.9%** overall, with hits on all three re-entries. The serialized
system+tools fingerprint stays `ba29b0fae48aa536`. The cached prefix is not rebuilt
from changing briefs.

The after justice.gov run has 6.0 ms unattributed and Macy's has 9.4 ms. REI has
9099.1 ms: a failing `expect !text "Press & Hold"` repeatedly sleeps 250 ms in
`crates/program/src/executor.rs`, outside the existing executor env timer. The easy
slice also exposes these guard sleeps. This PR reports that residual rather than
silently adding it to model time. Existing `env_ms` semantics remain unchanged.

## Reproduction and checks

Run in `.worktrees/speed-realsites` only. The baseline executable was built at
`0d51125` and saved as `/tmp/bdu-speed-baseline` before rebuilding. The helper was
introduced later but replays the same captured goals and commands:

```sh
cargo build --release
uv run bench/speed_realsites.py run before --binary /tmp/bdu-speed-baseline
uv run bench/speed_realsites.py probes before --binary /tmp/bdu-speed-baseline
uv run bench/speed_realsites.py run after
uv run bench/speed_realsites.py probes after
ANTHROPIC_MODEL=claude-sonnet-5-5 BDU_NO_REGISTRY=1 BDU_SESSION=speed \
  uv run bench/harness.py --tasks-file bench/omw-tasks.json --levels easy --arms bdu --repeats 1 --skip-write --results bench/results/omw-easy-speed.jsonl
uv run bench/judge.py bench/results/omw-easy-speed.jsonl
uv run bench/speed_summary.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
uv run bench/headless_speed.py
git diff --check
```

The deterministic fixture uses its own headless Chromium, dynamic loopback CDP port
and isolated session-state directory. It suppresses rAF, drives geometry changes
from CDP with explicit layout reads, verifies the actual click, ignores head/aria-live/
outside-main tickers, checks strict timeout and one-time settle reuse, and confirms
that a click delayed by 220 ms followed by a 550 ms navigation commit returns the
new document. It closes its session and terminates its disposable browser.
Earlier live fixture checks passed for scoped quiet/navigation; the motion fixture
was moved to headless to remove real-window frame/focus contention from the test.


## Easy Online-Mind2Web slice

Historical reference: `bench/results/omw-sonnet-5-5.judged.jsonl`, easy bdu rows.
Final run is built from integration commit `768c881`, merging main `b6c377e`
(brief/answer validation and provider support) while preserving the speed changes.
It uses the exact requested harness arguments, Sonnet 5.5, registry disabled, and
session `speed`. All complete timing runs are retained:
`omw-easy-speed-pre-answer-fix.*` is the first 10-task run;
`omw-easy-speed-pre-main-merge.*` is the subsequent run before main integration
(4/10 judge-a, 12.471 s median wall, 1062.7 ms median env/authored action);
`omw-easy-speed.*` is the final 10-task integrated-code run. A two-row interrupted exploratory
run is labeled `omw-easy-speed-intermediate.*`. Interrupted/contaminated partial
attempts are not part of the final comparison.

| Metric | Historical before | Final after |
|---|---:|---:|
| Tasks | 10 | 10 |
| Judge-a passes | 8/10 | 4/10 |
| Median harness wall s | 15.757 | 14.980 |
| Median executor env ms | 6439 | 2893.5 |
| Median env / authored action or navigation ms | 3301.3 | 1075.3 |
| Pooled mean env / authored action or navigation ms | 3381.3 | 797.2 |

The comparable old/new action denominator is authored `navigate`, `click`, `fill`,
`select`, `key`, `scroll` statements, excluding initial navigation. It is an
**estimate**, since suffixes after a failed guard can be unexecuted. It excludes
reads from the denominator but includes browser/read/guard work in env time;
250 ms guard retry sleeps remain explicitly unattributed. No old easy-slice
subspan telemetry exists; the instrumented three-site baselines provide the
before/after subspan comparison above.

The median env/action estimate is **1.075 s, above the 0.8 s target**. Real-site
latency acceptance is not achieved despite lower env cost and wall time. The
Macy's document/CDP tail and geometry deadline failures remain unresolved.
Counting actual instrumented attempts instead gives **1.137 s** after (no comparable
old telemetry exists), also above target. The final active-settle median is 491.8 ms. The pooled env/action mean is 797.2 ms,
but it is not the requested median and does not make the acceptance gate pass.

Judge-a is **4/10, down from 8/10**, so the no-accuracy-drop requirement is also
**not met**. The first complete speed pass was also 4/10; the breadcrumb fix
recovered justice.gov on the final pass but did not recover the total acceptance
threshold. This is a failing acceptance result, not a release-ready speed claim.

Final judge-a failures:

- BoardGameGeek: returned the Hotness list without checking ratings or 2-player suitability.
- Weather Network: no captured page/read output supporting the current wind values.
- Thumbtack: no captured observations confirming search results for 10203.
- Drugs.com: returned the general interactions overview without opening the disease-interaction details.
- Best Buy: keyword search without demonstrated open-box filtering; some results were mislabeled.
- UPS: incomplete run, no final answer.

The judge intentionally receives attempted program strings and final answer, not
tool output. That evidence limitation is unchanged; it does not excuse or remove
these failed rows. Resolve factual task omissions and establish comparable execution
provenance in a separately reviewed evaluation change before claiming restored accuracy.
The next latency work is renderer/CDP delay, navigation/document completion tails,
and guard retry accounting; rAF removal alone does not achieve the requested target.

## Final verification

`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
`cargo test --workspace` (**206 passed, 5 opt-in tests ignored**),
`uv run python -m unittest discover -s bench -p 'test_*.py'` (**22 passed**),
`uv run bench/headless_speed.py` (**one CDP fixture passed**, 6.08 s), and
`git diff --check` pass. All owned measurement session tabs were closed; disposable
headless Chromium and its temporary profile were removed. No VMs or snapshots
were created. See [summary.json](speed-realsites/summary.json) for reproducible aggregates.

## Overnight same-day regression gate (2026-11-03)

This section supersedes the historical merge recommendations above. The requested
comparison uses the exact ten easy tasks in `bench/omw-tasks.json`, the user's
Chrome on 19222, Sonnet 5.5 for execution, and `bench/judge.py` (Opus 5.5).
These tasks are a tuning/regression set, not held-out accuracy evidence or a
leaderboard claim. The subsequently added held-out policy in `docs/OVERNIGHT.md`
is respected by making no generalization beyond this requested regression gate.
All harness invocations, including their cleanup, hold the shared Chrome flock.
FAST and STRICT are unset. Registry replay is disabled. No real-site accuracy
numbers come from headless Chrome.

| Arm | Judge-a pass | Median wall | Median env | Calls | Gate |
|---|---:|---:|---:|---:|---|
| Same-day main (`62ad4e5`) | 6/10 | 23.709 s | 10.524 s | 49 | baseline |
| Rebased speed, first run | 5/10 | 11.947 s | 2.183 s | 30 | fail: accuracy |

The gate requires judge-a passes >= main and median executor environment time
< main. Environment time uses the harness's existing `env_ms` definition in
both arms; first navigation, first settle, brief, connection and close costs
are separately exposed under `bdu.phases`, not folded into that metric. Wall
time includes them. [Gate JSON](speed-realsites/overnight-gate-1.json) contains
the paired per-task phases, failures and deopts. The baseline JSONL files are
copied verbatim from the main checkout's same-day measurements.

First-run diagnosis: Justice returned navigation links after a failed forms
guard; its navigation settle was 445 ms, while three later conservative settles
each consumed ~5 s. BGG took 112.50 s / 12 calls / 64.364 s executor environment
time, with missing-content guards, unsuccessful reads and a security-verification
page. Thumbtack's final answer still contained `Loading`, after a click-intercept
repair. Best Buy returned its search shell without products. UPS returned a
missing-page message. The latter two were already failures in main; Justice and
Thumbtack regressed while BBB changed from fail to pass.

The one permitted retry adds an additional pending-Fetch/XHR condition within
the *same* DOMContentLoaded + 300 ms stable / 2 s navigation budget. A route can
otherwise expose a stable loading shell while its data is in flight. Images do
not hold this condition; Fetch/XHR are classified by resource type, never host.
The retry adds a local SPA regression whose data arrives after 600 ms, alongside
the slow-fetch capped/non-quiet case. All four headless mechanism tests pass.
An initial headless retry failed the whole-command <2.2 s check with a 2.235 s
settle under build contention; its raw log is retained in
`speed-realsites/overnight-retry-headless-initial.txt`. The outer SPA check now
allows input/process/scheduling overhead, retains the non-quiet assertion, and
the separate uncommitted-navigation test still asserts the settle span's range.

Gateway caching is already functioning: all six second model calls in run 1
have nonzero `cache_read_input_tokens` (2,100–4,741). Justice call 1 created
4,493 cache tokens, and call 2 read those 4,493 tokens. No cache header, placement
or minimum-size workaround was necessary. The captured system/tools prefix is
immutable over re-entry. Call 2's new messages therefore extend the same prefix.

[Every run-1 model call](speed-realsites/overnight-gate-1.calls.csv) records task,
call index, uncached input, cache creation/read tokens, output tokens, first-token
latency and total response latency. Across 30 calls, median client-observed TTFT
is 2,332.840 ms and median total is 2,872.083 ms. TTFT starts before HTTP send and
ends at the first nonempty generated text, tool-JSON or thinking delta; it
excludes SSE metadata and includes gateway buffering. Total ends when the
complete response stream is consumed. The baseline did not record per-call
latencies, so it cannot support a TTFT comparison.

Judging was resumed incrementally. Two rows (Drugs.com and Best Buy) were
redundantly judged when an earlier invocation was still finishing; both repeats
had identical judge-a/b verdicts. The canonical file retains the *first* judgment
for each task, in harness order. All 12 raw attempts are archived in
`bench/results/omw-easy-speed-overnight-1.judge-attempts.jsonl`; no verdict was
selected by outcome.

Exact commands (from `.worktrees/speed-realsites`; repeat `N=1` then `N=2`):

```sh
cargo build --release
cargo test --workspace
uv run bench/headless_speed.py
N=1
env ANTHROPIC_MODEL=claude-sonnet-5-5 BDU_MODEL=claude-sonnet-5-5 \
  BDU_CDP=http://127.0.0.1:19222 BDU_SESSION=speed-overnight BDU_NO_REGISTRY=1 \
  flock /tmp/bdu-chrome-19222.lock uv run bench/harness.py \
  --tasks-file bench/omw-tasks.json --levels easy --arms bdu --repeats 1 \
  --bdu target/release/bdu --results bench/results/omw-easy-speed-overnight-${N}.jsonl
uv run bench/judge.py bench/results/omw-easy-speed-overnight-${N}.jsonl
uv run bench/speed_gate_report.py bench/results/omw-easy-main-today.judged.jsonl \
  bench/results/omw-easy-speed-overnight-${N}.judged.jsonl \
  --output docs/evidence/speed-realsites/overnight-gate-${N}.json
```

Run-1 binary SHA256: `f8e6e4f0750f41fcbf846e5a924ea5bca3d4065cc24646d432e02d11aa3e8528`.
Retry binary SHA256: `1504b183ef083d12c006b083e9133dfe7524c59fbe8c0549f8e70912e42b08cd`.
The second rebase only incorporated the newer overnight-plan document; it did
not change the measured runtime. Rust workspace tests pass: 218 passed,
10 intentionally ignored opt-in tests. The headless mechanism run executes its
four ignored tests explicitly on a disposable profile and random CDP port.

### Final decision: ship the minimal fallback

| Arm | Judge-a pass | Median wall | Median env | Calls | Gate |
|---|---:|---:|---:|---:|---|
| Same-day main | 6/10 | 23.709 s | 10.524 s | 49 | baseline |
| Speed run 1 | 5/10 | 11.947 s | 2.183 s | 30 | fail: accuracy |
| Speed retry (pending route-data check) | 4/10 | 7.858 s | 2.512 s | 19 | fail: accuracy |

The permitted retry failed, so the branch was reduced to the hit-test coordinate
correction and diagnostics. Its `cli/src/surface.rs` runtime diff against main
is solely the document-coordinate conversion for `DOM.getNodeForLocation` after
scrolling; input dispatch remains in viewport coordinates. The settler's only
diff is exposing the shared profile collector. Default settle, navigation waits,
frame-based actionability, the original actionability deadline, foregrounding,
and repeated-settle behavior all match main. The experimental FAST policy is
not present in the merged runtime. The breadcrumb answer-validation change was
also removed so no unrelated behavioral changes enter through this fallback.

Kept diagnostics: connection, initial navigation/settle, brief and close phases;
executor/model overlap reconciliation and residual time; profile JSON; per-call
cache usage, TTFT and total response latency. System/tools are captured once per
client for an immutable cache prefix. The harness records profiles and honors
its selected CDP endpoint for execution, page counts and cleanup.

The full experiments, opt-in scoped settle, route-data revision and four-test
mechanism suite are preserved at branch `speed-realsites-experiment-20261103`
(tip `bf215dc` before the fallback). Both failed accuracy runs and their complete
per-task phase/deopt evidence remain committed; no additional model retry was
run. The experimental four-test passing log is
`speed-realsites/overnight-experiment-headless.txt`. The final
`speed-realsites/headless-fixture.txt` instead tests only the coordinate fix on
main's unchanged settle/actionability policy and passes.

[Retry gate JSON](speed-realsites/overnight-gate-2.json) records each task's
verdict, phases, deopts and failure. Thumbtack now returns actual electrician
matches and passes judge-a. Justice still returns navigation links; BGG dumps
lists without identifying a game meeting both constraints; Best Buy returns a
search shell; UPS returns a missing-page message. BBB is rejected because the
captcha makes the observed page ambiguous. Drugs.com is rejected by the existing
text judge for lack of independent observations: the action-only history has
attempted commands and the final answer, rather than their execution outputs.
The same task passed judge-a in the baseline and first speed run; this is a
limitation/variability of the unchanged text judging protocol, not a reason to
override its recorded verdict. Weather, Thumbtack, Apple and Mayo pass.

[Every retry model call](speed-realsites/overnight-gate-2.calls.csv) records TTFT
and total latency for all 19 calls. Medians: **1,532.535 ms TTFT**, **2,314.683 ms
total**. All five second calls have nonzero cache reads (2,354–4,779 tokens),
including Justice call 2 at 4,493 tokens. Across both runs every second call
(11/11) reads the cache. No prompt-cache repair is required.

These timings belong to the rejected speed candidates. The merged minimal
fallback was verified by workspace tests and its dedicated coordinate regression;
it was not given a third model/accuracy run, so neither candidate's timing or
accuracy is attributed to the final merged runtime. Held-out/full-Easy and
owned-browser acceptance remain separate overnight work.

Final fallback verification: `cargo build --release`; `cargo test --workspace`
(**216 passed**, 0 failed, 7 opt-in ignored); `uv run bench/headless_speed.py`
(**1 coordinate regression passed**); `cargo fmt --all -- --check`;
`git diff --check`. Rebasing onto main's newer overnight-plan additions changed
only documentation/benchmark artifacts and retained the verified runtime.
