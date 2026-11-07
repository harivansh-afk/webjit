# Scoped read performance

Base: `main` at `5b828e37`. Host: Spark (aarch64, NixOS), stock Chromium 149
headless, private XDG directories per run, never port 19222. All host-call
figures are `wall_ms / settle_ms` from the result JSON (`host_calls`), not
process time. Five runs per page; medians and maxima over the five.

## Where the time went

A `read(<paragraph ref>)` lifted the whole document: `read_tree` called
`tree()` (bounded overview = `Accessibility.getFullAXTree` of the main frame
plus child frames) and only fell back to a subtree lift when that overview was
partial or lacked the ref. A CSS `find` lifted the same overview a first time,
and a read of a remembered ref lifted it a third time to repair its label. On
the Aardvark article the overview alone is ~3.2 MB of JSON.

CDP profile (`crates/lift/examples/read_profile.rs`, fresh tab, scoped lift
first, then the overview; `json_reparse`, `rust_build`, `rust_match` are
re-measured on the received payload, so they are a split of the round trip,
not additional cost; `transfer_calibration` is a same-size string
`Runtime.evaluate`, isolating encode + loopback + decode without AX work):

| Page | call | wall ms | bytes | AX nodes | JSON parse | Rust build | Rust match | transfer calibration |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Wikipedia Aardvark | `Accessibility.getFullAXTree` | 162 | 3,165,638 | 8,665 | 34 | 7 | 2 | 52 |
| Wikipedia Aardvark | bounded overview (`webjit_lift::snapshot`) | 213 | | 3,869 kept | | | | |
| Wikipedia Aardvark | `Accessibility.queryAXTree` (paragraph subtree, 60 nodes) | 159–167 each | 47,810 | 60 | 0.5 | | | |
| Wikipedia Aardvark | `Accessibility.queryAXTree` (same node, `role` that matches nothing) | 163–167 | | 0 | | | | |
| Wikipedia Aardvark | `Accessibility.getPartialAXTree` (one node, no relatives) | 1.0–1.3 | | 1 | | | | |
| Wikipedia Aardvark | `Accessibility.getAXNodeAndAncestors` | 1.5–1.6 | | | | | | |
| Wikipedia Aardvark | scoped lift (`snapshot_subtree`: enable + lifecycle wait + breadth-first children) | 82 first in session; 12–22 warm | | 60 | | | | |
| Wikipedia Aardvark | role query `paragraph @3` (`resolve_target`) | 230 | | | | | | |
| Wikipedia Aardvark | `DOM.getDocument` depth 0 / `Runtime.evaluate` meta / `Accessibility.enable` | 1.4 / 1.3 / 0.9 | | | | | | |
| GitHub rust tags | `Accessibility.getFullAXTree` | 20 | 299,864 | 769 | 3 | 1 | 0.3 | 5 |
| GitHub rust tags | bounded overview | 91 | | 378 kept | | | | |
| GitHub rust tags | `Accessibility.queryAXTree` (h2 subtree) | 151 first, then 15–17 | 1,226 | 2 | | | | |
| GitHub rust tags | `Accessibility.getPartialAXTree` (one node) | 0.4–0.8 | | | | | | |
| GitHub rust tags | scoped lift | 43 first in session; 2–12 warm | | 2 | | | | |
| html.spec.whatwg.org | `Runtime.evaluate` / `Accessibility.getFullAXTree` | no answer within the 15 s CDP budget | | | | | | |

Reading of the profile:

- The document lift is renderer work plus serialization: `getFullAXTree` is
  ~160 ms on the article, of which only ~45 ms is JSON (34 ms parse, 52 ms
  calibrated transfer, overlapping) and ~9 ms is Rust. Nothing in the Rust
  side was worth optimizing; the fix is not lifting the document.
- `queryAXTree` is not a cheap subtree read: it schedules a document-wide
  accessibility update and answers after it, ~165 ms on the article whatever
  the subtree and even when nothing matches. It is only cheap on pages whose
  update is cheap (GitHub tags, the test fixture).
- `getPartialAXTree` / `getChildAXNodes` are synchronous per-node reads
  (~1 ms). A breadth-first walk costs one round trip per tree level with the
  children of a level fetched concurrently: ~10 ms for the 60-node paragraph.
  They read the renderer's cache as is, so the first read after
  `Accessibility.enable` waits one rendering lifecycle (the renderer builds
  the tree there) and the walk is rejected (falls back) when a reply
  references a node it never returned.
- On the WHATWG single-page spec (>100k elements) the renderer does not
  answer `Runtime.evaluate` within 15 s after navigation; building its
  accessibility tree once per session costs ~8 s (see the live table).

## What changed

