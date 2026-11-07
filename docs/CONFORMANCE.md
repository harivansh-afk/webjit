# Offline browser conformance

## Determinism audit (2026-11-06)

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
