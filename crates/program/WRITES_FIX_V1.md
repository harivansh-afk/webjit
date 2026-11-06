# Cold-write regression fix

Rebased `jit-solid` onto main `0795483`. Measured implementation:
`0dab8c653b506e6dfb4a908226a2c3212899d085`. Nothing pushed or merged.

## Behavior

Navigation policy no longer implies stored replay. `writes.expected == None`
collects effects from a first execution; `Some(...)` installs a stored contract,
including an empty legacy contract that must reject uncontracted writes. The
write gate, off-tree target handling, and assertion instrumentation all use this
explicit state. Top-level replay/variants in `cli/src/program.rs` and nested
registry reuse already install it explicitly; their protections remain intact.

The changed-form live test also exposed a fallback bypass: a contract rejection
before dispatch could fall through into a fresh execution of the same source.
`write_contract_failed()` now makes that rejection return the deopt to the caller.
A changed form is not automatically submitted without its stored contract.

Product changes are in `crates/program/src/write_contract.rs:57-64`,
`crates/program/src/python.rs:288` and `1198`, and `cli/src/program.rs:520`.
Navigation policy, benchmark harness, tasks, JIT, and CDP are unchanged.

## Verification

```text
cargo build --release                                          PASS
cargo test --workspace --release                               289 passed, 0 failed, 84 ignored
cargo clippy --workspace --all-targets -- -D warnings            PASS
cargo fmt --all                                                PASS
cargo fmt --all --check                                        PASS
cargo test --release --test write_replay -- --ignored --nocapture
                                                               1 passed, 0 failed (4.13 s)
cargo test --release --test conformance -- --ignored --test-threads=4
                                                               55 passed, 0 failed (73.33 s)
git diff --check                                               PASS
```

Before the fix, the new cold click/form and fetch-repeat tests both reproduced
`write contract missing or target changed` and returned `Status::Deopt`.
Afterward, all 16 hermetic write tests pass. Coverage includes a cold executor
with navigation policy that clicks a button, fills/submits a form, completes
with `Status::Done`, and records both effect contracts. Cold fetch repetition
with explicit `again=True`, caught assertion control flow, and acting on a
CSS-grounded target omitted from the lift are covered. Explicit stored replay
still rejects missing contracts, changed identities/effects, and duplicate writes.

## Requested smoke measurement

Executed exactly, once per task, sequentially; no reruns or exclusions:

```sh
uv run --script bench/measure.py run --tasks all --arms webjit --phase cold --label writes-fix-v1
```

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit | cold | 30/30 (100%) | 8.047 | 2.000 | 8860.500 | 0.026 | — |

Errors: 0. Medians include failures; unavailable metrics are omitted.

All requested targets were met: **30/30**, **median 2 turns**, **zero write-contract
deopts**. Exactly 17/30 tasks took two turns. These are the existing smoke
substring checks. Model: `claude-opus-5-5`; Chromium: 149.0.7827.114.

Binary SHA256: `d7660c4a2e1bbc2e58f33c2ed7b5e0658ba15a451a28e325f5a97bd10802620d`. The current release binary matched the
manifest again after measurement. Build/conformance completed before the
benchmark; the release binary was not rebuilt during it. Each task used the
harness's isolated XDG directories/profile. No cleanup errors or remaining owned
Chromium processes were found; port 19222 was never used.

## Deopt reason counts

Count only returned tool-result messages containing `DEOPT at step`. Classify
the exception before the `statement:` and page-context excerpt; do not count
assistant discussion, prompts, or words in page text.

| Reason | Count |
|---|---:|
| Write-contract gate / unresolved contract target | 0 |
| Wait without a condition | 2 |
| Missing ref/target | 5 |
| Idempotency guard (identical write) | 1 |
| Empty done answer | 1 |
| Action evaluation TypeError (getAttribute) | 1 |
| Regex miss | 1 |
| Total | 11 |

The 11 deopts occurred in 10/30 tasks; all recovered.
The duplicate-write refusal remains a separate idempotency protection, not a
missing-contract rejection. Other deopts were not hidden or excluded.

| Task | Deopt category |
|---|---|
| wiki-search | Wait without a condition |
| wiki-search | Missing ref/target |
| ddg-search | Wait without a condition |
| checkboxes | Idempotency guard (identical write) |
| gh-repo | Empty done answer |
| pypi | Action evaluation TypeError (getAttribute) |
| form-multi | Missing ref/target |
| books-stock | Regex miss |
| quotes-first | Missing ref/target |
| quotes-tag | Missing ref/target |
| docs-version | Missing ref/target |

