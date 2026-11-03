# Prompt variants: explore vs whole-program vs whole-program Python

Date: 2026-11-03. Binary: 16d19f5 (branch prompt-ab, worktree .worktrees/prompt-ab).
Model: claude-sonnet-5-5, one repeat, `BDU_NO_REGISTRY=1 BDU_SESSION=promptab`, bench/tasks.json (30 tasks),
harness substring judge (`success` = completed, every `expect` substring present, no error).

## Variants

Selected by `BDU_PROMPT`; nothing else in the run loop changes.

- `explore`: crates/model/src/language.md and language_py.md as on main (commit range 6bed0bd..8efff0a):
  "on a site you do not know, write a SHORT program that ... ENDS WITHOUT return"; re-entry asks
  for a short program that may end without return.
- `whole`: crates/model/src/language_whole.md = `git show 6bed0bd:crates/model/src/language.md`
  (whole task in one program, `expect` guards, "Prefer ONE program ... every re-entry costs a model
  call", `{var}` targets, `select` for native dropdowns) plus the later non-exploration rules: never
  return a raw page dump, candidate-hint awareness, the BLOCKED line, one run_program call per
  response. Re-entry text is the pre-change "Write a program for the remaining work." The
  dump-validation and blocked-site logic in cli/src/run.rs is unchanged.
- `whole-py`: crates/model/src/language_whole_py.md = the pre-change language_py.md plus whole-program
  guidance for Python: guard dialogs and variants with `if read_all(target):` (read_all is `[]` when
  nothing matches; there is no exists()), compute in the program, never done() with raw text.
  `BDU_PROMPT=whole-py` implies Python mode; the run also set `BDU_LANG=py`.

## Environment

All three arms ran serially on a private headless Chromium (`chromium --headless=new
--remote-debugging-port=19237 --user-data-dir=/tmp/bdu-promptab-profile`), not the user's Chrome on
19222. bench/harness.py now honours `BDU_CDP` (default unchanged). the-internet.herokuapp.com returned
200 throughout, so all 30 tasks ran in every arm.

The headless window is 780x493 (`innerWidth x innerHeight`). That is a confound against the
baseline row, which ran on the user's real Chrome:

- Wikipedia's Vector skin collapses the sidebar TOC and the searchbox at this width: wiki-contents
  fails in every arm ("Toggle the table of contents" is all the navigation holds), and wiki-search
  takes 11 (explore), 6 (whole) and 4 (whole-py, failed) calls hunting for a `searchbox` that is not
  rendered. The pre-change matrix did wiki-search in 1 call on real Chrome.
- DuckDuckGo served its "Select all squares containing a duck" bot challenge to headless Chromium:
  ddg-search took 8 (explore) and 5 (whole) calls and failed in whole-py.
- `click link "next"` on https://books.toscrape.com/ fails deterministically with
  `RuntimeError: action failed: DOM.getNodeForLocation` in this viewport, with zero model calls:
  `printf 'navigate https://books.toscrape.com/\nclick link "next"\nreturn ok\n' | bdu --json program`.
  books-next cost explore 8 calls, whole 5 calls (failed), whole-py 3 calls. The pypi explore failure
  is the same error on the release-history tab. This is a runtime hit-test bug, not a prompt effect.
- wiki-table fails in all arms: the `/Python[^\n]*/` regex read returns the General comparison row
  without the "1991" first-appeared column; the baseline needed 4 calls and a detour to the Python
  article for the same task.

These confounds hit every arm equally, so the arm-to-arm comparison stands; the comparison to the
baseline row does not.

## Results

| Variant | Pass | Calls | One-call tasks | Median wall s | Input tokens | Output tokens | Errors/timeouts |
|---|---:|---:|---:|---:|---:|---:|---:|
| baseline (pre-change matrix) | 30/30 | 42 | 22 | 5.4 | 224,163 | 8,548 | 0 |
| explore | 25/30 | 67 | 17 | 6.3 | 424,576 | 13,648 | 0 |
| whole | 26/30 | 60 | 18 | 5.2 | 363,972 | 13,289 | 0 |
| whole-py | 22/30 | 47 | 20 | 5.0 | 242,214 | 12,378 | 0 |

Per-task model calls (FAIL marks a harness-judge failure):

| Task | baseline (pre-change matrix) | explore | whole | whole-py |
|---|---:|---:|---:|---:|
| hn-top | 2 | 2 | 2 | 3 |
| wiki-search | 1 | 11 | 6 | 4 FAIL |
| ddg-search | 1 | 8 | 5 | 1 FAIL |
| dropdown | 1 | 1 | 1 | 1 |
| checkboxes | 1 | 3 | 2 | 1 FAIL |
| dynamic-loading | 1 | 1 | 1 | 1 |
| gh-repo | 1 | 1 | 1 | 1 |
| pypi | 2 | 2 FAIL | 6 | 3 |
| mdn | 3 | 1 | 2 | 1 |
| form-multi | 2 | 2 | 1 | 1 |
| inputs | 1 | 1 | 1 | 1 FAIL |
| dropdown-one | 1 | 1 | 1 | 1 |
| checkboxes-both | 1 | 2 | 1 FAIL | 2 FAIL |
| add-remove | 2 | 1 FAIL | 2 | 1 |
| books-price | 1 | 2 | 3 | 2 |
| books-category | 1 | 1 | 1 | 1 |
| books-next | 2 | 8 | 5 FAIL | 3 |
| books-stock | 1 | 1 | 1 | 1 FAIL |
| quotes-first | 1 | 1 | 1 | 1 |
| quotes-tag | 1 | 3 | 4 | 3 |
| wiki-contents | 1 | 1 FAIL | 1 FAIL | 1 FAIL |
| wiki-table | 4 | 1 FAIL | 1 FAIL | 1 FAIL |
| docs-version | 1 | 1 | 1 | 1 |
| docs-dependencies | 3 | 2 FAIL | 3 | 2 |
| mdn-parameters | 1 | 1 | 1 | 3 |
| httpbin-form | 1 | 2 | 2 | 2 |
| hn-newest | 1 | 3 | 1 | 1 |
| github-language | 1 | 1 | 1 | 1 |
| github-prs | 1 | 1 | 1 | 1 |
| pypi-version | 1 | 1 | 1 | 1 |

## Reading

- `whole` beats `explore` on every aggregate: +1 pass (26 vs 25), 7 fewer calls (60 vs 67), one more
  one-call task (18 vs 17), lower median wall (5.2 s vs 6.3 s) and 14% fewer input tokens. The pass
  margin is one task on one repeat and is inside noise; the call and token savings are consistent
  with the mechanism (explore ends programs on purpose to look at the brief; ddg-search alone spent
  six "program ended without return" re-entries that way).
- Excluding the four environment-bound tasks (wiki-contents, wiki-table, books-next, ddg-search), it
  is explore 23/26 at 49 calls, whole 25/26 at 48 calls, whole-py 21/26 at 41 calls. The remaining explore failures (pypi hit-test error, add-remove returning lines
  instead of a count, docs-dependencies returning page prose) are all "returned what was read instead
  of answering"; whole's remaining failure (checkboxes-both: `read lines boxes = checkbox` returned
  nothing after clicking) is a read-semantics gap, not a prompt failure.
