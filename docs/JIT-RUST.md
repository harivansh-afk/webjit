# Local atlas compiler

The compiler is part of `webjit`. It never calls a model or reads provider
credentials. `jit ingest <requests.jsonl>` and `jit compile <directory>` turn
recorded responses into per-host URL templates, response schemas, and typed
Python functions. Browser programs call them as `site.function(...)`.

Compilation retains atlas identities, endpoint/schema metadata, SDK source
variants (`sdk.py` and `sdk.monty.py`), and the `sdk_brief.md` readiness contract.
Model label probabilities, field labels, label caches and `labels.json` are no
longer produced or consulted. Existing function and argument names survive
incremental ingestion. New names come from resource paths, GraphQL operation
names and query keys, with deterministic collision suffixes. Row names preserve
the response fields; docstrings describe fields and arguments.

## Replay eligibility

A response must contain a detectable JSON row array or object payload, or an
existing HTML lift. The request must be GET or a parsed GraphQL query. The shared
`graphql-parser` check rejects mutations, subscriptions, malformed operations,
ambiguous selection and unproven persisted operations. GraphQL GET operations are
pinned in the URL; only their variables become arguments. Ordinary POST reads
are refused regardless of historical safety labels.

Mechanical URL and operation word checks exclude authentication, account,
commerce, writes, telemetry, analytics, beacons and advertising. Checks include
camelCase, encoded paths and action/operation query values. A generalized route
cannot conceal an unsafe observed path. Runtime authorization also checks the
concrete replay path and pins the GraphQL operation before sending anything.
Only recorded origins are eligible.

## HTTP transport

Both the program's `fetch()` host function and compiled SDK functions use the
webjit process's reqwest client. Standard CDP `Network.getCookies` supplies the
current cookies for each target URL, including HttpOnly cookies. The current
page supplies its User-Agent, Origin and Referer. Requests do not execute page
JavaScript and require no custom browser fetch command or CORS response headers.

Each redirect is checked against the allowed atlas/browser-observed origins
before it is sent; credentials are looked up again for that target and sensitive
application headers are stripped across origins. Non-GET/HEAD requests require
`allow_write` (compiled GraphQL queries are separately authorized). Reads have a
1 MiB response limit, a 30-second request timeout and at most ten redirects.
Process-side responses join the recording, but cannot grant new observed origins.

## Exploration and ingestion

`webjit explore` follows static HTML links with same-origin GETs only. It never
opens an interactive page, executes scripts, submits forms, chooses search terms,
or follows off-origin redirects. Traversal uses sorted URLs, at most 16 requests,
a queue of at most 64 links, five seconds per request including body consumption,
and the same 1 MiB body limit. It explores public pages without importing browser
cookies. Dynamic sites are learned by recording a caller-authored program.

Post-program ingest remains a detached invocation of the same executable, bounded
at 90 seconds. Ingest failure does not change the program result. Successful
ingest deletes raw retained recordings; failures keep the newest 20 runs. Atlas
writes remain locked per host, atomic per file, with `sdk.py` published last.
The warm-answer pipeline and the `jit answer`/`jit phrase` commands are removed.
The host agent chooses functions and interprets their fresh results.

## Verification

Hermetic tests cover JSON, HTML, GraphQL and cursor fixtures. Goldens check both
SDK variants and full atlas files byte for byte, including repeated compilation.
Schema differential tests retain 100 sample sets. Safety tests cover write and
telemetry paths, GraphQL GET/POST mutations, concrete argument paths and origin
boundaries. Credentials do not affect compiler output or test behavior.

The ignored `cookie_authenticated_cross_origin_program_and_sdk` test requires
`WEBJIT_CDP` pointing at a disposable stock Chromium. It starts two loopback
servers: A's page script calls B, which requires an HttpOnly cookie and returns
no CORS headers. It proves that browser fetch fails CORS, records a successful
process-side program fetch, ingests it, and runs a fresh program using `site` and
`fetch()`. It also checks write refusal, oversized responses and refused redirects.
It never uses a public server or provider credential.

## Acceptance on Spark, 2026-11-06

All commands below exited successfully on `jit-local`, based on the parallel
provider-removal commit `8f79587`:

| Command | Result |
| --- | --- |
| `cargo build --release` | Passed |
| `cargo test --workspace --release` | 148 passed, 9 ignored |
| `OPENAI_API_KEY=bogus cargo test --workspace --release` | 148 passed, 9 ignored |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| `cargo fmt --all --check` | Passed |
| `WEBJIT_CDP=http://127.0.0.1:19223 OPENAI_API_KEY=bogus cargo test -p webjit-jit --release --test browser -- --ignored --nocapture` | 1 passed |

Both `webjit jit compile` and `webjit jit ingest` generated callable functions for
all four recordings, without a key and with a bogus key. Repeating either command
without a key produced byte-identical `endpoints.json`, `sdk.py`, `sdk.monty.py`
and `sdk_brief.md` files. The emitted signatures were:

```python
# json
search_items(item_id: int, page: int, q: str) -> list[SearchItemsRow]
# html
detail_article() -> list[DetailArticleRow]
# graphql
search(q: str) -> list[SearchRow]
# cursor
list_cursor_size(token: str, size: int) -> list[ListCursorSizeRow]
```

The separate manual CLI run used stock Chrome `149.0.7827.114`, an isolated XDG
profile and loopback servers on two different origins. B set an HttpOnly cookie
and returned no CORS headers. The page's browser fetch failed CORS. A recording
program's host `fetch()` returned revision 3; detached ingest generated the API;
a fresh program's compiled `site` call returned revision 4 and direct `fetch()`
returned revision 5. Server logs confirmed the cookie, page Origin/Referer and
Chrome User-Agent on the process requests. Static exploration issued one GET and
did not execute the page's script. `webjit browser stop` reported `running: false`
after both the manual run and the ignored test. Port 19222 was never used.

`rg -i 'decisions|openai|gpt-6' crates cli` matched only captured webpage text in
five existing lift fixtures (`apnews`, `bbc`, `hn-front`, `hn-comments`, and
`rust-book`). Those are inert parser inputs, not provider integrations. Excluding
fixture directories yields zero matches. No provider or verification crate
remains in the workspace. This atlas commit does not modify `cli/src/run.rs` or
`crates/model`; their deletion comes from the separate parallel commit.
