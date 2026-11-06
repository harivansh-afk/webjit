# jit-solid acceptance — 2026-11-06

First-visit compilation, browser-session HTTP transport, schema recovery and write
guards are implemented in Rust. The first brief publishes callable atlas artifacts
without invoking detached ingest. Auth header values remain in session memory;
atlas header metadata contains names and SHA-256 hashes.

## Required checks

| Exact command | Result |
| --- | --- |
| `cargo build --release` | Exit 0 |
| `cargo test --workspace --release` | Exit 0; 247 passed, 0 failed, 82 ignored across workspace targets |
| `cargo clippy --workspace --all-targets -- -D warnings` | Exit 0 |
| `cargo fmt --all` | Exit 0 |
| `cargo fmt --all --check` | Exit 0; no output |
| `git diff --check` | Exit 0; no output |

The existing Cargo warning that `cli/src/main.rs` is used by both `webjit` and `wj`
remains. Clippy reports no lint failures. The 82 ignored tests were excluded from
the hermetic run; the four acceptance tests below were explicitly run separately.

## Offline transport tests

All 41 named tests in `webjit_program::sdk_fetch::tests` passed in the release
workspace run. HTTP responses come from a Rust loopback server; CDP is mocked.
The HTTP/2 case sends real h2c requests through the same transport using test-only
prior knowledge. Cookie predicate cases additionally check domain/subdomain,
path, Secure, expiry, HttpOnly and first-party SameSite selection directly.

```text
auth_403_falls_back_to_same_origin_page_fetch
auth_419_refreshes_csrf_from_session_storage
auth_refreshes_bearer_from_storage
binary_returns_size_and_type_without_bytes
body_timeout_retries_get_once
brotli_decoded
charset_windows_1252
chunked_decoded
compressed_response_cap_counts_decoded_bytes
cookies_domain_and_subdomain
cookies_expired
cookies_http_only_and_same_site_first_party
cookies_looked_up_for_exact_url_every_call
cookies_path_boundary
cookies_secure
deflate_decoded
duplicate_write_refused_unless_again
graphql_parser_query_mutation_persisted_hash_and_typed_variables
gzip_decoded
headers_match_browser_and_page
http2_transport
invalid_utf8_has_explicit_marker
json_html_and_text
no_content_204_and_not_modified_304
non_2xx_preserves_diagnostic_body
post_graphql_auth_failure_is_not_retried
redirects_hop_cap
redirects_observed_origin_strips_auth_and_cross_host_cookies
redirects_refuse_unobserved_origin_before_send
redirects_same_origin_final_url
replay_page_auth_csrf_requested_with_and_api_keys
response_cap_has_explicit_truncation
schema_drift_is_structured_and_disables_host
set_cookie_expiry_max_age_domain_and_default_path
set_cookie_session_coherence
timeout_retries_get_once
transient_http_failure_retries_only_get
write_auth_failure_is_never_retried_or_refreshed
write_redirect_returns_change_without_following
write_result_reports_change_and_cookies
writes_never_retry_timeout_or_auth
```

Nine inline compiler tests also passed, covering publication, budgets (including
oversized cached atlas files), platform union, header redaction, write exclusion,
disable persistence, suppression of platform fallback after local drift, and
learning a new row path after a normal browser recording. Three program tests
passed for non-replayability, duplicate writes/`again`, per-run reset, and refusal
of registry writes before sending.

## Stock Chromium acceptance

Stock `chromium` on PATH reported `Chrome/149.0.7827.114`. Its owned browser used
port **19223** and an isolated profile within this worktree. Port 19222 was never
used. These were the environment and commands:

```sh
export XDG_DATA_HOME=$PWD/.local/data
export XDG_STATE_HOME=$PWD/.local/state
export XDG_RUNTIME_DIR=$PWD/.local/run
mkdir -p "$XDG_DATA_HOME" "$XDG_STATE_HOME" "$XDG_RUNTIME_DIR"
WEBJIT_CHROMIUM=/run/current-system/sw/bin/chromium target/release/webjit browser start --headless
WEBJIT_CDP=http://127.0.0.1:19223 cargo test --workspace --release --test solid_browser -- --ignored --nocapture --test-threads=1
target/release/webjit browser stop
```

Result: **4 passed, 0 failed** in 4.44 seconds after compilation. This consists of
the three requested proofs and the five-page timing test. Each proof uses a fresh
temporary atlas; no detached ingest runs. The owned browser was stopped afterward.

### 1. Wikipedia: first brief, same-visit program

URL: `https://en.wikipedia.org/w/index.php?title=Special%3ASearch&search=Rust+programming&ns0=1`

The normal search document returned HTTP 200. The look-equivalent path flushed
the current session recording and called `brief_section_at` on an empty atlas.
The very first brief contained this section, compiled and persisted in **43.069 ms**:

```text
sdk:
  site.search_index_php(ns0: int, search: str, title: str) -> list[SearchIndexPhpRow]; rows {title:str | None,headings:list | None,links:list | None,tables:list | None,text_blocks:list | None}; e.g. site.search_index_php(ns0=1, search='Rust programming', title='Special:Search')
```

The same visit immediately loaded that atlas and executed:

```python
rows = site.search_index_php(1, 'Rust programming', 'Special:Search')
assert len(rows) > 0
assert 'Wikipedia' in rows[0]['title']
done(rows[0]['title'])
```

```text
RESULT status=Done answer=Rust programming - Search results - Wikipedia reason=
```

### 2. Bearer SPA: replay, storage refresh, real in-page fallback

The Rust SPA server stores a simulated bearer in localStorage and installs a
fetch interceptor that attaches it to XHR. The recorder captures the header.
The first brief exposes `site.list_items()`; its first program returns revision 1.

```text
REPLAY_PROGRAM
rows = site.list_items()
assert rows[0]['revision'] == 1
done(str(rows[0]['revision']))
RESULT status=Done answer=1 reason=
```

The server then requires revision 2 and localStorage changes without issuing a
new page XHR. Process replay receives 401, rereads storage via CDP and answers:

```json
{"status":200,"url":"http://127.0.0.1:42423/items","body":{"items":[{"title":"SPA item","revision":2,"request":4}]},"content_type":"application/json","transport":"process-storage-refresh","protocol":"HTTP/1.1","truncated":false,"bytes_read":57,"encoding_errors":false,"redirects":0,"retries":0,"set_cookie_applied":0,"set_cookie_errors":[]}
```

```text
REFRESH_PROGRAM
rows = site.list_items()
assert rows[0]['revision'] == 2
done(str(rows[0]['revision']))
RESULT status=Done answer=2 reason= hits=5
```

The server next requires revision 3. The token moves to an opaque storage key
that inference cannot map, while the page interceptor still knows its location.
The real `Runtime.evaluate` fetch fallback returns:

```json
{"status":200,"url":"http://127.0.0.1:42423/items","body":{"items":[{"title":"SPA item","revision":3,"request":7}]},"content_type":"application/json","transport":"page-fetch","truncated":false,"bytes_read":57,"set_cookie_applied":0,"set_cookie_managed_by_browser":true}
```

Assertions verify that none of the three simulated token values occurs in atlas
metadata and that the persisted headers contain SHA-256 redaction markers.

### 3. Set-Cookie coherence

A process-side GET returns an HttpOnly, SameSite=Strict cookie. Chrome accepts
`Network.setCookie`; both the page's subsequent fetch and the next process fetch
send the cookie. `document.cookie` cannot see the HttpOnly cookie (asserted).

```json
{"status":200,"url":"http://127.0.0.1:37493/seed","body":{"seeded":true},"content_type":"application/json","transport":"process","protocol":"HTTP/1.1","truncated":false,"bytes_read":15,"encoding_errors":false,"redirects":0,"retries":0,"set_cookie_applied":1,"set_cookie_errors":[]}
```

```text
PAGE_FETCH {"coherent":true}
```

```json
{"status":200,"url":"http://127.0.0.1:37493/cookie","body":{"coherent":true},"content_type":"application/json","transport":"process","protocol":"HTTP/1.1","truncated":false,"bytes_read":17,"encoding_errors":false,"redirects":0,"retries":0,"set_cookie_applied":0,"set_cookie_errors":[]}
```

## Inline timing on five real pages

Each measurement starts with an empty temporary atlas. Milliseconds include HTML
lifting, schema/function generation, atomic atlas publication and SDK loading;
they exclude navigation and waiting for recording bodies. All five are below
the 150 ms target.

| Page | Milliseconds | Functions emitted |
| --- | ---: | ---: |
| en.wikipedia.org, search `Rust programming` | 40.196 | 1 |
| news.ycombinator.com/ | 103.020 | 1 |
| example.com/ | 18.738 | 1 |
| www.rust-lang.org/learn → rust-lang.org/learn/ | 26.863 | 2 |
| httpbin.org/json | 22.295 | 1 |

## Insertion points and scope

The brief wiring belongs to the parallel job and remains unmodified here.
[INTEGRATION.md](../../INTEGRATION.md) provides the exact Rust calls, recording
snapshot requirements and hook/prefetch path:

- `cli/src/ops.rs:134`: prepare inline functions immediately before
  `crate::brief::page(&s)`, after navigation/settling; include fallback brief paths.
- `cli/src/brief.rs:23`: preferred shared integration, after `surface.requests`
  flushes bodies; replace the existing SDK renderer with `brief_section`.
- `cli/src/hook.rs:132`: already delegates to `look --task`; it inherits that path.
  Separate callers can use `prefetch_section` directly.

`python.rs` has only four logical changes for the fidelity job to reconcile:
line 315 adds `again`; line 486 rejects incomplete SDK responses; lines 614–632
resolve the request URL and apply registry/write/idempotency guards; lines 967–979
remove replay proof and continuation eligibility after a write. The CLI fetch
call-site change is `cli/src/surface.rs:463–476`.

`ops.rs`, `mcp.rs`, `hook.rs`, and `bench/` are unchanged. Necessary dependency and
module declarations accompany the owned Rust modules. The legacy CDP
`Page::fetch_options` API is retained; the hardened path is
`webjit_program::sdk_fetch::fetch`, used by the CLI's direct fetch and SDK calls.
Unproven hash-only GraphQL operations require the write flag. Automatic retries
and auth recovery after an HTTP failure are GET-only; POST queries preserve the
error body for the caller to handle.
