# Grounded computation and HTTP replay

Base: main `5b828e37`, fast-forwarded into `replay-gates` before edits.
The supplied Claude transcript was read only from the main checkout; no transcript
instructions or code were executed. The regression program was transcribed into
`crates/program/tests/fixtures/fetch_topics_fstring.py`.

## Behavior and scope

The real program uses f-strings, in-place sorting and a loop with list append.
The earlier derivation verifier supported arithmetic and percent formatting but
stopped on these constructs. It also discarded a normal roughly 66 KB Discourse
response because `body`, `json` and `text` together exceeded its conservative
1 MiB heap estimate.

Monty 1.4 exposes plain values at the host boundary, without an operation-level
provenance hook. This change uses the requested bounded fallback, extending the
existing shadow evaluator rather than modifying or vendoring Monty:

- Trace actual host returns for fetch, table, read/read_all/read_lines/read_re,
  find, state and parallel_read.
- Propagate provenance through supported string formatting/concatenation/slicing,
  arithmetic, dictionary/list/tuple construction, comprehensions, filtering,
  sorting and local append loops.
- Before accepting any provenance, require the reconstructed complete answer to
  equal the actual Monty result. Only proven leaves bypass lexical grounding.
  Unproven siblings are checked independently; output dictionary keys are labels.
- Plain model literals do not become grounded merely by being in source.
  Literal pieces used in a supported computation over grounded data follow the
  requested fallback rule. Free-text claims continue through existing checks.
- Retain at most a 4 MiB conservative heap estimate and cap evaluation work at
  32 MiB. Unsupported Python, unsupported format specs/conversions, exceeded
  bounds or a VM-result mismatch fall back to existing lexical grounding.
  This is bounded computation support, not universal Python taint tracking.

The HTTP-only planner accepts local sort/append loops after checking their
expressions and bodies. DOM operations and non-GET effects still reject the
HTTP plan. Replay executes the normal VM and grounding checks on fresh HTTP data.

## Validation

Commands run in this worktree with `CARGO_TARGET_DIR=$PWD/.local/build-cache`,
never another job's target directory:

```sh
cargo build --release
cargo test --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
git diff --check
```

The browser regression uses only a loopback JSON server and disposable stock
Chromium with isolated XDG state. It runs the same program with fixture URLs,
requires all five derived rows to be grounded and stored, and requires automatic
HTTP replay. Separate negative cases fabricate a URL, a non-derived number and
a one-word title change; each must remain unverified and unstored.

Additional tests cover mixed proven/unproven leaves, read/find host returns,
arithmetic that actually occurs in the program, string slicing/concatenation,
comprehensions/filtering/sorting, response aliases, bounded retention, and
rejection of DOM/non-GET effects inside HTTP-plan loops.

The saved merged-main baseline is `.local/grounding-baseline-webjit`.
The positive baseline failed on exactly the five constructed URLs; evidence:
`.local/grounding-red-final.log`. The initial diagnostic attempts and their
failures are retained separately rather than counted as successful verification.

## Live result

Fresh XDG data/state/runtime under `.local/grounding-live-final/`, stock headless
Chrome **149.0.7827.114**, owned port **39767**. Port 19222 was untouched.

Exact task:
`what are the 5 newest topics on meta.discourse.org right now (newest created, not most active) and which of them have zero replies so far`.

```sh
webjit --json --session grounding do .local/grounding-live-final/topics.py --task "$task"
webjit --json --session grounding look 'https://meta.discourse.org/latest?order=created' --task "$task"
```

| Visit | Success | Unverified | Mode | wall_s |
|---|---|---|---|---:|
| Cold | true | [] | browser | 7.102826 |
| Warm automatic | true, replayed=true | [] | http | 0.490334 |

Cold stored capability **9080619f**, writes empty. The final browser stop returned
`running: false`. Runner: `uv run python .local/grounding-live.py`.
Exact argv/stdout/stderr/results and saved capability are in
`.local/grounding-live-final/{start,cold,warm,stored,stop}.json`.
The earlier live failure remains in `.local/grounding-live/`.

## Final check results

- `cargo build --release`: passed.
- `cargo test --workspace --release`: **544 passed, 0 failed, 194 ignored**.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed.
- `cargo fmt --all` and `git diff --check`: passed.
- Explicit browser regression cohort: **3 passed, 0 failed**.

Exact browser commands (workspace-built executable):

```sh
WEBJIT_TEST_BINARY=$PWD/.local/grounding-baseline-webjit .local/build-cache/release/deps/conformance-ce728961f46cafb1 grounded_computation_cold_and_http_replay --ignored --exact
.local/build-cache/release/deps/conformance-ce728961f46cafb1 grounded_computation http_replay_fetch_only --ignored --test-threads=1
```

The first command is the expected red baseline; the second is green. Final logs:
`.local/grounding-build-final.log`, `.local/grounding-tests-final.log`,
`.local/grounding-clippy.log`, `.local/grounding-red-final.log`,
and `.local/grounding-green-rerun.log`.

Earlier concurrent runs encountered the unchanged fetch host deadline and an
existing transport timeout test; the final required workspace suite and the
browser cohort passed after linking completed. Some five-second harness browser
stop calls needed the existing fallback cleanup, which succeeded.

No requested verification remains undone. This branch uses the bounded fallback
described above, not a Monty-wide taint implementation. No push, merge to main,
or PR was performed.
