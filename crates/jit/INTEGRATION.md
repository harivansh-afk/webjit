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
page origin, at most 24 accepted records, at most 192 KiB of request plus response
body per record and 512 KiB of bodies in total. Oversized/incomplete bodies cannot
provide schemas. Atlas JSON
reads are capped at 8 MiB, including already cached platform metadata. Compilation
uses a nonblocking host lock; a busy compiler leaves already published functions
available. Host artifacts use the detached compiler's formats and atomic file
writer. Inline registration also fingerprints the visit so `Sdk::load` merges
existing platform functions immediately. Detached ingest still publishes/refines
shared platform definitions after the run.

The brief/ops wiring is intentionally owned by the parallel job. Exact insertion
points in this checkout:

1. `cli/src/ops.rs`, `Ops::look`: after the optional `s.navigate`/`s.settle` block,
   immediately before `let brief = crate::brief::page(&s).await?`. Flush recording,
   snapshot only rows whose `session == s.page.session`, then call
   `webjit_jit::inline_functions(&records, &s.url().await?)`. This publishes the
   SDK before the existing brief's `Sdk::from_user_dir` lookup and before
   `crate::jit::finish` launches detached ingest. Apply the same preparation before
   any fallback brief return in that function.
2. Preferred shared rendering point: `cli/src/brief.rs`, `page`, immediately after
   `surface.requests(None).await?` (which already flushes recording). Snapshot
   current-session rows, call `webjit_jit::brief_section(&tree.url, &records, 1500)`
   and replace the existing `text.push_str("\nsdk:")` plus loader loop with that
   section. This gives signatures, row fields and an example without duplicate
   SDK blocks. It also covers program/fallback briefs that use this formatter.
3. `cli/src/hook.rs`, `prompt` already invokes `look URL --task TASK`; it inherits
   the shared path without a second compile. A separate in-process prefetch caller
   can call `prefetch_section` after flushing and taking the same session snapshot.
   Do not call it before document/response bodies are available.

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
same Rust transport entry and a look-equivalent first-brief function; they do not
claim that the parallel CLI brief wiring is installed.
