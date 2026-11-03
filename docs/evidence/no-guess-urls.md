# Seen-URL navigation policy

Implementation: `no-guess-urls`, based on main `98999ea`; measured implementation `7b195d7`.
A goal run shares normalized seen hrefs across re-entry and helper tabs. Only the goal
origin's root or a href emitted in a brief/read may be navigated to. Rejected navigations
never execute and give up to 15 ranked suggestions. `BDU_ALLOW_URL_GUESS=1` opts out of
that restriction. The 12-call default is unchanged. Standalone `exec` has no goal and
keeps unrestricted navigation.

Navigate and URL-changing clicks check the settled title, first heading in main (or the
first document heading), and committed top-level document HTTP status. Error landings
deopt before subsequent reads/returns, without dialog recovery. CDP retains document
responses outside its lossy event broadcast, keyed by session/frame/loader, so iframe
and subresource failures and old documents do not count.

## Protocol and selection

Sonnet `claude-sonnet-5-5`, `whole` DSL prompt, registry disabled, one repeat, same user's
Chrome `http://127.0.0.1:19222`. Every harness invocation is wrapped in
`flock /tmp/bdu-chrome-19222.lock`. Rows contain `/proc/loadavg` at start/end, task and
binary hashes, full programs and run trace. Both arms use the same task files and judge
`bench/judge.py` (Opus `claude-opus-5-5`, judge A is the gate). This is the repository's
text judge, not official visual WebJudge. Time measurements include shared-host load.

The six tuning tasks are the six named cases in the request: UMich, Civil Division
forms, UPS Simple Rate, Merriam-Webster, Fox Sports MLS, and ICLR 2016. Source:
`/tmp/easy83-bench/results/easy83-main-owned-r1.judged.jsonl`. The supplied description
and file differ: the literal first-statement/non-root/judge-A-fail filter yields **17**
rows, not six; UMich's first navigate is the root and its later programs guess deep URLs.
The frozen six-task file follows the explicitly named cases; no selection uses new gate
outcomes. Held-out easy seed 31 is copied verbatim from
`.worktrees/oneshot-easy/bench/omw-easy-heldout-31.json` (already tracked in this base).
Seed 31 overlaps the six named tuning tasks on UMich (`180ed2ec377ef3a4af9035a21522091a`) and Fox Sports (`b6d10e9bd19b4009a02dea0e98f4e1ae`); eight of its ten tasks are disjoint from these six. It is the requested existing slice, not a wholly untouched gate.
The historic held-out score 5/10, 22 calls, 15.5 s is context only; the gate uses a fresh
main run on the same Chrome, rather than treating old results as current.

One interrupted branch pilot was excluded before judging because a release rebuild
could replace its binary between rows; final branch runs use a separate immutable copy.

## Gates

### (a) Six named guessed-URL failures (tuning)

| arm | judge A | judge B | calls total | median wall | median tokens/task |
| --- | ---: | ---: | ---: | ---: | ---: |
| main `98999ea` | 0/6 | 0/6 | 16 | 17.28 s | 13,348 |
| navigation `7b195d7` | 2/6 | 2/6 | 29 | 25.35 s | 36,335 |

Gate (a) passes: 2 > 0. UMich and Fox Sports improve. The other four still fail:
Civil forms stops at search results; UPS stops at shipping services without prices;
Merriam-Webster guesses frequency; ICLR stops before the requested recording.
This accuracy gain costs more calls, tokens, and wall time on the tuning set.

### (b) Existing easy seed 31

| arm | judge A | judge B | calls total | median wall | median tokens/task |
| --- | ---: | ---: | ---: | ---: | ---: |
| main `98999ea` | 4/10 | 6/10 | 36 | 21.25 s | 36,170 |
| navigation `7b195d7` | 5/10 | 6/10 | 54 | 27.59 s | 49,366 |

Gate (b) passes: 5 >= 4. Both requested merge conditions hold. All judge-A rows are
graded except the explicit incomplete run below; no judge API failures occurred.

On the **eight disjoint tasks**, judge A regresses from **4/8 to 3/8**. The overall
improvement includes the same two tuning wins (UMich and Fox Sports). This is not
independent evidence of a general accuracy improvement. The additional disjoint loss is
Trader Joe's: the branch reads the dietary lists instead of applying the requested
low-fat/vegan filters. Remaining branch failures are Qatar (cap), Albion Basin date,
Wanderlog route evidence, DMV renewal rejected for the supplied dummy identifiers,
and Trader Joe's filters.

