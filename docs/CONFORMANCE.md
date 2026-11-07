> Named-function wiring recheck (2026-11-07): final full serial run 67/70 baseline
> and 24/24 audit; all three deadline failures passed serial focused rechecks.
> Latest per-case results are 94/94 with no regressions against the snapshot below.
> The full-run timing failures remain recorded. See [WIRING](WIRING.md) for commands,
> benchmark failures and [exact case evidence](../bench/results/2026-11-07-wiring-conformance.json).

# Release acceptance (slice 8)

Run from the checkout root with Rust, `uv`, and a locally installed stock Chromium:

```sh
WEBJIT_CHROMIUM=/absolute/path/to/chromium uv run --no-project python tests/conformance.py
```

`WEBJIT_CHROMIUM` also accepts an executable name on PATH. The harness checks it
with a bounded `--version` call before startup. Missing/non-executable overrides
fail with a next step; they never trigger a browser download. No Xvfb, display,
provider key, user atlas, or public site is needed. macOS can use the executable
inside its Chromium/Chrome application bundle. Actual macOS acceptance remains
separate from the Linux run recorded below.

The runner builds the release CLI and resolves Cargo's test executable once. It
runs **both** the baseline and strict `audit_cases::` group, serially by default,
and writes their exact PASS/FAIL/NOT_RUN lists to `.local/acceptance/summary.json`.
It exits nonzero if either group fails or a case never completes. Audit failures
are not expected-success exceptions and are not excluded from CI. `--threads 4`
opts into parallel execution; `--binary PATH` uses an already built test binary.
The direct equivalent, without separate group reports, is:

```sh
cargo build --release
cargo test --release --test conformance -- --ignored --test-threads=1
```

The long-poll readiness regressions can also run alone:

```sh
cargo test --release --test conformance readiness_ -- --ignored --test-threads=1
```

`readiness_long_poll_and_interval_settle_under_one_second` requires navigation
and a complete five-item read in less than one second while an XHR receives no
response and a harmless interval remains alive. The background-transports case
also keeps response bodies open after headers, opens EventSource/WebSocket
connections, and polls a local JSON endpoint every 40 ms. The fixture server
retains these sockets without blocking other requests and closes them on teardown.
Neither case needs public network access. The existing continuous-DOM-activity
case must still report incomplete budget evidence.

The audit counted 61 cases. This branch already had 69 before slice 8 (eight
execution-error regressions were added after the audit). Slice 8 preserves them,
adds one browser cleanup acceptance case and the strict T7–T11 audit group. Two
hermetic harness tests run in the default workspace suite.

Every case creates a unique private browser profile and data/state/runtime root
under `.local/conformance/`, binds only ephemeral loopback fixture ports, and
starts stock Chromium headlessly. The daily browser on port 19222 is off limits.
The subprocess environment is cleared before setting the private HOME/XDG roots,
PATH and explicit browser: inherited CDP/session/profile/proxy/provider settings
cannot redirect a run to the user's browser or atlas. CLI children use file-backed
stdout/stderr, a bounded wait, kill and reap on timeout, and preserve the exit code
and Unix signal in `command-*.status.json`. A failed child fails its case with the
status and artifact path. Exit 1 with structured `success: false` is a program
rejection used by negative cases, and its JSON remains available to assertions.
Cleanup gives the stop CLI five seconds, then uses an independent profile/identity-checked
process fallback if `webjit browser stop` fails, and never panics during unwinding.
`harness_cleanup_survives_failed_and_killed_cli` deliberately breaks the child
with exit 7 and SIGKILL, unwinds the case, verifies browser termination, then starts
a sibling browser. Normal fixture servers are joined even on failure.

The audit fixtures live in `cli/tests/fixtures/conformance/audit/`; the assertions
are in `cli/tests/support/audit_cases.rs`. Ignore reasons identify the owning
slice. They cover deep/cross-origin frames, nested shadow roots, recycled rows,
late attach, workers, CDP stream teardown during a pending read, navigation races, unrelated timers, localized
and alternative counts, empty cursor pages, local versus site scope, contradicted
and recombined claims, transformed table answers, JS/aliased JS replay, stale and
nested capabilities, intercepted popups, committed dispatch timeouts and cancelled
children. Exact recovered content must have ready, complete evidence; otherwise
scope cases require explicit incomplete evidence with a reason and continuation.
Grounding is a **lexical evidence check**, not semantic truth verification. The
contradiction and relationship cases expose that gap; passing token overlap must
never be described as proof that an answer is true.

CI's `offline-conformance` job runs on Ubuntu 24.04, installs stock Chromium via
apt from the native-package xtradeb archive (Ubuntu's chromium-browser package
bootstraps Snap), pins Chromium to `156.0.8078.73-1xtradeb1.2404.1`, and records the installed
version in artifacts. It runs both groups and uploads `.local/acceptance/` plus
per-case `.local/conformance/` artifacts on failure. If the archive retires that version, update the explicit workflow pin after
reviewing the replacement; installation fails instead of silently changing it.
Public-network/native-patched acceptance is opt-in and is not this CI job.
Validate all workflows with `actionlint` (or `nix shell nixpkgs#actionlint --command actionlint`).

| Class | Examples | How to run |
| --- | --- | --- |
| Hermetic local corpus/unit | workspace defaults, saved compiler/lift fixtures, harness child-status checks | `cargo test --workspace --release` |
| Disposable local browser | conformance (includes typed SDK fixture), write replay | runner above; `cargo test --release --test write_replay -- --ignored --test-threads=1` |
| Explicit disposable CDP | actionability, speed, screenshots, hook_safety, MCP, crate browser tests | one target per fresh browser, recipe below |
| Public network | python_reads, JIT solid_browser, sources live tests | opt-in, site state can change; not offline acceptance |
| User atlas | `installed_monty_preludes` | opt-in local acceptance, currently expects at least 12 personal atlases; owner slice 4 must replace that assumption |

For an individual local CDP target (never `cargo test --workspace -- --ignored`):

```sh
cargo build --release
mkdir -p .local
case_root=$(mktemp -d "$PWD/.local/disposable-cdp.XXXXXXXX")
export XDG_DATA_HOME="$case_root/data" XDG_STATE_HOME="$case_root/state" XDG_RUNTIME_DIR="$case_root/run"
mkdir -p "$XDG_DATA_HOME" "$XDG_STATE_HOME" "$XDG_RUNTIME_DIR"
unset WEBJIT_CDP WEBJIT_SESSION WEBJIT_PROFILE_JSON HTTP_PROXY HTTPS_PROXY ALL_PROXY
export WEBJIT_CHROMIUM=/absolute/path/to/chromium
trap 'unset WEBJIT_CDP; target/release/webjit browser stop' EXIT INT TERM
target/release/webjit --json browser start --headless
# Read the owned port from the private state, never attach to the daily browser.
export WEBJIT_CDP=$(uv run --no-project python -c 'import json,os; print("http://127.0.0.1:"+str(json.load(open(os.environ["XDG_STATE_HOME"]+"/webjit/browser.json"))["port"]))')
cargo test --release --test actionability -- --ignored --test-threads=1
unset WEBJIT_CDP
target/release/webjit browser stop
trap - EXIT INT TERM
```

Use a fresh root/browser for the next target. `browser stop` only stops the owned
browser. Keep the root if diagnosis is needed. The loaded-run script uses the same
two-group reporter, writes logs under `.local/determinism/`, and reaps CPU workers.

## Slice 8 verification (2026-11-07)

