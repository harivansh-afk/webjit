# Page corpus

Captured with the worktree release binary against Chrome on port 19222, in a dedicated background `WEBJIT_SESSION=corpus` tab; the tab was closed after capture. No login or model calls. Raw fixtures contain public page content and CDP accessibility metadata. Captures are point-in-time observations, not live-site assertions. Iframe fixtures cover the main-frame iframe node; `getFullAXTree` does not recursively capture child-frame documents. Dynamic loading is captured before pressing Start.

Regenerate: `cargo test -p webjit-lift -- --ignored corpus_report`

Characters are Unicode scalar values; tokens are chars/4 (rounded up). Both compact modes use a 1500 token budget. Landmarks count main/navigation/banner/contentinfo/search/form. Tables count real `table` roles; lists count `list` roles.

| Fixture | URL | Bytes | Raw AX nodes | Tree nodes | Compact chars | Est. tokens | Interactive chars | Landmarks | Tables | Lists |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| hn-front | https://news.ycombinator.com/ | 623919 | 1607 | 952 | 4097 | 1025 | 3967 | 1 | 1 | 0 |
| hn-comments | https://news.ycombinator.com/item?id=8863 | 1577022 | 3880 | 1470 | 5375 | 1344 | 5183 | 1 | 1 | 0 |
| wiki-short | https://en.wikipedia.org/wiki/Hello,_world | 1738893 | 4587 | 2219 | 5995 | 1499 | 5973 | 14 | 1 | 31 |
| mdn-flatmap | https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array/flatMap | 1197010 | 3393 | 1743 | 5930 | 1483 | 5896 | 7 | 2 | 16 |
| docsrs-serde | https://docs.rs/serde/latest/serde/ | 241315 | 635 | 354 | 5849 | 1463 | 4939 | 4 | 0 | 9 |
| pypi-httpx | https://pypi.org/project/httpx/ | 536995 | 1520 | 786 | 5945 | 1487 | 5943 | 12 | 0 | 23 |
| github-repo | https://github.com/rust-lang/rust | 860536 | 2113 | 982 | 5949 | 1488 | 5974 | 8 | 1 | 11 |
| github-issues | https://github.com/rust-lang/rust/issues | 923635 | 2424 | 1014 | 5960 | 1490 | 5973 | 14 | 0 | 14 |
| github-issue | https://github.com/rust-lang/rust/issues/1 | 675763 | 1791 | 660 | 5622 | 1406 | 4828 | 7 | 0 | 7 |
| duckduckgo | https://duckduckgo.com/?q=rust&ia=web | 477456 | 1262 | 592 | 5943 | 1486 | 5948 | 4 | 0 | 16 |
| internet-login | https://the-internet.herokuapp.com/login | 26579 | 67 | 28 | 1267 | 317 | 737 | 1 | 0 | 0 |
| internet-dropdown | https://the-internet.herokuapp.com/dropdown | 14536 | 35 | 17 | 816 | 204 | 659 | 0 | 0 | 0 |
| internet-checkboxes | https://the-internet.herokuapp.com/checkboxes | 15062 | 39 | 17 | 736 | 184 | 528 | 1 | 0 | 0 |
| internet-tables | https://the-internet.herokuapp.com/tables | 111995 | 290 | 188 | 3850 | 963 | 2119 | 0 | 2 | 0 |
| internet-dynamic_loading-2 | https://the-internet.herokuapp.com/dynamic_loading/2 | 15770 | 41 | 16 | 845 | 212 | 588 | 0 | 0 | 0 |
| internet-inputs | https://the-internet.herokuapp.com/inputs | 14787 | 38 | 15 | 666 | 167 | 476 | 0 | 0 | 0 |
| internet-iframe | https://the-internet.herokuapp.com/iframe | 53465 | 118 | 60 | 2193 | 549 | 1471 | 1 | 0 | 0 |
| books-list | https://books.toscrape.com/ | 504128 | 1403 | 662 | 5870 | 1468 | 5812 | 23 | 0 | 5 |
| books-product | https://books.toscrape.com/catalogue/a-light-in-the-attic_1000/index.html | 67126 | 180 | 86 | 3137 | 785 | 942 | 2 | 1 | 1 |
| crates-search | https://crates.io/search?q=serde | 277348 | 746 | 414 | 5980 | 1495 | 5979 | 6 | 0 | 26 |
| wiki-long | https://en.wikipedia.org/wiki/History_of_computing | 3342527 | 8797 | 4167 | 5942 | 1486 | 5926 | 14 | 1 | 46 |
| bbc | https://www.bbc.com/ | 1280853 | 3156 | 1102 | 5992 | 1498 | 5944 | 7 | 0 | 3 |
| apnews | https://apnews.com/ | 1561422 | 4035 | 1268 | 5823 | 1456 | 5879 | 3 | 0 | 28 |
| usa-gov | https://www.usa.gov/ | 226851 | 585 | 273 | 5992 | 1498 | 5986 | 8 | 0 | 7 |
| example | https://example.com/ | 15726 | 39 | 15 | 1273 | 319 | 165 | 0 | 0 | 0 |
| rust-book | https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html | 999953 | 2780 | 1400 | 5970 | 1493 | 5992 | 3 | 0 | 28 |
| w3c-tables | https://www.w3.org/WAI/tutorials/tables/ | 266491 | 704 | 383 | 5983 | 1496 | 5780 | 11 | 0 | 16 |
| httpbin-forms | https://httpbin.org/forms/post | 44094 | 90 | 49 | 1411 | 353 | 996 | 1 | 0 | 0 |
| internet-nested-frames | https://the-internet.herokuapp.com/nested_frames | 2059 | 5 | 3 | 151 | 38 | 125 | 0 | 0 | 0 |
| internet-status | https://the-internet.herokuapp.com/status_codes | 26940 | 71 | 35 | 1657 | 415 | 966 | 0 | 0 | 1 |
| quotes | https://quotes.toscrape.com/ | 136807 | 381 | 195 | 4242 | 1061 | 4242 | 2 | 0 | 1 |
| python-docs | https://docs.python.org/3/library/itertools.html | 4365024 | 14027 | 7019 | 5938 | 1485 | 5886 | 8 | 3 | 5 |

