# Cross-origin GET-submit settle — 2026-11-07

## Behavior and diagnosis

Merged `main` into `discourse-settle` first (fast-forward from `4536edf5` to
`e80196da`, including replay-gates and autofill). Removed main's duplicate
`ProgramResult.wall_s` initializer, which otherwise fails release compilation
with E0062. Updated one stale replay-unit-test assertion to the merged navigation/write split, retaining explicit coverage for legacy Navigate capabilities. No surface input semantics changed.

The blocking signal was **a pending CDP `Script` request belonging to the old
portal loader**. Wikipedia's suggestions use JSONP, not an XHR in this trace:
`en.wikipedia.org/w/api.php?...gpssearch=Aardvark...callback=callbackStack.queue[0]`.
Script resources deliberately have no data-request expiry. Chrome reported
neither `Network.loadingFinished` nor `Network.loadingFailed` for this outgoing
request, and the tracker keyed its lifetime only to request/frame identity.
The frame survives the cross-origin navigation, so that entry kept the network
fence false even after the article renderer certified readiness.

In the isolated pre-merge live trace, relative to program launch:

| Time (s) | Signal |
| ---: | --- |
| 1.842 | Form navigation starts |
| 1.894 | JSONP Script starts, portal loader `CD6B1E6C53B1BDCB16977953210F7C31` |
| 1.982 | Article commits, loader `5293DFCF11962DF2398BF26F362385B3`, same frame |
| 2.692 | Article frame stops loading |
| 3.493 | Renderer fence completes; network fence remains blocked |
| 11.831 | Post-submit settle exhausts its 10-second budget |

The original live trace used the retained pre-merge CLI (it predates the
`host_calls` JSON schema). The merged-main baseline's new autofill pre-submit
wait changes this race: **none of its five live runs reproduced the constant
10-second stall**. The two-port fixture reproduces it deterministically on that
merged baseline, including both a pending suggestion XHR and old-loader JSONP.
Do not attribute all live before/after improvement to this patch: host load fell
and the original reported measurements predated the new autofill behavior.

On `Page.frameNavigated`, settle now retires known outgoing-loader requests for
that frame. It preserves incoming Document/Script/Stylesheet requests, other
frames, unknown ownership, event-loss guards and all action-attribution counters.
Same-document navigation does not retire requests. No timeout was shortened and
budget exhaustion still means incomplete evidence.

## Hermetic regression

`readiness_cross_origin_submit_with_pending_suggestions_settles_under_one_second`
uses two independent `127.0.0.1:0` servers. The GET destination receives
`search=Aardvark&pending=true`; the latter records XHR state at submit. A separate
never-completing JSONP endpoint reproduces the actual Script fence, and the test
requires that request to have reached the server. Complete destination reads and
**fill's total settle_ms < 1000** are asserted, including pre-submit settle.

Conformance red/green: **10507.772 ms → 684.395 ms** for fill settle, with complete destination evidence after the fix. The baseline test fails its timing assertion; the fixed test passes.

Separately instrumented fixture results (JSON and timelines retained below):

| Build | Program wall_s | Fill settle_ms |
| --- | ---: | ---: |
| Merged baseline | 10.935082 | 10506.788 |
| Fixed | 1.280598 | 716.035 |

The program wall includes initial navigate, action validation and the final read;
the sub-second requirement is the fill/submit settle fence. In both traces the
old requests remain unfinished at CDP level; the fix retires their readiness
ownership rather than aborting or pretending to complete them.

## Live acceptance

All runs own isolated XDG directories and disposable headless stock Chromium.
No access to port 19222. Five Wikipedia runs execute the explicit Python program
via `webjit --json --session settle-accept do FILE --task ...`, with JIT recording
enabled. These are full executions, not `--reuse` replays. Every article URL,
first-paragraph answer, readiness flag and completeness flag passed.

The program is:

```python
navigate('https://www.wikipedia.org/')
fill('searchbox "Search Wikipedia"', 'Aardvark', submit=True)
p = find('#mw-content-text section[data-mw-section-id="0"] > p:not(.mw-empty-elt)', by='css')
done(read(p[0]))
```

p90 uses nearest rank (the maximum of five). Wall times come from result JSON,
not subprocess duration.

| Case | Median wall_s | p90 wall_s |
| --- | ---: | ---: |
| Wikipedia, merged baseline | 7.365493 | 11.003377 |
| Wikipedia, fixed | 4.667911 | 6.401558 |
| Discourse navigate, fixed | 3.360791 | 4.378130 |

Fixed Wikipedia per-host-call milliseconds, median / p90:

| Call | wall_ms | validation_ms | settle_ms |
| --- | ---: | ---: | ---: |
| navigate | 1163.461 / 1390.669 | 1.275 / 3.235 | 1043.167 / 1190.739 |
| fill | 1740.954 / 2651.390 | 0.430 / 0.474 | 1087.683 / 1600.102 |
| find | 9.949 / 14.547 | 0.001 / 0.001 | 0.000 / 0.000 |
| read | 839.860 / 1073.570 | 0.001 / 0.001 | 164.886 / 170.587 |
| done | 30.152 / 54.476 | 0.001 / 0.001 | 0.000 / 0.000 |