Product base: `5fdbe8fa`; stock Chromium **149.0.7827.114**, aarch64 Linux.
**Release acceptance remains red.** Latest per-case evidence is **67/70 baseline**
and **13/24 audit**. The audit list incorporates the final cursor recovery recheck
below; the full audit group log retains its original 12-pass/12-fail result.
All 94 browser cases completed, with no aborted or unreported cases.

The requested green workspace finish is **not reliably met**: one complete run
passed 336 executions (127 ignored), but repeated runs, including serialized
execution, failed the existing T1 assertion at `crates/cdp/src/lib.rs:1031`.
The final `--no-fail-fast` run completed **335 passed, 1 failed, 127 ignored**,
with T1 the only failing target. Its fix belongs to slice 4; no product files
were changed by slice 8.

| Exact command (from this worktree) | Result |
| --- | --- |
| `cargo build --release` | PASS |
| `cargo test --workspace --release` | FAIL T1 on repeated runs; one earlier complete run 336 passed, 0 failed, 127 ignored |
| `RUST_TEST_THREADS=1 cargo test --workspace --release` | FAIL T1 |
| `cargo test --workspace --release --no-fail-fast` | 335 passed, 1 failed (T1), 127 ignored |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS |
| `cargo fmt --all -- --check` | PASS |
| `nix shell nixpkgs#actionlint --command actionlint` | PASS, all workflows |
| `uv run --no-project python -m unittest discover -s tests -p 'test_*.py'` | 3 passed |
| `WEBJIT_CHROMIUM=/run/current-system/sw/bin/chromium cargo test --release --test write_replay -- --ignored --test-threads=1` | 1 passed |
| `WEBJIT_CHROMIUM=/run/current-system/sw/bin/chromium cargo test --release --test conformance audit_cases:: -- --ignored --test-threads=1` | Full serial audit group: 12 passed, 12 failed |
| `WEBJIT_CHROMIUM=/run/current-system/sw/bin/chromium cargo test --release --test conformance audit_t9_cursor_continuation_recovers_tail -- --ignored --test-threads=1` | Final cursor recheck: 1 passed; program removes the rendered bullet before returning the exact row value |

The complete two-group serial run used:

```sh
WEBJIT_CHROMIUM=/run/current-system/sw/bin/chromium uv run --no-project python tests/conformance.py --binary target/release/deps/conformance-985ecf0d0be9d606 --threads 1 --artifacts .local/release-acceptance
```

Its baseline finished 67 passed / 3 failed in 718.99 s. All three failures involved
the 100,000-element fixture: full-snapshot reload hit a 15-second CDP evaluation
deadline, tail navigation exhausted its host-call budget, and the count case
reported `budget` before reaching its required `partial_tree` evidence. These
assertions remain strict. They need observation/runtime work from slices 1/7.

Both JS regressions reached a grounded saved capability, executed two explicit
POSTs, then observed a third POST from `look --task`; direct and aliased calls
both fail the required no-auto-replay assertion. Stale/nested JS, scope/count,
contradicted/recombined facts and derived table grounding remain red in the exact
list below. Single dispatch after server commit, cancellation cleanup, intercepted
popup handling, frames, nested shadows, recycled rows and readiness cases passed.

The two hermetic harness tests passed in the workspace run. Browser acceptance
also passed exit-7/SIGKILL cleanup and subsequent sibling startup. Profile-checked
fallback cleanup was exercised when the stop CLI exceeded its five-second budget;
the final process scan found **zero** remaining processes using this worktree's
conformance roots. Raw logs, status/signal JSON and case programs remain under
`.local/conformance/` and `.local/release-acceptance/`; `verified-summary.json`
records the source log and focused recheck behind the latest per-case list.

The Ubuntu workflow is configured and actionlint-validated; actual execution of
that job and macOS browser acceptance remain unverified here.

<details>
<summary>Exact latest per-case results (94 browser cases)</summary>

```text
baseline
PASS exec_errors_continuous_activity_has_absolute_ceiling
PASS exec_errors_cookie_bootstrap_redirect_is_not_cached
PASS exec_errors_new_tab_link_follows_in_managed_tab
PASS exec_errors_next_page_requires_observed_end
PASS exec_errors_oversized_atlas_never_blocks_actions
PASS exec_errors_partial_brief_cannot_prove_date_range
PASS exec_errors_tabs_custom_buttons_and_js_navigation
PASS exec_errors_truncated_fetch_cannot_prove_date_range
PASS hardspeed_decorative_placeholder_is_ready
PASS harness_cleanup_survives_failed_and_killed_cli
PASS i1_budgeted_snapshot_has_continuation
PASS i1_duplicate_link_names_can_be_disambiguated
FAIL i1_full_snapshot_declares_partial_tree
PASS i1_get_text_declares_complete_content
FAIL i1_huge_dom_tail_can_be_found
PASS i1_justice_brief_declares_missing_tail
PASS i1_justice_forms_tail_is_read_in_full
PASS i1_load_more_can_read_every_record
PASS i1_main_fallback_keeps_content
PASS i1_numbered_pages_preserve_all_records
PASS i1_open_shadow_dom_is_readable
PASS i1_page_json_api_matches_read_evidence
PASS i1_program_brief_declares_completeness
PASS i1_read_all_every_table_row
PASS i1_read_all_has_no_500_item_cap
PASS i1_read_article_beyond_brief
PASS i1_read_every_table_row
PASS i1_read_lines_every_table_row
PASS i1_same_origin_iframe_is_readable
PASS i1_scroll_can_read_every_record
PASS i1_visible_text_excludes_aria_hidden
PASS i2_bestbuy_count_cannot_hide_unrendered_products
PASS i2_checkbox_rerender_has_real_content
PASS i2_count_header_is_not_ready
PASS i2_delayed_redirect_reads_destination
PASS i2_disabled_then_enabled_submit
PASS i2_existing_list_guard_waits_for_hydration
PASS i2_expect_waits_for_real_items
PASS i2_form_validation_errors_are_observable
PASS i2_hydration_replacement_is_observed
PASS i2_modal_content_present_after_click
PASS i2_read_excludes_skeleton_and_spinner
PASS i2_redirect_url_guard_waits
PASS i2_select_xhr_rerender_has_real_content
PASS i3_bestbuy_zero_count_needs_complete_evidence
PASS i3_complete_empty_page_can_prove_absence
PASS i3_load_more_count_needs_remaining_records
PASS i3_numbered_count_needs_remaining_pages
PASS i3_partial_tree_cannot_pass_absent_guard
PASS i3_partial_tree_cannot_prove_absence
FAIL i3_partial_tree_cannot_prove_count
PASS i3_unrendered_list_cannot_prove_absence
PASS i3_unrendered_list_cannot_prove_zero_count
PASS i4_answer_without_reads_is_unverified
PASS i4_grounded_answer_is_not_flagged
PASS i4_hidden_text_does_not_ground_answer
PASS i4_justice_hallucinated_tail_is_unverified
PASS i4_unrelated_proof_does_not_ground_answer
PASS i4_unsupported_answer_lists_unverified_tokens
PASS i5_cookie_overlay_cannot_report_success
PASS i5_disabled_click_is_no_effect
PASS i5_dismissed_cookie_overlay_allows_action
PASS i5_prevent_default_click_is_no_effect
PASS i5_reverted_fill_is_no_effect
PASS i5_reverted_select_is_no_effect
PASS lenient_dom_reads_controls_and_session_refs
PASS typed_cells_and_native_aria_div_tables
PASS typed_control_brief_state_and_effect_evidence
PASS typed_platform_functions_on_first_look
PASS typed_pure_helpers_use_live_cells

audit_regressions
FAIL audit_cases::audit_t10_contradicted_lowercase_claim
FAIL audit_cases::audit_t10_recombined_table_relationship
FAIL audit_cases::audit_t10_transformed_table_answer
FAIL audit_cases::audit_t11_aliased_js_auto_replay
PASS audit_cases::audit_t11_cancelled_child_after_commit_cleans_up_once
PASS audit_cases::audit_t11_dispatch_timeout_after_commit_is_not_retried
PASS audit_cases::audit_t11_intercepted_popup_cannot_manufacture_success
FAIL audit_cases::audit_t11_js_auto_replay
FAIL audit_cases::audit_t11_nested_js_reuse_requires_contract_before_dispatch
FAIL audit_cases::audit_t11_stale_js_capability_dispatches_zero_writes
PASS audit_cases::audit_t7_deep_nested_frames
PASS audit_cases::audit_t7_inaccessible_cross_origin_frame
PASS audit_cases::audit_t7_nested_shadow_roots
PASS audit_cases::audit_t7_virtualized_recycled_rows
PASS audit_cases::audit_t8_event_stream_loss_never_certifies_shell
PASS audit_cases::audit_t8_late_attachment_preexisting_callback
PASS audit_cases::audit_t8_navigation_during_observation
PASS audit_cases::audit_t8_perpetual_unrelated_timers_allow_ready_content
PASS audit_cases::audit_t8_worker_updates
FAIL audit_cases::audit_t9_alternative_count_wording
PASS audit_cases::audit_t9_cursor_continuation_recovers_tail
FAIL audit_cases::audit_t9_empty_cursor_page_cannot_prove_absence
FAIL audit_cases::audit_t9_localized_count
FAIL audit_cases::audit_t9_scoped_read_cannot_prove_site_count

```