- A read whose target resolves to a backend node lifts only that subtree
  (`webjit_lift::snapshot_subtree`): `Accessibility.enable` (once per
  session, followed by one rendering lifecycle), `getPartialAXTree` for the
  root, then breadth-first `getChildAXNodes`, de-duplicated, bounded by
  `MAX_NODES`. Frame boundaries, nodes without an accessibility object and
  stale replies keep the physical-subtree fallback (`bounded_ax`), which
  includes accessible frames and marks inaccessible content partial. The same
  AX-to-tree builder and prose renderer run on the result, so the evidence is
  byte-identical to the document path (proved by the conformance comparison).
- Targets resolve without the document: refs directly; `css` via
  `DOM.querySelectorAll` (no overview lift any more); role + name via one
  `Accessibility.queryAXTree` at the document root filtered by role, with the
  core resolver's normalization, tiers, compatible-role fallback and `@index`
  applied to the candidates in document order. Name-only selectors, pages
  with child frames (the overview resolver sees accessible frames too), and
  selectors the query cannot settle fall back to the unchanged document path,
  so the answer is the same as before, only slower.
- Resolved role/name targets are cached per surface under settle's content
  stamp (`[timeOrigin, version]`, bumped by every observed mutation); a
  different or missing stamp discards them (at most 64). The subtree content
  itself is always re-read.
- Unscoped reads (`read()` of the document, `read_all`, `read_re`) and the
  `look` brief keep the bounded overview and its `partial` / `budget` markers,
  including the complete lift when the overview is partial.
- Readiness scope: a globally certified page is not re-scoped (the scope
  change would invalidate its certificate and cost a 150 ms quiescence
  window). Without a certificate the subtree becomes the readiness scope as
  before, and a document-level readiness cap no longer prevents that subtree
  from getting its own wait.
- Executor: after a scoped read the cached tree is the subtree and the
  selected target (with its document `@index` already applied) resolves to
  its root; actions, scrolls and expects drop that tree. A remembered ref
  only consults the full overview when its subtree read fails to contain it.

## Live per-host-call milliseconds

Program per run: `navigate(url)`, `p = find(css)`, `x = read(p[0])`,
`y = read(p[0])`, `assert x == y`, `done(y)`. Selectors: Wikipedia
`#mw-content-text section[data-mw-section-id="0"] > p:not(.mw-empty-elt)`,
GitHub `main h2`, WHATWG `h1`. `before` is the base binary built from `main`
at `5b828e37`; `after` is this branch. When WHATWG navigation deopts at the
15 s budget, the same find/read program is rerun on the loaded page and those
calls are shown.

| Page | Build | Run | navigate wall/settle | find | read 1 wall/settle | read 2 wall/settle | read complete |
|---|---|---:|---:|---:|---:|---:|---|
| wikipedia | before | 1 | 2590 / 1682 | 15 | 1197 / 167 | 1190 / 330 | yes |
| wikipedia | before | 2 | 1373 / 753 | 7 | 794 / 162 | 1364 / 328 | yes |
| wikipedia | before | 3 | 1097 / 454 | 9 | 805 / 166 | 929 / 324 | yes |
| wikipedia | before | 4 | 1062 / 541 | 12 | 791 / 164 | 947 / 306 | yes |
| wikipedia | before | 5 | 1270 / 562 | 10 | 735 / 169 | 900 / 314 | yes |
| wikipedia | after | 1 | 1473 / 782 | 8 | 27 / 2 | 22 / 2 | yes |
| wikipedia | after | 2 | 1312 / 613 | 10 | 25 / 1 | 33 / 4 | yes |
| wikipedia | after | 3 | 1113 / 439 | 9 | 23 / 2 | 33 / 2 | yes |
| wikipedia | after | 4 | 1044 / 543 | 10 | 32 / 2 | 30 / 3 | yes |
| wikipedia | after | 5 | 1015 / 477 | 8 | 31 / 3 | 28 / 2 | yes |
| github | before | 1 | 1584 / 1031 | 9 | 197 / 162 | 395 / 321 | yes |
| github | before | 2 | 875 / 755 | 6 | 203 / 162 | 392 / 322 | yes |
| github | before | 3 | 883 / 735 | 7 | 202 / 161 | 384 / 320 | yes |
| github | before | 4 | 862 / 716 | 10 | 207 / 162 | 390 / 311 | yes |
| github | before | 5 | 861 / 709 | 10 | 200 / 162 | 378 / 319 | yes |
| github | after | 1 | 1765 / 1146 | 12 | 13 / 2 | 11 / 1 | yes |
| github | after | 2 | 902 / 759 | 9 | 10 / 1 | 6 / 1 | yes |
| github | after | 3 | 880 / 719 | 11 | 12 / 2 | 11 / 1 | yes |
| github | after | 4 | 917 / 757 | 9 | 7 / 1 | 11 / 4 | yes |
| github | after | 5 | 760 / 627 | 8 | 10 / 2 | 12 / 2 | yes |
| whatwg | before | 1 | 15002 / 9413 (deopt; read on loaded page) | 437 | 625 / 285 | 595 / 257 | yes |
| whatwg | before | 2 | 14505 / 10002 | 7575 | 54 / 0 | 61 / 0 | no |
| whatwg | before | 3 | 12687 / 10002 | 350 | 88 / 0 | 49 / 0 | no |
| whatwg | before | 4 | 15001 / 9180 (deopt; read on loaded page) | 286 | 578 / 253 | 2413 / 1853 | yes |
| whatwg | before | 5 | 15002 / 8131 (deopt; read on loaded page) | 264 | 617 / 284 | 590 / 267 | yes |
| whatwg | after | 1 | 15001 / 9236 (deopt; read on loaded page) | 246 | 280 / 34 | 8557 / 39 | yes |
| whatwg | after | 2 | 11349 / 8206 | 366 | 8722 / 7850 | 533 / 293 | no |
| whatwg | after | 3 | 15002 / 10002 (deopt; read on loaded page) | 359 | 496 / 58 | 338 / 45 | yes |
| whatwg | after | 4 | 15001 / 0 (deopt; read on loaded page) | 349 | 511 / 53 | 325 / 47 | yes |
| whatwg | after | 5 | 15001 / 10002 (deopt; read on loaded page) | 256 | 297 / 38 | 263 / 38 | yes |

