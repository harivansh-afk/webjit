# Independent step verification

`BDU_STEP_VERIFY=1` enables typed Decisions checks inside the DSL executor.
Default remains **off**, pending the paired acceptance gate below. Work is confined
to `.worktrees/step-verify`, branch `step-verify`; main is not modified by this work.

## Current execution contract

After settled navigation/actions and before reads, one batched request asks about
readiness, demonstrated identity mismatch and demonstrated missing action effect.
Evidence includes fresh main-landmark node text (document fallback), full URL,
title, first heading and expanded/checked/selected/focused controls outside main.
Identity uses destination URL guards; arbitrary text/link/control-presence guards
cannot define a page category. Those native guards still execute normally. The
step request omits the overall goal so a local effect is not mistaken for the
completion of later task requirements. Mismatch predicates require probability
**>= 0.8**; lower confidence continues the program.

A confirmed mismatch builds up to 20 ranked enabled controls with labels/hrefs,
plus scroll and continue-as-written. The chooser sees the goal, next statement,
requirements, previous reads and current page. It executes one confident choice
through the ordinary executor, re-verifies once, records any remaining semantic
mismatch and resumes the same statement. Native guards/actions retain their own
contracts. Choices below 0.6 are retried once at that statement; two consecutive
low-confidence answers or an empty element candidate set deopt to the planner.
An eight-question choice budget persists across planner regenerations; attempting
a ninth question deopts with exactly `choice budget`. Choice-action failures are
recorded; the native statement may retry within the same budget.

Readiness below 0.5 triggers one native re-settle and one fresh check. A second
not-ready answer continues with a `not_ready` mark on the read, its saved page
provenance and any eventual proof citation. It does not itself deopt. Marks are
attached to specific reads, not inferred from a page URL or an unrelated earlier
loading observation. The harness exposes the marked page to judge B and computes
`answer_from_not_ready` from the final successful return's actual citations.

`return ... proved r1=var` remains the terminal contract. Syntactic grounding is
checked first, then each requirement is independently judged against its cited
read/guard and recorded page excerpt. Proof failures name the requirement and
deopt. Provenance resets at planner re-entry; the choice budget does not.
Transport/schema failures remain explicit verifier errors. Python execution and
completeness of planner-declared requirements are outside this experiment.

The on path buffers DSL programs to see upcoming guards; off retains streaming.
That latency difference remains in measured wall time. `decision_calls` counts
actual step/choice/proof requests; `choice_reentries` counts local repair entries;
`choice_calls` counts choice questions including low-confidence retries. None are
added to planner calls. Choice executions, errors and persistent recheck failures
are separately retained in `decision_events`.

## Measurement protocol and provenance

The interrupted `bench/results/step-verify` and `step-verify-v2` artifacts are
preserved as historical evidence, not acceptance results. V2 contains 75 rows
per arm/repeat from the earlier two-repeat interleaved plan. The three-hour
continuation supersedes that plan with `bench/results/step-verify-v3`: all 83
tasks, **one repeat per arm, off first then on**, on the same patched build-3
Chromium at port 19236 and the same release binary. No historical rows are
reused. The port lock serializes browser work; judges may run concurrently with
later tasks. Both arms retain every failure in the all-83 denominator.

Agent: Sonnet 5.5; planner cap: 12. Unmodified `bench/judge.py` uses Opus 5.5
judges A and B, with bounded host observations for B. Failures remain in the
all-83 denominator. Complete rows and judging coverage are required by the
report. After primary judging exits, malformed/ungraded cells may be retried at
most twice using the unchanged `judge_row` function and evidence. Valid grades
are not rerolled; original files and every retry are preserved. The existing
ineligibility rules are reapplied if recovered B evidence identifies a block. Timeouts without CLI JSON have unknown usage, not zero actual usage.
Other host workloads are present; load is recorded per task.