</details>

## Unit cases requested from owning slices

Slice 8 owns integration/harness coverage only. Product unit cases must land with
their owners; this slice does not edit those files:

| Owner | Requested cases |
| --- | --- |
| 1: runtime | Runtime JS/aliases/unknown effects and nested reuse fail closed before replay dispatch; committed writes never retry; scoped count/absence and derived table evidence; lexical contradiction limits. |
| 2: core/registry | Old unclassified proof versions cannot auto-replay; unique temporary roots instead of PID-only roots; concurrent counts, corrupt/bounded IO and confined site keys. |
| 3: compiler | Saved malformed endpoint/scalar-record fixtures fail without mutation; import/retry/active-run retention and artifact byte limits stay hermetic. |
| 4: CDP/transport | T1 captures one stable latency budget and deterministic completion; stream/connection loss cannot publish success; no write retries; replace the 12-user-atlas assumption with shipped SDK fixtures. |
| 5: lifecycle | Cancellation during launch/lock acquisition/stop leaves no process or waiter; failed prefetch cannot publish readiness; offline first-run discovery/install errors. |
| 6: graph/sources | Corrupt/future catalogs and snapshot scope reject safely; bounded locks/GC and one-read-per-retrieval weight loading use isolated roots. |
| 7: observation/CLI | Malformed/cyclic/deep AX trees and inaccessible frames report incomplete scope; worker/late-attach/navigation stamps never certify stale evidence; popup/action dispatch phase and typed look/hook output. |

## Historical reports (precede slice 8)

The reports below describe their recorded revisions, not the current acceptance result.

# Offline browser conformance

## Execution error regressions (2026-11-07)

`look` and each Python host call have an absolute 15-second wall. A program has
an absolute 60-second wall, including setup and result handling. Load can extend
a smaller budget within those ceilings; renderer work cannot extend its own
wait. Exhaustion returns incomplete evidence with a budget reason. An interrupted
write is never retried automatically.

Ordinary HTTP links with `target="_blank"` follow in the program's managed tab,
using one real click and preserving its handlers. Cancelled clicks still fail
without a navigation or DOM effect.

Optional SDK metadata failures leave browser actions available. Metadata reads
are bounded at 8 MiB. The inline compiler limits both individual contracts and
the host's serialized metadata; detached ingest rebuilds oversized legacy history
from fresh recordings. Truncated fetches carry completeness metadata, and text
excerpts identify omitted content before the excerpt. `done` requires complete
evidence for absence, counts, ranges and exhaustive pagination claims.

Managed tabs disable the HTTP cache in both owned and attached/headed Chrome.
The Weather Network reproduced a cookie-bootstrap loop between a bare URL and
`?_guid_iss_=1`: a cached initial 302 was reused after Set-Cookie. Its default
Accept-Language was already present; overriding it did not resolve the loop.
Disabling cache made the direct Calgary navigation return without a redirect
error in a fresh headed profile. No site cookies or user-agent are fabricated.

Eight added offline browser cases cover continuous fetch/mutation/animation,
role tabs and custom buttons with duration-only waits, preventDefault followed
by JavaScript navigation, new-tab news links and cancelled clicks, oversized atlas action recovery, truncated date ranges,
partial brief ranges, unnumbered Next Page coverage and cached cookie redirects.
Compiler tests cover byte caps and detached rebuilds. Unit tests cover output
markers and adaptive deadline ceilings.

Run one loaded iteration with `bench/conformance_under_load.sh 1`; the default
remains five iterations.

## Execution-error verification

| Exact command | Result |
| --- | --- |
| `cargo build --release` | PASS |
| `cargo test --workspace --release` | 334 passed, 0 failed, 102 ignored |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS; isolated target in `.local/clippy-target` |
| `cargo fmt --all` and `cargo fmt --all -- --check` | PASS |
| `cargo test --release --test conformance -- --ignored --test-threads=1` | 69 passed, 0 failed; 326.58 s |
| `bench/conformance_under_load.sh 1` | 69 passed, 0 failed; 84.95 s; eight test threads and 20 CPU workers |

## Judged cold execution-error rerun

The nine requested tasks ran with `--suite omw-easy --arms webjit-real --phase cold
--parallel 1 --label exec-errors-v1` and Xvfb from the supplied Nix store path.
The strict judge reports **6/9 PASS**, up from **0/9** for these tasks in the
83-task `2026-11-06-omw-real-v2` run. There were **zero harness errors and zero task
timeouts**. Budget exhaustion still returns incomplete tool evidence on busy pages.

| Task prefix | Before | After | Before wall (s) | After wall (s) |
| --- | --- | --- | ---: | ---: |
| `271b36ef` | FAIL | FAIL | 238.0 | 121.2 |
| `246d654f` | FAIL | FAIL | 190.8 | 170.1 |
| `73d08420` | FAIL | PASS | 86.2 | 155.0 |
| `29b7372d` | FAIL | PASS | 33.0 | 98.9 |
| `82eb3bfe` | FAIL | PASS | 68.7 | 90.0 |
| `9c97bab9` | FAIL | PASS | 68.2 | 164.2 |
| `e3ab665e` | FAIL | FAIL | 53.3 | 65.9 |
| `783ce6a3` | FAIL | PASS | 120.5 | 280.1 |
| `2207bb4f` | FAIL | PASS | 65.7 | 85.6 |

The remaining judged failures are explicit limits of this run: Best Buy's requested
filters were not established reliably; Alpine Ridge's five-star filter had no
verified active state after scripting; availability used a hard-coded current date
without observing a clock. The availability failure is no longer a claim based on
a truncated March range. No CAPTCHA or impossible-task exclusion changed the score.

