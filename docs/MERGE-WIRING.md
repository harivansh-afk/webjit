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

## Verification

Final commands, counts and live measurements are recorded below after validation.
