# Main into wiring

This merge integrates main at `5b828e37` into the named-functions implementation.
It keeps the five MCP tools and the unified store. `look --task` again performs
main's guarded automatic read replay, including unnamed successful candidates;
`run` and `site.*` remain the explicit named path. Automatic replay never sends
stored writes. The hook and registry CLI remain removed.

## Semantic resolutions

- Task-template matching, origin-keyed fetch programs, literal slots and bound
  structured contracts now live in `crates/functions`. Main's HTTP eligibility,
  fetch grounding, stable identity checks, GET-search verdicts, page-POST
  ownership and replay acceptance accounting are retained.
- Data-only `look`, `run` and nested `site.*` programs use the HTTP-only surface
  with the same profile's cookies. Successful HTTP/program tiers are persisted.
- Response keys, read selectors and guards are structural, not task parameters.
  Binding unchanged values preserves the original Python source. New slot values
  bind both Python literals and complete structured identity/URL components.
- Program-issued fetches keep task/resource names such as `latest_topics`.
  Only answer-linked rows enter hints. Conditional JSON normalization preserves
  conservative lineage. The fetch `body/json/text` shape is documented and
  supported without retaining three duplicate payloads in bounded derivations;
  the verifier still requires equality with the VM's actual result.
- Long-poll ageing, outgoing-document retirement, autofill, actionability,
  tolerant JSON/fetch shapes, retention locks and bundles were retained along
  with their tests. `bench/measure.py --suite real`, real tasks and `.mcp.json`
  survive. Validation uses only this worktree's target directory.

## Registry test accounting

All 17 registry test scenarios have ports in
`crates/functions/tests/registry_ports.rs`, supplemented by the existing function
migration, storage, ranking, binding, dispatch and runtime tests. The added HTTP
tier regression checks accepted/failing counters and durable tier state.

Some assertions described mechanisms deliberately removed with the registry:

- `schema_evidence_and_generation_cache_fail_closed`: the mutable global
  snapshot cache and pointer-identity assertions no longer apply. The port checks
  immediate disk readback, changed/missing runtime evidence, format rejection
  and preservation. Every test owns its store; there is no shared test cache.
- `skips_and_prunes_legacy_or_missing_proofs_without_migration`: stale proof is
  rejected and originals retained. Pruning is absent because import is explicitly
  non-destructive; migration tests cover missing/future proof and idempotence.
- `corrupt_and_oversized_entries_are_diagnostic_quarantined_and_bounded`:
  corrupt/oversized envelopes fail closed and remain intact; there is no
  quarantine command or separate quarantine retention policy.
- `count_byte_and_age_caps_cover_sites_and_global_storage`: the unified store
  enforces per-scope count/byte caps with LRU, including failed uses. Registry
  global/age GC is absent; named functions do not expire merely from age.
- `oversized_store_preserves_committed_entry_and_cleans_interrupted_temp` and
  `path_identity_permissions_and_failed_deletions_are_explicit`: the ports check
  committed-data preservation, ignored interrupted files, canonical identity,
  private modes and explicit mutation errors. Registry deletion/GC APIs are gone.
- `rebinding_is_literal_only_and_links_successful_variants`: literal-safe binding
  and structured contract substitution are retained. `base` ancestry for a
  replacement program is replaced by named upserts and immutable saved dependency
  IDs; the existing migration test retains original ancestry metadata.
- `brief_is_bounded_and_has_two_actionable_matches`: bounded callable signatures
  replace the old two-item reuse menu. Existing function tests enforce the
  eight-entry hint, sample, candidate exclusion and shared callable names.

The removed hook tests remain inapplicable: no prompt hook or prefetch handoff
exists. No assertion about runtime grounding, writes, search verdicts, slot
identity or HTTP eligibility was relaxed.

The default-thread run exposed a loopback transport test whose 30 ms timeout
also expired on its intended successful retry under contention. Its synthetic
response delay is now 750 ms against a 250 ms requested timeout (also shared by
the companion retry/write fixtures); exact one-retry/two-hit and no-resend
assertions remain. Production transport deadlines are unchanged.

## Other test accounting

The removed prompt-hook unit tests are `conservative_browser_prompts`,
`install_and_remove_preserve_other_settings_and_shared_handlers`, and
`replay_and_deopt_context` (each formerly ran in both CLI binary targets).
`unsettled_prefetch_does_not_publish_session_or_keep_its_target` and the two
`hook_safety` browser tests also have no remaining hook/prefetch API to exercise.

The old `do` reuse/base/confirmation schema and escaped-slot request-construction
tests are replaced by rejection of those fields, structured `run` arguments and
literal-safe function binding tests. The global replay-discovery hint was removed,
so `replay_discovery_does_not_reveal_saved_request_data` no longer has an output to
inspect. The three old `brief` source/SDK recipe tests are replaced by the function
hint/prelude/provider tests; those separate brief sections no longer exist.

