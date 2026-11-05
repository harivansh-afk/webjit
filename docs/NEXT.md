# webjit: how it works, what is janky, and the path to a standard

Written 2026-11-02 after the first head-to-head (docs/BENCH.md) and before the model
matrix (section 9). Evidence files it leans on: docs/evidence/benchmarks-landscape.md and
docs/evidence/prior-art-and-pain.md.

## 1. What `webjit run "<goal>"` actually does

No screenshots are ever sent. The model sees text only: the goal, a 1.5k-token brief of the
page, and later the values its own program read.

One model, one conversation (cli/src/run.rs):

1. Registry first. If a stored capability's goal template matches, its program runs with
   zero model calls. A guard failure falls through to step 2.
2. Navigate to the first URL in the goal, settle, lift the page, compact it to a brief.
3. One request to the Messages API: system prompt = crates/model/src/language.md (cached),
   user message = `GOAL: ... BRIEF: ...`, one tool `run_program`. The response streams; each
   program line executes the moment it arrives (crates/program/src/executor.rs `run_stream`).
4. If the program `return`s, that text is the answer. If a guard fails or the program ends
   without a return, the same conversation gets a `tool_result` with the failed step, the
   values read so far, a fresh brief and the goal restated, and the model writes a program
   for the remaining work. `max_calls` caps these re-entries (default in cli/src/main.rs).
5. A re-entry that only needs to format values already read goes to `WEBJIT_MODEL_FAST`.
6. A task that succeeded with one program and no deopt is compiled into the registry.

So the goal is not "set and forgotten": it is the first message of the conversation and is
restated on every re-entry. There is no second planning model.

From Claude Code there are two routes, and the difference matters:

- `webjit run` hands the goal to webjit's own model (`ANTHROPIC_MODEL`, default `claude-opus-5-5`).
  Claude Code waits for the answer. One extra model instance, no shared context.
- `webjit snapshot -i` then `webjit program` (or the MCP `program` tool) lets Claude Code write the
  program itself. Zero extra model calls, and the writer has the conversation's context
  (which account, what was on the previous page). This is the faster path for interactive
  use and the one the skill should push harder.

## 2. The core, layer by layer

| Layer | Where | What it does |
|---|---|---|
| CDP | crates/cdp | WebSocket to Chrome, request ids, event broadcast, target attach |
| Lift | crates/lift | `Accessibility.getFullAXTree` -> typed `Tree`; ref = Chrome backend node id; compaction to a token budget with folding |
| Settle | crates/settle | injected script: MutationObserver + patched `fetch`/XHR + rAF counter; quiet = document complete, no pending fetch, no mutation for 200 ms, two frames; 5 s cap; main frame only |
| Program | crates/program | parser, executor: resolve targets on fresh state (exact name, substring, reverse substring, role-only), act in batches, `expect` re-observes for 10 s, dialog dismissal with one retry |
| Surface | cli/src/surface.rs | click = `scrollIntoViewIfNeeded` + `getBoxModel` centre + three `Input.dispatchMouseEvent`; fill = JS focus/clear + `Input.insertText` (+Enter); select = JS value + input/change events |
| Model | crates/model | raw Messages API, SSE, line-level streaming of the tool input |
| Registry | crates/registry | goal template with `{p1}` slots from fill/select literals, replay-first |

## 3. The jankiest parts, ranked by what they cost

1. **Writes are blind.** A click is a mouse event at the box centre. There is no hit test
   (a sticky header or overlay at that point swallows the click), no stability check (the
   element is still animating), no enabled or visibility check, and no effect check (nothing
   mutated, no focus change, no navigation after the click). Playwright does all of these in
   its injected script before every action and retries; agent-browser inherits that. This is
   the one place agent-browser is more accurate than webjit today. Silent misclicks are the
   dominant write failure mode.
2. **`fill` bypasses the keyboard.** `Input.insertText` fires `input` but not per-key
   `keydown`/`keyup`. Masked inputs, autocomplete widgets and editors that key off keydown
   see nothing. Clearing via `this.value = ''` fights React's tracked-value setter.