Calls rise from 36 to 54 and median wall from 21.25 s to 27.59 s. The requested merge
gate does not impose a cost threshold. The merge follows that gate, with these accuracy
and cost limitations recorded. The Qatar branch run exhausted the
12-call cap without a final answer; `judge.py` labels that incomplete run `ineligible`.
It is counted as zero in the same ten-task denominator, not excluded as a bot wall.
The raw harness itself marks no tasks ineligible in either arm.

Neither runtime URL guard fired in these final 16 branch tasks: the programs followed
site navigation without attempting an unseen deep navigate or landing on a detected
error page. The observed package gain is consistent with the prompt steering behavior;
this experiment does not isolate the runtime guard's marginal effect. Runtime enforcement
is established by the no-model mechanism tests.

Raw and judged rows, hashes, verification records and computed summaries are in
[`bench/results/no-guess-urls/`](../../bench/results/no-guess-urls/).

## Integration scope

While the frozen accuracy binaries ran, main merged the independent evidence-return
work. This branch integrates it at `f4c6bc0`, preserving both policies and their tests.
The combined code passes 226 workspace tests, lint, and the explicit headless navigation
acceptance test. The accuracy comparison isolates navigation against the requested pinned
base; combined evidence-return plus navigation accuracy has not been rerun. Neither the
historic seed-31 5/10 nor the other worker's results substitute for this gate.

## Reproduction

Accuracy commands ran from `.worktrees/no-guess-urls` at `7b195d7`, before integration,
with gateway credentials already in the environment (no credentials stored in this report):

```sh
# Pin and build the original main without modifying the main checkout.
mkdir -p target/main-source
git archive 98999ea | tar -x -C target/main-source
cargo build --release --manifest-path target/main-source/Cargo.toml --target-dir target/main-build
# Accuracy binary source: 7b195d7, before evidence-return integration.
cargo build --release
cp target/release/bdu target/no-guess-bdu

export ANTHROPIC_MODEL=claude-sonnet-5-5
export BDU_CDP=http://127.0.0.1:19222 BDU_PROMPT=whole BDU_LANG=dsl BDU_NO_REGISTRY=1
mkdir -p bench/results/no-guess-urls
for arm in main branch; do
  if [ "$arm" = main ]; then binary="$PWD/target/main-build/release/bdu"; else binary="$PWD/target/no-guess-bdu"; fi
  export BDU_SESSION="no-guess-$arm"
  for slice in guessed heldout31; do
    if [ "$slice" = guessed ]; then tasks=bench/omw-easy-guessed.json; else tasks=bench/omw-easy-heldout-31.json; fi
    result="bench/results/no-guess-urls/$arm-$slice.jsonl"
    flock /tmp/bdu-chrome-19222.lock uv run bench/harness.py --arms bdu --repeats 1 \
      --tasks-file "$tasks" --bdu "$binary" --results "$result"
    uv run bench/judge.py "$result"
  done
done
```

Actual main invocations used `BDU_SESSION=no-guess-main` and branch invocations
`BDU_SESSION=no-guess-final`. Main set the inert `BDU_LANGUAGE=dsl`; its effective
language was the default DSL. Both arms' result records confirm `whole`/DSL.

Mechanism checks (all changes committed and pushed before tests):

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
chromium --headless --no-sandbox --disable-gpu --remote-debugging-port=19371 \
  --user-data-dir=/tmp/bdu-no-guess-headless --ozone-platform=headless \
  --password-store=basic about:blank
BDU_CDP=http://127.0.0.1:19371 cargo test -p bdu navigation_policy_and_error_landings -- --ignored --nocapture
git diff --check
```

All passed before integration (221 workspace tests) and after integration (226 tests), plus the explicit headless acceptance test in both versions. The headless test uses a loopback HTTP fixture, no model calls, and covers
blocked unseen/cross-origin navigation, normalized seen paths, root navigation,
read-discovered links across programs, navigate/click error landings (404, 503, soft
title/heading errors, redirects), healthy iframe/subresource errors and recovery to a
healthy document. Mock executor coverage verifies both streamed and parallel segments
cannot bypass the shared seen-link policy. Headless results establish mechanism behavior;
accuracy gates exclusively use the user's Chrome.
