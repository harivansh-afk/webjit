# Readiness continuation acceptance — 2026-11-07

## Bounded data requests

Readiness no longer requires network silence. Navigation, DOMContentLoaded and
explicit actions open a 500 ms admission window for fetch/XHR work. Each admitted
data request blocks for at most 500 ms, including a response whose headers arrive
but whose body never finishes. Later background polls do not enter that cohort;
EventSource and WebSocket are background transports. Both the renderer hook and
CDP tracker enforce this rule. Requests are neither aborted nor fabricated as
completed, and their action-attribution counters remain intact.

Pending requests and scheduled callbacks gate readiness while they run, but
only DOM/scope/input changes advance the content generation and its 150 ms
stability clock. A completed telemetry callback with no DOM effect cannot
invalidate an accessibility capture. Deferred scripts, document/style
resources, imminent one-shot work, explicit loading indicators and framework
hydration retain their independent fences. Later DOM changes always invalidate
the observed generation, including changes from aged-out requests. A certificate
describes that stable rendered generation; it does not promise that background
data will never change the page. Deadline exhaustion still produces incomplete
budget evidence, and explicit guards still fail closed.

The local long-poll and background-transport fixtures in `cli/tests/conformance.rs`
exercise this distinction without contacting external sites. See
[the Discourse measurement report](DISCOURSE-SETTLE.md) for live timelines and
before/after timings.

## Cross-origin form submission

The network fence follows document ownership as well as request type. On
`Page.frameNavigated`, requests from the same frame's old, known loader are
retired from readiness. Chrome may abandon a JSONP suggestion script during a
GET form navigation without emitting `loadingFinished` or `loadingFailed`.
Keeping that old script would exhaust the settle budget after the destination
renderer already certified. Incoming document/scripts/styles, other frames,
unknown ownership and event-loss guards retain their fences. Same-document
navigation does not retire requests. Action/request/submission attribution
counters remain intact for replay gates.

The two-port GET-form conformance fixture leaves a suggestion XHR pending at
submit and starts an old-document JSONP request during navigation. It requires
complete destination evidence and less than one second of fill/submit settle.
See [the submit diagnosis and measurements](SUBMIT-SETTLE.md) for the timeline,
red/green regression and live results.

## Earlier continuation verification

Rebased `backfill` onto main `15d52e0a` (slices 1–7). This report supersedes
READINESS-LIVE.txt's pending-authorization status; that file retains the earlier
measurements and failure transcript context.

Budget exhaustion now returns available content with `ready=false` and
`completeness.complete=false, reason=budget`. Navigation, reads and `done()`
continue. Explicit `wait()`, conditional waits and `expect_text()` still fail on
unsettled content. Complete later reads can supersede diagnostic navigation
budget evidence; the existing absence/count evidence guards remain enforced.
Optional pre-navigation graph capture is capped at 250 ms so leaving a busy
page cannot consume a second readiness budget. `get text` also reports readiness
truthfully. Rebase integration removes references to the deleted foreground
command and restores doctor size fields from its bounded storage scan.

## Verification

- `cargo build --release`: PASS.
- `CARGO_BUILD_JOBS=8 cargo test --workspace --release`: 483 passed, 0 failed,
  144 ignored (live acceptance runs separately).
- `cargo clippy --workspace --all-targets -- -D warnings`: PASS.
- `cargo fmt --all --check` and `git diff --check`: PASS.
- Local HTTP smoke: blocked hydration returns its stale server content marked
  incomplete; continuous fetch/mutation activity returns observed content and
  reaches `done()` in 12.41 s, including navigation from the already-busy page.
  All three explicit guards fail with budget evidence. Owned browser stopped.
  Raw smoke/profile output: READINESS-CONTINUATION-LIVE.txt.
- Final serial conformance: **72/72 baseline passed; 22/24 audits passed**.
  The overall runner exits 1 for the two audit failures listed below. Exact
  cases are in READINESS-CONFORMANCE.json; failures are retained verbatim in
  READINESS-CONTINUATION-AUDIT.txt. One browser-stop command timed out during
  baseline cleanup; its fallback cleanup succeeded and the case passed.

Remaining audit cases (both labeled owner slice 7 in the test source):

- `audit_cases::audit_t7_inaccessible_cross_origin_frame`: the scoped read
  reports “Restricted records” as complete despite inaccessible frame content;
  the requested tail is absent, producing an assertion error instead of scoped
  incomplete evidence. This is an unresolved completeness defect.
- `audit_cases::audit_t8_worker_updates`: returns `WORKER-FRESH-71` successfully
  with incomplete/budget evidence. The audit requires complete ready evidence
  for successful output and rejects this permitted continuation. The worker
  readiness fence remains unresolved; this audit was not weakened.

No slice-1 audit failures remain.

Conformance command:

```sh
uv run tests/conformance.py --binary target/release/deps/conformance-d68cb0e9a52685f8 --threads 1 --artifacts .local/continuation/conformance-final
```

## Requested Sonnet rerun

```sh
uv run --script bench/reliability.py run --tasks wiki-search,mdn-methods,github-tag --arms webjit --repeats 2 --model sonnet --parallel 1 --label slice7-continuation
```

| Task | Repeat 1 wall / turns | Repeat 2 wall / turns | Median wall / turns |
|---|---:|---:|---:|
| wiki-search | 22.656 s / 4 | 22.079 s / 4 | 22.368 s / 4 |
| mdn-methods | 14.122 s / 2 | 14.571 s / 2 | 14.347 s / 2 |
| github-tag | 9.754 s / 3 | 10.409 s / 3 | 10.082 s / 3 |

All six passed; all task wall medians are below 30 seconds. Wikipedia misses
the ≤3-turn target. Overall median is 14.347 s / 3 turns. The strict benchmark
gate fails on three Wikipedia deopts: each repeat's document-wide `read_re`
encounters inaccessible frame content; repeat 2 also selects a nonexistent
second paragraph. These are not readiness-budget exceptions. MDN and GitHub
have zero deopts. Raw transcripts, runner snapshot and frozen-binary hash are
in `bench/results/2026-11-07-slice7-continuation/` and the adjacent JSONL.
The `sonnet` alias resolved to `claude-sonnet-5-5`.

## Direct page profiles

Fresh isolated data directory, owned headless Chrome, `webjit --profile look
<URL>`. Conformance was running concurrently; no idle-host claim is made.

| Page | Renderer readiness | Total |
|---|---:|---:|
| Wikipedia `/wiki/Main_Page` | 493.7 ms | 834.6 ms |
| MDN `/en-US/docs/Web/JavaScript` | 1714.6 ms | 2029.0 ms |
| example.com | 186.8 ms | 365.5 ms |

Wikipedia meets the 500 ms readiness target. MDN's 400 ms target remains unmet;
the earlier network trace found real `/api/v1/whoami` and `/pong/get` fetches,
which remain readiness dependencies. The permanent animation fence and detached
MDN runner frame request fixes are retained. The profiling browser was stopped.

The original backfill live transcript and six-site cold/warm brief comparison
remain in READINESS-BACKFILL-LIVE.txt and BACKFILL-LIVE.txt.
