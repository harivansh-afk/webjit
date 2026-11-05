# Rust compiler port

The site compiler runs from the `webjit` executable. Warm answer execution is in
process; post-run ingest is a detached invocation of the same executable, bounded
at 90 seconds. Compilation failure does not change the task result. Successful
ingest deletes the raw recording; failures retain the newest 20 runs. Atlas writes
remain locked per host, atomic per file, with `sdk.py` published last.

## Compatibility evidence

The original Python suite passed: **77 tests, plus one subtest**. Rust retains the
names and coverage of **75** of those tests. The two removed tests belong to the
removed research-only detail-capture path, listed below. Additional tests cover
schema differentials, CLI ingest without external tools, execution of emitted
Monty source, and native browser transport.

Python and Rust CLI ingest were run on identical recordings **before deleting the
Python package**. With no Decisions credential, the Python runs used exact-evidence
cache entries containing **empty answer lists**. This bypasses Python's missing-key
exception without assigning any labels. Rust used its explicit no-key path.

| Recording | endpoints.json | labels.json | sdk.py | sdk.monty.py | sdk_brief.md |
| --- | --- | --- | --- | --- | --- |
| JSON items, changing IDs/query values, nullable price | identical | identical | identical | identical | identical |
| HTML main content, resolved link, spanning table cell | identical | identical | identical | identical | identical |

All ten file diffs are **empty, byte for byte**. No field migrations or exceptions
are needed for these fixtures. Existing atlas IDs, schemas, metadata, function
names, and readiness markers retain their format. The permanent golden suite also
compares labelled JSON, HTML, GraphQL, and cursor endpoint metadata, and compares
both SDK source variants byte for byte. A further 100 deterministic sample sets match Genson's
schema output, including nullable fields and mixed object/array alternatives.

## Runtime and limits

- Missing `OPENAI_API_KEY` deliberately differs from Python: ingest succeeds with
  unlabelled, non-generated endpoints. Warm answers abstain with an explicit
  `no key` reason. A subsequent ingest with credentials can label those endpoints.
- Decisions transport reuses `webjit-verify`; phrasing reuses `webjit-model`;
  browser requests and recording reuse `webjit-cdp`. Mock HTTP tests exercise
  transient retries, exact-evidence caches, and completed-label checkpoints.
- SDK calls execute directly against the attached page. Concurrent reads use
  separate CDP sessions on the same tab, preserving cookies without sharing
  interception lifetimes. Candidate plans and results remain auditable. Recorded
  response rows are never substituted for fresh evidence.
- GraphQL safety uses `graphql-parser`; HTML lifting uses `scraper`. PDF support
  remains in the live document path using `lopdf`, retaining the 4 MiB input and
  first-50-pages limits. PDF text layout may differ from the former extractor;
  byte-equivalent extraction across arbitrary PDFs is not claimed.
- Generated Python SDK source remains an atlas output contract. The compiler does
  not execute an external Python interpreter; browser programs use the existing
  embedded Monty sandbox.
- Live Decisions labelling, positive warm acceptance, and provider phrasing of a
  positively graded warm candidate could not be exercised because the environment
  has no OpenAI key. No live labels were fabricated. These paths have deterministic
  tests, including rejection after failed document fetch/navigation and phrasing
  failures.

## Removed research paths

The entire top-level Python compiler package is removed, including its dependency
lock, reports, assessment outputs, recorder drivers, and tests. Research commands
`collect`, `collect-tasks`, `evaluate`, `report`, and `learn-detail` are not exposed.
Their implementation paths were `task_collect.py`, the collection driver in
`collect.py`, `detail_capture.py`, `fake_runtime.py`, `reporting.py`,
`reporting_v2.py`, and evaluation/report-generation functions in `answerability.py`.
Production candidate construction and linking from that module remain in Rust.

Only these original tests were dropped:

- `test_fire_rate.py::test_cold_capture_uses_only_observed_unvisited_detail`
- `test_fire_rate.py::test_detail_selection_retains_result_names_not_in_goal`

The former subprocess-opening test is retained as a deterministic ten-second
native-open deadline test. Replay assertions now use native request/schema/row
helpers, generated-source goldens, and an actual Monty execution test.

## Crate modules

`answerability`, `arguments`, `collect`, `explore`, `generate`, `ingest`, `label`,
`label_support`, `links`, `live`, `naming`, `pagination`, `schema`, `ssr`, `template`.
`lib.rs` supplies shared JSON serialization and URL helpers. `sdk_support.py` is
SDK output source, and `survey.js` is the fixed exploration survey. CLI dispatch,
deadlines, detached ingest, and run retention stay in `cli/src/jit.rs`.

## Validation

- Workspace tests, strict Clippy, formatting, and the standard release build pass.
- Both requested Nix package evaluations pass. Linux packaging selects the static
  musl toolchain; Darwin retains its platform's standard system-library linkage.
- Five existing live browser tests pass: actionability, MCP stdio, Python control
  reads, screenshots/re-entry, and below-fold coordinate handling.
- The additional native browser test passes concurrent SDK reads, HTML document
  fetching, atlas ingest, and exploration that blocks an unknown POST before the
  local server receives it.
- The pre-existing installed-atlas corpus test remains opt-in; it requires at least
  12 user atlases and was not used as port acceptance.
- The dependency/reference scan has no external compiler-launcher or source-
  embedding matches; the top-level compiler directory is absent.

The additional Linux build at
`target/aarch64-unknown-linux-musl/release/webjit` is confirmed by `file` to be a
**statically linked aarch64 ELF executable**. The standard host-target Cargo build
still uses glibc; the musl artifact is the standalone Linux binary. Nix validation
here is derivation evaluation, not full package builds or a Darwin runtime test.

The static binary passed a fresh-HOME acceptance run with a restricted PATH on
which uv was absent. Doctor reported the compiler as built in and contained no
launcher/Python diagnostic lines. Two successive autonomous goal runs returned
`success: true`; each had `warm_attempted: false`, `warm_accepted: false`, and the
reason `no key: OPENAI_API_KEY is missing; Decisions labelling and warm answers
are unavailable`. Anthropic was configured; OpenAI was not. Live recordings and
explicit fixture ingest produced two endpoints with `generated: false`, zero
label probabilities, and `not_generated_reason: not labelled page content`.
The CLI ingest command exited successfully. No action is needed to use the cold
path; an OpenAI credential is needed to exercise live labelling and warm grading.