| Page | before read 1 median / max | after read 1 median / max | after read 2 median / max |
|---|---:|---:|---:|
| wikipedia | 794 / 1197 (5/5) | 27 / 32 (5/5) | 30 / 33 (5/5) |
| github | 202 / 207 (5/5) | 10 / 13 (5/5) | 11 / 12 (5/5) |
| whatwg | 578 / 625 (5/5) | 496 / 8722 (5/5) | 338 / 8557 (5/5) |

The Wikipedia paragraph read went from ~800 ms (of which ~165 ms settle) to
~27 ms (~2 ms settle); GitHub from ~200 ms to ~10 ms. WHATWG reads on the
loaded page are 260–510 ms either way, plus one ~8.5 s read per session on
this branch when the renderer builds the spec's accessibility tree after
`Accessibility.enable` (the base binary never enabled accessibility on that
page). Navigation and `find` are unchanged within noise.

## Hermetic conformance

`cli/tests/conformance.rs`:

- `read_perf_large_scoped_and_unscoped`: generated fixture of 2,500 filler
  paragraphs (>5,000 DOM nodes) served by the test server; `find(css)` +
  two `read(ref)` under 50 ms each and one `read_re` (unscoped document lift)
  under 300 ms. With `WEBJIT_READ_BASELINE=<old binary>` the same program
  runs on the old binary and the serialized excerpt, readiness, completeness,
  answer and unverified tokens must be byte-equal.
- `read_perf_region_index_and_mutation`: role + name, repeated read (cache
  hit), `paragraph @2`, `read_lines`, then a click replaces the region and the
  same selectors re-resolve.

Results on the base binary (red): scoped 396 / 696 ms, unscoped 315 ms. On
this branch (green): scoped 12–21 / 9–16 ms, unscoped 188–278 ms; evidence
identical to the base binary.

## Reproduction

```sh
export CARGO_TARGET_DIR=$PWD/target
cargo build --release
cargo build --release -p webjit-lift --example read_profile

# Base binary from a clean checkout of the merge base.
mkdir -p .local/read-perf/base-src && git archive 5b828e37 | tar -x -C .local/read-perf/base-src
(cd .local/read-perf/base-src && CARGO_TARGET_DIR=$PWD/target cargo build --release) \
  && cp .local/read-perf/base-src/target/release/webjit .local/read-perf/webjit-base

# Live: five runs per page, own headless browser and XDG per label, stopped at the end.
uv run --no-project cli/tests/read_perf.py .local/read-perf/webjit-base base
READ_PERF_PROFILE=$PWD/target/release/examples/read_profile \
  uv run --no-project cli/tests/read_perf.py target/release/webjit after
# Raw results: .local/read-perf/{base,after}/<page>-<n>.json, summary.json, <page>-cdp.json

# Hermetic (owns a disposable headless Chromium, no external network).
cargo test --release --test conformance -- --ignored --test-threads=1 read_perf_
WEBJIT_TEST_BINARY=$PWD/.local/read-perf/webjit-base \
  cargo test --release --test conformance -- --ignored --test-threads=1 read_perf_large_scoped_and_unscoped   # red
WEBJIT_READ_BASELINE=$PWD/.local/read-perf/webjit-base \
  cargo test --release --test conformance -- --ignored --test-threads=1 read_perf_large_scoped_and_unscoped   # evidence equality

cargo test --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```