3. **Settle is a heuristic with a fixed tax.** Every action pays a 200 ms quiet window and
   rides a monkeypatched `fetch` that pages can detect or freeze. Sites with WebSockets or
   polling are never quiet and always pay the 5 s cap. Child frames are ignored.
4. **Iframes are invisible.** `getFullAXTree` on the main target does not include
   out-of-process iframes. Payment forms, LTI embeds and Canvas tools inside iframes do not
   exist to the model, so it fails without knowing why.
5. **Compaction can fold away the one element that matters.** The 1.5k budget drops long
   text, then folds runs of same-role siblings, then truncates. A needed row inside a folded
   run forces a deopt. There is no focus or zoom primitive to recover cheaply.
6. **The language cannot compute.** Counting, sorting, filtering and rewording all need a
   second model call ("program ended without return" then a formatting call). On the 30-task
   run this was the main reason 13 of 30 tasks needed more than one call.
7. **Ambiguity resolves silently.** Substring matching picks the first of many matches. The
   model is not told the target was ambiguous.
8. **Reads flatten heuristically.** `prose()` renders tables as `a | b` rows and lists as
   lines, but colspan, nested lists, aria-hidden text and virtualised lists (only rendered
   rows exist) are partial or wrong. Nothing scrolls to materialise more rows.
9. **Dialog dismissal is a word list.** English-only button names, and it accepts cookies on
   the user's behalf without being asked.
10. **Foreground requirement.** Chrome drops synthetic input to hidden tabs, so the acting
    tab must be visible. On a real desktop Chrome this steals focus, and it rules out parallel
    writes (parallel reads already work in background tabs). agent-browser hit the same wall
    and fixed it with `Emulation.setFocusEmulationEnabled` (their issue #2146: a background
    click went from 5.19 s to 0.16 s); we have not adopted it yet.
11. **Registry matching is a regex over the goal text.** Paraphrases miss, slots come only
    from fill/select literals, the head-word sub-slot is a hack, and nothing checks that a
    replayed program's reads mean the same thing on today's page.
12. **Model client details.** Legacy fine-grained streaming beta header instead of
    `eager_input_streaming` on the tool, no `strict` schema, no effort control, no refusal
    handling, no fallbacks.
13. **Unsupported interactions.** File upload, drag, hover menus, date pickers,
    canvas-rendered UIs, keyboard-only widgets.
14. **The benchmark is ours.** 30 tasks on simple public sites, one repeat, substring
    judging. It shows the control plane works; it does not measure write accuracy on hard
    sites and it is not comparable to published numbers.

## 4. Why program mode beats a step loop, and where it does not

A step loop (agent-browser, Browser Use, Playwright MCP) pays a snapshot plus a model
round-trip per action. On Opus 5.5 that is 8 to 9 s median per task on our 30 tasks against
4.1 s for webjit, and 139 or 69 model calls against 48 (docs/BENCH.md). The saving is
structural: one generation, guards instead of observations, execution overlapped with
generation, and zero calls on repeats.

Where a step loop is still better today:

- Actuation. Playwright's actionability checks make each click more likely to land.
- Recovery. A step loop observes after every action, so it notices a misclick immediately.
  webjit notices only at the next `expect`, or never if the program had none.
- Unknown flows. When the model cannot predict the next page (multi-step wizards, search
  results that vary), it writes a short program, deopts, and writes another: the same
  round-trips as a step loop plus a parse.

The fix for all three is the same: make actuation report what happened, and make guards
automatic rather than optional.

## 5. Python instead of a DSL

Implemented as an opt-in second frontend (`WEBJIT_LANG=py`, `webjit program --lang py`),
using Monty's persistent REPL and suspend/resume API. See [implementation and
comparison evidence](PYTHON.md). The design rationale below remains historical.

Evidence for code as the action format: the CodeAct paper and smolagents report about 30%
fewer steps and higher success when the model writes code rather than JSON tool calls,
because one block can loop, branch and keep intermediates (docs/evidence/benchmarks-landscape.md).
Our own data agrees: the formatting re-entry exists only because the DSL cannot compute.