Fixed per-run program wall_s and call wall_ms / settle_ms:

| Run | wall_s | navigate | fill | find | read | done |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 4.667911 | 1390.669 / 1190.739 | 1886.751 / 1221.739 | 14.547 / 0.000 | 839.860 / 157.698 | 32.282 / 0.000 |
| 2 | 4.359908 | 1163.461 / 1043.167 | 1691.804 / 1087.683 | 12.359 / 0.000 | 732.591 / 164.886 | 20.336 / 0.000 |
| 3 | 4.222727 | 1146.107 / 1040.543 | 1566.584 / 966.329 | 9.949 / 0.000 | 740.686 / 164.489 | 30.152 / 0.000 |
| 4 | 5.009629 | 1154.326 / 1030.269 | 1740.954 / 1083.052 | 8.747 / 0.000 | 1003.824 / 169.228 | 21.658 / 0.000 |
| 5 | 6.401558 | 1197.651 / 1078.639 | 2651.390 / 1600.102 | 6.147 / 0.000 | 1073.570 / 170.587 | 54.476 / 0.000 |

Discourse's five subsequent `read_lines('table')` checks each returned **30 topic
headings**, complete and ready, without `partial`. Its earlier 7.485 s median is
now 3.361 s, but the original under-2-second target remains unmet on this host.
The host was quieter than the first task, not idle: one-minute load was
67.0→56.5 for the merged Wikipedia baseline, 45.9→40.5 for fixed Wikipedia and
39.7→42.9 for fixed Discourse. No claims about other live sites are made here.

## Commands and checks

From `/home/rathi/Documents/Git/webjit/.worktrees/discourse-settle`:

```sh
git merge --no-edit main
cargo build --release
RUST_TEST_THREADS=1 cargo test --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
cargo fmt --all --check
git diff --check

# Red/green conformance using the same compiled test harness.
WEBJIT_TEST_BINARY=$PWD/.local/submit-settle/webjit-before target/release/deps/conformance-ce728961f46cafb1 --ignored --exact readiness_cross_origin_submit_with_pending_suggestions_settles_under_one_second
WEBJIT_TEST_BINARY=$PWD/.local/submit-settle/webjit-after target/release/deps/conformance-ce728961f46cafb1 --ignored --exact readiness_cross_origin_submit_with_pending_suggestions_settles_under_one_second
WEBJIT_TEST_BINARY=$PWD/.local/submit-settle/webjit-after target/release/deps/conformance-ce728961f46cafb1 --ignored --test-threads=1 readiness_ replay_get_search_ replay_search_post_ autofill_ i2_
WEBJIT_TEST_BINARY=$PWD/.local/submit-settle/webjit-before target/release/deps/conformance-ce728961f46cafb1 --ignored --test-threads=1 autofill_

# Frozen pre-fix baseline and fixed binaries, both built from this worktree.
SETTLE_BINARY=$PWD/.local/submit-settle/webjit-before uv run bench/settle_submit.py baseline
SETTLE_BINARY=$PWD/.local/submit-settle/webjit-after uv run bench/settle_submit.py after
SETTLE_BINARY=$PWD/.local/submit-settle/webjit-after uv run bench/settle_navigation.py submit-followup discourse
SETTLE_BINARY=$PWD/.local/submit-settle/webjit-before uv run --with websockets bench/trace_submit.py fixture-before --fixture
SETTLE_BINARY=$PWD/.local/submit-settle/webjit-after uv run --with websockets bench/trace_submit.py fixture-after --fixture
SETTLE_BINARY=$PWD/.local/submit-settle/webjit-after uv run --with websockets bench/trace_submit.py after
```

- `cargo build --release`: passed.
- `RUST_TEST_THREADS=1 cargo test --workspace --release`: **527 passed, 0 failed, 191 ignored** across 55 test/doc-test suites. The loader-ownership, replay compatibility and screenshot-retention unit tests passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed.
- `cargo fmt --all`, `cargo fmt --all --check`, `git diff --check`: passed.
- New browser conformance: baseline red at 10507.772 ms; fixed green at 684.395 ms.
- Five Wikipedia programs and five Discourse navigation/read checks: all successful and complete.

The additional ignored browser run passed 22/24 cases (readiness, hydration, GET-search replay and POST classification included). Two autofill conformance cases fail identically on both the
saved merged baseline and fixed build: `autofill_datalist_and_focus_rewrite` and
`autofill_enter_rejects_escape_value_change`. Both encounter `press('Enter')` →
`target script failed: "Uncaught"`. The first workspace run also hit a screenshot-retention lock failure during parallel testing; the exact test passes in isolation, and the full serial workspace rerun passed. No screenshot behavior was changed. These inherited autofill failures are outside the
loader-fence change; they have not been hidden or weakened.

Evidence: [machine-readable summaries, timelines and profiles](../bench/results/2026-11-07-submit-settle/).
Summaries include every host-call timing, browser version, binary SHA-256 and
host load. Full raw traces/results and check logs remain under
`.local/submit-settle/`; Discourse raw results are under `.local/settle-evidence/`.
All owned browsers are stopped at the end of each measurement. Two conformance cleanup commands hit the harness timeout; their fallback cleanup succeeded.
