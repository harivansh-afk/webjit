# Write contracts and first-look brief acceptance

Branch: `jit-solid`, rebased onto `main` (`e46ea95`). All implementation remains
Rust. No push, merge, or PR. No changes to ops.rs, surface.rs, hook.rs, mcp.rs, or
bench/. Stock Chromium 149.0.7827.114; isolated profiles only, never port 19222.

## Behavior

Successful writes retain replay eligibility when they have an observed contract.
Contracts live in existing capability proof metadata under
`__webjit_write_contracts:`; registry storage and grounding remain unchanged.
Both top-level registry replay and nested reuse install and check the contracts.
Preceding live guards, including caught Python assertions, cannot be bypassed.
Missing contracts or changed identities fail before dispatch. After dispatch,
navigation, DOM/value hashes, or response status/shape must match. A failure
stops execution with a brief and suppresses blind repair prefixes; it cannot
undo a write the server already accepted. Nested reuse shares the write ledger
and preserves action/evidence reports. Fresh explicit `again=True` is supported;
registry replay never bypasses duplicate-write refusal.

Exact state/URL/argument matching is conservative: changed inputs may need a new
contract. Actions without an observed effect cannot supply a replay contract.
Site SDK functions still compile only reads. Transport writes remain single-shot.

The shared brief publishes inline SDKs first and then passive hydration/JSON-LD
sources, within a combined 700-character budget. Inline compilation allows
384 KiB per record and 512 KiB total, so the roughly 265 KB Wikipedia home document
fits without removing work bounds. A large-document hermetic regression covers it.

## Verification

| Exact command | Result |
|---|---|
| `cargo build --release` | PASS |
| `cargo test --workspace --release` | 267 passed, 0 failed, 84 ignored |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS |
| `cargo fmt --all` | PASS |
| `cargo fmt --all --check` | PASS |
| `git diff --check` | PASS |
| `cargo test --release --test conformance -- --ignored --test-threads=4` | 55 passed, 0 failed; 73.39 s |
| `cargo test --release --test write_replay -- --ignored --nocapture` | 1 passed, 0 failed; 3.75 s |

The workspace run includes all **41 offline transport tests** and these **13
hermetic write-contract tests**, all passing:

- `legacy_registry_write_without_contract_deopts_before_sending`
- `changed_request_deopts_before_dispatch`
- `changed_status_deopts_after_one_dispatch_without_continuation`
- `caught_python_guard_failure_still_deopts_before_write`
- `failed_preceding_guard_deopts_before_dispatch`
- `fetch_contract_replays_status_and_shape`
- `changed_shape_deopts_and_cannot_be_caught_to_send_another_write`
- `written_run_records_contract_and_rejects_duplicates`
- `replay_idempotency_cannot_be_bypassed_with_again`
- `again_is_explicit_and_guard_resets_per_run`
- `graphql_mutation_uses_response_contract`
- `dom_contract_pass_and_missing_effect_deopt`
- `nested_reuse_shares_write_ledger_and_checks_child_contract`

The existing Cargo manifest warning about `main.rs` being shared by `webjit` and
`wj` remains. Raw logs are `.local/contracts-verified-*.log`.

## Live registry write replay transcript

The ignored Rust test starts its own local HTTP form server and isolated Chromium,
submits once, stores the grounded capability, then submits through the registry.
The server counts exactly two POSTs. The checked marker is emitted only by the
runtime's live post-write contract check, not by the program or test fixture.

```text
PROGRAM
navigate("http://127.0.0.1:33185/")
expect_url("http://127.0.0.1:33185/")
expect('button "Submit"')
click('button "Submit"')
done(read('main'))

FIRST {
  "success": true,
  "text": "Submitted\naction: navigate http://127.0.0.1:33185/: navigation\naction: click button \"Submit\": navigation, focus moved\nwrite contract: recorded\nurl: http://127.0.0.1:33185/submitted\n"
}
REGISTRY_REPLAY {
  "success": true,
  "text": "replayed (0.230s)\nSubmitted\naction: navigate http://127.0.0.1:33185/: navigation\naction: click button \"Submit\": navigation, focus moved\nwrite contract: checked\nurl: http://127.0.0.1:33185/submitted\n"
}
PASS submissions=2 registry_replayed=true live_contract_checked=true
```

## Fresh-data Wikipedia look transcript

```sh
unset WEBJIT_CDP WEBJIT_SESSION WEBJIT_JIT
export XDG_DATA_HOME=$PWD/.local/first-look-contracts-v2/data
export XDG_STATE_HOME=$PWD/.local/first-look-contracts-v2/state
export XDG_RUNTIME_DIR=$PWD/.local/first-look-contracts-v2/run
mkdir -p "$XDG_DATA_HOME" "$XDG_STATE_HOME" "$XDG_RUNTIME_DIR"
target/release/webjit browser start --headless
target/release/webjit look https://en.wikipedia.org/
target/release/webjit browser stop
```

This data directory was empty before the run. Chromium used port **38723** and
reported `owned browser stopped` afterward. The first brief contained:

```text
url: https://en.wikipedia.org/wiki/Main_Page
title: Wikipedia, the free encyclopedia
sdk:
  site.detail_wiki() -> list[DetailWikiRow]; rows {title:str | None,headings:list | None,links:list | None,tables:list | None,text_blocks:list | None}; e.g. site.detail_wiki()
sources:
[json_ld] jsonld.Article() -> list[ArticleRow] (0.900, 1 rows)
[json_ld] jsonld.ImageObject() -> list[ImageObjectRow] (0.900, 1 rows)
[json_ld] jsonld.Organization() -> list[OrganizationRow] (0.225, 2 rows)
```

SDK plus sources: **396 characters**, SDK first. The document URL is Wikipedia's
redirect destination. No previous atlas or detached-ingest result was available
to this first brief.

## Integration locations

- `cli/src/brief.rs:51-84`: session snapshot, inline SDK, passive source collection,
  ranking, and combined budget. `brief_section` is called at line 60; sources at
  lines 75-76. Existing `ops.rs::look` calls this shared formatter; no ops hunk.
- `cli/src/program.rs:371-377`: install capability write contracts for replay.
  Line 398 prevents fallback execution after an attempted fetch write. Lines
  85-96 print the recorded/checked marker.
- `crates/program/src/python.rs:277-379`: DOM pre/post contracts;
  lines 769-817: fetch contracts; lines 1138-1144: replay assertion instrumentation;
  lines 1232-1251: completion check and write-aware continuation suppression.
- `crates/program/src/reuse.rs`: installs child contracts and shares the ledger.
  `crates/registry/src/nearest.rs:250` passes the existing proof metadata through.

No requested acceptance checks remain undone.