What a Python-subset program buys:

- No formatting re-entry: `return f"{len(rows)} rows, first is {rows[0]}"`.
- Loops over pagination and lists; `if` on the presence of a dialog or a login form.
- A grammar every model has seen millions of times. Small models slip on a novel DSL.
- Guards and reads stay host functions: `click(role, name)`, `expect_url(glob)`,
  `read(role, name) -> str | list[str]`.

What it costs, and how to keep the current advantages:

- Streaming execution. Today lines execute as they arrive. With Python, execute each
  top-level statement as soon as it is complete (balanced brackets, dedent). Multi-line
  blocks wait for their end. That keeps overlap for the common straight-line program.
- Sandbox. The interpreter must have no I/O except our host functions, hard time and
  memory limits, and pause/resume at every host call so the executor owns control flow.
  Monty (pydantic/monty, Rust crate `monty`) is built for exactly this: a Python interpreter
  in Rust with external functions as the only exit, microsecond start, serialisable pause.
  Starlark (starlark-rust) is the fallback: Python syntax, deterministic, but its incremental
  evaluation is documented as debugging-only.
- Registry. Parameterise string literals as today; the stored program is Python with slots.
- Canonical form. Keep a small statement subset for the registry and for static checks
  (every `click` followed by a guard, no `return` before the reads it uses).

Recommendation: adopt a Python subset with host functions, keep the six primitives and the
guard semantics unchanged, and measure on the matrix before switching the default. The
matrix (section 9) tells us whether small models need this more than large ones.

## 6. Writes: what Chromium can give us

Three levels, in order of invasiveness. Do the first regardless; the second is where the
real gain is.

**Level 0, no patch: actionability and effect reports.** Before an action: scroll into view,
wait until the box is stable across two frames, hit-test the click point (`DOM.getNodeForLocation`
does this browser-side, or `elementsFromPoint` per shadow root as Playwright does) and
confirm the hit is the target or its descendant, check enabled and visible, retry up to a
bound. Take the click point from `DOM.getContentQuads`, not the box model. Enable
`Emulation.setFocusEmulationEnabled` so hidden tabs accept input. After an action: report what changed (focus moved, value
changed, DOM mutated, request started, navigation started). An action with no effect is a
first-class failure the executor can deopt on. This is Playwright's design and it is why
agent-browser's clicks land; cost is one injected call per action, not a round-trip per
check.

**Level 1, a thin Chromium patch exposing what Google already built.** Chromium carries an
in-tree actor framework used by Gemini in Chrome: click, type, select, scroll, navigate and
drag tools that act on a DOM node id from inside the renderer, a page stability monitor, and
`AnnotatedPageContent`, the structured page proto that `Page.getAnnotatedPageContent`
returns in 50 ms where `getFullAXTree` takes 260 ms. That command is already in the
protocol (experimental) and its proto carries geometry, z-order, clickability with the
reason, form values and cross-frame content in one call, so the observation side needs no
patch: moving lift to it fixes the iframe gap and most of the compaction pressure. None of
the actor tools are reachable over CDP; they are wired only to Gemini through mojo. A patch that adds an `Agent` domain with `Agent.invoke`, `Agent.getState` (with a
version so we can lift incrementally) and `Agent.waitStable` replaces our injected settle
script, our five-round-trip click and our blind writes with renderer-side code that Google
maintains. It also lets us deliver input to hidden tabs, which unlocks parallel writes. The
prior-art evidence file records what exists and what the patch must touch.

**Level 2, a new engine (Lightpanda).** Not worth it. Compatibility is the product; a new
engine loses on the sites that matter first.

## 7. The physics of 100x

Per-task floors with a model in the loop:

| Component | Today (Opus 5.5, median task) | Floor |
|---|---|---|
| First token from the model | about 1 s | TTFT of the model used (local model: 50 ms) |
| Program generation | 100 to 300 tokens, 1 to 2 s | overlapped with execution |
| Page load and render | 0.3 to 1 s per navigation | the site's own speed |
| Settle windows | 200 ms per action | renderer-side stability, near 0 |
| Lift and compact | 20 to 50 ms | 5 ms incremental |

