# Atlas learning after every run

`bdu run` now queues detached per-host atlas compilation after success or a returned run error. `BDU_ATLAS=0` disables compilation. Recordings are retained, new endpoint labels reuse evidence-hash caches, existing endpoints merge without changing public SDK names, and per-run reports track compile time and estimated label cost. Warm candidates add typed goal arguments, live listing-to-detail links and HTML lifts.

The reader atlas is frozen at the start of each repeat; detached compilation writes to the accumulating atlas. Repeat 1 begins empty. Each repeat starts with a fresh browser profile on port 19234. The same 83 tasks run in the same order, then 12 previously unseen sites run twice. Sonnet 5.5 performs tasks; unchanged `bench/judge.py` uses Opus 5.5 for judges A and B, including observations. Failed/missing judgments count as false.

Acceptance remains p >= 0.90 after the original sufficiency predicate and best-candidate decision, followed by successful phrasing. Listing/detail joins use fresh rows; stored rows cannot become live answers.

| Repeat | Completed rows | Fire rate | Accepted B | Judge A | Judge B | Median wall s | Mean calls | Mean tokens |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| repeat-1 | 83 | 0/83 (0.0%) | 0/0 | 38/83 | 36/83 | 28.83 | 6.90 | 96,809 |
| repeat-2 | 83 | 14/83 (16.9%) | 14/14 | 29/83 | 42/83 | 28.11 | 5.61 | 84,217 |
| repeat-3 | 83 | 15/83 (18.1%) | 15/15 | 27/83 | 39/83 | 27.96 | 5.71 | 86,109 |
| heldout-1 | 12 | 0/12 (0.0%) | 0/0 | 1/12 | 4/12 | 69.88 | 9.08 | 140,490 |
| heldout-2 | 12 | 2/12 (16.7%) | 1/2 | 0/12 | 2/12 | 67.10 | 8.92 | 178,522 |

Runtime Decisions tokens by repeat: repeat-1=0, repeat-2=3365394, repeat-3=3734333, heldout-1=0, heldout-2=725575.

Calls and tokens are planner/phrasing usage. Decisions usage and label cost are recorded separately; interrupted requests can lack usage, so token counts are lower bounds.

## Compile cost per run

| Repeat | Runs / host compilations | Failed hosts | Median compile s / run | Median completion lag s | Total label USD estimate | Mean label USD / run |
|---|---:|---:|---:|---:|---:|---:|
| repeat-1 | 83 / 674 | 2 | 1.437 | 1.995 | 3.603411 | 0.043415 |
| repeat-2 | 82 / 598 | 0 | 0.579 | 0.723 | 0.969538 | 0.011824 |
| repeat-3 | 82 / 650 | 0 | 0.678 | 0.827 | 0.195623 | 0.002386 |
| heldout-1 | 11 / 127 | 0 | 3.738 | 3.933 | 0.347978 | 0.031634 |
| heldout-2 | 12 / 62 | 0 | 0.539 | 0.669 | 0.011161 | 0.000930 |

Per-run timing, question counts, batch usage and estimates: `bench/results/atlas-every-run/compile-per-run.json`. Estimates sum worker-log batch costs, including completed label calls before a later compile failure, rounded to six decimals per batch. They use the compiler’s existing pricing formula, not a billing export. Failed API requests without usage remain unpriced. Compile wall sums sequential host compilation durations per run, excludes worker startup, recording parsing and lock queue time and is outside the run’s critical path. Completion lag measures from recording persistence to final compilation report publication, including startup and queueing.

## Held-out goals

- d730f4ff450da1bd60a836163736ef6a: Go to https://www.rei.com/ and Find the best-selling GORE-TEX men's hiking shoe priced between $100.00 and $199.99 with a rating of 4 stars or higher, and show its most helpful comment.
- 5d542a7ec1fa142ba73cc87d970caf39: Go to https://dblp.org/ and Find the most cited publication at the 2022 CVPR main conference.
- 2c20d87a046fadcb6ff07ee877bfbf37: Go to https://www.irs.gov/ and Open the form 8843 for tax year 2022.
- b922508886ded315c9835457a6eb43ea: Go to https://jobs.chronicle.com and Browse tenured/tenure-track faculty positions in Computer Sciences & Technology in California.
- b320c68bffc1f3c7f2a8dc9d5478fb27: Go to https://www.ign.com/ and Find a walkthrough for the game "The Legend of Zelda: Breath of the Wild" on ign.
- 2c8ef01a92c71ba9ef2e59bb17eea2b3: Go to https://www.costco.com/ and If there are any discounts on the Apple Mac Studio, add the one with the largest absolute discount to my cart; otherwise, add the cheapest one.
- fb7b4f784cfde003e2548fdf4e8d6b4f: Go to https://www.discogs.com/ and Open the page with an overview of the submission of releases on Discogs.
- c801d1c951f59297f526bab84fa86c6e: Go to https://store.steampowered.com/ and Browse the latest negative reviews from players with over 100 hours of playtime for the game that won the 2023 VR Game of the Year Award.
- 1ab384fb3a791edfb410213cc6b82151: Go to https://phet.colorado.edu/ and Show me the result of a proton emission decay for a Beryllium nucleus with 6 protons and 4 neutrons in the simulation.
- 824eb7bb0ef1ce40bfd49c12182d9428: Go to https://www.kohls.com/ and Get the lowest priced women's plus size one piece swimsuit in color black with a customer rating of at least 5 on Kohls.
- fcf4952d2a1d80ea505c555c3c3b54e7: Go to https://www.cars.com/ and Find the cheapest used  8-cylinder bmw made between 2005-2015 and priced from 25,000 to  50,000 dollars with mileage less than 50,000 miles or less.
- c39d6c245f8243993e707d54d2f4acec: Go to https://www.leagueoflegends.com/ and Browse the final skin in the list for the champion Ahri.

