# Independent step verification

`BDU_STEP_VERIFY=1` enables typed Decisions checks inside the DSL executor.
Default is **off**. This experiment started from main `6a5a736` in
`.worktrees/step-verify`, branch `step-verify`; main was not modified.

## Implementation

Readiness, page identity and intended effect are batched into one request. A
readiness probability below 0.5 triggers one native settle and one fresh batch;
a second not-ready result deopts without reading. Upcoming guards define an
explicit expected-page alternative alongside search results, detail, listing,
error, login, captcha and other. Identity/effect failures use the local choice
repair path. Action batches are checked as well as navigation and reads, including
filter changes that do not change URL. Returns also check current readiness.

Choice repairs rank current enabled controls by label overlap with the goal,
requirements and next statement; include labels/hrefs, scroll and continue; and
execute through the normal executor. Typing candidates reuse the next fill's
known text, never generated text; without such text they focus the control. Candidate actions already attempted at a
statement are excluded on subsequent repairs. Two consecutive choices below 0.6
or an exhausted element candidate set return to the planner. A confident choice
is counted separately and the same statement/verification is retried. A failed
native guard is never bypassed by selecting continue.

The existing `return ... proved r1=var` contract remains the sole terminal path.
Syntactic grounding is checked first, then each cited requirement is independently
judged against its actual read/guard and recorded page excerpt. Failed predicates
name the requirement and deopt. Read and guard provenance resets at planner
re-entry, preserving the existing ban on stale proofs. Transport/schema failures
fail closed and are retained as diagnostics, rather than silently accepting a
return. Response names, types, choices and finite probabilities are validated.

The enabled DSL path buffers the program before executing, to make upcoming
guards available at transition boundaries. The off path keeps existing streaming.
This overlap cost is part of the experiment, not subtracted from wall time.
Python execution is outside this experiment. Requirements remain planner-declared;
this change does not derive a complete requirement list from the goal.

`decision_events` records request kind, statement, page/intent, typed questions,
response/usage, latency, transport failures, chosen repairs and native repair
errors. Planner calls retain their existing counter. No extra return verifier
(`BDU_VERIFY`) or SDK/registry/warm routing runs in either benchmark arm.

## Experiment protocol

All 83 tasks in `bench/omw-easy.json`, two repeats per arm. Each task runs both
arms in both repeats before advancing; arm order alternates by task and reverses
between repeats. All four files use the same release binary and scratch browser,
with per-task host load, binary hash, executed programs and host observations
retained by `bench/harness.py`. Per-file harness repeat is 1; the `r1`/`r2` filename
identifies the independent experiment repeat. No historical controls are used.
The shared port lock serializes browser execution; no final benchmark task is rerolled.
Five initial development rows were archived in `step-verify-development` before
judging, after static review found omitted typeable candidates and missing choice
actions in judge evidence. Both defects were fixed; all four final arms restart
from zero. These development rows are excluded from the acceptance gate.
Judging is resumable and overlaps execution in batches every four tasks.

Agent: `claude-sonnet-5-5`, 12 planner calls maximum, whole DSL prompt. Judges A
and B: unchanged `bench/judge.py`, `claude-opus-5-5`; B receives bounded host
observations. Failed/error/ineligible tasks remain in the all-83 denominator.
Eligible scores are supplementary. Timeouts without CLI JSON have unknown usage,
not zero actual usage; totals are recorded lower bounds when such rows exist.
Other unrelated workloads run concurrently; recorded load is descriptive, not a
claim of an idle or perfectly controlled host.

Default flip requires strictly higher all-task judge B in **each** repeat and
no higher all-task median wall in **each** corresponding repeat. No accuracy
threshold or historical result substitutes for that gate.

Decisions cost uses reported usage and the [Decisions API rates](https://developers.openai.com/api/docs/guides/decisions):
$0.10 per million uncached input tokens, no output charge; cached reads use
$0.01 per million from [standard Luna pricing](https://developers.openai.com/api/docs/pricing).
No explicit cache writes are requested. The report refuses to price unexpected
cache writes without their TTL. Cost is an estimate from usage, not an invoice;
failed requests lacking usage are unpriced.

## Exact commands

All code commits were pushed before tests/measurements. Credentials are loaded
only into the process environment; they are not stored in artifacts.

```sh
cd /home/rathi/Documents/Git/browser-dom-use/.worktrees/step-verify
cargo test
cargo build --release -p bdu
git diff --check
mkdir -p /tmp/bdu-step-verify
cp /tmp/bdu-agent-b3/launch.sh /tmp/bdu-step-verify/launch.sh
sed -i 's@/tmp/bdu-agent-b3/profile@/tmp/bdu-step-verify/profile@g; s/19225/19236/g' /tmp/bdu-step-verify/launch.sh
/tmp/bdu-step-verify/launch.sh > /tmp/bdu-step-verify/chromium.log 2>&1
# In another shell, same worktree:
uv run --no-project bench/step_verify.py > /tmp/bdu-step-verify/bench.log 2>&1
uv run --no-project bench/step_verify_report.py
```

The launcher exports `WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000`
and uses build-3 patched Chromium with `--enable-agent-protocol`, port 19236 and
fresh `/tmp/bdu-step-verify/profile`. The runner sets `BDU_CDP`, `BDU_SESSION`,
`BDU_NO_REGISTRY=1`, `BDU_SDK=0`, `BDU_VERIFY=0`, `BDU_LANG=dsl`, `BDU_PROMPT=whole`,
`BDU_WARM=0`, `ANTHROPIC_MODEL=claude-sonnet-5-5`, and each arm's `BDU_STEP_VERIFY`.
It reads the supplied OpenAI key file without logging it. For each task and arm:

```sh
uv run --script bench/harness.py --arms bdu --repeats 1 \
  --tasks-file bench/omw-easy.json --tasks TASK_ID \
  --bdu "$PWD/target/release/bdu" \
  --results bench/results/step-verify/MODE-rREPEAT.jsonl
uv run --script bench/judge.py bench/results/step-verify/MODE-rREPEAT.jsonl
```

## Results

Measurement is running. No default flip is justified until all four arms and
judges finish. Results and final limitations will be recorded here before the
completion report.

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
