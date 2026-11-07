# Discourse settle: bounded requests and DOM certificates

The readiness deadline stall and incomplete topic reads are fixed. The local
fixture passes under one second. **The live Discourse target below two seconds
remains unmet** on this loaded host: Latest median/p90 was 7.485/9.699 s, and Hot
was 3.658/4.253 s. All ten following topic-list reads were complete and ready.

The 10-second stall had two independent sources. The renderer counted every XHR
until `loadend`, while the CDP tracker required all data requests to finish and
then 150 ms of network silence. Discourse's message-bus XHR returns HTTP 200
headers but leaves its response body open. Neither fence could certify it.

In the isolated baseline trace, the topic list already had 31 DOM rows at
5.021 s. The poll started at 5.038 s, received headers at 6.268 s, and never
completed during the trace. At 6.830 s the renderer had only that XHR pending,
no DOM change for 546 ms, and `ready=false`. It still reported
`requests:XMLHttpRequest` at the deadline. The program's readiness span consumed
10,001 ms. The timings include a busy shared host and cold resource loading;
they do not attribute all initial loading time to settle.

Bounding the poll exposed a second source of retries. The site's
`discourse-client-performance.js` scheduled telemetry callbacks during
accessibility capture. Their start and finish advanced the content certificate
although the DOM mutation count stayed at 8,374. That repeatedly invalidated
otherwise unchanged reads. The fix separates pending work from DOM generations:
callbacks gate readiness while pending, but only their actual DOM effects
invalidate content. It does not recognize Discourse URLs or disable its scripts.

Evidence: [network/readiness timeline](../bench/results/2026-11-07-discourse-settle/before-timeline.json)
and [telemetry callback stacks and generations](../bench/results/2026-11-07-discourse-settle/telemetry-signals.json).
Raw CDP events, profiles, CLI result JSON, and test logs are retained under
`.local/settle-evidence/` in the worktree. Source logs under the user's `ab-src`
directory were only read.

Navigation, DOMContentLoaded, and explicit actions open a 500 ms data-request
admission window. Admitted fetch/XHR requests block for at most 500 ms, whether
no response arrives or a response body stays open. Later background polling does
not extend the window. EventSource/WebSocket are background transports. Deferred
scripts, document/styles, actual DOM stability, loading indicators and framework
hydration retain independent fences. The Rust waiter wakes at the next request
expiry rather than imposing another 150 ms network poll. Action request counters
remain intact; requests are not aborted. A complete read certifies its observed
DOM generation, not all future content from background activity. Budget and
explicit-guard semantics are unchanged.

The local fixture's original result was **10.291775957 s**, with both navigation
and `read_lines` marked `ready=false`, `completeness.complete=false`, `reason=budget`.
The test failed its unchanged one-second limit. The background-transport fixture
also covers headers with an unfinished body, EventSource, WebSocket, continuous
short polling, and telemetry timers that do not change the DOM.

## Measurement method

`bench/settle_navigation.py` uses a private XDG tree and disposable headless stock
Chromium, checks that its port is not 19222, and stops it in `finally`. It records
five runs per case from the CLI JSON `wall_s`, using `navigate(url); done(...)`.
Hot measures `click('link Hot')` after a separate navigation to Latest. Each
Discourse navigation/click is immediately followed by `read_lines('table')`,
checking at least five topic headings, complete/ready observation metadata, and
no `partial` node state. Topic headings identify rows because unnamed structural
row nodes are omitted by `read_lines`. The local fixture additionally measures
navigation and its read in a single program under one second.

Median is the middle sample; p90 uses nearest rank (the maximum of five). Each
run uses real navigation, not a saved replay. Browser startup is excluded from
`wall_s`; browser caches retain the repository's existing policy. No daily
browser, model provider, external write, push, merge, or PR is involved.

```sh
uv run bench/settle_navigation.py final
```

## Validation and live results

| Command | Result |
| --- | --- |
| `cargo build --release` | PASS |
| `CARGO_BUILD_JOBS=8 cargo test --workspace --release` | 500 passed, 0 failed, 146 ignored |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS |
| `cargo fmt --all` and `cargo fmt --all -- --check` | PASS |
| `git diff --check` | PASS |
| `CARGO_BUILD_JOBS=8 cargo test --release --test conformance readiness_ -- --ignored --test-threads=1` | 4 passed, 0 failed |
| `CARGO_BUILD_JOBS=8 cargo test --release --test conformance i2_ -- --ignored --test-threads=1` | 13 passed, 0 failed |