A model task cannot drop below roughly TTFT plus one page load, about one second. So:

- 100x in wall time is real only for repeats (registry: already 0 model calls, 1.4 to 2.3 s,
  mostly page load; with prefetch and renderer-side stability, under 0.5 s) and for the
  parts we control (settle, lift, actuation), which together can go from about 1 s to under
  50 ms per task.
- 100x in tokens is already there (36k to 101k per step for agent-browser against 1.5k per
  task).
- 100x in accuracy means a failure rate from about 3% to 0.03%, and that comes from writes
  that report their effect, guards that are automatic, iframes that exist, reads from data
  rather than from rendered text, and a regression corpus that grows from every failure.

The remaining lever on model time is which model and when: a local reflex model on Spark
for the common program (TTFT 50 ms, 200 tok/s), escalation to Sonnet or Opus on deopt, and
a shared capability registry so most repeats never call any model.

## 8. What "a standard" would mean

A standard is a contract plus a conformance suite plus a public eval, not a tool.

1. **State contract.** The typed page: node kinds, names, values, states, refs that are
   stable for the life of a node, a `structure` summary, and an incremental diff form.
   Versioned. Any engine (patched Chromium, stock Chromium through a polyfill, a remote
   browser) can implement it.
2. **Action contract.** Six operations (navigate, click, fill, select, key, scroll), each
   returning an effect report, plus `stable`. Actionability rules spelled out.
3. **Program contract.** The Python subset, host functions, guard semantics, deopt message
   shape, and the registry's capability format with slots.
4. **Conformance suite.** The fixture corpus (crates/lift/fixtures, 33 pages today) grown
   to hundreds, plus live write fixtures on sites we control.
5. **Eval.** A WebBench-style split (read tasks, write tasks), an LLM judge with a published
   prompt, and latency, calls and cost columns next to success. Run on a model matrix.

## 9. Model matrix

30 tasks, one repeat, registry off for webjit, same model in every arm. Cells: passing tasks,
sum of per-task median wall time, total model calls, total input tokens. Haiku 5.5 is not
served by the local gateway, so the cheap arm is Haiku 4.5. Results: bench/results/full-r1.jsonl
and bench/results/matrix-*.jsonl; taxonomy via bench/profile.py.

| Model | webjit | agent-browser step | agent-browser batch |
|---|---|---|---|
| Opus 5.5 | 29/30, 187 s, 48 calls, 225k tok | 30/30, 348 s, 139 calls | 30/30, 294 s, 69 calls |
| Sonnet 5.5 | 30/30, 202 s, 42 calls, 224k tok | 29/30, 440 s, 152 calls, 433k tok | 28/30, 423 s, 66 calls, 209k tok |
| Haiku 4.5 | 18/30, 235 s, 55 calls, 238k tok | 30/30, 353 s, 232 calls, 1.99M tok | 11/30, 179 s, 65 calls, 208k tok |

What it says:

- Sonnet 5.5 loses nothing against Opus on webjit (30/30, 22 one-call tasks) and is 2.1x faster
  than either agent-browser arm on the same model. Program mode is the right default for
  Sonnet-class models.
- A step loop tolerates a weak model; program mode does not yet. Haiku 4.5 in the step loop
  passes everything by observing after every action, at 232 calls and 2M input tokens. In
  program mode it guesses targets it has not seen and writes prose instead of a program.
- The batch arm (one script per call, agent-browser) collapses on Haiku (11/30), mostly
  because it answered in prose rather than calling the tool; webjit has the same failure on
  2 of 12 Haiku failures.

Haiku's webjit failures, with the fix each implies (bench/profile.py and the deopt reasons):