## Compiler repairs at the cold/warm boundary

Cold task execution finished before these fixes; all 83 cold task rows and judgments were retained unchanged. Two cold compilations failed: mixed numeric/text query values on Shein and oversized Decisions input on Macy’s. Query inference now accounts for all observations, cached labels preserve fresh metadata, and label requests bound the evidence view and total batch size while retaining full atlas schemas. Completed endpoint labels are checkpointed before later failures. The failed recordings were recompiled before freezing repeat 2; no task or judgment was retried. The extra work below is separate from the per-run compile table.
- `1793757143973412224-36085` (us.shein.com): 1.30 s; estimated labels $0.000000; resulting statuses: ['ok'].
- `1793758260728029371-72321` (www.macys.com): 379.46 s; estimated labels $1.505045; resulting statuses: ['ok'].

A preliminary seven-row cold run was stopped to fix recording-retry handling and excluded in full. The reported cold repeat restarted with an empty atlas and fresh profile. Argument helpers were finalized while that repeat was cold; it made zero warm attempts. Each warm-repeat manifest records the final Python hashes.

## Post-measurement correctness fixes

After every measurement completed, atlas publication was changed to write `sdk.py` last because its presence signals readiness to the Rust loader. Frozen read snapshots and completed compilers exclude this initial-publication race from the experiment.

The incremental route matcher now distinguishes JSON from HTML lifts. The retained-record audit found 17 eligible UPS records matching an HTML route under the old rule, plus two bodyless ineligible Fox Sports records. UPS task `92160852a6bbbc165cee4e14ab0b1d59` did not accept warm and failed Judge B in all three repeats. Its measured results are retained unchanged. This compiler fix has targeted unit coverage but no new live benchmark; the tables describe the measured compiler, not a claim of identical final-compiler performance. See `format-audit.json` for recording/line references.


## False accepts

- heldout-2, `2c20d87a046fadcb6ff07ee877bfbf37`: p=0.97; Judge B: {"reasoning": "The agent queried the IRS prior-year forms listing for 8843. The host-recorded observations show a 2022 row and a link to https://www.irs.gov/pub/irs-prior/f8843--2022.pdf, so the correct form and URL were identified. The task, though, was to open the 2022 Form 8843. No action navigated to or loaded that PDF, and no observation shows its contents. Finding the link is not the same as opening the form, so the core requirement is unsupported.", "verdict": false, "failure_reason": "The agent found the link to the 2022 Form 8843 PDF on the IRS prior-year forms page but never opened it. No observation shows the PDF loading or its contents being viewed. The task required opening the form, not just finding its URL.", "impossible_task": false, "reached_captcha": false, "status": "graded"}. Full live rows and decision transcript are in `false-accepts.json`.

Warm evidence is archived in `bench/results/atlas-every-run/warm-audits.tar.gz`; `warm-audit-index.json` maps each phase/task to its decision transcripts and file hashes.

## Exact commands

```sh
git worktree add .worktrees/atlas-every-run -b atlas-every-run main
cd .worktrees/atlas-every-run
# Commit and push before every test and measurement.
git push -u origin atlas-every-run
cargo test
(cd jit && uv run pytest)
cargo build --release
uv run --no-project python bench/atlas_measure.py
# At the cold/warm boundary, after committing and pushing the correctness fixes:
uv run --project jit python bench/atlas_repair.py
uv run --no-project python bench/atlas_measure.py --start repeat-2
uv run --no-project python bench/atlas_report.py
uv run --no-project python bench/atlas_archive.py
uv run --project jit python bench/atlas_format_audit.py
git diff --check
```

The measurement driver loads the requested OpenAI key without printing it, sets `BDU_WARM_FIRST=1`, freezes atlas read inputs, and invokes `bench/harness.py` followed by `bench/jit_judge_stream.py`. Per-repeat manifests retain exact harness commands, Git revision, binary hash, and atlas hashes. All background compiler transcripts remain with the run recordings.

## Failures and unfinished work

- repeat-1 `2207bb4f21786690cfed20b37253fb8b`: ValueError: bdu returned non-JSON (exit 1):     at ms     dur ms  span
      0.0      208.1  total
      0.0       53.0    connect
     53.1      153.2    first navigate
     53.1      153.1      navigate
    206.4        0.6    recording
Error: navigate