The old books reuse browser scenario is covered by the loopback link-slot
conformance case and the public Soumission series. Replacement `base` ancestry
is intentionally absent. The JS automatic-replay scenario is covered by the
`audit_t11_js_auto_replay` and aliased/stale/nested cases plus program write tests.
The ordinary graph-growth test's `route:` assertion is obsolete because route
hints were removed; graph ingestion remains. Executor reuse cases are ported to
function-library calls with fresh-proof, escaping and outer-evidence assertions.
The local form test now exercises named `run` and live effect contracts.

Browser verification found that AX marks both a document and its active control
focused. Enter now binds the descendant control, with a hermetic regression and
the three unchanged autofill acceptance cases. Non-element form inspection also
returns no form instead of throwing `this.closest is not a function`.
GET-search replay fixtures now enable request recording, which is required to
certify a submission as GET navigation. Hint-only checks omit `--task` so they
inspect the brief rather than triggering the restored automatic replay.

## Interface fixes after the merge

Real Claude Code runs on main showed three interface defects; wiring fixes the
causes rather than the rendering alone.

- A successful replay now starts with one line,
  `replayed live now (0.4 s, http): answer complete, evidence grounded`, then
  the answer. Fetch actions render as `action: fetch GET <url>: 200` and their
  evidence as `fetch GET <url> 200, 31 KB, complete`; actions without a control
  no longer print `unverified` or `state=unavailable`. The `look` description
  says a replayed result is the live answer.
- The brief leads with `functions:`; each entry is one line with the
  signature, the task it answered and a concrete `run name(...)` call (programs
  add `or look(url, task)`). A proven program that already answered a task is
  listed even without a `save` name; recorded endpoint candidates still wait
  for an answer link. No empty section is printed.
- `js()` is classified by its settled page effect. Read-only JavaScript no
  longer marks a program `writes: unknown`, so the Hacker News
  navigate→js→navigate program becomes a saved, replayable capability. Its
  first run records `__webjit_js_read_only:1` in the proof; a stored contract
  admits js only with that proof and re-verifies the effect after dispatch.
  Unobserved or page-changing js stays an unknown write.
- `do` records the session task before the browser opens, and a `look` without
  task reuses it, reporting `task: (from session)` and `task_source`.

Hermetic coverage: `program::tests::replayed_results_lead_with_the_live_answer_header_and_name_requests`,
`brief::tests::saved_capabilities_lead_the_brief_and_absence_is_one_line`,
`brief_leads_with_saved_programs_their_task_parameters_and_call_syntax`,
`javascript_is_classified_by_its_settled_effect_and_replays_under_a_read_contract`,
`javascript_is_classified_by_its_observed_effect`, and the stdio
`mcp_session_remembers_the_last_task_for_taskless_look`.

## Verification

Second merge (main `dadf74d7`, then `bc8589bc`): the inline per-do compile gave
way to main's `jit::finish` after every do plus `wait_pending` in look; the
new `HttpSurface.anonymous` flag is `false` for nested `site.*` replays; the
grounded-computation conformance cases query `webjit_functions::Store` instead
of the removed registry; `LookResult::Page` carries both `wall_s` and
`task_source`.

| Command | Result |
|---|---|
| `cargo build --release` | Passed |
| `cargo test --workspace --release` (default threads) | 554 passed, 0 failed, 192 ignored |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| `cargo fmt --all` | Clean |

Live, isolated headless stock Chromium and per-job XDG dirs
(`python3 bench/merge_replay.py --label <label>`; raw results under
`.local/merge-replay/<label>/`):

| Case | Pass | Median wall_s |
|---|---:|---:|
| Discourse cold do, then 5× `look --task` (`replay_mode: "http"`, < 0.6 s) | 5/5 | 0.30 |
| Discourse plain `look` in a fresh session leads with the saved program | yes | 1.7 |
| Discourse taskless `look` in the same session replays with `task: (from session)` | yes | 0.31 |
| Wikipedia Aardvark 5× `look --task` | 5/5 | 12.7 |
| Wikipedia Platypus slot 5× `look --task` | 5/5 | 9.7 |
| Books Soumission slot 5× `look --task` | 5/5 | 1.3 |
| MCP stdio: five tools; `look`/`do` descriptions say verbatim; `look` names `replayed live now` | yes | – |

The Books cold program uses `read(find('p.price_color', by='css')[0])`: the
bare `read('p.price_color')` target fails on that page with
`partial_tree` (inaccessible content in the selected scope).

Real harness (`python3 bench/measure.py run --suite real --arms webjit --tasks discourse-newest,hn-show --repeats 1 --label wiring-probe`):

| Task | Phase | Pass | Turns | Wall s | Warm path |
|---|---|---:|---:|---:|---|
| discourse-newest | cold | yes | 3 | 13.5 | look, do(save) |
| discourse-newest | warm | yes | 2 | 8.0 | one `look` replayed over HTTP; the model answered from it |
| hn-show | cold | yes | 4 | 20.7 | look, do, repair do(save) |
| hn-show | warm | yes | 3 | 14.3 | `look` led with the saved js program; one `run` replayed it live |

Raw transcripts: `bench/results/2026-11-07-wiring-probe2.jsonl` and its
directory. The earlier `wiring-probe` cohort (same binary minus the nested
js-proof fix) had HN warm at 6 turns because `run` refused the stored
read-only js; it is retained beside it.