The long-poll fixture passed at **0.963750802 s**, including navigation and
`read_lines`, with complete/ready evidence. The background-transport fixture
passed at **1.476166534 s**. Their fixed limits remain 1.0 s and 1.5 s; they are
not scaled with machine load. The continuous-DOM-activity test still produces
incomplete budget evidence. The 13 hydration cases include delayed redirects,
XHR rerenders, empty results/count headers, skeletons and framework hydration.
[Fixture measurements and metadata](../bench/results/2026-11-07-discourse-settle/conformance.json)
include the red and intermediate runs as well as the final green results.

Some loaded conformance runs exceeded the harness's five-second browser-stop
limit. Its profile/identity-checked fallback succeeded; this is separate from
the timed program result. No browser lifecycle code was changed.

| Case | Before median / p90 (s) | After median / p90 (s) | After success / ready |
| --- | ---: | ---: | ---: |
| Discourse Latest | 13.098 / 13.431 | 7.485 / 9.699 | 5/5 |
| GitHub tags | 3.172 / 6.472 | 3.480 / 4.963 | 5/5 |
| Wikipedia Aardvark | 5.129 / 5.770 | 3.190 / 5.472 | 5/5 |
| Hacker News | 1.016 / 1.663 | 0.919 / 1.453 | 5/5 |
| Discourse Hot click | 18.659 / 20.104 | 3.658 / 4.253 | 5/5 |

Every Discourse read returned 30 topic headings, with `ready=true`,
`completeness.complete=true`, and no partial node state. The raw observations
also identify the correct table: “All latest topics” or “All hot topics”. The
baseline Hot timings include four failed host-call deadlines; only one click
program succeeded. The baseline navigation programs otherwise succeeded while
Discourse readiness was budget-marked.

The three control-site baseline measurements ran immediately after the final
five-site measurements, using the frozen original binary and the same navigation
programs. Wikipedia and Hacker News improved in both median and p90. GitHub's
separate-batch median rose by 0.308 s while p90 fell by 1.509 s, so an additional
five-pair comparison alternated original/fixed binaries in one isolated session
and reversed ordering on alternate pairs. Its original/fixed median was
**5.842/3.901 s**, and p90 **8.168/7.397 s**; all ten programs were complete and
successful. This favors the fix but is not a claim of statistically proven
latency equivalence on a shared busy host. Both sets are retained in
[results.json](../bench/results/2026-11-07-discourse-settle/results.json).

```sh
uv run bench/settle_navigation.py final
SETTLE_BINARY=$PWD/.local/settle-evidence/webjit-before uv run bench/settle_navigation.py baseline-controls github wikipedia hackernews
uv run bench/results/2026-11-07-discourse-settle/github-paired.py
```

The final browser was stock Chromium 149.0.7827.114, headless on port 45641;
the control baseline used port 46081. Each run owned its private profile and XDG
directories. The final one-minute host load was 65.30 before and 59.59 after;
control-baseline load was 59.59 before and 62.47 after. The paired comparison
ran at 61.87–73.23. Compilation on other worktrees continued throughout these
measurements; these are not idle-host numbers. Raw JSON includes all five
samples, exact binary hashes, readiness, URLs, and read completeness.

The [final diagnostic timeline](../bench/results/2026-11-07-discourse-settle/after-timeline.json)
separates the remaining page startup from the eliminated poll deadline. In that
run DOMContentLoaded finished at 2.316 s of document time. A sample at 2.407 s
of trace time still had zero topic rows; the first sample with 31 DOM rows was
at 3.878 s. The message-bus poll began at 3.883 s,
received headers at 4.318 s, and remained open when readiness certified. The
renderer wait was 3.969 s rather than exhausting ten seconds. The following
read was complete; the navigation/read program completed in about 5.1 s. This
run cannot establish a sub-two-second usable topic list: its topics were not
yet rendered at two seconds. Browser cache policy, native frame fencing and
host-call budgets were preserved.

Remaining acceptance: demonstrate Latest/Hot below two seconds on representative
live runs. No site-load acceleration or cache-policy change is claimed here.
All owned browsers were stopped; no daily browser, push, merge or PR was used.