## Largest pages

By raw fixture bytes:

- python-docs: 4365024 bytes
- wiki-long: 3342527 bytes
- wiki-short: 1738893 bytes
- hn-comments: 1577022 bytes
- apnews: 1561422 bytes

## Pages with no main landmark

hn-front, hn-comments, duckduckgo, internet-login, internet-dropdown, internet-checkboxes, internet-tables, internet-dynamic_loading-2, internet-inputs, internet-iframe, books-list, books-product, example, httpbin-forms, internet-nested-frames, internet-status, quotes

## Skipped pages

- https://en.wikipedia.org/wiki/Linux: raw fixture exceeds 8 MB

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

## Annotated page content source

`Page.getAnnotatedPageContent` was called through `webjit_cdp::Page::cmd` against
Chrome 149 on `http://127.0.0.1:19222`, with
`{"includeActionableInformation":true}`. The exact return shape is
`{"content":"<base64>"}`: **binary protobuf encoded as a JSON string, not a
JSON-ified protobuf**. The first Example Domain response had 4,252 base64
characters / 3,189 decoded bytes. It decoded as `AnnotatedPageContent`, version
1.0, actionable-elements mode. Public page responses vary with page content.
The discovery example always creates and closes its own background tab:

```sh
cargo run -p webjit-lift --example apc_dump
APC_DECODE=1 cargo run -p webjit-lift --example apc_dump -- https://example.com/
```