- `whole-py` has the fewest calls (47), the most one-call tasks (20) and the fewest tokens, but only
  22/30. Its eight failures are Python read semantics, not planning: read_lines on a form reports
  checkboxes as role `text` without checked state (checkboxes, checkboxes-both), `read_lines('spinbutton')`
  has no value after fill (inputs), the UPC regex missed the table text (books-stock), and the two
  Wikipedia/DDG environment cases. It is the cheapest arm when it works and the right place to spend
  the next fix, but it cannot be the default on this evidence.
- No arm reproduces the pre-change matrix's 30/30 at 42 calls. Beyond the viewport confounds, that
  matrix also ran with the formatting fast-model re-entry that the exploration merge removed; this
  branch does not restore it.

## Decision

`whole` is now the default (`BDU_PROMPT` unset or `whole`); `explore` and `whole-py` stay selectable.
It wins on passes with fewer calls, as step 4 of the job required, and it is the prompt the 30/30
baseline was measured with.

## To verify next, on the user's real Chrome (not run here)

1. The hard Online-Mind2Web slice (bench/omw-tasks.json, 18 tasks) with `BDU_PROMPT=whole` against the
   2/18 explore result, judged with bench/judge.py. The exploration change was motivated by that slice
   and did not help it; the claim to check is that the whole-program prompt with guards and deopt
   re-entry is at least as good there now that hit-test and brief-truncation bugs are fixed.
2. The easy suite on real Chrome for `whole` and `explore` to confirm wiki-search returns to 1 call
   and that the call gap holds without the viewport confounds.
3. The books.toscrape `link "next"` hit-test failure at 780x493: reproduce with the program above on
   real Chrome at a small window, then fix in cli/src/surface.rs `actionable`.
4. Python read semantics for checkbox state and spinbutton values (read_lines), which cap whole-py.

## Commands

```sh
chromium --headless=new --remote-debugging-port=19237 --user-data-dir=/tmp/bdu-promptab-profile \
  --ozone-platform=headless --password-store=basic about:blank &
cargo build --release
export ANTHROPIC_MODEL=claude-sonnet-5-5 BDU_NO_REGISTRY=1 BDU_SESSION=promptab BDU_CDP=http://127.0.0.1:19237
for v in explore whole whole-py; do
  [ $v = whole-py ] && export BDU_LANG=py || unset BDU_LANG
  BDU_PROMPT=$v uv run --script bench/harness.py --arms bdu --repeats 1 --tasks all \
    --bdu target/release/bdu --results bench/results/prompt-$v.jsonl
done
```

Results: bench/results/prompt-explore.jsonl, prompt-whole.jsonl, prompt-whole-py.jsonl. Baseline row:
bench/results/matrix-claude-sonnet-5-5.jsonl (arm bdu).

## Python control reads follow-up (2026-11-03)