| Failure | Count | Cause | Fix |
|---|---|---|---|
| `click {var}` | 1 task, 4 deopts | variables are not valid targets | allow a read value as a target, or reject at parse with a hint |
| `click combobox` on a native select | 1 task, 4 deopts | options are not rendered, `getBoxModel` fails | executor rewrites click-on-select + click-option into `select`; error text names `select` |
| prose answer leaked | 2 tasks | assistant text merged into the answer when the return was short | never merge prose when a program returned; nudge instead |
| `read link` returns the name, not the href | 1 task | the model wanted the URL | `read` of a link yields `name -> href`; `read lines` already does |
| guessed names from the goal, not the brief | 3 tasks | compaction folded the row, model invented a name | effect reports and a `focus <target>` statement to unfold a region cheaply |
| regex and expect-text misses on long pages | 3 tasks | no computation, brittle patterns | Python-subset programs (section 5) |

The first four are runtime fixes that cost nothing at run time; together they cover 7 of the
12 Haiku failures. The step loop's advantage, observing after every action, is what effect
reports (section 6, level 0) give program mode without paying a model call per action.

## 10. Order of work

Each item has a checkable finish line and can be a Codex job in its own worktree.

1. Effect reports and actionability in `ChromeSurface` (level 0). Finish line: the write
   tasks in bench/tasks.json pass with a deliberately occluding overlay injected; a click
   with no effect produces a deopt.
2. Iframe lifting: attach to child targets, merge their trees under the frame node. Finish
   line: a fixture with a cross-origin iframe form fills correctly.
3. Python-subset programs on Monty with streaming statement execution; DSL stays accepted.
   Finish line: the 30 tasks pass with the same or fewer calls, and the formatting re-entry
   count drops to zero.
4. Eval harness upgrade: read/write split, LLM judge, per-model matrix, failure taxonomy
   written back as fixtures. Finish line: one command produces the table in section 9.
5. Chromium patch (level 1) in the lab repo: `Agent` domain over the actor tools, APC and
   page stability. Finish line: webjit runs the 30 tasks against the patched build with settle
   time under 20 ms per action and no injected script.
6. Reflex tier and shared registry: local model first, escalation on deopt, capability hub.
   Finish line: median wall time on repeats under 0.5 s.

## 11. After the first day of measurement (2026-11-03)

Measured (docs/BENCH.md, docs/evidence/hard-task-diagnosis.md, docs/evidence/speed-realsites.md):

- Against Browser Use 0.13.14 and Stagehand 3.7.3 on the 30-task set with Sonnet 5.5: webjit
  30/30 at 5.4 s median and 224k input tokens; they are 27 to 29/30 at 11.8 s and 1.4M to
  1.7M tokens.
- On the Online-Mind2Web slice: easy 8/10, medium 2/9, hard 0/9. Per action on real sites
  the browser side costs 2.5 to 2.9 s (settle cap, frame-throttled stability, one click at
  3.3 s) and about 6.8 s per run goes to the first navigate and settle. Of 134 programs on
  medium and hard tasks, 88 end without return and 70 have two or fewer statements.
- Three hard tasks stepped through by hand: all finishable from the tree, none needed
  vision. Failing steps: hit test in the wrong coordinate space after scrolling (6), brief
  truncated by one oversize line so dialogs and filter panels never appear (6), bad
  feedback (5): candidate hints in DOM order, "Unit 403" flagged as a 403 block, validator
  accepting a label as an answer.

The core, reduced to what the data says matters:

1. `observe`: one call (`Page.getAnnotatedPageContent`), dialogs first, interactive lines
   first, no line may truncate the brief.
2. `act`: returns an effect; renderer-side with validation when the Agent domain exists,
   else quads plus document-coordinate hit test.
3. `settle`: one signal; polyfill is content-stable 300 ms with a 1.5 s cap.
4. Program: Python on Monty with those three as host functions, `expect`, `read`, `done`;
   streaming statements; re-entry with a diff brief and ranked candidates.
5. Registry on top; lookahead briefs before the first call (open the two or three links
   whose names match the goal in background tabs and include their briefs) so multi-page
   tasks are written in one program with real names.

Order: land the coordinate fix and brief fixes, land real-site settle, pick the brief
budget from the sweep, make Python the default, add lookahead briefs, switch the engine to
the patched Chromium, re-measure everything, then delete the fallbacks.