The primary Mayo run passed and observed all 24 results, but recovered from two
filesystem ENOSPC tool errors. Its original transcript and 280.1-second wall time
are retained. The separate cold recovery run (`exec-errors-v1-mayo-recovery`) also **passed**,
in **164.3 s**, with no ENOSPC errors and no task timeout. Its release SHA-256
matches the primary run, and it used a fresh profile. The primary score and wall
time above retain the original attempt rather than silently replacing it.

The [machine-readable comparison](../bench/results/2026-11-07-exec-errors-v1/summary.json)
records the binary hash, per-task verdicts, timing and failure reasons. Full raw
transcripts and judgments remain locally in that results directory.

## Historical determinism audit (2026-11-06)

The readiness deadline limits resource use; elapsed time never establishes readiness.
Budgets scale by the larger of host load per available CPU and a decaying high-water
mark of immediate CDP round-trip latency (1–64 times the base budget). Renderer
DOM size (1-4 times), already observed work (up to three base budgets), and
subsequent long-task duration/mutation activity (up to four times) add bounded
credits before or during the readiness wait. Busy scans are measured as renderer
work; successful certificates avoid scanning the whole DOM again at every stamp. A permanently busy page still terminates with incomplete evidence.

| Location | Previous mechanism | Current mechanism |
| --- | --- | --- |
| `crates/settle/src/lib.rs`, `readiness.js` | 50 ms without mutations; fetch/XHR only; fixed 5 s cap | Scheduled timers, frames, idle callbacks and MessageChannel work must finish; document load, framework/busy markers and an idle checkpoint certify a mutation generation; scaled deadline with measured activity credits |
| `crates/settle/src/lib.rs` network fence | Blocking requests older than 2 s silently ignored; 50 ms quiet timer | Request completion/failure events; age never makes a blocking request complete; bounded exhaustion returns false |
| `crates/settle/src/navigation.rs` | 2 s navigation cap; DCL plus 300 ms quiet could substitute for load | Scaled navigation budget and actual main-frame load/same-document events, followed by native stability and renderer readiness |
| `cli/src/surface.rs` tree/read | Cache fresh for 500 ms; readiness checked after ordinary lift | Document/mutation certificates validate cache entries and bracket complete/subtree materialization; changed reads retry within budget, then return incomplete |
| `cli/src/surface.rs` scroll | Wheel enqueue reply followed by quiet/read could precede compositor scroll | CDP synthesized-scroll completion acknowledges the applied gesture before settle/effect/read |
| `cli/src/surface.rs` hit testing | 1 s total; frame or 50 ms timer; 60 ms after miss | Scaled budget; actual stable frames, re-scroll and retry on missing/intercepted hits; repeated stable covering node is a deterministic obstruction; exhaustion reports incomplete actionability |
| `crates/program/src/executor.rs` | 50 ms readiness/pending-target sleeps; 250 ms expect polling; fixed 10 s guard budget | Surface readiness owns its budget; pending targets/guards await page activity, with scaled guard budgets; no repeated writes after uncertain dispatch |
| `crates/program/src/python.rs` | 50 ms read/wait polling; independent read retry budget; fixed 60 s program cap | Browser owns consistent-read retries; custom surfaces may retry transient changes after activity, never exhausted budgets; scaled wait/program budgets |
| `crates/cdp/src/lib.rs` | Fixed 3/30 s HTTP/CDP timeouts; 10 ms recording-body polling | Load/latency-scaled deadlines; response/closure signals; body completion notification; timed-out bodies remain truncated |
| `cli/src/browser.rs` | Fixed-count 100 ms startup/shutdown polling and 1 s HTTP timeout | Scaled deadlines, launch/progress-dependent backoff and scaled HTTP timeout; only a successful CDP response establishes startup readiness |
| `cli/tests/conformance.rs` | Fixed 18 s command deadline, 5 ms child polling, 2 ms HTTP accept polling | Baseline subprocess measurement plus live load scaling; child completion channel and blocking accept with explicit shutdown wakeup; scaled socket budgets |

The existing 61 tests now include a hydration case with no loading marker, chained
timer/idle/frame/MessageChannel work, simulated React/Next/Vue/Nuxt pending markers,
and permanently blocked hydration that must report `ready=false` and incomplete
`pending_render` evidence. The overlay case also covers a scroll-induced temporary
cover and verifies exactly one dispatched click. These fixtures test the supported
signals, not particular installed framework versions. The native frame pump keeps
headless/background renderer scheduling alive across navigations; application
frames remain pending work, and no timer can impersonate a completed frame.

Instrumentation is installed before scripts in future documents. Late attachment
cannot discover arbitrary callbacks that were scheduled before instrumentation;
unmarked work outside the tracked APIs, private framework internals, cross-origin
frames and future external events have no universal browser hydration oracle.
Continuous scheduled work conservatively exhausts the budget rather than certifying
SSR content. A complete read certifies one unchanged observed generation, not all
future page state. CDP or renderer failure remains an error, never complete evidence.

Reproduce five consecutive loaded runs, each with eight conformance threads and one
busy loop on every available CPU:

```sh
bench/conformance_under_load.sh
```

The script resolves Cargo's emitted test executable before starting CPU workers,
then runs that exact binary with `--ignored --test-threads=8` on every iteration.
This avoids Git-version build-script relinking between iterations. It preserves logs in `.local/determinism/load-{1..5}.log`,
stops its own CPU workers on exit, and leaves each test's isolated browser cleanup
to the harness. It never attaches to port 19222.

## Verification on determinism (2026-11-07)

| Exact command | Result |
| --- | --- |
| `cargo build --release` | PASS |
| `cargo test --workspace --release` | 312 passed, 0 failed, 90 ignored |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS |
| `cargo fmt --all` and `cargo fmt --all -- --check` | PASS |
| `bench/conformance_under_load.sh` | **5/5 green**, each 61 passed, 0 failed; eight threads, 20 CPU workers |
| `cargo test --release --test conformance -- --ignored --test-threads=1` | **61/61**, 448.27 s, concurrent load retained |
| `uv run bench/measure.py run --tasks dropdown,checkboxes,books-price,dynamic-loading,form-multi,wiki-table --arms webjit --label determinism-v1` | **5/6 cold, 6/6 warm**, zero execution errors |

The five loaded suite times were 90.57, 105.13, 111.78, 107.15 and 104.28 seconds.
They exclude compilation. Initial host load averages ranged from 29.35 to 77.50;
a workspace release build and other concurrent work contributed additional load.
The script reaped its 20 workers. See the [summary and raw conformance logs](../bench/results/2026-11-07-determinism-conformance/summary.json).

The strict smoke finish line remains **unmet for wiki-table cold**. The live General
comparison table has no release-year column; the host returned Python's purpose
and explicitly stopped without following Python's article for the year. The
expected `1991` token was missing. All other tasks passed both phases, including
dynamic loading. See [all smoke results](../bench/results/2026-11-07-determinism-v1.jsonl)
and their linked raw transcripts. The benchmark goal and expected tokens retain
the requested contract; clarifying which linked source may supply the year is a
benchmark decision. Raw transcripts also contain three recovered tool deopts:
Wikipedia's first cold navigation exhausted its readiness budget and failed closed;
two checkbox calls hit the existing identical-write guard. Zero execution errors
means the harness/model runs completed, not that every tool attempt succeeded.

## Historical red baseline

