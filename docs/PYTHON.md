# Python programs on Monty

`WEBJIT_LANG=py webjit run "<goal>"` selects the Python prompt. The default remains DSL.
`webjit program --lang py < program.py` executes without a model. MCP's `program`
tool accepts `language: "py"` (omitting it keeps DSL). `run_program` includes an
explicit `language` field; the runner routes on that field and records each
program's language in its JSON `languages` array.

```python
rows = read_lines('main')
links = []
for row in rows:
    if row['role'] == 'link' and row['href']:
        links.append(f"{row['name']}: {row['href']}")
done('\n'.join(links))
```

## API findings

Verified against the downloaded `monty` and `monty-types` **1.4.0** sources,
[Monty's README](https://github.com/pydantic/monty) and its
[Rust API documentation](https://pydantic.dev/docs/monty/api/rust/monty/).

Incremental execution **is supported**. `MontyRepl::feed_start` consumes a session
and returns `ReplProgress`. `Complete { repl, value }` gives back the same heap
and globals for the next statement. Nothing already executed is replayed.
External functions are `MontyObject::function` values supplied as named inputs.
A call yields `ReplProgress::FunctionCall`, including positional/keyword arguments
and a source range. The host awaits the existing asynchronous browser executor
and invokes `call.resume(ExtFunctionResult::Return(value), ...)`. A failed call
resumes with `ExtFunctionResult::Error(MontyException)`, so Python can catch it;
an uncaught exception deopts. `done()` is intercepted at the suspension and
returns immediately without resuming any following code.

The host refuses OS calls, unknown names and asynchronous futures. An AST pass
allows only `re`, `json` and `math` imports and rejects `eval`, `exec` and
`__import__`. All three allowed modules were exercised in a unit test. No
filesystem mounts, credentials, environment variables or network clients enter
the sandbox. Print output is disabled; `done(str)` is the answer channel.

## Execution and limits

The existing streamed lines feed a statement chunker. Ruff checks syntax rather
than counting punctuation inside strings. A complete statement waits for one
unindented lookahead line; `else`, `elif`, `except` and `finally` remain attached
to the preceding suite. Blank lines do not flush a block. Brackets, multiline
strings and backslash continuations stay buffered until complete. EOF flushes
the final statement. Compound statements wait until their full suite arrives.
If the model puts `language` after `program` in tool JSON, lines wait for the tag;
the normal language-first order retains generation/execution overlap.

A monotonic **60-second program wall deadline** covers incoming lines and browser
calls. Monty's VM feed/turn budgets are tightened to the remaining deadline
before every feed and resume, so CPU loops are bounded too. The VM heap limit is
**64 MiB**; source input is capped at **1 MiB**. Host browser trees and Rust parser
allocations are outside Monty's heap accounting. Re-entry starts a new program
and interpreter; variables persist between statements within one program only.

Source feeds are padded with preceding newlines so exceptions (including inside
functions defined by earlier feeds) retain original program line numbers.
Deopts contain the failing source statement and traceback. End without `done()`
is exactly `program ended without return`.

Actions and guards reuse the DSL executor's resolution, settling, dialog retry
and ten-second expect loop. Python executes browser calls sequentially; it does
not infer the DSL's independent parallel read segments.

| Function | Result |
|---|---|
| `navigate(url)`, `click(target)`, `fill(target, text, submit=False)`, `select(target, value)`, `key(name)`, `scroll(dy)` | `None` |
| `expect_url(glob)`, `expect_text(s, present=True)`, `expect(target, present=True)` | `None`, or an exception after waiting |
| `read(target)`, `read_re(pattern)`, `brief()` | string |
| `read_all(target)` | list of matching nodes' text, capped at 500 as in DSL |
| `read_lines(target)` | subtree nodes with `role`, `name`, `value`, `href`; missing value/href is `None` |
| `done(answer)` | ends the program with a string answer |

Targets remain DSL strings: `'link "Next"'`, `'button "Add" @2'`, `'e42'`.
`read_lines` omits nodes with no name, value or href, matching DSL line reads.
Registry entries carry a language tag (legacy entries default to DSL). Python
parameters are parsed string literals, including single quotes and escapes.
Bindings are re-encoded as literals, preventing goal arguments from injecting
Python source. Dynamic f-string contents are deliberately not parameterized.
Python ref literals are retained; unlike DSL, they are not canonicalized into
role/name targets when stored, so a stale ref deopts and falls back to the model.

## Files

| File | Change |
|---|---|
| `crates/program/src/python.rs` | Chunker, persistent Monty session, sandbox checks, typed host calls and errors |
| `crates/program/src/executor.rs`, `src/lib.rs` | Integrate Python methods and export chunker; remove two existing Clippy warnings |
| `crates/program/tests/executor.rs` | Structured read computation, error recovery, limits, allowed modules and streaming without repeated effects |
| `crates/program/Cargo.toml`, `Cargo.lock` | Monty/types and Ruff parser/AST dependencies |
| `crates/model/src/language_py.md` | Python system prompt and host function contract |
| `crates/model/src/language.md`, `src/lib.rs` | DSL language tag, prompt selection, tool schema and streamed language events |
| `crates/registry/src/lib.rs`, `Cargo.toml` | Backward compatible language tags and safely escaped Python literal parameters |
| `cli/src/main.rs`, `ops.rs`, `mcp.rs` | CLI `--lang`, MCP `language`, no-model dispatch |
| `cli/src/run.rs` | Language-aware replay, streaming dispatch, deopt instructions and storage |
| `bench/programs/python-smoke.py` | Model-free Chrome fixture covering every browser host function |
| `bench/python_compare.py` | Paired, registry-disabled comparison with raw durable results and tab cleanup |
| `README.md`, `docs/NEXT.md`, `docs/PYTHON.md` | Usage, implementation status and evidence |

## Verification

Commands run from `.worktrees/python-programs` after commits were pushed:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release
git diff --check
WEBJIT_CDP=http://127.0.0.1:19222 target/release/webjit --session python-programs --json program --lang py < bench/programs/python-smoke.py
WEBJIT_CDP=http://127.0.0.1:19222 target/release/webjit --session python-programs close
uv run bench/python_compare.py
```

The comparison script sets `WEBJIT_NO_REGISTRY=1`, `ANTHROPIC_MODEL=claude-sonnet-5-5`,
`WEBJIT_MODEL_FAST=claude-sonnet-5-5`, `WEBJIT_CDP=http://127.0.0.1:19222`, and session
`python-programs`, alternating `WEBJIT_LANG=dsl` and `py`. Each pair runs once; an
existing result is skipped rather than rerun. Pass requires executor success and
all substrings from `bench/tasks.json`, the existing benchmark's limited judge.
The raw records preserve answers and source so a human can audit that judge.


## Paired comparison (2026-11-02)

Model and implementation: `claude-sonnet-5-5`, source commit `803cfee` (binary
implementation `daf3b3e`; the next commit adds only the smoke input). No registry,
one run per task and language. Wall times below are webjit's wall time, excluding
process startup and final session-tab cleanup. Raw records:
[`bench/results/python-programs.jsonl`](../bench/results/python-programs.jsonl).

| Task | DSL pass | Calls | Wall s | Python pass | Calls | Wall s |
|---|---|---:|---:|---|---:|---:|
| hn-top | pass | 1 | 10.80 | pass | 2 | 15.14 |
| pypi | FAIL | 2 | 12.12 | pass | 1 | 3.62 |
| mdn | pass | 3 | 15.11 | pass | 1 | 12.19 |
| wiki-table | FAIL | 1 | 3.93 | FAIL | 1 | 6.43 |
| docs-dependencies | FAIL | 2 | 10.72 | pass | 2 | 9.47 |
| books-next | pass | 2 | 3.62 | pass | 1 | 3.37 |
| gh-repo | pass | 2 | 21.12 | pass | 2 | 5.98 |
| github-prs | pass | 1 | 4.74 | pass | 1 | 3.82 |

Python passed **7/8**, DSL **5/8**. Python used **11 calls / 60.02 s** versus
DSL's **14 calls / 82.16 s**. Python needed one call on **5/8**, falling short of
the requested **6/8** target. This result is retained without reruns or tuning
against the same tasks. One of the five one-call Python runs failed the judge
(`wiki-table`); four tasks both passed and used one call.

Python's three re-entries:

- `hn-top`: exploratory `print` loop with no `done()`.
- `docs-dependencies`: exploratory `print` of computed dependency text, no `done()`.
- `gh-repo`: called `json.dumps` without `import json` (uncaught `NameError`, line 7).

Both Wikipedia answers omitted `1991`. DSL's other failures were PyPI (returned
only the project description, missing version/date) and docs-dependencies
(failed heading lookup then returned the wrong count). The substring judge does
not establish full answer correctness, and one run per pair is not statistically
stable evidence.

Measured overlap was **3,434 ms Python** versus **594 ms DSL**, summed over the
eight tasks (`overlap_ms`: environment+model time minus phase wall time, clipped
at zero). Every Python task except `github-prs` recorded positive overlap; this
retains streamed execution, with no whole-program wait imposed by Monty. The
unit streaming test also confirms that a click executes before EOF and occurs
exactly once. Overlap is an approximate accounting metric, not a CPU trace.

The model-free Chrome smoke passed in **1.377 s**, **1,364 ms** environment time.
All 16 benchmark records report successful tab cleanup. The existing live MCP
stdio smoke also passed. Normal workspace tests passed **162 tests** with two
intentional ignores (the MCP smoke is run separately; the other regenerates the
corpus report). Strict Clippy and formatting checks passed.

Remaining limitations: the 6/8 one-call target is unmet, Python does not infer
parallel browser segments, dynamically computed f-string text is not registry
parameterized, and Python ref targets are not canonicalized on storage. DSL
remains the default. No Freestyle VM or snapshot was created for this Rust/CDP
work.


## Final integration checks

`main` advanced during this work with the variable-target/native-select runtime
change. It was merged into `python-programs` in `3a26757`, preserving both sets
of tests. Final workspace verification passed **173 tests**, plus strict Clippy.
The paired model results above remain from their recorded pre-merge snapshot;
they were not rerun after integration.

A model-free `while True: pass` program deopted at **60.006 s** with Monty's
`TimeoutError: feed time limit exceeded`; its tab was closed. Reproduce with:

```sh
printf 'while True:\n    pass\n' | WEBJIT_CDP=http://127.0.0.1:19222 target/release/webjit --session python-programs --json program --lang py
WEBJIT_CDP=http://127.0.0.1:19222 target/release/webjit --session python-programs close
WEBJIT_CDP=http://127.0.0.1:19222 cargo test -p webjit --test mcp -- --ignored
```

PR: [Programs: Python subset on Monty](https://git.harivan.sh/harivansh-afk/webjit/pulls/3).
The localhost SSH remote required `tea pr create --repo harivansh-afk/webjit`
to identify the repository; creation succeeded with that explicit slug.

After rebuilding the merged runtime, the full Chrome Python smoke passed again
in **1.393 s**, and the live MCP smoke passed again. A seeded Python registry
capability replayed a computed answer (`42`) with **zero model calls**,
`WEBJIT_LANG=dsl` and both model credential variables removed, confirming dispatch
uses the stored language tag. The temporary registry was removed and session
`python-programs` was closed after the checks.

## Page data and request recordings

Every attached page records Network requests for the current run. `webjit --json run`
and `webjit --json program` return `requests_path`, a private JSONL file under
`$XDG_DATA_HOME/webjit/runs/` (default `~/.local/share/webjit/runs/`).
`webjit requests --session NAME` prints the latest run's JSONL, even after closing
its tab. Each row uses the [JIT recording format](JIT.md): request, response,
relative millisecond timing and the most recent action mark (one-based index,
kind, target). Initial load has a null action. Redirect hops have separate rows.
Cookie and authorization header values are `<redacted>` in both directions.
Requests without a received response have `status: 0` and `mime: ""`.
JSON and HTML bodies are retained only below 1 MiB; unavailable, oversized and
other bodies are null with `body_truncated: true`. `size` is CDP's encoded
transfer size; the decoded body also has a strict 1 MiB limit. Body retrieval
has a three-second deadline, and final flushing is bounded to four seconds;
unavailable or late bodies remain marked truncated. The `recording` profile
span reports persistence time. Unicode line separators are escaped in JSONL.

| Function | Result |
|---|---|
| `requests(filter=None)` | List of dicts: `url`, `method`, `status`, `mime`, `size`, `action` (index or `None`), `body`. JSON bodies are parsed. Optional string filter matches a URL substring. Only this run and page are included. |
| `fetch(url, method="GET", body=None, headers=None, allow_write=False)` | `{"status": int, "body": parsed_json_or_text}` using page credentials. Relative URLs resolve against the page URL. Cross-origin URLs and redirects are refused. Non-GET/HEAD methods require explicit `allow_write=True`. A dict/list body is JSON encoded; headers are a dict of strings. |
| `js(expr)` | Evaluates a page expression, awaiting promises. JSON-compatible values round-trip; other values, non-finite numbers and cycles become strings. |

```python
endpoints = requests('/api/search')
result = fetch('/api/search?q=shoes')
assert result['status'] == 200
done(str(result['body']))
```

A `data: N json endpoints (...)` hint in the brief signals when `requests()`
can expose data already loaded by the site. `js()` runs page JavaScript with
page privileges; use read expressions for inspection. These host calls are
bounded by the existing program deadline. They are not sandboxed pure reads.

DSL equivalents store JSON text for `{var}` substitution:
`requests rows = "/api/"` (empty filter allowed), `fetch result = "/api/search"`
(GET only), and `js value = "document.title"`. Use Python for structured data,
custom fetch methods, headers or bodies.

The brief’s `data:` hint is opt-in with `WEBJIT_BRIEF_DATA=1` (default off).
Recording and `requests()`/`fetch()`/`js()` remain available without the flag.
The default planner prompt is unchanged.

## Compiled site SDK runtime

Python goal runs load the session host's local `sdk.monty.py` when a sibling
`sdk.py` exists in `~/.local/share/webjit/atlas/<host>/`. Regenerate without model calls:

```sh
uv run --project jit python -m jit.generate --target monty
```

Normal atlas compilation now emits both targets. The CPython `sdk.py` is preserved. Monty 1.4 supports dataclasses and annotations,
but rejects exception inheritance; large literal schemas also exceed its parser
nesting limit. The Monty target uses ordinary methods on `site`, lists of dicts,
`ValueError` deopts and JSON-decoded metadata. Pagination generators are not exposed
by this target. Every call validates the full response schema before returning rows;
the host independently checks the returned rows against the live fetched response.
HTML endpoints use an inert browser DOMParser lift with main landmarks, headings,
links, span-expanded tables and text blocks. External observed origins remain subject
to browser CORS. Replay restricts origin, endpoint path, method and request body;
GraphQL operations remain fixed to the compiled query while variables may change.

`WEBJIT_BRIEF_SDK=1` adds up to 600 characters of SDK signatures/documentation after
`structure:`. Before planning, one Decisions choice question selects a function or
`none`; a function with p > 0.6 is placed first and recommended for data, with UI
reserved for the rest. Run JSON includes `routing: {function, p}` when selected and
`sdk_invoked` (attempted SDK fetches). Routing failures abstain. `WEBJIT_SDK=0` disables
loading for controlled comparisons. The existing default DSL prompt is unchanged;
brief SDK hints, data hints and verification remain off by default.

Python programs declare `require("constraint")` and finish with
`done(answer, proved={"r1": "read1", "r2": "sdk1", "r3": "g1"})`.
IDs refer to host-recorded reads, successful SDK results and passed expect guards,
numbered independently in call order. A proof is required for every declared
requirement; empty results and evidence from earlier programs cannot prove it.
`WEBJIT_VERIFY=1` also requires declarations and sends Python returns through the same
Decisions verifier/re-entry path as DSL. Programmatically computed answers remain
allowed. Python navigation in goal runs uses the DSL guessed-URL rule, including
URLs actually returned in structured reads and validated SDK results.


### SDK repair diagnostics and frozen atlases

`WEBJIT_ATLAS_DIR` selects an atlas root (default `~/.local/share/webjit/atlas`). The
loader binds recorded endpoint metadata to a Monty-compatible `site` namespace,
accepting pass-three `sdk_monty.py` or the earlier `sdk.monty.py` marker without
rewriting either. CPython-only generators are not exposed.

With `WEBJIT_BRIEF_SDK=1`, the initial brief includes up to 400 characters of worked
examples after SDK signatures. Examples require an endpoint's `answerable.p >=
0.9` and a matching successfully replayed call in `answerability.json`. Arguments
and the first row come from that recording, and are labeled as recorded output.
They are not evidence for the current run.

Schema changes no longer abort SDK calls. Returned row dictionaries carry
`_schema_warning`; run JSON also contains `sdk_warnings`. Empty results remain
empty and their warning is recorded in JSON. Host-backed proof still comes only
from the actual fetched response. Non-JSON/non-HTML bodies remain errors.
Missing arguments report the complete signature and example values. HTTP errors
report status and at most 200 body characters; browser network refusals report
status/body as unavailable and list this site's observed origins.

`sdk_events` records function, arguments, returned row count, schema warning,
HTTP status when available, and failure class. A successful SDK call means it
returned rows, not that those rows answered the goal or passed the verifier.