Caused by:
    action failed: navigate https://www.theweathernetwork.com/: net::ERR_TOO_MANY_REDIRECTS

- repeat-2 `2207bb4f21786690cfed20b37253fb8b`: ValueError: bdu returned non-JSON (exit 1):     at ms     dur ms  span
      0.0      170.4  total
      0.0       27.3    connect
     27.4      142.4    first navigate
     27.4      142.4      navigate
    169.8        0.2    recording
Error: navigate

Caused by:
    action failed: navigate https://www.theweathernetwork.com/: net::ERR_TOO_MANY_REDIRECTS

- repeat-2 `26a0e5c21c145dd8448aa92f35bec5ea`: ValueError: bdu returned non-JSON (exit 1):     at ms     dur ms  span
      0.0   134565.2  total
      0.0   134565.2    connect
Error: websocket

Caused by:
    0: IO error: Connection timed out (os error 110)
    1: Connection timed out (os error 110)

- repeat-2 `3f312ae3efc3c3e90ababe050dd4e7ae`: ValueError: bdu returned non-JSON (exit 1):     at ms     dur ms  span
      0.0    75782.3  total
      0.0       46.7    connect
     46.8     6769.2    first navigate
     46.8      356.7      navigate
    403.4     6412.5      settle
  15756.4    60003.2    brief
  15756.4    60003.2      lift
  75766.7        6.8    recording
Error: action failed: CDP Accessibility.getFullAXTree did not answer within 30s

- repeat-3 `2207bb4f21786690cfed20b37253fb8b`: ValueError: bdu returned non-JSON (exit 1):     at ms     dur ms  span
      0.0      166.0  total
      0.0       30.9    connect
     31.0      134.4    first navigate
     31.0      134.4      navigate
    165.4        0.2    recording
Error: navigate

Caused by:
    action failed: navigate https://www.theweathernetwork.com/: net::ERR_TOO_MANY_REDIRECTS

- repeat-3 `3f312ae3efc3c3e90ababe050dd4e7ae`: ValueError: bdu returned non-JSON (exit 1):     at ms     dur ms  span
      0.0    70079.9  total
      0.0       35.5    connect
     35.6     4763.0    first navigate
     35.6      107.1      navigate
    142.6     4655.9      settle
  10063.2    60002.4    brief
  10063.2    60002.4      lift
  70069.6        4.8    recording
Error: action failed: CDP Accessibility.getFullAXTree did not answer within 30s

- repeat-3 `bbbc243b4f18a7a897f0bc84e11d293f`: ValueError: bdu returned non-JSON (exit 1):     at ms     dur ms  span
      0.0   141743.2  total
      0.0       35.6    connect
     35.7     1724.3    first navigate
     35.7      487.2      navigate
    522.9     1237.1      settle
   1760.8      112.4    brief
   1760.8      106.6      lift
   1867.4        4.1      compact
   4306.0      128.7    lift
   6588.7        0.0    settle
   6589.1      197.7    lift
   6789.5        8.0    compact
   8922.5      184.5    lift
   9107.6        5.0    compact
  10681.5      153.8    lift
  10835.8        5.1    compact
  12900.3      173.9    lift
  13074.9        5.1    compact
  14465.1      215.8    lift
  14680.8        8.4    compact
  17385.7      140.6    lift
  17527.2        7.9    compact
  21174.1        0.0    settle
  21174.1      546.7    lift
  21720.8    60003.1    lift
  81724.0    60007.8    lift
 141731.9        8.4    recording
Error: action failed: CDP Accessibility.getFullAXTree did not answer within 30s

- repeat-3 `c2153fc053112e89c2f103869c4d6890`: TimeoutError: task exceeded wall-clock limit
- heldout-1 `5d542a7ec1fa142ba73cc87d970caf39`: TimeoutError: task exceeded wall-clock limit
- A process killed before `run` returns cannot execute the post-run recording hook.
- Compilation depends on `uv`, the JIT project and a usable Decisions key; failure is retained in `atlas.json` and `atlas.log` without changing the answer.
- Warm-first remains opt-in. No merge or default rollout is claimed.
- Rejected warm attempts, including parameter conversion and HTML TrustedHTML/DOMParser failures, remain in the task rows and audit archive. Per-repeat rejection reasons are retained in `summary.json`.
- Serial repeated tasks are not a randomized control: changing site content and model variability can affect judge scores and latency. These results measure accumulated coverage, not a causal latency estimate.
- Raw recordings remain in the local scratch atlas; `atlas.tar.gz` preserves compiled artifacts. No fresh Nix Chromium realization was performed.
- The held-out IRS false accept found the correct Form 8843 PDF link but did not open the document. The unchanged sufficiency decision gave p=0.97; Judge B rejected the missing action.

## Verification and cleanup

`cargo test` and `(cd jit && uv run pytest)` pass; the latter reports 57 passed. All 273 assigned rows have both judge results, matching task sets and task hashes. The binary is identical in every phase, and warm runtime Python hashes match across repeat 2, repeat 3 and both held-out visits. The final compiler fixes above are separate. `verification.json` records audit preservation and browser cleanup on port 19234.
