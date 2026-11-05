# Overnight plan: past SOTA on Online-Mind2Web Easy

## Evening 2026-11-03: decisions and the JIT line

Decided with Hari: Python becomes the program language and the DSL goes; webjit becomes a
resident runtime (`webjit serve`) with thin CLI and MCP clients; the Decisions API verifier
goes in the loop once gated; the JIT API compiler is the line of work (spec:
`docs/JIT.md`). Findings that drove it: a fresh agent's review
(`docs/evidence/agent-review-1.md`), transcript evidence that agents bypass webjit for loops,
page-context fetch and DOM queries, 23 of 24 Easy-split sites loading JSON endpoints on
the homepage, and both browsers serving a 530 px viewport all night. The desktop-viewport run (branch `viewport`, `WEBJIT_VIEWPORT`, 83 tasks): judge A 37/75 (49%), judge B 42/75 (56%), median wall 33.9 s, browser time 8.2 s, against 58/46% A and 56/59% B at 530 px in two repeats. Neutral on accuracy, 3 s slower from heavier pages. Hygiene, not a lever; branch parked with the flag available, not merged. Workers tonight: `jit-recorder`, `jit-compiler`,
`jit-experiment`, `jit-verifier`, each on its own browser port, each with a measured
finish line from the spec's protocol.