## Live local-form transcript

The Rust test owns a local HTTP server and isolated Chromium. It counts POSTs:
first visit submits once, second visit replays with checks, and a changed form
deopts before a third POST. The old prefix-only replay-output assertion was
updated for main's answer-first output format.

```text
PROGRAM
navigate("http://127.0.0.1:38147/")
expect_url("http://127.0.0.1:38147/")
expect('button "Submit"')
fill('textbox Message', 'Hello')
click('button "Submit"')
done(read('main'))

FIRST {
  "success": true,
  "text": "Submitted\naction: navigate http://127.0.0.1:38147/: navigation\naction: fill textbox \"Message\": value changed, focus moved\nwrite contract: recorded\naction: click button \"Submit\": navigation, focus moved\nwrite contract: recorded\nurl: http://127.0.0.1:38147/submitted\nevidence:\nread main completeness=complete excerpt=Submitted\nclick button \"Submit\" (e17) kind=navigation+focus state=unavailable\nfill textbox \"Message\" (e6) kind=value+focus states=[\"focused\"] value=\"Hello\"\nread Expect { url: None, text: None, target: Some(Target { role: \"button\", name: \"Submit\", index: 0, ref… completeness=complete excerpt=Message textbox \"Message\" Submit\nread Expect { url: Some(\"http://127.0.0.1:38147/\"), text: None, target: None, absent: false } completeness=complete excerpt=Message textbox \"Message\" Submit\nnavigate http://127.0.0.1:38147/ kind=navigation state=unavailable\n"
}
REGISTRY_REPLAY {
  "success": true,
  "text": "Submitted\nreplayed (0.353s)\naction: navigate http://127.0.0.1:38147/: navigation\naction: fill textbox \"Message\": value changed, focus moved\nwrite contract: checked\naction: click button \"Submit\": navigation, focus moved\nwrite contract: checked\nurl: http://127.0.0.1:38147/submitted\nevidence:\nread main completeness=complete excerpt=Submitted\nclick button \"Submit\" (e38) kind=navigation+focus state=unavailable\nfill textbox \"Message\" (e27) kind=value+focus states=[\"focused\"] value=\"Hello\"\nread Expect { url: None, text: None, target: Some(Target { role: \"button\", name: \"Submit\", index: 0, ref… completeness=complete excerpt=Message textbox \"Message\" Submit\nread Expect { url: Some(\"http://127.0.0.1:38147/\"), text: None, target: None, absent: false } completeness=complete excerpt=Message textbox \"Message\" Submit\nnavigate http://127.0.0.1:38147/ kind=navigation state=unavailable\n"
}
CHANGED_FORM {
  "success": false,
  "text": "DEOPT at step 4: replay stopped: line 4: Traceback (most recent call last):\n  File \"<python-input-3>\", line 4, in <module>\n    fill('textbox Message', 'Hello')\n    ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nRuntimeError: write contract missing or target changed; inspect the live page and repair the program\nstatement:\nfill('textbox Message', 'Hello')\n\nurl http://127.0.0.1:38147/\ntitle \"Form\"\ne47 form\n  e48 textbox \"Message\"\n  e61 button \"Submit\"\nevidence:\nread Expect { url: None, text: None, target: Some(Target { role: \"button\", name: \"Submit\", index: 0, ref… completeness=complete excerpt=Revised form Message textbox \"Message\" Submit\nread Expect { url: Some(\"http://127.0.0.1:38147/\"), text: None, target: None, absent: false } completeness=complete excerpt=Revised form Message textbox \"Message\" Submit\nnavigate http://127.0.0.1:38147/ kind=navigation state=unavailable\n"
}
PASS first_visit_submitted=true submissions=2 registry_replayed=true live_contract_checked=true changed_form_deopt=true
```

## Raw evidence

- [Benchmark rows](../../bench/results/2026-11-06-writes-fix-v1.jsonl)
- [Manifest and transcripts](../../bench/results/2026-11-06-writes-fix-v1/manifest.json)
- Local validation logs: `.local/writes-fix-{build,workspace,clippy,fmt,live,conformance,benchmark}.log`.

No requested checks remain undone. The eleven non-contract deopts above remain
outside this focused regression fix.
