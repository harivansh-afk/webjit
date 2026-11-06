# First-visit JIT integration

The synchronous Rust APIs are exported at the crate root:

```rust,ignore
webjit_jit::inline_functions(&records, &url) // Vec<FunctionBrief>
webjit_jit::brief_section(&url, &records, 1500) // complete sdk: section, or empty
webjit_jit::prefetch_section(&url, &records, 1500) // identical hook/prefetch entry
```

`FunctionBrief` has `id`, `name`, `signature`, `row_fields` and `example`.
The root-specific `_at` variants support isolated callers/tests. The default root
is the same atlas root used by `Sdk::from_user_dir`. No model, subprocess or Tokio
runtime is involved. Compilation considers the newest 256 records for the current
page origin, at most 24 accepted records, at most 384 KiB of request plus response
body per record and 512 KiB of bodies in total. Oversized/incomplete bodies cannot
provide schemas. Atlas JSON
reads are capped at 8 MiB, including already cached platform metadata. Compilation
uses a nonblocking host lock; a busy compiler leaves already published functions
available. Host artifacts use the detached compiler's formats and atomic file
writer. Inline registration also fingerprints the visit so `Sdk::load` merges
existing platform functions immediately. Detached ingest still publishes/refines
shared platform definitions after the run.

The shared `cli/src/brief.rs::page` formatter now flushes recording through
`surface.requests(None)`, snapshots current-session rows, and renders
`webjit_jit::brief_section(..., 500)` first. It then passively collects hydration
and JSON-LD records, persists their source snapshots, ranks them, and appends
`webjit_sources::brief_section` in the remaining space. Both sections together,
including labels, stay within 700 Unicode characters. Sitemaps are not fetched
by look. SDK publication happens before detached ingest or same-visit programs.

`cli/src/ops.rs::look` already calls this formatter after navigation/settling and
on fallback briefs. No ops hunk is needed, leaving the parallel registry `reuse:`
section independent. `cli/src/hook.rs::prompt` delegates to look and inherits it.
Other prefetch callers can use `prefetch_section` with flushed session records.

Keep the recording mutex only while taking the snapshot; compilation does disk
I/O. The caller can use `spawn_blocking` in a long-lived async server. A platform
identity on an unknown host is established from its passive current visit, never
from a hostname guess. An example is emitted only when the complete line fits the
character budget; Unicode is counted in characters.

The CLI's `ChromeSurface::sdk_fetch` now calls
`webjit_program::sdk_fetch::fetch(&self.page, ...)`. Direct `Page::fetch_options`
in the CDP crate is a legacy path retained for existing callers and is not the
hardened transport. Both the Python `fetch` host and compiled `site` calls flow
through `ChromeSurface::sdk_fetch`. The ignored `solid_browser` tests use that
same Rust transport entry and a look-equivalent first-brief function. The
write-contract acceptance transcript also records a real fresh-data CLI look.