Three development stages run the first ten tasks: calibration, bounded re-entry,
and readiness. The initial calibration launch raced the release build on its
first task. Its mixed-binary output is retained under `step-verify-calibration`;
the nine matching-binary rows plus a fresh first task form the valid ten-task
`step-verify-calibration-valid` set. The initial calibration and re-entry stages
used the harness's read-only goal suffix; readiness and full acceptance use the
original benchmark goals. These development runs do not enter the acceptance
table. Each later stage records binary, harness, judge and task hashes in its
manifest and refuses to resume across a hash change.

Default flip requires higher all-task judge B and no higher median wall in the
requested single pair, with complete grading. A partial run or favorable
development subset cannot justify it. Infrastructure interruptions and missing
usage are reported explicitly alongside the acceptance table.

Decisions cost is estimated from reported usage, not an invoice. Rates checked
2026-11-04: $0.10/M uncached input, $0.01/M cached reads, $0.125/M 30-minute cache
writes and $0.25/M 12-hour writes; output is free. Cache reads/writes are included
in input totals and subtracted before pricing uncached input. Missing write TTL
breakdowns stop the report instead of silently undercounting. Sources:
[Decisions pricing](https://developers.openai.com/api/docs/guides/decisions#pricing-and-availability),
[standard Luna rates](https://developers.openai.com/api/docs/pricing).

## Exact commands

Code is committed and pushed before tests or measurements. Credentials are read
only into process environments and never printed or stored in artifacts.

```sh
cd /home/rathi/Documents/Git/browser-dom-use/.worktrees/step-verify
# After each code change:
git add <explicit-code-paths>
git commit -m '<imperative subject>'
git push origin step-verify
cargo test
uv run --no-project python -m unittest discover -s bench -p test_harness.py
cargo build --release -p bdu
# Wait for successful build completion before starting a measurement.
export WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000
/tmp/bdu-step-verify/launch.sh > /tmp/bdu-step-verify/chromium-calibration.log 2>&1
# Separate shell, same worktree:
uv run --no-project bench/step_verify.py --output bench/results/step-verify-calibration --limit 10 --mode on --repeats 1
# Calibration-valid was seeded with the nine rows bearing binary 369226ccc379;
# the runner filled the missing first task after the build completed.
uv run --no-project bench/step_verify.py --output bench/results/step-verify-calibration-valid --limit 10 --mode on --repeats 1
uv run --no-project bench/step_verify.py --output bench/results/step-verify-reentry --limit 10 --mode on --repeats 1
uv run --no-project bench/step_verify.py --output bench/results/step-verify-readiness --limit 10 --mode on --repeats 1
uv run --no-project bench/step_verify.py --output bench/results/step-verify-v2
uv run --script bench/retry_step_judges.py bench/results/step-verify-v2
uv run --no-project bench/step_verify_report.py --output bench/results/step-verify-v2
git diff --check
```

The launcher uses `/tmp/bdu-step-verify/profile`, `--enable-agent-protocol` and
port 19236. The runner loads the supplied OpenAI key file and sets `BDU_CDP`,
`BDU_SESSION=step-verify`, `BDU_NO_REGISTRY=1`, `BDU_SDK=0`, `BDU_VERIFY=0`,
`BDU_LANG=dsl`, `BDU_PROMPT=whole`, `BDU_WARM=0`, `ANTHROPIC_MODEL=claude-sonnet-5-5`
and the appropriate `BDU_STEP_VERIFY` flag. Each run invokes:

```sh
uv run --script bench/harness.py --arms bdu --repeats 1 \
  --tasks-file bench/omw-easy.json --tasks TASK_ID \
  --bdu "$PWD/target/release/bdu" --results OUTPUT/MODE-rREPEAT.jsonl
uv run --script bench/judge.py OUTPUT/MODE-rREPEAT.jsonl
```

## Results

### Full Easy-83 pair — completed 2026-11-04

**Keep the default off.** Judge B fell from 36/83 to 34/83, and median wall rose
from 34.22 s to 47.96 s (+40.2%). Both acceptance conditions fail.
One repeat per arm, off first, all 83 tasks, Sonnet 5.5, Opus 5.5 A/B and a
12-planner-call cap. Primary judging and bounded recovery are complete.

| Metric | Off | On |
|---|---:|---:|
| Tasks | 83 | 83 |
| Judge A | 34/83 | 38/83 |
| Judge B | 36/83 | 34/83 |
| Median wall | 34.22 s | 47.96 s |
| Recorded planner calls | 485 | 680 |
| Decisions calls | 0 | 1914 |
| Choice re-entries | 0 | 280 |
| Choice questions | 0 | 336 |
| Planner tokens input / output | 7,201,226 / 120,084 | 11,578,051 / 199,572 |
| Estimated Decisions cost | $0.000000 | $0.577691 |
| Answers citing not-ready reads | Unmeasured | 1/48 (2.08%) |
| Runs missing CLI usage | 10 | 0 |
| Ungraded judge cells after recovery | 0 | 0 |

Off planner usage is a **recorded lower bound**, not a zero-usage claim for ten
failed runs. On has full CLI usage. On the **73 identical tasks with usage in
both arms**, planner calls increased **485 → 562 (+15.9%)**, and median wall increased
**35.70 → 44.60 s**. This diagnostic subset does not replace the all-83 scores or gate.
Inputs include reported cache reads/writes; Decisions cost is an estimate from
reported usage, not an invoice. Four Decisions requests have explicit verifier
errors; unavailable usage is not imputed. Choice questions are separate from
planner calls. The on arm had 114 low-confidence-twice fallbacks, 63 choice-budget
fallbacks, and two empty-candidate fallbacks.

The not-ready share uses actual cited-read marks on accepted returns: task
`82eb3bfedd78456a0230b389f4e7a938` supplied the one marked answer, which both judges
passed. The denominator is 48 returned answers, not 83 attempts or 34 B passes.
Off does not run a readiness verifier, so its share cannot be measured.

| Recorded deopt family | Off | On |
|---|---:|---:|
| program ended without return | 173 | 191 |
| Unproven requirements | 1 | 121 |
| native action failure | 74 | 42 |
| LookupError | 50 | 61 |
| expect | 59 | 37 |
| Ungrounded answer | 30 | 51 |
| choice budget | 0 | 63 |
| missing run_program | 11 | 37 |
| landed on an error page | 8 | 12 |
| raw page dump | 14 | 3 |
| intended effect not applied | 0 | 5 |
| step verifier unavailable | 0 | 4 |
| navigation policy | 2 | 1 |
| blocked-site answer contract | 2 | 1 |
| click had no effect | 2 | 1 |
| RegexError | 1 | 1 |
| page identity mismatch | 0 | 1 |

Histograms retain terminal deopts at the planner cap, which do not cause a
further planner call. Detailed reasons remain in the raw rows and task summary;
the ten off runs lacking CLI JSON have unknown deopt histories.

**Limitations and interruptions.** The off arm had eight consecutive connectivity
failures starting at 08:35 UTC: one planner API error containing an upstream DNS
timeout, then seven browser DNS failures. The runner was briefly paused between
tasks while host DNS and the live Redfin page were checked; it resumed once
connectivity recovered. Those failures remain in the all-83 denominator and were
not rerun. Redfin then timed out at the 180-second task limit, and another task
failed an accessibility-tree/CDP request. The on arm had no harness-level errors.
See [outage evidence](step-verify-outage.json). This asymmetric outage limits
causal accuracy comparisons; it does not rescue the failed latency gate or the
higher planner count on usage-complete pairs.

Each arm originally had one ungraded judge cell. Each recovered on its first
bounded retry; valid cells were retained, and original judgments and every retry
are saved. The final counts above include recovery. No valid grade was rerolled.
The browser profile was shared and arm order was fixed off-then-on as requested.
Retained popup page counts ranged 2–11 off and 11–27 on (no reported cleanup
errors), so browser accumulation/cache effects are a limitation. Median host
load was 0.97 off and 1.09 on; this is one measured pair, not repeated evidence
of a causal treatment effect.

[Machine-readable summary](../../bench/results/step-verify-v3/summary.json),
[per-task summary](../../bench/results/step-verify-v3/task-summary.json), and
[build/run manifest](../../bench/results/step-verify-v3/manifest.json) retain all
83 rows per arm and the same binary/harness/judge/task hashes. The runner source
commits differ only because evidence/reporting helpers were committed between
arms; the executable and harness/judge inputs were unchanged.

**Completion and omissions.** Both full arms, both judges, bounded recovery and
the report finished within the three-hour budget. No executor routing patch was
made: the dominant missing-return class has no resumable next statement, so a
one-line choice call would still need Sonnet afterward. The conditional five-task
patch check was therefore not run. A broader controller for constructing missing
reads/proofs/returns was not implemented. The release binary was not rebuilt;
no Rust code changed during this continuation. Default remains opt-in.

The scratch browser was stopped after task 83 at about 10:18 UTC with
`kill -TERM 797324`; its launcher exited 0 and
`ss -ltnp 'sport = :19236'` showed no listener. A literal argv pre-check did not
match the launcher process; shutdown was verified from the owned launch session
and closed port. [Cleanup record](../../bench/results/step-verify-v3/cleanup.json).
No other browser port was used.

### Development checks

Calibration-only development: judge A 5/10, judge B 6/10, median wall 35.52 s,
71 planner calls, 218 Decisions calls, estimated Decisions cost $0.067686.
Bounded re-entry development: judge A 6/10, judge B 5/10 (one ungraded B
response: JSONDecodeError), median wall 33.59 s, 56 planner calls, 177 Decisions
calls, 19 choice re-entries, estimated Decisions cost $0.066764.
Readiness development: judge A 5/10, judge B 5/10, median wall 41.96 s,
62 planner calls, 190 Decisions calls, 14 choice re-entries, estimated Decisions
cost $0.060804. No persistent not-ready read occurred in this ten-task subset;
continuation and cited-read marking are covered by the end-to-end executor test.
The full single-pair continuation is complete; see the table above. Default is off.

## Calibration audit (2026-11-04 continuation)

Manually reviewed the recorded evidence of the first ready (p >= 0.5),
identity/effect-flagged transition from each of the first 20 affected tasks in
`bench/results/step-verify/on-r1.jsonl`, in file order. This is a deterministic
convenience sample, not a random estimate of all transitions. The audit records
are embedded in the original harness rows; full excerpts, original answers,
planner calls and event indexes are preserved in
[step-verify-calibration.json](step-verify-calibration.json). No fresh page state
was substituted for the recorded transition. “Manual” means agent inspection of
the evidence under a human-readable rubric, not an independent human rater.

**14/20 (70%) clearly false mismatches, 1/20 confirmed mismatch, 5/20 uncertain.**
Among determinate cases, 14/15 (93.3%) are false. Uncertain cases are not counted
as false. Judgments concern the executed transition, not completion of the goal.
Native guards still enforce exact program expectations. Several guards incorrectly
anticipate a later target after merely opening a menu or category.

| # | Task prefix | Expected guards | Verifier identity; effect p | Manual assessment and evidence |
|---|---|---|---|---|
| 1 | 005be9dd | `expect text "Baggage"` | other; 0.0 | **false**: Navigation toggle is explicitly expanded. Baggage is a later target, not a page kind; its absence is a native guard issue. |
| 2 | 0632e496 | `expect url *gluten-free*; expect text "gluten-free chocolate chip cookies no nuts"` | search results; 0.97 | **false**: Query, heading and result links all match; search results overlaps the expected alternative. |
| 3 | 16200f51 | `expect url *eggplant*mushrooms*; expect text "eggplant"` | other; 0.0 | **true**: Still on Cookpad home, empty search box; requested eggplant/mushrooms results are absent. |
| 4 | 180ed2ec | `expect text "University of Michigan"` | page kind expected by the program guards; 0.01 | **false**: Navigation reached exactly umich.edu with University of Michigan title. This assesses the step, not whether this destination solves the original task. |
| 5 | 1fc28d91 | `expect text "Bitcoin"` | other; 0.0 | **false**: Bitcoin quote is visible, satisfying the guard; no page category is implied by Bitcoin text. |
| 6 | 20a460a8 | `none` | listing; 0.42 | **uncertain**: Focused Theater & Comedy control but mixed homepage events; no expanded or selected state proves the transition either way. |
| 7 | 23204728 | `expect url *letter=F*` | listing; 0.06 | **false**: URL letter=F and Conditions that begin with F headings demonstrate the filter. |
| 8 | 246d654f | `expect text "Alpine Ridge"` | search results; 0.98 | **false**: Alpine Ridge query URL, heading and result cards agree; search results is compatible. |
| 9 | 2532fd40 | `none` | other; 0.0 | **uncertain**: Generic action repair intent omits the action being assessed; ZIP and search dialog alone cannot determine its intended effect. |
| 10 | 26810ed9 | `expect text "New York"` | detail; 0.07 | **false**: New York URL/title/heading show navigation succeeded; forecast temperature may have changed. |
| 11 | 26a0e5c2 | `none` | other; 0.0 | **false**: Close Search plus Search and Location controls demonstrate the search interface opened; cookie prompt is a separate obstacle. |
| 12 | 271b36ef | `expect text "Samsung"` | search results; 0.03 | **false**: Loaded search results, query URL and Samsung TV product headings demonstrate submission. |
| 13 | 29526b17 | `none` | detail; 0.16 | **uncertain**: Humira detail is loaded, but generic action repair intent cannot establish which effect was intended. |
| 14 | 29b7372d | `none` | listing; 0.0 | **uncertain**: Finance research URL is visible; generic action repair supplies no specific expected effect. |
| 15 | 34992feb | `expect url *registration*` | page kind expected by the program guards; 0.0 | **false**: Registration URL and Register Your Vehicle heading match both action and guard. |
| 16 | 34ccd15a | `none` | other; 0.12 | **false**: Explore Megabus control explicitly has expanded state. |
| 17 | 3621b099 | `none` | other; 0.0 | **false**: No cookie consent controls remain in the recorded excerpt following Reject Optional; unrelated content is loaded. Excerpt-bounded judgment. |
| 18 | 3dca7cbe | `expect text "Car Jack"` | listing; 0.0 | **false**: Automotive category navigation succeeded. Car Jack is a subsequent category target, not the effect of clicking Automotive. |
| 19 | 3ec0f613 | `expect url *get-accredited*` | page kind expected by the program guards; 0.01 | **false**: Get-accredited URL, title, heading and accreditation content match. Incidental captcha marker is not evidence of failed navigation. |
| 20 | 3f312ae3 | `expect text "AFC East"` | listing; 0.0 | **uncertain**: Standings URL/title loaded, but AFC East is absent from this bounded excerpt; cannot establish whether the table is omitted or not loaded. |

## Routing diagnosis and bounded continuation (2026-11-04 08:04 UTC)

Deadline: 11:04 UTC (three hours). The requested acceptance run supersedes the
older two-repeat plan: one repeat per arm, all 83 tasks, **off first**, then on.
Fresh output: `bench/results/step-verify-v3`; previous results are retained.
The default may change only with higher all-83 judge B and no higher median wall.

[Per-task routing audit](step-verify-routing.json) lists every development deopt,
its planner call, destination (including cap exhaustion), choice re-entry and
choice request. Calibration predates explicit choice-entry instrumentation, so
its recorded choice requests are included rather than claiming zero repairs.

| Development set | End without return | Read/lookup bypass | Answer contract bypass | Proof bypass | Guard after dialog bypass | Low confidence twice | Choice budget | Other |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Calibration-valid | 13 | 8 | 9 | 6 | 0 | 26 | 0 | 2 |
| Re-entry | 14 | 3 | 6 | 10 | 1 | 14 | 0 | 0 |
| Readiness | 17 | 6 | 9 | 12 | 3 | 7 | 1 | 0 |

Readiness has 55 deopts: 47 bypass choice, seven exhaust low-confidence retries,
and one exhausts the choice budget. No development deopt reports empty candidates. Three final-cap deopts do not cause a further
Sonnet invocation; 52 actual re-entries plus ten initial calls yield 62 calls.
Most native guards already call `repair_step`; only failed rechecks after a
successful dialog dismissal bypass it. End-of-program is the largest individual
bypass class, followed by proof failures. The chooser can execute a control or
scroll and resume a supplied statement; it cannot synthesize missing reads,
proof bindings or a return. At program end there is no next statement, and no
maintained per-requirement satisfaction state identifying the next unmet item.
Adding a call to `repair_step` there would still deopt immediately afterward.
Therefore no obvious one-line routing fix reduces planner calls while retaining
the terminal proof contract. Executor behavior remains unchanged; the conditional
five-task fix verification is not applicable. Measurement uses the current build.

### Development task routing summary

`End`, `Read`, `Answer`, `Proof`, `Guard`, `Other` bypass choice. `Low` and
`Budget` mean choice was attempted before the terminal deopt. The JSON audit
preserves full reasons and every event/call index. A deopt at the call cap is a
terminal failure, not another planner invocation.

**calibration-valid**

| Task prefix | Planner calls | End | Read | Answer | Proof | Guard | Other | Low | Budget | Choice entries / requests |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0632e496 | 2 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | unrecorded / 0 |
| 16200f51 | 3 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | unrecorded / 0 |
| 180ed2ec | 10 | 2 | 0 | 1 | 0 | 0 | 0 | 6 | 0 | unrecorded / 15 |
| 1fc28d91 | 6 | 0 | 2 | 1 | 0 | 0 | 0 | 2 | 0 | unrecorded / 5 |
| 20a460a8 | 12 | 0 | 2 | 3 | 2 | 0 | 2 | 3 | 0 | unrecorded / 6 |
| 2207bb4f | 4 | 1 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | unrecorded / 7 |
| 23204728 | 5 | 0 | 1 | 0 | 0 | 0 | 0 | 3 | 0 | unrecorded / 7 |
| 246d654f | 12 | 4 | 2 | 2 | 2 | 0 | 0 | 2 | 0 | unrecorded / 6 |
| 2532fd40 | 5 | 0 | 0 | 0 | 1 | 0 | 0 | 3 | 0 | unrecorded / 8 |
| 005be9dd | 12 | 6 | 1 | 0 | 0 | 0 | 0 | 5 | 0 | unrecorded / 10 |

**reentry**

| Task prefix | Planner calls | End | Read | Answer | Proof | Guard | Other | Low | Budget | Choice entries / requests |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 005be9dd | 12 | 7 | 1 | 0 | 1 | 0 | 0 | 3 | 0 | 3 / 6 |
| 0632e496 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 / 0 |
| 16200f51 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 / 0 |
| 180ed2ec | 8 | 0 | 0 | 2 | 4 | 0 | 0 | 1 | 0 | 1 / 2 |
| 1fc28d91 | 5 | 1 | 0 | 1 | 0 | 0 | 0 | 2 | 0 | 4 / 6 |
| 20a460a8 | 12 | 2 | 2 | 2 | 3 | 0 | 0 | 3 | 0 | 3 / 6 |
| 2207bb4f | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 / 0 |
| 23204728 | 2 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 / 0 |
| 246d654f | 9 | 4 | 0 | 1 | 1 | 0 | 0 | 2 | 0 | 4 / 6 |
| 2532fd40 | 5 | 0 | 0 | 0 | 0 | 1 | 0 | 3 | 0 | 4 / 7 |

**readiness**

| Task prefix | Planner calls | End | Read | Answer | Proof | Guard | Other | Low | Budget | Choice entries / requests |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 005be9dd | 12 | 6 | 2 | 0 | 0 | 0 | 0 | 3 | 1 | 5 / 8 |
| 0632e496 | 2 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 / 0 |
| 16200f51 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 / 0 |
| 180ed2ec | 6 | 3 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 / 0 |
| 1fc28d91 | 5 | 0 | 0 | 1 | 1 | 0 | 0 | 2 | 0 | 3 / 5 |
| 20a460a8 | 12 | 1 | 2 | 3 | 4 | 1 | 0 | 1 | 0 | 1 / 2 |
| 2207bb4f | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 / 0 |
| 23204728 | 8 | 2 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 / 0 |
| 246d654f | 12 | 5 | 1 | 2 | 2 | 1 | 0 | 1 | 0 | 4 / 5 |
| 2532fd40 | 3 | 0 | 0 | 1 | 0 | 1 | 0 | 0 | 0 | 1 / 1 |


### Continuation provenance and commands

The previous thread actually left 75 rows in each v2 arm/repeat, despite the
handoff saying the full measurement had never run. They are retained unchanged
as partial historical evidence; none is reused in v3.

Concrete missing-return examples from readiness planner call 1:
`005be9dd` declares two requirements and only clicks Toggle navigation;
`180ed2ec` declares two requirements and only reads navigation/footer;
`246d654f` declares four requirements, searches Alpine Ridge and checks its text.
These are partial programs without a terminal statement, not a misclassified
native guard. A useful end-of-program continuation would require a broader
controller capable of selecting unmet requirements and constructing grounded
reads/returns, beyond a one-line routing change.

The scratch browser was relaunched with the supplied script (its exact contents):

```sh
export WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000
exec /nix/store/xbxz077kh6zk5hkxi0qalnba3b2bv8zv-chromium-149.0.7827.114/bin/chromium \
  --user-data-dir=/tmp/bdu-step-verify/profile --remote-debugging-port=19236 --enable-agent-protocol \
  --ozone-platform=wayland --disable-gpu-compositing --no-first-run --no-default-browser-check \
  --disable-background-timer-throttling --disable-renderer-backgrounding --disable-backgrounding-occluded-windows \
  --window-position=-5000,-5000 --window-size=1280,900 about:blank
```

The actual launch was `/tmp/bdu-step-verify/launch.sh > /tmp/bdu-step-verify/chromium-calibration.log 2>&1`.
Current binary SHA-256: `89e88521aa1de19d3723605f53e6977f8628efd02a94d7bfa370c0cc75f579aa`.
No executor changes or rebuild were made in this continuation. The supplied
release binary matches the readiness/v2 manifests. The runner validates matching
binary, harness, judge and task hashes before combining arms.

```sh
export OPENAI_API_KEY=$(cat /home/rathi/Documents/Git/computer-use/.openai-api-key)
uv run --no-project bench/step_verify.py --output bench/results/step-verify-v3 --mode off --repeats 1 > /tmp/bdu-step-verify/v3-off.log 2>&1
# After all 83 off tasks finish; commit and push complete baseline rows first:
uv run --no-project bench/step_verify.py --output bench/results/step-verify-v3 --mode on --repeats 1 > /tmp/bdu-step-verify/v3-on.log 2>&1
# After primary judges exit:
uv run --script bench/retry_step_judges.py bench/results/step-verify-v3
uv run --no-project bench/step_verify_report.py --output bench/results/step-verify-v3 --repeats 1
```

The runner invokes `bench/harness.py` and unmodified `bench/judge.py` as documented
above, preserving host observations for judge B. Both arms use all 83 original
goals, Sonnet 5.5, Opus 5.5 A/B, 12 planner calls and a 180-second task timeout.
Off has no readiness verifier, so its not-ready-answer share is **unmeasured**.

### Continuation validation and final commands

Code/evidence commits were pushed before each measurement phase. The 36 harness
unit tests passed. Report regression checks matched the saved readiness totals
(62 planner calls, 190 Decisions calls, 14 choice entries, A/B 5/5) and preserved
all baseline values when grouped histograms were added. Final report assertions
verify 83 unique expected task IDs and grades per arm, one binary hash matching
the manifest, and explicit cache-write TTL attribution. Rust tests were not
rerun in this continuation because executor code and binary were unchanged.

```sh
uv run --no-project python -m unittest discover -s bench -p test_harness.py
# After each selected arm's primary judges exited:
uv run --script bench/retry_step_judges.py bench/results/step-verify-v3 --mode off > /tmp/bdu-step-verify/v3-retry-off.log 2>&1
uv run --script bench/retry_step_judges.py bench/results/step-verify-v3 --mode on > /tmp/bdu-step-verify/v3-retry-on.log 2>&1
uv run --no-project bench/step_verify_report.py --output bench/results/step-verify-v3 --repeats 1 > /tmp/bdu-step-verify/v3-summary.log
git diff --check
```
