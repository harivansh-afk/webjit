
## Invariants and findings

- Every checked-in fixture is loaded through `tree_from_raw`; the manifest must account for every fixture file. Each capture is below 8,000,000 bytes.
- Both compact modes must be nonempty and fit 6000 characters plus their URL/title header. Role checks parse the role position, avoiding false positives from page text containing words like `none`. Synthetic refs at or above e1000000 must never appear as refs. Interactive mode must preserve a button/link/textbox/combobox when present in the source tree. Line prose must retain HTTP link URLs when present.
- Prose must omit `[hasPopup` flags and introduce no adjacent repeated sequence of four or more words. The original unconditional repetition invariant was too broad: Books to Scrape repeats a title in its breadcrumb, image alt and heading; BBC repeats image descriptions; DuckDuckGo repeats a result title; PyPI repeats Python classifiers; Python's iterator documentation deliberately repeats `A B C D`. The narrowed check permits a repeated sequence only if that exact adjacent repetition already occurs in the tree's leaf-name stream. It excludes aggregate parent names from this justification and scans across line boundaries as well as within lines.
- Real table rows, including column/row headers, must appear with nonempty cell prose joined by ` | `. Cell-internal block newlines become spaces. Nested rows may be embedded within an outer row, so the check matches the complete joined row in the prose rather than demanding a standalone line for nested rows.
- **Fixed in core:** table rows previously used `text()`, which concatenated aggregate cell/link names and their text children. Hacker News immediately failed row validation. Rows now use each cell's `prose()`, retaining the existing name deduplication and joining cells with ` | `.
- **Fixed in core:** MDN's `DisclosureTriangle` and docs.rs's `term` emitted their aggregate accessible name followed by the same child text. These two container roles now use the existing descendant-text path. The corpus passes without deleting genuine repeated page content. No lifter changes were needed.
- No budget, synthetic-ref, dropped-role, interactive-control, popup-flag or link-URL failures were found.

## Capture and validation commands

From `.worktrees/corpus`:

```sh
cargo build --release
uv run --no-project scripts/capture-corpus.py
cargo fmt
cargo test -p webjit-lift --test corpus -- --nocapture
cargo test -p webjit-lift -- --ignored corpus_report
cargo test --workspace
cargo clippy --workspace -- -D warnings
cargo fmt --check
git diff --check
git push -u origin corpus
```

The capture script runs `WEBJIT_SESSION=corpus target/release/webjit --background open <url>` followed by `snapshot --raw`, validates size/content, writes the raw JSON unchanged, and closes the session in a `finally` block. The release binary was built once before capture. Initial corpus tests exposed the failures described above; after the minimal core fixes all 32 pages pass. The report test is intentionally ignored in routine tests because it rewrites this document.

The Linux AX capture exceeded 8 MB and was discarded; no login or bot-wall pages were retained. Captured pages require no network or running browser during tests. Main-frame AX snapshots do not test child-frame document traversal, and no controls were activated during capture. Nothing was merged into main.

Final validation: `cargo test --workspace` passed 132 tests with zero failures and one intentionally ignored report generator. `cargo test -p webjit-lift -- --ignored corpus_report` passed the report generator. `cargo clippy --workspace -- -D warnings`, `cargo fmt --check`, and `git diff --check` all exited 0. Capture was executed as `uv run --no-project /tmp/webjit-capture-corpus.py`; the identical script is checked in at `scripts/capture-corpus.py` for reproduction.
