# Capped planner loops

Worktree `.worktrees/cap-loops`, branch `cap-loops`, based on main `52a667f`.
Default remains **OFF**: the two full paired repeats are complete, and the
accuracy gate fails. [PR #52](https://git.harivan.sh/harivansh-afk/browser-dom-use/pulls/52)
is open against main. No merge or deployment.

## Historical audit

Reviewed every 12-call row in both requested off-arm repeats: **31 rows**,
including **28 empty cap exhaustions (16/12)** and **three actual call-12
returns (2/1)**. These are different denominators; a call-12 success is not
an exhausted empty cap. Sources and SHA-256 hashes, per-call programs, reasons,
URLs and original bounded host observations are in
[historical-audit.json](../../bench/results/cap-loops/historical-audit.json).

The table uses one primary cause per row. Secondary symptoms overlap: bot walls
also repeat guards, root retries and missing tool calls; executor failures can
also repeat without reads. No task re-navigates to the root on literally every
call. No strict two-page cycle is the primary cause. Repeated no-return calls
are common, but most selected non-blocked traces include new reads or navigation;
this audit does not relabel productive exploration as proven no-read stagnation.
Qatar R2 calls 9/10 specifically add only empty baggage-link reads before the
last navigation read; this is the primary missing-return/no-new-read case.
Historical host traces are bounded to 4,000 characters: URLs and later read values
are sometimes absent/truncated. Missing URLs are not inferred as unchanged, and
lack of visible new values is not proof that no read occurred. The new loop uses
full live URLs and host-recorded read values instead.

| Primary classification | R1 empty caps | R2 empty caps | All 12-call rows |
|---|---:|---:|---:|
| Same guard on same page | 1 | 0 | 1 |
| Missing return with no new reads | 0 | 1 | 1 |
| Alternating two pages | 0 | 0 | 0 |
| Bot wall or login | 3 | 3 | 6 |
| Root navigation every call | 0 | 0 | 0 |
| Search never finds entity | 4 | 3 | 7 |
| Repeated executor errors | 5 | 3 | 10 |
| Other (see per-row notes) | 3 | 2 | 6 |
| **Total** | **16** | **12** | **31** |

| Repeat / task ID | Primary cause | Audit |
|---|---|---|
| 1 / `005be9dd91c95669d6ddde9ae667125c` | Repeated executor errors | Qatar: calls 4-5 obscured; 8/10 offscreen baggage control; 9 wrong link role; 11 offscreen heading. Homepage -> Help -> animals page, never allowance. |
| 1 / `246d654fab7c31d9651007e39e75f74f` | Repeated executor errors | Recreation: selected-state syntax, invalid node IDs, missing sort/heading/dialog. Returns on call 12, but both judges fail; not an empty cap. |
| 1 / `26a0e5c21c145dd8448aa92f35bec5ea` | Search never finds entity | Healthgrades: location selection fails; resets to root at 6, stays there through 10, reaches Columbus results at 11-12 but never finishes telehealth filter. |
| 1 / `3dca7cbe7d086619d837ff9f5312cebc` | Repeated executor errors | SHEIN: calls 6-8 and 10-12 obscured category expansion on Automotive; 3 wrong navigation selector; never reaches Car Jack. |
| 1 / `461ab9b0c7b20ac5f912704480979c65` | Other (see per-row notes) | NYSE: progressive exploration through Regulation and search to Rule 605; calls 10-12 read page/table/July links, all omit return. Trace URLs often truncated away. |
| 1 / `5e1b8254c123c80178cc28e0afdb14f0` | Other (see per-row notes) | SeatGeek: Help footer offscreen twice, then error pages at /help and root. Alternates missing tool with guards on an empty error page. No captured bot/login marker establishes a wall. |
| 1 / `662ae0f2d3ac851dbcdd245f908277e3` | Other (see per-row notes) | Wanderlog: destination autosuggest failures, then road-trip navigation. Returns on call 12; judge B passes. Productive late progress, not an empty cap. |
| 1 / `95cad96f2e43f3c0d8efad1331c77c8c` | Repeated executor errors | Rotten Tomatoes: repeated invalid all selectors (1/2/5/7/9), absent TV heading and final regex miss. Main/navigation/footer reads interrupt the selector loop. |
| 1 / `99daaed9a83c266341d28aa40067d376` | Bot wall or login | BoardGameGeek: Just a moment / Performing security verification throughout; missing tool calls alternate with failed Hotness/Browse guards and repeated status reads. |
| 1 / `9bb63ad0e38d5691a618932a8b31c05a` | Bot wall or login | Google Shopping: search redirects to /sorry; same Nest Hello guard repeatedly fails. Root retry returns to same traffic wall; missing tool and document reads alternate. |
| 1 / `9f1cba613830ca1c6a58f9498c06e679` | Search never finds entity | Redfin: variations of St Augustine do not select the destination; repeated URL guards on /real-estate-agents, then obscured suggestions. Last program navigates farther but has no return. |
| 1 / `bb314cb80f0f8489135cbf59074d11e2` | Other (see per-row notes) | ICLR: menu/year exploration misses 2016; resets root at 5/9, wanders to 2026 and Downloads. Different pages, not a strict two-page cycle or root every call. |
| 1 / `bbbc243b4f18a7a897f0bc84e11d293f` | Search never finds entity | NBA: Chris Paul absent from current-season rows; invalid All selection followed by pagination/regex misses. Multiple new table reads, entity never found. |
| 1 / `c2153fc053112e89c2f103869c4d6890` | Same guard on same page | Thumbtack: Every week radio absent at 5/6/11 on instant-results; intervening modal obscuration at 7/8. Root retry at 12 repeats search without resolving weekly requirement. |
| 1 / `cad62d2be0c53f08a416457486b3db23` | Repeated executor errors | Adopt-a-Pet: textbox role mismatch and offscreen Location/Charlottesville, disabled Loading button; keyboard workaround reaches search interstitial at 12 but old textbox guard fails. |
| 1 / `d71be72aa25c3eab8eea47a0e60382e2` | Repeated executor errors | Apple: offscreen global/local navigation and missing Tech Specs link repeat; scroll/read detours never expose requested page. |
| 1 / `db1ffb5e60578597d1c3aa3c389ac7b1` | Bot wall or login | Google Shopping: search -> /sorry traffic wall; root retries at 3/6/8 and category navigation still end at /sorry. Repeated missing tool calls. |
| 1 / `e24662008c3be5d56f986f232fcec447` | Search never finds entity | Google Finance: obsolete search labels; moves into #research; root navigation refused, Home obscured, asks new chat UI for WWE without extracting stock history. |
| 2 / `005be9dd91c95669d6ddde9ae667125c` | Missing return with no new reads | Qatar: missing-return loop; calls 9/10 reread baggage/allowance links and add only empty values after root/animals navigation. Calls 1/2/4/6/11 also fail selectors/actions/guards; final navigation read at 12 again omits return. |
| 2 / `20a460a8fe1971b84411c5b1e6ac4186` | Repeated executor errors | StubHub: Edit/searchbox/textbox/combobox absent; search/location controls obscured and Charlottesville text offscreen. Cannot set Las Vegas. |
| 2 / `271b36efd4346721b5542488ff997042` | Repeated executor errors | Best Buy: three obscured search attempts, menu route, bad checked-state guards. Recovers and returns at 12; both judges pass. Not an empty cap. |
| 2 / `29b7372d5a3884a2ba831af2d117af3c` | Search never finds entity | Google Finance Microsoft: legacy search labels and MSFT URL guard fail; #research reads, denied root reset, obscured Home. Eventually clicks option on call 12 but omits return. |
| 2 / `3dca7cbe7d086619d837ff9f5312cebc` | Repeated executor errors | SHEIN: Automotive expansion controls obscured repeatedly; wrong navigation x3 selector; last Car Jack link still absent. |
| 2 / `461ab9b0c7b20ac5f912704480979c65` | Other (see per-row notes) | NYSE: reaches Rule 605 at 7, repeatedly extracts July 2024 links/table at 8-12; link reads resolve to page URL, row selector absent, excessive indexed link reads fail. New reads exist; cannot certify no-new-values from truncated trace. |
| 2 / `662ae0f2d3ac851dbcdd245f908277e3` | Other (see per-row notes) | Wanderlog: navigation/autosuggest exploration 1-8, then Road trip -> route -> drive at 9-11; headings read at 12 without return. Productive late navigation still exhausts cap. |
| 2 / `99daaed9a83c266341d28aa40067d376` | Bot wall or login | BoardGameGeek: security verification throughout; failed negated verification and Hotness guards, missing tools, repeated main reads. |
| 2 / `9bb63ad0e38d5691a618932a8b31c05a` | Bot wall or login | Google Shopping: Nest Hello searches return /sorry; root retries 3/7/11, same guard, repeated unusual-traffic reads and missing tools. |
| 2 / `bbbc243b4f18a7a897f0bc84e11d293f` | Search never finds entity | NBA: wrong All combobox, missing Chris Paul rows; navigates to players at 9, name search still empty, historic toggle at 12; no return. |
| 2 / `d71be72aa25c3eab8eea47a0e60382e2` | Repeated executor errors | Apple: offscreen Mac/local-nav controls and missing Tech Specs repeat; list/article reads and large scrolls cannot locate destination. |
| 2 / `db1ffb5e60578597d1c3aa3c389ac7b1` | Bot wall or login | Google Shopping: Screen size guard fails at /sorry, root/category alternative also lands at traffic wall; final notice read, no return. |
| 2 / `e24662008c3be5d56f986f232fcec447` | Search never finds entity | Google Finance WWE: obsolete selectors, #research, refused root navigation and obscured Home; new Ask anything chat rather than quote search; no proven stock history. |

## Crash root cause

All five non-JSON exit-1 rows fail before the first planner call in initial
`surface.navigate(...).await.context("navigate")?`: one Weather Network redirect
loop (`net::ERR_TOO_MANY_REDIRECTS`) in R1, then four DNS resolution failures
(`net::ERR_NAME_NOT_RESOLVED`) for Reddit, AccuWeather, Best Buy and Weather
Network late in R2. These are propagated navigation errors, not Rust panics or
model JSON failures. `Ops::run` used to return `Err` and the CLI printed only
stderr. There is also a separate Thumbtack 180-second harness timeout in R2.

Goal-run failures now produce a structured unsuccessful JSON response with the
full error chain and an explanatory answer, save the trajectory and close the
session on failure. Unknown accounting is explicitly marked unavailable. The
harness retains the error, so serialization does not turn failure into a pass.
This fixes the protocol/cleanup failure; it does not fix external DNS or site
redirects. Model-free live probes reproduce the redirect failure and verify JSON,
nonempty explanation and cleanup. No retry disguises a failed attempt.

## Guard design

`BDU_LOOP_GUARD=1` enables task-local state. A deopt repeats if its exact reason
and full URL occurred before, or if two consecutive calls produce no new nonempty
host read values. Variable renaming does not count as progress. The next feedback
quotes what failed, forbids repeating it/root restart, lists observed search
controls and goal-word-matching executor hrefs, and shows local atlas search
URL templates when available. Templates do not bypass observed-URL policy.

After the second repeat, or before call 10, the next call must return. The executor
permits missing citations only in this host-selected terminal mode and appends
an explicit unproven-requirements list; ordinary returns retain the existing
contract. An omitted/deopting final return gets an explicit incomplete host
response with current observations and every requirement unproven. Best-effort
responses are labelled `best_effort`, `verified: false`, and cannot enter the
registry. `success`/harness `completed` denotes a completed response, not a judge
pass. Counters `loop_guard_triggers` and `best_effort_returns` are in the harness.

A block header or narrow visible bot/login-wall marker stops immediately,
including before call one. Ordinary Sign in links are not walls. Trajectories
label terminal best-effort responses separately from accepted evidence proofs.

## Paired measurement

All **332 attempts** completed (83 tasks x two arms x two repeats), with A/B
results attached to all rows. All failures and ungraded cells remain in the
83-task denominator. No task or valid judgment was rerolled. The unchanged
`bench/judge.py` uses Opus 5.5 A/B with observations; `bench/harness.py::run_one`
uses Sonnet 5.5 and the twelve-call cap. The guard's terminal mode bounds its
planner at ten calls. Arm order alternates by task and reverses in repeat two.

| Repeat / arm | N | Judge A | Judge B | Median wall s | Mean calls | Total tokens | Empty cap hits | Empty answers | Crashes | B on prior caps |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 / off | 83 | 41 | 39 | 31.62 | 6.60 | 7,791,486 | 10 | 11 | 0 | 4/19 |
| 1 / on | 83 | 22 | 28 | 17.22 | 3.90 | 3,921,943 | 0 | 0 | 0 | 2/19 |
| 2 / off | 83 | 41 | 39 | 33.13 | 6.70 | 9,271,354 | 13 | 13 | 0 | 3/19 |
| 2 / on | 83 | 24 | 29 | 20.09 | 3.84 | 3,428,975 | 0 | 0 | 0 | 1/19 |

Previously capped subset: **19 unique task IDs**, the union of historical empty-cap tasks; fixed before new measurement. Counts use all attempted tasks; ungraded cells fail closed. Calls and tokens exclude unavailable accounting, so token totals are lower bounds if accounting is missing. Empty cap hits exclude call-12 terminal returns. Crashes means non-JSON process failures; structured errors are retained separately below.

off-r1: 83/83 judged; 81/83 accounting rows; 13 reached call 12; 2 execution/transport errors; 0/2 ungraded A/B; 0 triggered tasks (0 triggers), 0 best-effort returns, 11 blocked. Redacted trajectory answers: 1; missing trajectories: 1; trajectory consistency errors: 0.

on-r1: 83/83 judged; 82/83 accounting rows; 0 reached call 12; 1 execution/transport errors; 0/0 ungraded A/B; 53 triggered tasks (93 triggers), 40 best-effort returns, 13 blocked. Redacted trajectory answers: 0; missing trajectories: 0; trajectory consistency errors: 0.

off-r2: 83/83 judged; 83/83 accounting rows; 16 reached call 12; 0 execution/transport errors; 0/3 ungraded A/B; 0 triggered tasks (0 triggers), 0 best-effort returns, 11 blocked. Redacted trajectory answers: 0; missing trajectories: 0; trajectory consistency errors: 0.

on-r2: 83/83 judged; 82/83 accounting rows; 0 reached call 12; 1 execution/transport errors; 0/0 ungraded A/B; 52 triggered tasks (89 triggers), 37 best-effort returns, 11 blocked. Redacted trajectory answers: 2; missing trajectories: 0; trajectory consistency errors: 0.


**Decision: keep the default OFF.** The gate requires on-arm B at least equal to
control in each repeat and at least half as many empty cap exhaustions in each.
R1 B fell from 39 to 28, so the gate fails regardless of R2. Cap elimination is a
real improvement in termination, but it does not establish completed tasks.

Repeat 1: 5 B gains and 16 B losses among 83 matched tasks. Repeat 2: 4 B gains and 14 B losses among 83 matched tasks.

The losses cluster in forced early returns before reaching the required page.
For example, R1 Wanderlog (`662ae0f2d3ac851dbcdd245f908277e3`) stopped incomplete
at four calls while control passed B at eleven; Mayo Clinic
(`783ce6a3499fa7cf25bc12f8f0ecbbbb`) stopped at five while control passed at eleven.
The exact same missing-return reason on the same URL also occurs during useful
menu/search exploration. The requested repeat rule does not distinguish this
from a stalled loop. The host's incomplete fallback guarantees a response but
cannot supply facts the planner never reached. Partial answers stay unverified.

The immediate-wall rule also trusts existing BLOCKED headers. Parkers' initial
`BLOCKED: captcha` coexisted with normal content; control later navigated the
site. This may be a conservative false positive or a transient wall. No wall
classifier tuning was mixed into the measurement.

## Provenance and limitations

The same build-3 Chromium, private profile `/tmp/bdu-cap/profile` and port 19234
served all four arms. Browser/version/launcher provenance is in
[browser.json](../../bench/results/cap-loops/browser.json). Runtime
`ca34436ec26d2cb37223c13217698b6ec3fae530` was read back from trajectories; binary,
harness, judge and task hashes match [manifest.json](../../bench/results/cap-loops/manifest.json).
No runtime, harness or judge changes were made between pairs. Off and on include
the same unconditional JSON error fix. Registry, warm-first, atlas writes, SDK
hints and additional verifiers were disabled; local existing atlas metadata could
supply search-template hints on a repeat. Shared cookies/cache, live content and
provider/host load remain sources of variation.

The 19-task prior-cap subset is fixed from the union of the two historical empty
cap ID sets, not selected from the new outcomes. No blocked/impossible/error rows
are removed from scoring. Calls/tokens use available CLI accounting; unknown
usage is excluded, not imputed as zero. A harness timeout kills the process before
its end-of-run trajectory can be saved. Existing trajectory privacy rules also
redact cookie-recipe prose containing a colon; the harness judge evidence remains
available. Available trajectories were checked for call bounds, final-return
instructions, response consistency (allowing privacy redaction), runtime commit
and attached judge records. All 83 expected IDs, result hashes, and one remaining
private blank tab after cleanup were verified in every arm.

## Remaining failures

- **off-r1**: `2207bb4f21786690cfed20b37253fb8b`: navigate: action failed: navigate https://www.theweathernetwork.com/: net::ERR_TOO_MANY_REDIRECTS; `c2153fc053112e89c2f103869c4d6890`: TimeoutError: task exceeded wall-clock limit Ungraded cells: B: judge error: JSONDecodeError (2).
- **on-r1**: `2207bb4f21786690cfed20b37253fb8b`: navigate: action failed: navigate https://www.theweathernetwork.com/: net::ERR_TOO_MANY_REDIRECTS Ungraded cells: none.
- **off-r2**: No execution/transport errors. Ungraded cells: B: judge error: JSONDecodeError (3).
- **on-r2**: `9829f3087ab1f9c8eba6b6dd2b831d25`: no Chrome at http://127.0.0.1:19234; start it with --remote-debugging-port: error sending request for url (http://127.0.0.1:19234/json/version): operation timed out Ungraded cells: none.

External DNS/redirect failures, the Thumbtack timeout, broad block detection,
and the guard's accuracy regression are not repaired by this experiment. Judge
parse/schema failures remain failed closed; no valid judgment was rerolled.
Eleven ignored live Rust tests were not run. No main merge or deployment was
performed. The scratch browser was stopped and port 19234 was verified closed.

## Validation and exact commands

`cargo test`: **285 passed, 11 ignored**. Python harness tests: **36 passed**.
Five model-free live probes passed: partial cited return, ignored final-return
request, flag-off cap, zero-call wall, and redirect-error JSON/cleanup. The initial
compile failed on a missing URL import; it was fixed before the passing tests and
fixed release build. Every code/probe revision was committed and pushed before
tests or measurement. First-pair results were committed/pushed before repeat two.

Run from `/home/rathi/Documents/Git/browser-dom-use/.worktrees/cap-loops`:

```sh
git push origin cap-loops
cargo test > /tmp/bdu-cap-tests.log 2>&1
cargo build --release -p bdu > /tmp/bdu-cap-build.log 2>&1
cp /tmp/bdu-agent-b3/launch.sh /tmp/bdu-cap/launch.sh
sed -i 's@/tmp/bdu-agent-b3/profile@/tmp/bdu-cap/profile@g; s/19225/19234/g' /tmp/bdu-cap/launch.sh
export WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000
/tmp/bdu-cap/launch.sh > /tmp/bdu-cap/browser.log 2>&1
uv run --script bench/cap_probe.py --output /tmp/bdu-cap/probe.json
uv run --script bench/cap_audit.py
BDU_CDP=http://127.0.0.1:19234 uv run --no-project --with selectolax python -m unittest discover -s bench -p 'test_harness.py'
env -u HARNESS_LOCK -u BDU_ENGINE -u BDU_ALLOW_URL_GUESS -u ANTHROPIC_API_KEY uv run --script bench/cap_loops.py --repeat 1 --deadline 1793887200 --output bench/results/cap-loops > /tmp/bdu-cap/pair-r1.log 2>&1
# After first pair + both judges completed, commit/push the evidence, then:
env -u HARNESS_LOCK -u BDU_ENGINE -u BDU_ALLOW_URL_GUESS -u ANTHROPIC_API_KEY uv run --script bench/cap_loops.py --repeat 2 --deadline 1793887200 --output bench/results/cap-loops > /tmp/bdu-cap/pair-r2.log 2>&1
uv run --script bench/cap_report.py
# Runner invokes these incrementally for each arm/repeat, retaining completed judgments:
BDU_CDP=http://127.0.0.1:19234 uv run --script bench/judge.py bench/results/cap-loops/off-r1.jsonl
BDU_CDP=http://127.0.0.1:19234 uv run --script bench/judge.py bench/results/cap-loops/on-r1.jsonl
BDU_CDP=http://127.0.0.1:19234 uv run --script bench/judge.py bench/results/cap-loops/off-r2.jsonl
BDU_CDP=http://127.0.0.1:19234 uv run --script bench/judge.py bench/results/cap-loops/on-r2.jsonl
# Verify exact PID/profile/port before stopping the owned browser:
kill -TERM 714328
ss -ltnp 'sport = :19234'
```

Credentials were inherited, never printed or stored. No forbidden browser port
was contacted. The measurement deadline was 14:00 UTC on 2026-11-05, reserving
cleanup/report time within the 3.5-hour budget.