Source: branch `py-reads`, implementation `3409ce7`, final prompt `4a445ed`, live-test
fixture `d9c1a6f`. Same model and substring judge as above, one repeat, registry disabled.
The eight IDs below are exactly the failed rows in `prompt-whole-py.jsonl`.

Python structured reads now retain unnamed controls and include the complete `Node.states`
list. `state(target)` returns role/name/value/states/href; `exists(target)` takes one live
observation without expect waits, retries or a missing-target deopt. Python reads invalidate
cached trees before observing, including between reads without browser actions. Control prose
retains focused state; DSL `read lines` also retains unnamed controls and state flags.

The spinbutton bug was AX numeric values being discarded by a string-only decoder. `fill`
already writes and verifies the DOM value; it needed no mutation change. Number and empty-string
values now survive lifting. Live checks verified 123 on the public inputs page, 7 -> 42 -> -3.5
on a local data page, public checkbox toggles, dropdown selection, local radio mutual exclusion,
and checked/disabled/focused/expanded/selected/required state flags. Chromium does not expose
native radio `required` in this fixture's AX properties; required is tested on the number input.

The private browser was launched with `--window-size=1280,900` on port 19239. Both final arms
used the same browser/profile/viewport serially. **Historical before rows used the old 780x493
viewport**, so before/after improvements cannot all be attributed to read semantics. Python
prompt guidance also now explains role targets versus CSS selectors, checked-state membership,
and formatting answers rather than returning dictionaries. The first implementation-only run
(`py-reads-whole-py.jsonl`) scored 4/8 in 10 calls; `checkboxes-both` had correctly checked both
controls but returned raw state dictionaries, and wiki-search used `main p` as though it were CSS.
The final full eight-task rerun below includes the prompt clarification; no individual retries
were substituted into the final table.

Each cell is **pass / model calls / wall seconds**. Before columns are historical; after columns
are the paired final reruns.

| Task | Before whole-py | Before whole | After whole-py | Paired whole |
|---|---:|---:|---:|---:|
| wiki-search | FAIL / 4 / 13.81 | PASS / 6 / 17.80 | PASS / 2 / 11.74 | PASS / 1 / 4.66 |
| ddg-search | FAIL / 1 / 3.46 | PASS / 5 / 25.05 | FAIL / 1 / 4.23 | FAIL / 4 / 11.46 |
| checkboxes | FAIL / 1 / 2.46 | PASS / 2 / 5.17 | PASS / 1 / 3.14 | FAIL / 2 / 6.35 |
| inputs | FAIL / 1 / 2.76 | PASS / 1 / 3.78 | PASS / 1 / 2.81 | PASS / 1 / 2.90 |
| checkboxes-both | FAIL / 2 / 5.83 | FAIL / 1 / 4.50 | PASS / 1 / 3.05 | FAIL / 1 / 3.16 |
| books-stock | FAIL / 1 / 2.66 | PASS / 1 / 4.35 | PASS / 2 / 3.96 | PASS / 1 / 2.28 |
| wiki-contents | FAIL / 1 / 3.54 | FAIL / 1 / 4.55 | PASS / 2 / 5.04 | PASS / 2 / 5.58 |
| wiki-table | FAIL / 1 / 3.58 | FAIL / 1 / 4.32 | FAIL / 2 / 6.34 | FAIL / 1 / 4.01 |

Final whole-py: 6/8 pass, 12 calls, 40.31 s total wall. Paired whole: 4/8 pass, 13 calls, 40.40 s total wall.

Remaining failures: final whole-py returns DuckDuckGo marketing headings instead of search
results (a duck-image bot challenge was explicitly observed in the initial run), and returns
the Python general-comparison row without the required 1991 year. Paired whole also fails both
checkbox tasks on answer formatting: live state is correct, but the required `checkbox 1: ...`
strings are absent. These remain harness failures. One repeat is insufficient to establish a
reliable model ranking; the deterministic control assertions provide the read-surface evidence.

Verification (all passed):

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --release
BDU_CDP=http://127.0.0.1:19239 cargo test --release -p bdu --test python_reads -- --ignored --nocapture
```

Reproduction commands (after `cargo build --release`; browser was killed after verification):

```sh
chromium --headless=new --remote-debugging-port=19239 --user-data-dir=/tmp/bdu-pyreads \
  --ozone-platform=headless --password-store=basic --window-size=1280,900 about:blank &
export ANTHROPIC_MODEL=claude-sonnet-5-5 BDU_NO_REGISTRY=1 BDU_SESSION=pyreads-bench
export BDU_CDP=http://127.0.0.1:19239
for variant in whole-py whole; do
  BDU_PROMPT=$variant uv run --script bench/harness.py --arms bdu --repeats 1 \
    --tasks wiki-search,ddg-search,checkboxes,inputs,checkboxes-both,books-stock,wiki-contents,wiki-table \
    --bdu target/release/bdu --results bench/results/py-reads-final-$variant.jsonl
done
```

Artifacts: `bench/results/py-reads-whole-py.jsonl` (initial implementation),
`bench/results/py-reads-final-whole-py.jsonl`, `bench/results/py-reads-final-whole.jsonl`.