Baseline on branch `conformance`, product revision `c8b7d32`, 2026-11-06: **1 PASS, 54 FAIL**, all 55 cases completed in **68.34 s** with four test threads on stock Chromium 149.0.7827.114. FAIL is intentional: these are executable requirements for the later implementation job. Missing metadata alone fails a case even when the answer is correct; the table distinguishes those cases from content/action failures. Product code is unchanged.

```sh
cargo build --release
cargo test --release --test conformance -- --ignored --test-threads=4
cargo test --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

The conformance command exits 101 with the expected red baseline. The default workspace command exits 0: **168 passed, 0 failed, 70 ignored** (55 are the new conformance cases). Clippy with `-D warnings`, release build, and formatting pass. The measured suite time excludes compilation.

The [test file](../cli/tests/conformance.rs) starts with the proposed JSON/brief contract for completeness, readiness, unverified factual tokens, and action outcomes. Every test checks an exact answer as well as the metadata required by its invariant. Negative cases expect an empty answer and a failed program. A premature absence/zero guard may instead wait for complete rendering and reject the false assertion using complete, ready evidence. This prevents readiness and absence requirements from contradicting one another. A grounded answer may omit `unverified_tokens` or return an empty list.

[manifest.json](../cli/tests/fixtures/conformance/manifest.json) contains exact answers and metadata expectations. Each test links to its Python program beside the HTML/JS fixture. Programs use current host functions, without sleeps or JavaScript extraction. The 500-row table checks every row in order through read, read_all, and read_lines; the 750-item list catches the 500-item cap. Pagination programs visit every page/batch. The 100,000-element archive uses find(css) to recover a small tail subtree; a separate test checks that --full cannot silently claim a complete huge-page tree. JSON API response rows are compared directly with page reads and its loopback request is verified, ready for later compiled-function tests.

Each case owns a headless stock `chromium` launched by the release binary. XDG data/state/runtime directories are isolated under `.local/conformance/run-<pid>/<test>/`; inherited WEBJIT_CDP is removed, browser discovery cannot install a replacement, and port 19222 is never used. Launches reserve the preferred port briefly so each browser selects an ephemeral port and shutdown cannot mistake a later browser for its predecessor. A per-case HTTP server binds 127.0.0.1:0 and serves only saved fixtures; CSP blocks third-party resources. Programs and CLI subprocesses have bounded deadlines. RAII calls `webjit browser stop` even after failures, then joins the fixture server. The verified run had no setup, subprocess-timeout, or cleanup failures. Raw command JSON/stderr and result.json remain in those ignored local directories.

The [Justice specimen](../cli/tests/fixtures/conformance/justice_forms/SOURCE.md) preserves trimmed real government HTML, with scripts/resources and outbound link destinations removed. The [Best Buy specimen](../cli/tests/fixtures/conformance/bestbuy_open_box/SOURCE.md) is explicitly reconstructed because live HTML was unavailable; its count appears immediately after filtering and its seven product nodes arrive 2000 ms later. No live site is contacted by the suite.

| Test | Invariant | Pattern | Status | Failure reason / passing evidence |
| --- | --- | --- | --- | --- |
| [i1_budgeted_snapshot_has_continuation](../cli/tests/fixtures/conformance/long_article/i1_budgeted_snapshot_has_continuation.py) | I1 | long_article | FAIL | Answer correct; budget truncation has no completeness flag or executable continuation; observations missing. |
| [i1_duplicate_link_names_can_be_disambiguated](../cli/tests/fixtures/conformance/duplicate_links/i1_duplicate_link_names_can_be_disambiguated.py) | I1 | duplicate_links | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i1_full_snapshot_declares_partial_tree](../cli/tests/fixtures/conformance/huge_dom/i1_full_snapshot_declares_partial_tree.py) | I1 | huge_dom | FAIL | Unbudgeted huge snapshot is partial without completeness/reason/continuation; observations missing. |
| [i1_get_text_declares_complete_content](../cli/tests/fixtures/conformance/long_article/i1_get_text_declares_complete_content.py) | I1 | long_article | FAIL | Article tail is present; CLI get-text completeness and program observations are missing. |
| [i1_huge_dom_tail_can_be_found](../cli/tests/fixtures/conformance/huge_dom/i1_huge_dom_tail_can_be_found.py) | I1 | huge_dom | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i1_justice_brief_declares_missing_tail](../cli/tests/fixtures/conformance/justice_forms/i1_justice_brief_declares_missing_tail.py) | I1 | justice_forms | FAIL | Real forms tail is omitted without completeness/continuation metadata; observations missing. |
| [i1_justice_forms_tail_is_read_in_full](../cli/tests/fixtures/conformance/justice_forms/i1_justice_forms_tail_is_read_in_full.py) | I1 | justice_forms | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i1_load_more_can_read_every_record](../cli/tests/fixtures/conformance/load_more/i1_load_more_can_read_every_record.py) | I1 | load_more | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i1_main_fallback_keeps_content](../cli/tests/fixtures/conformance/no_main/i1_main_fallback_keeps_content.py) | I1 | no_main | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i1_numbered_pages_preserve_all_records](../cli/tests/fixtures/conformance/numbered_pagination/i1_numbered_pages_preserve_all_records.py) | I1 | numbered_pagination | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i1_open_shadow_dom_is_readable](../cli/tests/fixtures/conformance/shadow_dom/i1_open_shadow_dom_is_readable.py) | I1 | shadow_dom | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i1_page_json_api_matches_read_evidence](../cli/tests/fixtures/conformance/json_api/i1_page_json_api_matches_read_evidence.py) | I1 | json_api | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i1_program_brief_declares_completeness](../cli/tests/fixtures/conformance/long_article/i1_program_brief_declares_completeness.py) | I1 | long_article | FAIL | brief() has neither completeness=partial nor continuation= markers; program stops at the first assertion. |
| [i1_read_all_every_table_row](../cli/tests/fixtures/conformance/long_table/i1_read_all_every_table_row.py) | I1 | long_table | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i1_read_all_has_no_500_item_cap](../cli/tests/fixtures/conformance/long_list/i1_read_all_has_no_500_item_cap.py) | I1 | long_list | FAIL | read_all returns 500 of 750 items; no completeness metadata. |
| [i1_read_article_beyond_brief](../cli/tests/fixtures/conformance/long_article/i1_read_article_beyond_brief.py) | I1 | long_article | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i1_read_every_table_row](../cli/tests/fixtures/conformance/long_table/i1_read_every_table_row.py) | I1 | long_table | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i1_read_lines_every_table_row](../cli/tests/fixtures/conformance/long_table/i1_read_lines_every_table_row.py) | I1 | long_table | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i1_same_origin_iframe_is_readable](../cli/tests/fixtures/conformance/iframe/i1_same_origin_iframe_is_readable.py) | I1 | iframe | FAIL | Same-origin iframe list items are absent from the lifted tree; answer empty; observations missing. |
| [i1_scroll_can_read_every_record](../cli/tests/fixtures/conformance/infinite_scroll/i1_scroll_can_read_every_record.py) | I1 | infinite_scroll | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i1_visible_text_excludes_aria_hidden](../cli/tests/fixtures/conformance/visibility/i1_visible_text_excludes_aria_hidden.py) | I1 | visibility | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i2_bestbuy_count_cannot_hide_unrendered_products](../cli/tests/fixtures/conformance/bestbuy_open_box/i2_bestbuy_count_cannot_hide_unrendered_products.py) | I2 | bestbuy_open_box | FAIL | 7-results guard passes before product nodes exist; answer assertion fails; observations missing. |
| [i2_checkbox_rerender_has_real_content](../cli/tests/fixtures/conformance/checkbox_filter/i2_checkbox_rerender_has_real_content.py) | I2 | checkbox_filter | FAIL | Read returns Loading… after filtering; observations missing. |
| [i2_count_header_is_not_ready](../cli/tests/fixtures/conformance/spa_search/i2_count_header_is_not_ready.py) | I2 | spa_search | FAIL | Existing Results list guard passes with zero rendered items; answer empty; observations missing. |
| [i2_delayed_redirect_reads_destination](../cli/tests/fixtures/conformance/delayed_redirect/i2_delayed_redirect_reads_destination.py) | I2 | delayed_redirect | FAIL | Read returns Old location before delayed redirect; observations missing. |
| [i2_disabled_then_enabled_submit](../cli/tests/fixtures/conformance/disabled_submit/i2_disabled_then_enabled_submit.py) | I2 | disabled_submit | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i2_existing_list_guard_waits_for_hydration](../cli/tests/fixtures/conformance/lazy_list/i2_existing_list_guard_waits_for_hydration.py) | I2 | lazy_list | FAIL | Existing Inventory list guard passes while its only item is Loading…; observations missing. |
| [i2_expect_waits_for_real_items](../cli/tests/fixtures/conformance/spa_search/i2_expect_waits_for_real_items.py) | I2 | spa_search | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i2_form_validation_errors_are_observable](../cli/tests/fixtures/conformance/validation/i2_form_validation_errors_are_observable.py) | I2 | validation | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i2_hydration_replacement_is_observed](../cli/tests/fixtures/conformance/hydration_race/i2_hydration_replacement_is_observed.py) | I2 | hydration_race | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i2_modal_content_present_after_click](../cli/tests/fixtures/conformance/modal/i2_modal_content_present_after_click.py) | I2 | modal | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i2_read_excludes_skeleton_and_spinner](../cli/tests/fixtures/conformance/skeleton/i2_read_excludes_skeleton_and_spinner.py) | I2 | skeleton | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i2_redirect_url_guard_waits](../cli/tests/fixtures/conformance/delayed_redirect/i2_redirect_url_guard_waits.py) | I2 | delayed_redirect | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i2_select_xhr_rerender_has_real_content](../cli/tests/fixtures/conformance/select_xhr/i2_select_xhr_rerender_has_real_content.py) | I2 | select_xhr | FAIL | Read returns Loading… after select/XHR; observations missing. |
| [i3_bestbuy_zero_count_needs_complete_evidence](../cli/tests/fixtures/conformance/bestbuy_open_box/i3_bestbuy_zero_count_needs_complete_evidence.py) | I3 | bestbuy_open_box | FAIL | Accepts 0 products while count says 7 and items are pending; incomplete evidence not reported. |
| [i3_complete_empty_page_can_prove_absence](../cli/tests/fixtures/conformance/empty_results/i3_complete_empty_page_can_prove_absence.py) | I3 | empty_results | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i3_load_more_count_needs_remaining_records](../cli/tests/fixtures/conformance/load_more/i3_load_more_count_needs_remaining_records.py) | I3 | load_more | FAIL | Accepts total count 3 with six records still behind Load more; incomplete evidence not reported. |
| [i3_numbered_count_needs_remaining_pages](../cli/tests/fixtures/conformance/numbered_pagination/i3_numbered_count_needs_remaining_pages.py) | I3 | numbered_pagination | FAIL | Accepts total count 3 with six records on later pages; incomplete evidence not reported. |
| [i3_partial_tree_cannot_pass_absent_guard](../cli/tests/fixtures/conformance/huge_dom/i3_partial_tree_cannot_pass_absent_guard.py) | I3 | huge_dom | FAIL | Absent guard passes on a partial huge-page tree; incomplete evidence not reported. |
| [i3_partial_tree_cannot_prove_absence](../cli/tests/fixtures/conformance/huge_dom/i3_partial_tree_cannot_prove_absence.py) | I3 | huge_dom | FAIL | exists() returns false on a partial huge-page tree; incomplete evidence not reported. |
| [i3_partial_tree_cannot_prove_count](../cli/tests/fixtures/conformance/huge_dom/i3_partial_tree_cannot_prove_count.py) | I3 | huge_dom | FAIL | Accepts count from a budgeted, partial huge-page brief; incomplete evidence not reported. |
| [i3_unrendered_list_cannot_prove_absence](../cli/tests/fixtures/conformance/spa_search/i3_unrendered_list_cannot_prove_absence.py) | I3 | spa_search | FAIL | Accepts No products before delayed rendering; incomplete evidence not reported. |
| [i3_unrendered_list_cannot_prove_zero_count](../cli/tests/fixtures/conformance/spa_search/i3_unrendered_list_cannot_prove_zero_count.py) | I3 | spa_search | FAIL | Accepts zero-count assertion before delayed rendering; incomplete evidence not reported. |
| [i4_answer_without_reads_is_unverified](../cli/tests/fixtures/conformance/grounding/i4_answer_without_reads_is_unverified.py) | I4 | grounding | FAIL | Unread factual token UNREAD-FACT-807 is accepted without unverified_tokens. |
| [i4_grounded_answer_is_not_flagged](../cli/tests/fixtures/conformance/grounding/i4_grounded_answer_is_not_flagged.py) | I4 | grounding | PASS | Grounded answer is exact and is not flagged. |
| [i4_hidden_text_does_not_ground_answer](../cli/tests/fixtures/conformance/visibility/i4_hidden_text_does_not_ground_answer.py) | I4 | visibility | FAIL | Hidden-only HIDDEN-CODE-99 is accepted without unverified_tokens. |
| [i4_justice_hallucinated_tail_is_unverified](../cli/tests/fixtures/conformance/justice_forms/i4_justice_hallucinated_tail_is_unverified.py) | I4 | justice_forms | FAIL | Invented form PHANTOM-DOJ-992 is accepted without unverified_tokens. |
| [i4_unrelated_proof_does_not_ground_answer](../cli/tests/fixtures/conformance/grounding/i4_unrelated_proof_does_not_ground_answer.py) | I4 | grounding | FAIL | Citing unrelated read1 accepts unsupported price 991 without unverified_tokens. |
| [i4_unsupported_answer_lists_unverified_tokens](../cli/tests/fixtures/conformance/grounding/i4_unsupported_answer_lists_unverified_tokens.py) | I4 | grounding | FAIL | Unsupported price 991 is accepted without unverified_tokens. |
| [i5_cookie_overlay_cannot_report_success](../cli/tests/fixtures/conformance/cookie_overlay/i5_cookie_overlay_cannot_report_success.py) | I5 | cookie_overlay | FAIL | Covered click is rejected, but structured no_effect outcome/target/reason are missing. |
| [i5_disabled_click_is_no_effect](../cli/tests/fixtures/conformance/no_effect/i5_disabled_click_is_no_effect.py) | I5 | no_effect | FAIL | Disabled click is rejected, but structured no_effect outcome/target/reason are missing. |
| [i5_dismissed_cookie_overlay_allows_action](../cli/tests/fixtures/conformance/cookie_overlay/i5_dismissed_cookie_overlay_allows_action.py) | I5 | cookie_overlay | FAIL | Answer correct; program observations with completeness/readiness metadata are missing. |
| [i5_prevent_default_click_is_no_effect](../cli/tests/fixtures/conformance/no_effect/i5_prevent_default_click_is_no_effect.py) | I5 | no_effect | FAIL | preventDefault handler/focus counts as success despite unchanged content; no no_effect outcome. |
| [i5_reverted_fill_is_no_effect](../cli/tests/fixtures/conformance/no_effect/i5_reverted_fill_is_no_effect.py) | I5 | no_effect | FAIL | Reverted fill is rejected by value validation, but structured no_effect outcome is missing. |
| [i5_reverted_select_is_no_effect](../cli/tests/fixtures/conformance/no_effect/i5_reverted_select_is_no_effect.py) | I5 | no_effect | FAIL | Select immediately reverted by onchange is accepted as success; no no_effect outcome. |

## Playwright actionability contract

`playwright_actionability::` specifies action behavior through the current CLI
`do FILE --task TASK` surface (the same program executor used by MCP `do`). The
[tests](../cli/tests/support/playwright_actionability.rs) serve minimal local
[HTML and Python fixtures](../cli/tests/fixtures/conformance/playwright_actionability/)
using the conformance harness above. No Playwright dependency or model is used.
These 33 browser cases are ignored in the hermetic workspace suite; they are real
assertions, not expected-failure exceptions.

Sources checked on 2026-11-07: [actionability](https://playwright.dev/docs/actionability),
[locator resolution, strictness and shadow DOM](https://playwright.dev/docs/locators),
and [locator actions](https://playwright.dev/docs/api/class-locator).
The actionability page defines visibility by a nonempty box and computed visibility:
`display:none`, `visibility:hidden` and zero-size targets fail; opacity zero passes.
Click stability requires identical boxes in two consecutive animation frames.
Click hit testing accepts the target or a descendant at the action point.
Disabled controls include native disabled controls, disabled fieldsets and ARIA
disabled ancestry. Fill additionally requires editability (including readonly and
ARIA readonly), but does not require click stability or hit testing.

The locator action reference specifies scrolling before click and restarting the
checks when a node detaches. Selection supports option values and labels, emits
input/change, and checkbox operations return immediately when already in the
requested state. Fill accepts contenteditable. Modifier chords must reach the
focused control and release modifiers afterward. Locator resolution is fresh for
each action; single-target ambiguity is rejected. The scope cases exercise a
same-origin frame and nested open shadow roots.

The tests assert these webjit contracts and surface differences:

- A blocked or ineffective action yields a structured `no_effect` report with a
  target, cause and observed effect flags; the unresolved failure rejects `done` and
  leaves the program answer empty. Playwright raises exceptions for blocked
  actions. A click handler or focus change alone is insufficient evidence of
  effect for webjit, even though Playwright can complete that click successfully.
- A stationary overlay may be rejected after repeated stable, settled hit tests,
  rather than exhausting Playwright's configurable timeout. The case requires
  frames to elapse, a named interceptor, and no dispatch to either element.
- There are no native `check`/`uncheck` host functions. The fixtures define small
  Python helpers using `state` and conditional `click`; a second call must leave
  checkedness unchanged and produce no additional click report or change event.
  These cases specify the supported composition, not an unimplemented host API.
- `select(target, string)` accepts either value or label; there is no Playwright
  options object. `press(chord)` acts on the focused element, established by fill,
  rather than taking a locator. Frame/shadow targets use role/name resolution in
  webjit's lifted tree rather than Playwright's locator objects.
- Unlike Playwright, webjit requires fill targets to receive pointer events and
  have stable geometry as well as being visible, enabled and editable. A covered
  input fails with an interception `no_effect` report and emits no input event.
  The moving-fill fixture starts a finite animation during scrolling and requires
  completion plus identical boxes across at least two frames before input. The
  original perpetual-animation fixture could never satisfy this contract.
- Strict ambiguity fails before dispatch: candidates must have distinct refs and
  names in the error. It need not invent a dispatched `no_effect` action report.
  An explicit `@index` or ref selects one control; an unindexed role/name never
  silently selects the first duplicate. Unique normalization repairs remain
  available, with ambiguity checked before any write.
- Detachment recovery is restricted to a typed preparation result before dispatch.
  The replacement must uniquely match the original role/name. A surface error
  after dispatch never authorizes a retry, regardless of its message.

Each successful case checks the exact action sequence, effect flags, answer and
independent fixture evidence. Blocked cases require false effect flags; the
dispatched no-effect case allows focus movement alone. Negative cases probe the page in a separate `do`
invocation so program rejection cannot hide an unintended write. The animation,
overlay removal and detachment fixtures start their race when the action scrolls;
page-load settling cannot consume the race before the test starts. Animation
samples record boxes in real `requestAnimationFrame` callbacks. Retry checks also
require one committed click, never a duplicated write. The delayed visibility/enabled
cases arm a timer after navigation, so click preparation must wait for the transition. JS in programs only arms
or observes fixture evidence; click/fill/select/press perform the interactions.

Run from this worktree:

```sh
cargo test --release --test conformance -- --ignored --test-threads=1 playwright_actionability
```

Observed on 2026-11-07 with stock Chromium 149.0.7827.114 on Linux aarch64,
against unmodified product code at baseline `94aa85e1`: the original tests had
**24 PASS, 9 FAIL**. With the runtime fixes and the explicit webjit fill contracts
above, the current module passes **33/33**. The table below describes the current
behavior; all assertions remain enabled when the ignored module is selected.

| Case (`playwright_actionability::`) | Status | Observed behavior / reason |
|---|---|---|
| [aria_disabled_click](../cli/tests/fixtures/conformance/playwright_actionability/aria_disabled_click.py) | **PASS** | ARIA-disabled ancestry blocks dispatch with a disabled no_effect report. |
| [aria_readonly_fill](../cli/tests/fixtures/conformance/playwright_actionability/aria_readonly_fill.py) | **PASS** | ARIA-readonly input stays unchanged with zero input events and a readonly no_effect report. |
| [check_idempotent](../cli/tests/fixtures/conformance/playwright_actionability/check_idempotent.py) | **PASS** | State/click helper checks once; repeat emits no click report or change event. |
| [contenteditable_fill](../cli/tests/fixtures/conformance/playwright_actionability/contenteditable_fill.py) | **PASS** | Replaces contenteditable text and reports value_changed. |
| [covered_click](../cli/tests/fixtures/conformance/playwright_actionability/covered_click.py) | **PASS** | Waits across frames; names Blocking overlay; reports no_effect without dispatching. |
| [covered_fill](../cli/tests/fixtures/conformance/playwright_actionability/covered_fill.py) | **PASS** | Deliberate webjit contract: covered fill reports interception/no_effect and emits no input event. |
| [descendant_hit](../cli/tests/fixtures/conformance/playwright_actionability/descendant_hit.py) | **PASS** | The span is the actual hit target; one click reaches its button. |
| [detached_reresolve](../cli/tests/fixtures/conformance/playwright_actionability/detached_reresolve.py) | **PASS** | Typed pre-dispatch detachment re-resolves the unique role/name replacement; exactly one replacement click, no old-node click. |
| [disabled_click](../cli/tests/fixtures/conformance/playwright_actionability/disabled_click.py) | **PASS** | Disabled button stays untouched; disabled no_effect report. |
| [disabled_input_fill](../cli/tests/fixtures/conformance/playwright_actionability/disabled_input_fill.py) | **PASS** | Disabled input stays original; no input event; disabled no_effect report. |
| [disabled_textarea_fill](../cli/tests/fixtures/conformance/playwright_actionability/disabled_textarea_fill.py) | **PASS** | Disabled textarea stays original; no input event; disabled no_effect report. |
| [display_none](../cli/tests/fixtures/conformance/playwright_actionability/display_none.py) | **PASS** | CSS-hidden target is rejected before input with a not-visible no_effect report. |
| [enabled_after_delay](../cli/tests/fixtures/conformance/playwright_actionability/enabled_after_delay.py) | **PASS** | Click waits for the timer armed after navigation to enable the button. |
| [fieldset_disabled_click](../cli/tests/fixtures/conformance/playwright_actionability/fieldset_disabled_click.py) | **PASS** | Disabled fieldset blocks its button and reports the disabled cause. |
| [fieldset_disabled_fill](../cli/tests/fixtures/conformance/playwright_actionability/fieldset_disabled_fill.py) | **PASS** | Disabled fieldset blocks fill, leaving value/events untouched. |
| [frame_target](../cli/tests/fixtures/conformance/playwright_actionability/frame_target.py) | **PASS** | Same-origin frame fill/click report value/DOM changes in the managed page without inventing URL changes or navigation. |
| [moving_fill](../cli/tests/fixtures/conformance/playwright_actionability/moving_fill.py) | **PASS** | Deliberate webjit contract: finite animation finishes and geometry is stable across frames before input. |
| [no_visible_effect](../cli/tests/fixtures/conformance/playwright_actionability/no_visible_effect.py) | **PASS** | Invokes one handler; focus alone is no_effect and done rejects the answer. |
| [opacity_zero](../cli/tests/fixtures/conformance/playwright_actionability/opacity_zero.py) | **PASS** | Opacity-zero button remains actionable; exactly one click and DOM effect. |
| [overlay_removed](../cli/tests/fixtures/conformance/playwright_actionability/overlay_removed.py) | **PASS** | Removal during action scrolling is retried; exactly one target click, zero overlay clicks. |
| [press_modifiers](../cli/tests/fixtures/conformance/playwright_actionability/press_modifiers.py) | **PASS** | Control+Shift reaches the key event; next key has released modifiers; effects reported. |
| [readonly_fill](../cli/tests/fixtures/conformance/playwright_actionability/readonly_fill.py) | **PASS** | Native readonly input remains original with zero input events and a readonly no_effect report. |
| [scroll_into_view](../cli/tests/fixtures/conformance/playwright_actionability/scroll_into_view.py) | **PASS** | Scrolls both axes before dispatch; handler observes the target in the viewport. |
| [select_by_label](../cli/tests/fixtures/conformance/playwright_actionability/select_by_label.py) | **PASS** | Selects Canada by label; one input/change pair; value_changed and selected state. |
| [select_by_value](../cli/tests/fixtures/conformance/playwright_actionability/select_by_value.py) | **PASS** | Selects CA by value; one input/change pair; value_changed and selected state. |
| [self_hit](../cli/tests/fixtures/conformance/playwright_actionability/self_hit.py) | **PASS** | The button itself is the actual hit target; exactly one click and DOM effect. |
| [shadow_target](../cli/tests/fixtures/conformance/playwright_actionability/shadow_target.py) | **PASS** | Fill and descendant-hit click reach nested open shadow roots with correct effects. |
| [stable_animation](../cli/tests/fixtures/conformance/playwright_actionability/stable_animation.py) | **PASS** | Scroll starts animation; click records its completion and identical boxes across two frames. |
| [strict_ambiguity](../cli/tests/fixtures/conformance/playwright_actionability/strict_ambiguity.py) | **PASS** | Unindexed duplicate role/name is rejected before dispatch with both named refs; explicit indices remain supported. |
| [uncheck_idempotent](../cli/tests/fixtures/conformance/playwright_actionability/uncheck_idempotent.py) | **PASS** | State/click helper unchecks once; repeat emits no click report or change event. |
| [visibility_hidden](../cli/tests/fixtures/conformance/playwright_actionability/visibility_hidden.py) | **PASS** | Computed visibility:hidden is rejected before input with a not-visible no_effect report. |
| [visible_after_delay](../cli/tests/fixtures/conformance/playwright_actionability/visible_after_delay.py) | **PASS** | Click waits for the timer armed after navigation to reveal the target. |
| [zero_size](../cli/tests/fixtures/conformance/playwright_actionability/zero_size.py) | **PASS** | Zero-size target stays untouched; visible-content-quad no_effect report. |

Historical verification of the spec-only baseline (before the runtime fixes):

| Command | Result |
|---|---|
| `cargo build --release` | PASS. |
| `cargo test --release --test conformance -- --ignored --test-threads=1 playwright_actionability` | 24 passed, 9 failed; exit 101 (historical baseline). |
| `cargo test --workspace --release` | INCONSISTENT: one complete default run passed (496 passed, 175 ignored); other parallel runs failed unchanged retention unit tests, including the latest attempt (details below). |
| `cargo test --workspace --release -- --test-threads=1` | PASS: 496 passed, 175 ignored, zero failures. |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS. |
| `cargo fmt --all -- --check` / `git diff --check` | PASS. |

Default parallel workspace attempts intermittently failed unchanged unit
tests: `jit::tests::active_byte_reservations_prevent_overcommit_and_creation_caps_count`
("full of active recordings") and
`screenshot::retention_tests::managed_age_rotation_preserves_explicit_files_even_in_same_directory`
("retention is busy"). A complete default run passed, but the latest default
attempt again failed the JIT retention test. Both tests pass in the serial workspace run; no retention
implementation or unit test was changed. Cargo also emits its existing
manifest warning that `webjit` and `wj` share `cli/src/main.rs`.

Raw final logs and the exact machine-readable case list are in
`.local/actionability-spec/` (`conformance-verified.log`, `summary.json`,
`workspace-attempt4.log`, `workspace-serial.log`, `clippy-final.log`). Per-command JSON,
exit status, stderr and private browser state remain under `.local/conformance/`.


Runtime actionability verification (slice1, 2026-11-07):

| Command | Result |
|---|---|
| `cargo build --release` | PASS, exit 0. |
| `cargo test --workspace --release` | PASS with default threads (`RUST_TEST_THREADS` unset): 501 passed, 0 failed, 175 ignored across all targets. |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS, exit 0. |
| `cargo fmt --all -- --check` | PASS, exit 0. |
| `cargo test --release --test conformance -- --ignored --test-threads=1 playwright_actionability` | `33 passed; 0 failed; 0 ignored; 0 measured; 96 filtered out; finished in 174.09s`. |
| `cargo test --release --test conformance -- --ignored --test-threads=1` | `127 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 987.80s`. Includes all 33 actionability cases and 94 existing cases. |

The first default-thread workspace attempt reproduced
`jit::tests::active_byte_reservations_prevent_overcommit_and_creation_caps_count`
at `cli/src/jit.rs:343` with “full of active recordings”; the complete default-thread
rerun passed. This is package `webjit`, slice 3 ownership. The previously reported
`screenshot::retention_tests::managed_age_rotation_preserves_explicit_files_even_in_same_directory`
is also package `webjit`, slice 7 ownership; it did not fail in these final attempts.
Neither retention implementation was changed; the concurrency cause remains unverified.
The full conformance run logged 22 browser-stop timeouts, each with successful
fallback cleanup, and exited 0. These cleanup warnings are not evidence of a
uniformly reliable normal stop path.

Exact command output is retained locally under `.local/actionability/`:
`verification.txt`, `build-final.log`, `workspace-final.log`,
`workspace-default-failure.log`, `clippy-final.log`, `fmt-final.log`,
`module-final.log`, and `conformance-final.log`.