**Evening results so far**
- Compiler (PR #31): 12 sites recorded, 33 SDK functions that replay, Decisions API at about 1 s per batched labelling call and $1.32 for 241 calls. Only 2 of 12 tasks answerable from the JSON-only SDK after a generic search; second pass (PR #32) admits first-party APIs on other origins, records during the real task, and templates server-rendered result pages as endpoints: 8 of 12 tasks answerable from the SDK alone, 63 functions replaying, 24 server-rendered endpoints. Remaining misses: Google Finance (framed RPC), StubHub and Best Buy (HTML shells), Recreation.gov (planner missed a sort). Decisions labelling across both passes: 461 calls, 1.1 s median, $3.23.
- JIT on six sites the compiler had never seen (Hacker News, ESPN, Allrecipes, IMDb, NPR, Wikipedia), run by hand: webjit solved all six through the UI while recording (13 to 2,408 requests per site); compiler templated 6 to 1,120 endpoints each and emitted 2 to 6 SDK functions per site; labelling about 1 s and a cent per 400 questions, roughly three minutes and ten cents per site. The emitted SDKs are unusable by a planner: hash names, empty docstrings, `path_5` parameters; the 12 Easy atlases share the defect. Replay found task-relevant rows on Allrecipes (the exact recipe) and NPR. Compiler pass three: names and docstrings from the labels, answerability computed by replay plus a decision question instead of a hand check, all 18 atlases regenerated, a Monty-target variant for the runtime.
- Compiler pass three (PR #36): semantic names and docstrings from labels, answerability by replay plus a decision predicate: 11 of 18 sites answer their task from the SDK at p >= 0.9 (5 of the 6 arbitrary ones), 89 functions replay, `sdk_monty.py` emitted for the runtime.
- Live check by hand in webjit's Python runtime on IMDb (recorder merged): homepage load, in-page fetch of the search page, in-page fetch of the title page, regex extraction: 4.0 s wall, zero model calls, correct title id. The warm-site shape works live; what remains is the runtime loading the SDK and the planner being steered to it (`jit-runtime`, in flight).
- SDK in webjit's runtime (PR #34, flags `WEBJIT_BRIEF_SDK`, routing, Python URL rule and evidence contract; Monty runs dataclasses but not exception inheritance or generators): 32 atlas-host tasks, two repeats: control judge B 42/64 at 34 s, SDK arm 34/64 at 30 s; the 8 compiler-answerable tasks: control 11/16 at 34 s, SDK 9/16 at 23 s with 40% fewer tokens. Faster, slightly less accurate; failures were missing arguments, fatal schema mismatches, fetch errors, and part of the run on the old hash-named SDKs. Pass two: named atlases frozen, the known-good call from the atlas shown as a worked example in the brief, schema mismatch as a warning, argument errors that name the arguments.
- SDK pass two in the runtime (PR #37, named atlases frozen, worked example in the brief, lenient schema): 32 tasks, two repeats, SDK arm judge B 29/64 at 27 s against control 42/64 at 34 s; answerable eight: 5/16 against 11/16 at 23 s against 34 s. 35 of 45 SDK calls returned data; the planner then answered from the first rows and skipped the goal's filters. Three measured passes, same shape: the planner takes the same shortcut with an API that it takes with a page. Decision: stop steering the planner; run the compiler's answerability procedure live (candidate calls from the atlas and the goal, executed in the page, rows graded by the decision model, planner used only to phrase) as its own arm on the 32 atlas-host tasks plus the six arbitrary ones. This is the first arm whose failure mode cannot be a planner shortcut.
- Live answerability arm (PR #39, `jit answer`): candidate SDK calls from the atlas and the goal, executed in the page, rows graded by the decision model, one phrasing call. 38 tasks: 5 accepted at p >= 0.9 and all 5 passed judge B; 7.8 s median; zero planner calls. Precision 100%, coverage 13%, and the coverage ceiling is mechanical: 28 fetch refusals because the runtime's fetch rejects the first-party origins the atlas allows, and a 3 s session-open limit that failed ESPN and Allrecipes before any candidate ran. Judge A cannot grade this arm (no action history). Next (`warm-first`): atlas origins allowed in fetch, the open limit fixed, and warm-first inside `webjit run` behind a flag: try the live answer on a warm site, fall back to the planner on abstain. On a warm site this can only raise accuracy, and it lowers wall by the coverage.
- Recorder (PR #30): network recording with action attribution, redaction, `requests()`, `fetch()` and `js()` host functions, 250 tests. Ten real-task recordings exported (3,677 requests, 680 JSON responses; Pelmorex observation and short-term endpoints, Thumbtack GraphQL ProList and SearchBar). Its 10-task check drifted 3 points inside the noise; merged with the brief's new `data:` line behind `WEBJIT_BRIEF_DATA`, default path byte-identical, end-of-run persistence 5 ms median. Next job `jit-runtime`: compiled SDKs loaded into webjit's Python runtime, SDK signatures in the brief behind `WEBJIT_BRIEF_SDK`, routing by a decision question, Python evidence contract and URL rule, measured on the 32 atlas-host tasks.
- Experiment arm (PR #33), pass one: a Python program with fetch, requests and js in a thin CPython runtime, no evidence contract. Cold: 1.5 calls, 19 s, 11k tokens, judge A 19/83 and B 12/83 against the UI arm's 42 and 40. Warm (32 tasks on atlas hosts): SDK loaded on 31, invoked on 6, judge A 11/32, B 5/32. The model wrote raw DOM JavaScript on 50 of 83 tasks and probed guessed URLs with fetch; 36 re-entries were missing `re` or `json` imports. Fast and wrong, like every unverified arm tonight. Pass two adds the evidence contract and the Decisions verifier to the arm, routes to an SDK function by a decision question before planning, forbids guessed URLs, and measures the 32 atlas-host tasks with two repeats, the 8 compiler-answerable tasks on their own line.
- Experiment arm pass two (PR #35): warm with contract, routing and verifier on 32 atlas-host tasks, two repeats: judge A 16/64 and B 16/64 against the UI arm's 35 and 36, 50 s median against 22 s, SDK invoked on 33 runs, zero tasks answered without navigation. On the 8 compiler-answerable tasks: 3/16 against 10/16. Audit: 77 re-entries were the arm's own proof rule rejecting cited SDK results, 9 were its leftover same-origin fetch block (which alone blocked four of the eight answerable cases), 41 were terminal execution failures. A broken measurement of the arm, not a verdict on the SDK; no third pass there. The product version (`jit-runtime`, Rust contract, observed-origin fetch) is the measurement that decides.
- Verifier (PR #29, `WEBJIT_VERIFY=1`, default off): on 20 tasks judge B 8 to 11, judge A 8 to 10, wall +8%, 224 to 387 ms per check, 80% agreement with the offline judge, about half a cent per task. The 83-task run with it on: judge A 33/72 (46%), judge B 36/72 (50%) against 56 to 59% off; median wall 40 s against 27 to 30; 8 calls; 27 tasks hit the cap and 2 of those passed. Among the 45 returns the verifier accepted, judge B passes 34 (76%). Verdict: good grader, bad loop. Next shape is verify-as-grade: one repair re-entry on rejection, then return the best answer labelled `verified: false` with the verdicts, so callers get a trust label with 76% precision instead of a cap burn. Measured (PR #38, `WEBJIT_VERIFY=grade`, 83 tasks): judge B 56.9%, the same as off; returns labelled verified pass judge B 72.5% (29/40) against 52.2% (12/23) for unverified; median wall 36 s against 27 to 30, 7 calls. Accuracy neutral, label useful, 20 to 33% slower. Merged as opt-in; default stays off. Results: `bench/results/easy83-owned-verify-r1.judged.jsonl`.

## Morning report, night 2 (2026-11-04, 08:10 local)

Nothing is running. Merged to main: PRs #41, #43, #44, #45. Open as evidence, not merged: #42 (step verification, negative result).

**What landed in main tonight**

- JIT warm path end to end: recorder, incremental compiler after every run (`WEBJIT_ATLAS=0` disables), warm-first hybrid behind `WEBJIT_WARM_FIRST=1`, `Agent.fetch` in the patched Chromium (incremental tree only; build 3 falls back to in-page fetch), candidate chaining, document-link rule.
- Grounding by citation: the answer may be formatted freely if every cited value appears. Smoke 24 to 28 of 30; gate-20 A 10 to 13, B 11 to 15.
- Verifier grade measured on two repeats and kept off (B 41/46 vs 45/44 off, 7 s slower, precision 69 to 74%).

**The compounding test (83 Easy tasks, empty atlas at start, warm from the previous repeat; same browser and judges)**

| repeat | warm fired | fired and correct (B) | judge A | judge B | median wall | mean calls |
|---|---:|---:|---:|---:|---:|---:|
| 1, cold | 0 | - | 38 | 36 | 28.8 s | 6.9 |
| 2 | 14 | 14/14 | 29 | 42 | 28.1 s | 5.6 |
| 3 | 15 | 15/15 | 27 | 39 | 28.0 s | 5.7 |
| after fire-rate fixes, r1 | 18 | 16/18 | | | | |
| after fire-rate fixes, r2 | 21 | 21/21 | | | | |

Held-out, 12 untouched sites, second visit: 3/12 and 1/12 fired, one false accept (Chronicle). Judge A falls on warm answers because they have no click history; B is the number. Fire rate on the 38-task answer set went 6 to 10 of 38 after `Agent.fetch` (35 of 36 fetch failures were CORS enforcement).

Why the warm path tops out: hand audit of 56 rejections: coverage 23 (fact on a page type the first visit never loaded), sequences 14, arguments 8, blocked 5, runtime 4, grader 2. Two thirds are facts the first visit did not see. The warm path is a real 25% of tasks at 7 to 13 s and near-perfect precision, not the route to the headline number.

**Cleanest current baseline on main (grounding job's off arm, two repeats, under load)**: judge B 45 and 44 of 83, judge A 40 and 40, median wall 21.7 and 21.9 s, 5 calls, 63k tokens. SOTA references: 83 to 90% accuracy, 22 s median.

**Step verification (first-visit accuracy lever)**: first build flagged a page-identity mismatch on most transitions and escalated each to Sonnet, so the on arm hit the 12-call cap (B level, wall doubled). Hand audit: 14/20 mismatches false, 1 true, 5 uncertain. Calibrated build, one paired repeat on the 83 split (PR #42, not merged):

| | off | on |
|---|---:|---:|
| judge A | 34 | 38 |
| judge B | 36 | 34 |
| median wall | 34.2 s | 48.0 s |
| planner calls (73 tasks with usage in both) | 485 | 562 |
| decision calls / choice re-entries | 0 | 1,914 / 280 |

Routing finding: 47 of 55 development deopts bypass the choice path, 17 of them programs that ended without a return. A choice over page elements cannot supply a missing read, proof or return. Step verification as built is a negative result; default off, PR left open as evidence. The accuracy lever is the missing-return class: the model will not write reads and returns for pages it has not seen. That is the one-shot gap named on night 1, now confirmed as the largest cold-path failure twice.

**Day 2 afternoon additions**

- Exploration on first contact (PR #47, merged, opt-in warm-first): second visit fire 21%, third visit 33% (43 tasks before budget), 39/39 accepts correct including all held-out, 8 novel sites 5/8 cold to 7/8 warm at 10 s. Judge B 53 to 58% on warm visits because the other two thirds still run the planner. Gate (80%, 12 s) not met.
- Two-phase return completion on Haiku 4.5 (PR #46, not merged): judge B 41 to 36 on the full repeat; completion accepted 44 of 279, 218 of the fallbacks were the completer abstaining because the reads did not contain the answer. Fourth negative result for fixing the planner's output after the fact. The reads themselves are wrong on unseen pages; the fix has to come before the program is written (lookahead from the atlas or exploration) or from sampling (racing).
- Explore-inline (PR #48, not merged): crawling during call one made first visits slower, 33 to 46 s, judge B 40 to 42; mid-run warm accepts fired 8% with 6 of 9 correct, because endpoints with pending labels were allowed. Lookahead on the same browser competes with the task's own loads.
- Racing N=2 (PR #49, not merged): judge B 46 to 35 on repeat 1, 24 to 25 on repeat 2 (52 tasks); median wall 26 to 42 s; tokens 0.82x. 63 of 81 races ended with both programs deopting, and only 5 of 18 contract wins passed judge B. Consistency did not improve (B both 19/19, at least once 31/27). Hidden targets reject native clicks, so programs ran on background tabs. Sampling two programs from the same blind planner does not produce an independent second try.
- Trajectories (PR #50, merged): every run writes a local training record with judge verdicts joined by the harness; `webjit trajectories stats|export`.
- Vision fallback (PR #51, not merged): screenshot step loop after the second deopt. First build triggered on 90% of tasks and lost (B 42 to 36/33). Fixed trigger and strict action schema: B 41 vs 41, wall 30 to 34 s, planner tokens down 88%, vision tokens 4.5M. Trigger still fired on 88% of tasks because almost every task deopts twice. Same model with screenshots is exactly as accurate as the same model with text. The gap is not text versus pixels.
- Failure anatomy of the off arm (two repeats): 42 pass; 9 blocked or impossible; 16 and 12 hit the 12-call cap and return nothing; 1 and 4 crashed with "webjit returned non-JSON (exit 1)"; the rest are wrong or unproven answers. A fifth of the split spends 36 s of model time and produces no answer. That class is engineering, not planner intelligence.
- Loop guard (PR #52, merged with the guard off by default): the audit of 28 capped tasks: 10 repeated executor errors (obscured clicks, offscreen targets, role mismatches, stale refs), 7 searches that never find the entity, 6 bot walls, 5 other. Only 2 were planner loops. The guard eliminated empty caps and halved wall and tokens but cut judge B 39 to 28 in both repeats: it stops productive exploration. The crash fix (DNS failures and redirect loops now return structured errors) is on.
- Executor robustness (PR #53, merged): obscured-click recovery in the browser patch (0004), stale-node retry, role fallbacks. One run: obscured errors 18 to 0, judge B 43 vs 44, two of six historically capped tasks now pass. `find` and `wait` were briefed to the model in the measured run and caused 48 new selector misses, so they stay in the code but out of the brief (`WEBJIT_BRIEF_FIND=1`). The merged subset was not re-benchmarked. Codex quota exhausted until Nov 10; the measurement was finished by a Claude agent. Rule from Hari: one run per experiment, reuse existing baselines, second repeat only before a default flip.
- Cold-path experiments stop here: gate, grade, step verification, two-phase, explore-inline, racing were all negative. Open decisions for Hari: vision fallback on deopt, or the policy model.

**What to look at first**
1. `docs/evidence/atlas-every-run.md` and `docs/evidence/fire-rate.md` for the warm path and the rejection audit.
2. `docs/evidence/grounding.md` for the baseline and the grade decision.
3. `docs/evidence/step-verify.md` for the calibration audit; the paired table lands when the job reports.

Open decisions for Hari: install the `Agent.fetch` build as the owned browser (19223) and daily Chrome (one restart each); whether warm-first goes default-on at 25% fire rate with the 0.9 bar, or waits for 95% precision on held-out.

## Morning report

Status at 13:00 UTC. All workers finished; nothing is running.

**Gates on the Easy split (83 official tasks, owned browser, Sonnet agent, Opus judge)**

| gate | target | pre-change main | tonight's main (evidence-return) | met |
|---|---|---|---|---|
| G1 judge pass | >= 80% eligible | A 40%, B 20% | A 51-62% (judge noise), B 65% | no |
| G2 median wall | <= 12 s | 18.4 s | 25.4 s stock, 25.6 s native engine | no |
| G3 median calls | <= 2 | 3 | 3.5 | no |
| G4 median tokens | <= 30k | 21k | 31k | no, by 1k |

Accuracy moved a lot (judge B tripled), speed went backwards because accuracy costs calls, and the native engine's browser-time saving (9.6 s to 6.1 s) is real but hidden behind model calls. The honest comparison row is the matched competitor run: on the same tasks, model, judge and browser, webjit passes more easy tasks than Browser Use and Stagehand at a quarter of the tokens, and all three fail medium and hard.

**Final: current main, native engine, two repeats (13:00 UTC)**

| repeat | judge A | judge B | wall | browser time | calls |
|---|---:|---:|---:|---:|---:|
| 1 | 58% | 56% | 26.9 s | 5.2 s | 5 |
| 2 | 46% | 59% | 30.0 s | 5.7 s | 6 |

Judge-B pass in both repeats 41%, in at least one 74%, agreement 47 of 70 paired tasks. The consistency gap (41 to 74) is the biggest number on the board: the system can do three quarters of the Easy split, it just does not do the same three quarters twice. That is where the next day goes: deterministic programs for sites already seen (registry with proofs, now merged), and the one-shot gap below.

**Still running at 10:40 UTC (all finished by 13:00)**
- A two-repeat Easy-split run of current main (142a0f6, native engine on build 3, owned browser restarted on build 3) with judging chained; results land in `/tmp/easy83-main-bench/results/` and give repeat agreement for the first time.
- The persistent Chromium build tree (/home/rathi/chromium-build) finished priming at 11:24 UTC. A handler change plus patch 0002 then rebuilt in 104 s (37 ninja steps). Iteration commands are in chromium/incremental.md.
- Fused `Agent.act` (patch 0002) verified at runtime: trusted click on a hidden tab, effect, final URL and annotated content in one reply, repeated calls on one session. Median round trip 13.5 ms versus 14.7 ms for the three-message sequence on a quiet local page, so the fused call is about protocol tidiness, not speed; the speed lives in the native stability wait. A full Nix release build with 0002 is not built. PR #4 (patch set, scripts, evidence) merged.

**What to look at first**
1. `docs/BENCH.md` Headline section and `docs/evidence/competitors-omw.md` for the numbers.
2. Your daily Chrome runs the patched build 3; see the Chromium section below for how to go back.
3. The next lever is the one-shot gap: in every run the largest deopt class is a program that ends without a return (explore in call one, answer in call two). Lookahead briefs or a two-phase program contract would turn 3.5 calls into 2.

**Merged to main tonight**
- Hit-test coordinate fix and per-phase timing diagnostics (from the speed branch).
- Prompt caching confirmed through the gateway: every second call reads cached tokens; median time-to-first-token 2.3 s, total 2.9 s per call.
- `webjit browser start|status|stop`: webjit owns a persistent headful patched Chromium on 19223; commands prefer it when running.

**Merged, accuracy**
- Evidence-return contract (PR #21): programs declare `require` lines and a `return` must cite a read or guard per requirement, or it is a deopt. Medium+hard 1/18 to 4/18 (judge B 0 to 3), held-out easy seed 31 5/10 to 6/10 (judge B 0 to 7/10). Cost: calls 22 to 47 and wall 15.5 s to 33.9 s on the easy slice. Accuracy was the gap; the Chromium path is where the time comes back.

- No-guessed-URL rule (PR #22): a navigate to an address never seen on the site, or a landing on a 404/error page, is a deopt. Six guessed-URL failures 0/6 to 2/6; held-out seed 31 4/10 to 5/10; calls and wall up again. The combination with evidence-return had not been measured when merged; the headline run below measures it.

**Competitors on the same tasks, model, judge and browser (PR #26)**

| level | webjit (no replay) A / B | Browser Use A / B | Stagehand A / B | webjit wall, tokens | Browser Use wall, tokens | Stagehand wall, tokens |
|---|---|---|---|---|---|---|
| easy (10) | 6 / 6 | 3 / 0 | 5 / 1 | 26 s, 30k | 58 s, 115k | 23 s, 80k |
| medium (10) | 1 / 3 | 2 / 0 | 2 / 2 | 74 s | 75 s, 202k | 39 s, 107k |
| hard (10) | 1 / 1 | 2 / 0 | 1 / 0 | 71 s | 81 s, 210k | 49 s, 159k |

Reading: with the same model and judge, webjit is at or above both frameworks on easy at a quarter of the tokens, and every framework fails medium and hard. Judge B sees observations only for webjit, so compare on judge A across frameworks. The medium/hard gap is the model and the text-only view, not something either competitor has solved with Sonnet. Defect found: default webjit replayed seven registry entries recorded before the evidence contract and lost two easy passes to them; the registry should only hold programs that passed the contract (fix queued for the morning).

**Easy split, 83 tasks, owned browser, all four runs judged (judge B sees webjit's observations)**

| main at | engine | eligible | judge A | judge B | median wall | browser time | calls | tokens |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| pre-change (62ad4e5) | stock | 70 | 28 (40%) | 14 (20%) | 18.4 s | 5.6 s | 3 | 21k |
| evidence-return (70fda1b) | stock | 72 | 37 (51%) | 47 (65%) | 25.4 s | 9.6 s | 3.5 | 31k |
| + URL rule (b8ec6cc) | stock | 72 | 39 (54%) | 44 (61%) | 35.1 s | 9.7 s | 6 | 54k |
| + URL rule, build 3 (0eee380) | native | 74 | 38 (51%) | 36 (49%) | 25.6 s | 6.1 s | 5 | 54k |

Reading: the evidence contract is the accuracy gain of the night (judge B 20% to 65%). The URL-rule run cost 10 s and 2.5 calls more for the same accuracy, but a gated revert of its prompt paragraph (branch `url-prompt-revert`, 20 tasks: judge A 9, B 8, 7 calls) did worse than either main on the same tasks (combined 13/15 at 6 calls, evidence-only 12/12 at 4), so the extra cost is not the paragraph and main keeps PR #22. Between-run variance from live sites and the judge is larger than the differences being chased here; the next comparisons need 3 repeats, which the merged harness now supports. The native engine removes 3.5 s of browser time on identical code; wall then follows model calls.

**Easy split, 83 tasks, owned browser (first full runs)**
- Pre-change main: judge A 28/70 eligible (40%), judge B 14/70 (20%), 13 ineligible, median wall 18.4 s, median 3 calls, about 21k tokens per task. Two independent judge passes agree on judge A.
- Second baseline from the Easy-split worker, same pre-change main, your Chrome: judge A 28/74 (38%), judge B 15/74 (20%), 9 ineligible, median wall 20.9 s, 3 calls, 18.7k tokens. Two environments, same number, so the baseline is solid.
- Reference bar, from the Online-Mind2Web paper (human evaluation, screenshot agents): Claude Computer Use 3.7 at 90.4% and OpenAI Operator at 83.1% on Easy. Browser Use Bench's 79.6 is a rubric score on a different, encrypted set. The 80% gate in this plan is below the paper's Easy rows.
- Evidence-return main (70fda1b), full split, owned browser: judge A 45/72 eligible (62%) versus 28/70 (40%) before; median wall 25.4 s versus 18.4 s; browser time 9.6 s versus 5.6 s; 3.5 calls versus 3; 31k tokens versus 21k. A second judge pass on the same rows with webjit's observations attached: judge A 37/72 (51%), judge B 47/72 (65%), both 35. The two judge-A passes on identical rows differ by 8 tasks, so a single judge pass carries about plus or minus 10 points of noise; the baseline's two passes agreed at 40%. Judge B at 65% against 20% before is the cleanest signal that the evidence contract works. Combined main (b8ec6cc): queued behind it on the same browser. Native-engine run on build 3: browser time per task 3.8 s versus 9.6 s on the stock path on the first 22 tasks.
- The Easy-split worker timed out at the 4 h MCP limit after completing its baseline; its infrastructure (loader, lock, ineligible tag, repeats, report, SOTA table) is being merged by a follow-up job.
- Main before evidence-return: 12 of 83 ineligible (captcha, access denied). Judge A about 38% of eligible on a judge that could not see observations; a re-judge with observations and the run on the new main are in flight. Median wall 17.6 s, median 2 calls.
- Failure clusters on the 32 judged failures: no observed evidence exported to the judge (about 12, partly a measurement artifact now fixed), guessed deep URLs landing on 404 or a hub page (6, worker `no-guess-urls` in flight), stopped at the landing or results page without applying the goal's filters (about 10, addressed by evidence-return), silent action failures (3), carousel content lifted as "Slide 1, Slide 2" (1).

**Measured and withheld**
- Read-settle (wait where the program reads): slower and no more accurate on tuned or held-out slices. PR #17 unmerged.
- Fast settle (DOMContentLoaded + 300 ms, 2 s cap): wall 23.7 s to 7.9 s but passes 6 to 4 of 10, because programs read loading shells. Follow-up `read-settle` waits where the program reads instead.
- Prompt tuning for one-shot: no gain over main on the easy slice; the dominant deopt is programs ending without a return, often because the DSL cannot filter or compute over what it read. That points at Python, which the `python-default` worker is deciding.
- Tracker blocking (`WEBJIT_BLOCK=1`, PR #18): four of eight sites settle 0.4-1.6 s sooner, three stay at the 5 s cap. Optional, default off.

**Decided tonight**
- Program language stays the DSL. Python on real Chrome: 28/30 at 37 calls vs 26/30 at 42 on the smoke set, but 0/18 vs 1/18 on medium+hard and 2/10 vs 5/10 on held-out easy (seed 31). Cheaper and faster, not more accurate. PR #20 holds the evidence; no trim PR.
- Prompt default stays `whole`: on held-out easy (seed 31) explore and whole both 5/10, whole at 22 calls and 15.5 s vs 52+ calls and 38 s.
- The gap is accuracy on medium and hard, not speed: both languages score about 1/18 there. A competitor run (Browser Use, Stagehand, same 30 tasks, same model, same judge, same owned browser) is in flight to tell whether that is webjit, the model, or the judge.

**Findings that change the picture**
- The 6/10 baseline was built before the default prompt flipped to `whole`; rebuilt main scores 4/10 at 26 calls on the same slice. A three-variant held-out run (explore, whole, whole-py; seed 31) is in flight to settle it.
- Owned browser with a fresh profile: same bot walls as the user's Chrome (BBB captcha, BoardGameGeek Cloudflare), none extra; accuracy at parity with rebuilt main. Routine benchmarks move to 19223.
- The patched browser's native wait: 19 ms per action on justice.gov vs 2.4 s, but returned early on Hacker News; combined with a navigation barrier in the Chromium thread.
- Host load averaged 45 on 20 cores all night (Chromium build 3 plus benchmarks); every wall-time number tonight is inflated and rows carry load averages.

**Chromium**
- Build 3 passed native acceptance (11,477 s): persistent sessions, trusted hidden-tab input, annotated content. Native wait plus navigation barrier settles a click in 0.7 s (Hacker News) and 1.0 s (justice.gov) with readyState complete 5/5, no caps. Patch 0002 (fused `Agent.act`) compile-checks; runtime verification waits for the incremental tree.
- PR #23 merged: the owned browser defaults to build 3 with the agent protocol on, and webjit selects the native engine when the browser offers it (WEBJIT_ENGINE=cdp forces the old path).
- Your daily Chrome now runs the build-3 binary with your normal profile, 41 tabs restored, `Agent.waitStable` answering on 19222. Two things to know: my first attempt signalled the wrong process (pid 93982, a Chromium child with the port in its command line; one tab may have shown a crash page), and a week-old stale headless screenshot Chromium holding [::1]:19222 was killed as part of the cleanup. To go back to stock: close Chrome and run `chromium/run-patched.sh --stock` from the chromium-agent worktree, or launch the stock wrapper by hand.
- Easy split with the native engine on build 3 (combined main 0eee380, port 19225): judge A 38/74 (51%), judge B 36/74 (49%), median wall 25.6 s, browser time 6.1 s (from 9.6 s), 5 calls (from 3.5), 54k tokens (from 31k). The native settle saves browser time but the run deopts more, so wall is unchanged and judge B drops. Correction after the stock-path run of the same combined main finished: that run takes 35.2 s median with 6 calls, 14 capped tasks and 373 re-entries, against 25.4 s, 3.5 calls and 241 re-entries for the evidence-only main. So the URL rule (PR #22), not the native engine, doubled the re-entries, and the native engine saved about 10 s of wall on identical code. Its judged accuracy is pending. The re-entry categories across the three runs:

| category | evidence main | combined, stock | combined, native |
|---|---:|---:|---:|
| program ended without return | 129 | 190 | 201 |
| no element matches | 29 | 76 | 67 |
| action failed | 17 | 68 | 54 |
| ungrounded answer | 37 | 33 | 35 |
| guard failed | 43 | 29 | 36 |
| error page landed | 0 | 6 | 6 |
| unseen URL refused | 0 | 1 | 2 |

The URL checks themselves fire 7 times; the cost comes from PR #22's prompt paragraph, which pushes programs to click through site navigation (more wrong link names, more intercepted clicks, more partial programs). If the judged accuracy is not above the evidence-only main, the prompt paragraph is reverted and the two executor checks stay. The biggest class in every run is a program that ends without a return: the model explores in call one and returns in call two, which is the one-shot gap in a single number. The deopt traces still show the native run has twice as many reads that came back empty or still loading (186 vs 91) and lookups failing with an empty page list, so the native wait returns before content arrives and programs re-enter. The URL rule accounts for only 7 re-entries. A barrier after the native wait plus a readiness wait at the read (PR #28, unmerged) cut re-entries 62 to 52 on the 10 easy tasks but added 2.5 s of browser time per task and did not raise judge B, so it stays parked; the native engine as merged is the better trade.

**Decisions for Hari**
- Switch the daily Chrome to the patched binary (approved; done once build 3 passes acceptance).
- Whether the Easy-split headline runs on the owned browser (recommended) or your Chrome.


Written 2026-11-03 04:00. Workers run until the gates below hold or the morning.

## Where we stand (measured today, main, user's Chrome on 19222)

| arm | tasks | judge pass | median wall | median env | calls |
|---|---|---|---|---|---|
| webjit main, Sonnet 5.5 | OMW easy 10 | 6/10 | 23.7 s | 10.5 s | 49 |
| Browser Use Cloud ultrafast (vendor) | OMW | ~ | 22 s | | |
| webjit main, Sonnet 5.5 | 30-task smoke | 30/30 | 5.4 s | | 42 |

Wall on a real-site task is roughly one third model, one third browser waiting
(settle caps, focus-throttled stability), one third first navigate + settle.
Five model calls per easy task where the design wants one: the calls are deopts,
not reasoning.

## Headline benchmark (from the user's note)

Online-Mind2Web **Easy split, all tasks** (official `level` field from the
Stagehand mirror), Sonnet 5.5 agent, Opus 5.5 WebJudge-style judge, 12 model
calls cap, three repeats, user's Chrome only. Report judge pass, median wall,
calls and tokens per task. Tasks where the site shows a captcha or a bot wall
are tagged `ineligible` and reported separately, never counted as passes.

## Gates (all on the Easy split, user's Chrome)

| gate | target | why |
|---|---|---|
| G1 judge pass | >= 80% of eligible | above the public 79.6 on BU Bench v2.1 and the Easy-split papers |
| G2 median wall | <= 12 s | Browser Use Cloud ultrafast reports 22 s |
| G3 model calls | median <= 2 | one program, at most one deopt |
| G4 tokens | median <= 30k per task | agent-browser used 433k/30 tasks; Browser Use 1.37M |

## Work, in order of expected gain

1. **One-shot rate (G3, drives G1 and G2).** Profile today's easy run with
   `bench/profile.py`, fix the two largest deopt causes in core/program/prompt,
   re-run the 10 easy tasks. Owner: `oneshot-easy`.
2. **Speed branch safe half (G2).** Hit-test coordinate fix, bounded load
   barrier, scoped settle behind a flag. Merge PR #12 when the same-day easy
   slice is not worse than main. Confirm prompt caching reads through the
   gateway (`cache_read_input_tokens`). Owner: speed thread.
3. **Python default (G3, G4).** Real-Chrome run of `whole-py` vs `whole` on the
   30-task set and the 18 hard tasks. Flip the default and open the trim PR
   (DSL parser, line streaming, glob, three prompt files, formatting re-entry)
   if Python is not worse at fewer calls. Owner: `python-default`.
4. **Easy-split infrastructure and baseline (all gates).** Loader for the full
   split, Chrome lock, ineligible tag, repeats, report with the SOTA rows,
   baseline of main. Owner: `bench-easy83`.
5. **Chromium build 3 and the native path (G2).** Callback ownership fix,
   `WEBJIT_ENGINE=agent` using `Agent.invoke` + `Agent.waitStable` instead of the
   injected settle, measured per-action env on the patched binary. Then patch
   0002: a fused `Agent.act` that acts, waits for stability and returns the
   annotated-content delta in one reply. Owner: chromium thread.
6. **Final run.** Easy split x3 on the best merged main, plus Browser Use OSS
   x1 on the same Chrome and judge for the comparison row. Owner: `bench-easy83`.

## Chrome lock

Every process that touches `http://127.0.0.1:19222` runs under
`flock /tmp/webjit-chrome-19222.lock`, including harness runs and one-off
`webjit` commands. Idle `webjit mcp` servers are exempt. Headless Chrome is fine for
mechanism tests but is blocked by Cloudflare and Akamai on real sites, so it
never produces accuracy numbers.

## Chromium changes that matter, ranked

1. Native stability (`Agent.waitStable`, PageStabilityMonitor) replaces the
   injected MutationObserver + 200 ms quiet + 5 s cap. Chrome knows about
   pending navigations, requests, layout and animations; we guess. Expected:
   env per action from 2.5-5 s to a few hundred ms.
2. Trusted actions on hidden tabs (`Agent.invoke`, verified today: `isTrusted`
   true with `document.hidden` true). Removes the foreground requirement and
   frame throttling, and allows N tasks on N tabs in one browser.
3. Fused act (patch 0002): one message does act + wait + annotated-content
   delta. One round trip per step instead of three to five.
4. Agent tabs exempt from background timer and raster throttling; animations
   forced to end state during settle so transitions never hold the quiet timer.
5. Prerender of the goal URL via speculation rules the moment the program names
   it, so the first navigate overlaps the model call.
6. Incremental annotated content: only the changed subtree after an action.

Not planned: fingerprint changes to evade bot walls. Accuracy numbers come from
the user's real profile. To measure the patched binary on real sites, the user's
Chrome itself has to run it; the chromium thread stages a one-command switch and
the user decides in the morning.

## Protocol and transport

CDP JSON over a local WebSocket costs well under a millisecond per message; the
cost is serial round trips and waiting, not framing. Items 3 and 1 above remove
the round trips. After that: launch Chromium from Rust over
`--remote-debugging-pipe` (no WebSocket, no port discovery, process owned by
webjit), keep one persistent connection per browser, decode annotated content
zero-copy with prost. These are worth doing once the larger waits are gone;
they are not what stands between 24 s and 12 s today.

## Known now vs likely found overnight

Known and actionable now: hit-test coordinate bug; load barrier hitting the
cap; five calls per easy task; brief budget stays at 1.5k; Python better on the
failed eight; Agent domain works; one callback bug blocks persistent sessions.

Likely to surface overnight: whether PageStabilityMonitor sees SPA XHR after a
click the way the injected settle does; how many Easy tasks are ineligible on
real sites regardless of agent; whether one-shot programs hold at 83-task
scale; judge agreement across repeats; the model-latency floor on the gateway
and whether caching is honoured; profile-switch friction for the patched
binary.

## The shape of the end state

Browser as a library owned by Rust: Chromium launched over a pipe, the page a
typed value (annotated content), actions trusted and renderer-side with native
stability, one Python program per task, registry replay with no model, hundreds
of hidden tabs in parallel. Floor per task is the site's own load time plus one
model call, about 5-8 s on real sites. Browser Use Cloud's 22 s is far above
that floor; the gates above are a waypoint, not the end.

## Fresh sites: no gate on tuned tasks

Any task a worker looked at while fixing something is a tuning task. A gate
runs on a held-out slice the worker has not seen: a seeded sample from the Easy
split disjoint from the tuning tasks (`bench/omw.py --split easy --seed <n>
--exclude <ids>`), and the final report breaks out tuned versus untouched tasks
separately. The 30-task smoke set and the 10-easy slice are tuning sets from
now on; they are regression checks, not evidence. Each new round of fixes gets
a new seed. A second held-out family (WebVoyager subset, then AssistantBench)
is added once the Easy split holds, so the same sites are never the whole story.

## Decision 2026-11-03 04:40: webjit owns the browser

webjit launches its own patched Chromium (`webjit browser start|stop|status`) with a
persistent profile under the user's data dir, headful on the user's display,
hidden windows, loopback port (19223 by default; pipe transport once a daemon
exists), launch flags owned by webjit. Attaching to a foreign Chrome stays
supported for the skill and for logins the user already has, but every default,
benchmark and design assumption from now on targets the owned browser. There
are no constraints on what the patch set may change inside Chromium; the only
test is measured speed and accuracy on real sites.

First question to answer, tonight: does the owned browser with a fresh
persistent profile see the same pages as the user's Chrome on the Easy slice
(same ineligible set, same pass), or do bot walls treat it differently? That
decides whether benchmarks move off 19222.