Schema: [Chromium common_quality_data.proto](https://chromium.googlesource.com/chromium/src/+/main/components/optimization_guide/proto/features/common_quality_data.proto).
The exact fetched schema and Chromium BSD license are vendored in
`crates/lift/proto/`. Generated Rust is committed; normal builds run no code
generator and require no `protoc`. Regenerate with
`cargo run -p webjit-lift --features regen --example regen`. The regeneration example
uses vendored protoc and converts the Editions descriptor's explicit field
presence to equivalent proto2 optional fields for prost-build 0.14.

`webjit snapshot --source apc` overrides `WEBJIT_LIFT`; `WEBJIT_LIFT=apc` selects APC for
all observations (CLI, executor and MCP). AX remains the default; unknown
`WEBJIT_LIFT` values fail with a descriptive error. `snapshot --raw --source apc`
returns the original command result; `apc::tree_from_raw` decodes it offline.
Unsupported APC commands or decoding errors are returned to the caller.

| APC information | Tree mapping |
| --- | --- |
| root / main FrameData | document; Tree URL/title from FrameData |
| heading | heading; `level=N` from DOM tag or aria-level |
| anchor / AnchorData | link with URL; rendered descendant text or explicit label |
| button controls / ARIA button | button, label or descendant name |
| text-like form controls | textbox (searchbox/spinbutton for search/number), field value |
| select-one / select-multiple | combobox / listbox; option children with values and selection/disabled states |
| checkbox / radio | checkbox / radio; checked state |
| table / row / cell | table / row / cell; explicit ARIA roles retained |
| ordered/unordered list / item | list / listitem |
| image / ImageInfo | image with caption/alt label |
| iframe / IframeData.FrameData | frame with URL/title and extracted children; frame-local focus |
| common_ancestor_dom_node_id | action ref; missing ids and option metadata use synthetic refs |
| interaction / form / ARIA attributes | clickable, disabled, checked, focused, expanded, required, readonly, selected, pressed |
| empty visible geometry / hidden annotated role | offscreen state; nodes retained. A zero-size node with a visible descendant (inline anchor around a positioned image) is not offscreen |
| unnamed, non-clickable, unfocused container | spliced: children attach to the parent, as the AX lifter does for unnamed generics; clickable containers stay as `generic [clickable]` |
| zero-size empty table/row/cell, empty text | dropped: CSS clearfix `display: table` pseudo-elements and whitespace text carry nothing |

**Attribute enrichment and limits:** the current schema does not encode heading
levels or all ARIA states and is not an accessibility-name algorithm.
`apc::snapshot` therefore requests `DOMSnapshot.captureSnapshot` (display,
visibility and generated `content` styles plus layout text) in parallel with APC
for heading levels, ARIA attributes, associated labels and rendered names.
APC alone determines tree membership, geometry, form values and action refs;
DOM-only nodes are never added. Enrichment removes what AX omits:
`aria-hidden="true"` subtrees (Hacker News comment navigation) and the
non-summary content of a closed `<details>` (MDN sidebar), and renders `<wbr>` as
a space (docs.rs item names). Pseudo-element text is placed by render position
(`::before`/`::marker` first, `::after` last) because `DOMSnapshot` lists it next
to its owner. The parity timings include this extra request,
protobuf decoding, and mapping. They are not timings for the APC command alone.
Offline `tree_from_raw` has only protobuf information. Rendered fragment
geometry helps join names; exact AX names for generated CSS content, hidden
name descendants and native widget internals remain a parity limitation.

The schema is experimental and Chrome 149 predates the vendored main revision;
unknown protobuf fields are tolerated. Offscreen nodes are retained with an
`[offscreen]` state; native widget internals such as the time input's
"Show time picker" button are AX-only. APC can include iframe interactive controls that
main-frame AX does not observe. A legacy frameset can yield no APC frame nodes.
The comparison retains these differences rather than filtering them to improve
the score. No model or agent benchmark calls are used. No golden image, VM or
snapshot is created by this work.

## Live APC parity

Set overlap is Jaccard: intersection / union of exact `(role, name)` pairs for button, link, textbox, combobox and checkbox; empty/empty is 100%. Both full lifters timed on the same loaded page, without model calls. Includes all 33 manifest URLs, including previously skipped Linux. Timings include CDP, decoding and mapping. AX is main-frame only; APC includes iframe descendants. Failed pages count against the 28-page gate.

| Page | AX ms | APC ms | Interactive overlap % | APC iframe nodes | AX only | APC only |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| hn-front | 78.7 | 41.9 | 99.3 | 0 | 0 | 1 |
| hn-comments | 104.0 | 134.4 | 98.8 | 0 | 0 | 1 |
| wiki-linux | 486.0 | 551.4 | 99.2 | 0 | 4 | 10 |
| wiki-short | 110.3 | 160.4 | 100.0 | 0 | 0 | 0 |
| mdn-flatmap | 149.6 | 179.8 | 98.2 | 0 | 2 | 1 |
| docsrs-serde | 25.2 | 23.1 | 100.0 | 0 | 0 | 0 |
| pypi-httpx | 59.7 | 149.0 | 100.0 | 0 | 0 | 0 |
| github-repo | 122.8 | 173.6 | 100.0 | 0 | 0 | 0 |
| github-issues | 105.3 | 206.9 | 100.0 | 0 | 0 | 0 |
| github-issue | 57.6 | 101.7 | 100.0 | 0 | 0 | 0 |
| duckduckgo | 39.0 | 49.0 | 100.0 | 0 | 0 | 0 |
| internet-login | 7.0 | 6.0 | 100.0 | 0 | 0 | 0 |
| internet-dropdown | 3.7 | 2.3 | 100.0 | 0 | 0 | 0 |
| internet-checkboxes | 4.3 | 3.7 | 100.0 | 0 | 0 | 0 |
| internet-tables | 8.8 | 7.3 | 100.0 | 0 | 0 | 0 |
| internet-dynamic_loading-2 | 2.5 | 2.6 | 100.0 | 0 | 0 | 0 |
| internet-inputs | 3.2 | 2.1 | 100.0 | 0 | 0 | 0 |
| internet-iframe | 8.5 | 9.0 | 100.0 | 1 | 0 | 0 |
| books-list | 112.9 | 67.4 | 100.0 | 0 | 0 | 0 |
| books-product | 6.6 | 6.3 | 100.0 | 0 | 0 | 0 |
| crates-search | 47.8 | 36.0 | 100.0 | 0 | 0 | 0 |
| wiki-long | 346.0 | 240.6 | 99.6 | 0 | 0 | 3 |
| bbc | 88.3 | 128.4 | 95.4 | 1 | 6 | 3 |
| apnews | 245.4 | 645.5 | 98.2 | 6 | 1 | 4 |
| usa-gov | 22.4 | 30.6 | 100.0 | 0 | 0 | 0 |
| example | 3.8 | 2.4 | 100.0 | 0 | 0 | 0 |
| rust-book | 62.9 | 50.3 | 99.3 | 0 | 0 | 1 |
| w3c-tables | 22.0 | 19.6 | 100.0 | 0 | 0 | 0 |
| httpbin-forms | 7.9 | 4.5 | 90.0 | 0 | 1 | 0 |
| internet-nested-frames | 1.2 | 2.1 | 100.0 | 0 | 0 | 0 |
| internet-status | 3.8 | 2.4 | 100.0 | 0 | 0 | 0 |
| quotes | 12.6 | 9.1 | 100.0 | 0 | 0 | 0 |
| python-docs | 301.0 | 328.9 | 100.0 | 0 | 0 | 0 |

32/33 pages reach 95%; median APC 36.0 ms. Order alternates AX-first/APC-first.

Exact differing pairs: [APC differences](evidence/apc-diffs.md).
