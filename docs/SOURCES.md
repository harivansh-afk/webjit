# Ranked page data sources

`webjit-sources` (Rust import `sources`) adds passive hydration and structured-data
providers, plus opt-in sitemap discovery. It does not call a model. AX and observed
network JSON remain the primary sources; these additions supplement them.

## Evidence and scope

The [2026-11-06 census](../bench/results/census/REPORT.md) measured 113 task visits
on 75 start URLs / 62 hosts. AX was the strongest single source (OMW any-term
coverage 61.4%, versus network 31.3%). The compiler additions selected here are:

| Provider | Presence, all visits | OMW any-term coverage | Role / prior |
| --- | --- | --- | --- |
| hydration | 30/113, 26.5% | 18/83, 21.7% | page records / 1.0 |
| json_ld | 30/113, 26.5% | 15/83, 18.1% | typed entities / 0.9 |
| sitemap | 63/113, 55.8% | not answer evidence | URL discovery / 0.5 |

Hydration and JSON-LD each added terms beyond DOM on 5/78 normally loaded visits.
These are lexical proxies, not task success or calibrated probabilities. Feeds,
API specs, forms-as-data, and JS literals are excluded from this crate. Microdata
is a cheap part of the JSON-LD provider when typed scopes are already present;
there is no separate probe or general RDFa implementation.

22/113 visits encountered a bot challenge. A provider's empty or failed result
cannot establish that a site has no data, or that the intended page was reached.
No challenge bypass is attempted. The caller must retain navigation/challenge
state, diagnostics, and the normal AX/network path.

## Provider contract and limits

`Provider::{name, cost_class, extract}` is the common contract.
`Provider::extract_report` additionally returns partial-collection diagnostics.
`Source::{Hydration, JsonLd, Sitemap}` supplies source identity and census priors.
Every `Record` has `source`, `path`, JSON `value`, serialized UTF-8 `bytes`,
`page_url`, and `Provenance { source, host, platform, extracted_at }`.
`extracted_at` is Unix seconds, not a publication date or freshness assertion.
The default platform label identifies the extractor/framework (for example `next`,
`apollo`, or `schema.org`). A compiler with an authoritative host-product fingerprint
can bind `Record.provenance.platform` to that product before compilation/ingestion;
credit must use the resulting function's exact provenance label.

Hydration and JSON-LD use CDP `Runtime.evaluate` on the current page. The JavaScript
clones data descriptors, skips getters/functions and never evaluates script text.
Serialization has a 50,000-node budget, depth 24, 10,000 keys/container, at most 64
records and 1 MiB total value bytes per provider. CDP execution is capped at two
seconds, with a three-second host timeout. Oversized, cyclic or malformed candidates
are discarded with an explicit diagnostic; they do not become strings
masquerading as parsed records. Strict `extract` / `decode_snapshot` reject an incomplete
provider snapshot; `extract_report` / `decode_report` / `collect` retain valid records
alongside the diagnostic. Compilation is capped at 128 functions, 1,000 rows
per function and recursion depth 20. These snapshots are bounded samples, never a
promise of complete enumeration.

* Hydration reads `__NEXT_DATA__`, `__NUXT__`, `__INITIAL_STATE__`,
  `__APOLLO_STATE__`, `__PRELOADED_STATE__`, `__RELAY__`, `__RELAY_STORE__`,
  `__RELAY`, `__remixContext`, `__reactRouterContext`, SvelteKit-prefixed globals,
  inline `application/json`, and Astro island props. Apollo/Relay caches become
  entity tables grouped by `__typename` and `id` / `__id` / original cache key;
  references remain references, with no speculative join or cycle expansion.
  Ordinary object row arrays and identified singleton entities compile to functions.
  Next Flight, executable Nuxt/Remix streams, Nuxt devalue reference tables, private
  Relay environments exposed only through methods, and arbitrary bootstrap programs
  are not decoded. Astro plain object/array and scalar tuple encodings are supported;
  unsupported tuple encodings fail closed.
* JSON-LD parses every bounded `application/ld+json` block, traverses arrays and
  `@graph`, groups entities by `@type` (including multi-types), and preserves nested
  relationships. Typed microdata scopes collect their own properties, excluding
  properties belonging to nested scopes. It is not a complete semantic-web parser.
  `Organization`, `WebSite`, and `BreadcrumbList` get a 0.25 content multiplier to
  reduce boilerplate. Matching a task still requires the grounding check.
* Sitemap reads `/robots.txt`, case-insensitive `Sitemap:` lines, `/sitemap.xml`,
  and bounded child indexes. It calls **`Page::fetch` itself**, using GET only, no
  body, no extra origins, writes disabled, current CDP cookies and checked redirect
  hops. Each GET has a four-second deadline and the fetch transport's streaming
  1 MiB decoded cap. At most six XML documents plus robots, 3 MiB aggregate XML,
  and fifteen seconds overall are allowed. Index/robots contents never grant new
  origins. Complete plain XML is parsed with `quick-xml`; DTDs, malformed/truncated
  XML, compressed maps and HTML fallbacks are rejected. At most 1,000 URLs or child
  references/document are retained. Records contain only discovered URLs, not page
  contents. Partial results expose errors via `extract_report` / `collect`; strict
  `extract` rejects partial sitemap results. Template heuristics collapse numeric
  segments to `{id}` and trailing/long/hyphenated slug segments to `{slug}`. This
  discovers route families; it does not infer endpoint parameter semantics.

## Typed functions and integration points

The checkout used for this change has no public `program::sdk::FunctionBrief` type.
`sources::FunctionBrief` is a serializable adapter carrying `name`, `signature`,
`description`, `row_type`, `row_schema`, `row_fields`, raw `rows`, provenance,
`record_paths`, `page_url`, `discovery_only`, `url_templates`, and `answer_weight`.
`row_fields` entries use the SDK-compatible `{name, path, schema}` projection shape.
`FunctionBrief::call(None)` projects object rows to those field names, including
safe identifiers for JSON keys. Sitemap functions also expose their collapsed
`url_templates` so a caller can choose the discovery pattern. `call(Some(pattern))` implements `sitemap.urls` for
an exact collapsed template or `*`, returning URL strings.

Examples:

```text
hydration.products() -> list[ProductRow]
jsonld.Product() -> list[ProductRow]
sitemap.urls(pattern: str) -> list[str]
```

Schema inference is the compiler's existing public `webjit_jit::schema::build`,
passed as the `sources::SchemaInference` function argument. This avoids a runtime
`sources -> jit` dependency, so jit can depend on sources later without a cycle.
The jit dependency here is test-only. There is no independent schema-inference
implementation that can drift from the compiler.

Exact future integration calls (no jit/program source is changed in this branch):

```rust,ignore
// At the loaded page / recording boundary:
let report = sources::collect(&page, false, webjit_jit::schema::build).await;
// Preserve report.diagnostics beside navigation/challenge state.
let functions = sources::ingest(
    &atlas_dir, &page_url, &report.records, webjit_jit::schema::build,
)?;
// A compiler already inside jit passes crate::schema::build instead.
// For a saved record stream without persistence:
let functions = sources::compile(&records, webjit_jit::schema::build);
let metadata = functions.iter().map(|f| f.ingest_metadata()).collect::<Vec<_>>();

// In look's brief, after source ingestion:
let ranked = sources::rank(&page_url)?;
let section = sources::brief_section(&ranked, 1200);
// Keep AX/network entries in the main brief. Source tags and discovery labels stay.

// Grounding: report once per attempted use, from the emitted provenance:
sources::credit(p.source, &p.host, &p.platform, grounded_ok)?;
```

`collect(..., true, ...)` explicitly opts into sitemap GET discovery. `collect`
returns in-memory functions as well as records. `ingest` atomically replaces the
exact page URL's snapshot in `<atlas>/<host>/sources.json`; an empty snapshot clears
that page's old functions. `rank` reads only that exact normalized URL, including
scheme, port, path and query. Other pages on the host do not inherit its answer rows.
Fragments are part of the URL identity as supplied by the page. Consumers must
refresh extraction before grounding; stored rows are historical snapshots.

`FunctionBrief::ingest_metadata` emits `generated: false` and `source_snapshot: true`,
array response schema, `row_path: []`, projected `row_fields`, `answer_weight`,
`url_templates`, and provenance.
The future compiler adapter must route source functions to snapshot extraction,
not HTTP replay. It must never fabricate a request, observed-origin grant, replay
contract or authorization from these records. Sitemaps have **answer_weight = 0**
and `discovery_only = true` permanently; their rank is a discovery priority.

## Weights and ranking

Weights live in `<atlas>/source-weights.json`, with separate host and platform maps
keyed by source. `Weights::open(atlas)` provides explicit-path `credit`, `weight`,
and `rank` variants for callers/tests; the free functions use `webjit_core::atlas_dir`.
Only source IDs, host/platform labels, contributions, and update timestamps enter
the weight file. Page rows are private atlas snapshots written with mode 0600.
Read/modify/write uses process locks and atomic rename; malformed files produce
an actionable error and are not silently overwritten.

For each host/platform observation, with elapsed days `d`:

```text
aged = contribution * 2^(-d / 30)
updated = 0.9 * aged + 0.1 * (ok ? 1 : 0)
weight = prior * sqrt(host_aged * platform_aged) * entity_multiplier
```

Unobserved host/platform contributions default to 1.0 (the engineering prior).
Unused or rejected attempted groundings should call `credit(..., false)` once;
there is no way to infer unused functions automatically. Ranking itself is read-only.
Time decay also applies between observations. Successful credit gradually restores
confidence, rather than granting arbitrary weight above the prior. Ties sort by
function name. Sitemap grounding credit is ignored; it can never become answer
content. `brief_section` includes whole lines fitting at most N Unicode characters,
with `[hydration]`, `[json_ld]`, or `[sitemap:discovery]` tags, weight and row count.
These priors are relative to other new providers; they do not demote AX/network.

## Verification

Hermetic tests cover Next, Nuxt, Apollo, Relay, Remix, SvelteKit, Astro, inline JSON,
JSON-LD Product/Article/Event/multi-type graphs, microdata, sitemap indexes/URL
families, provenance, input caps, URL-scoped persistence, ranking, credit, and decay.
The ignored `live_three_census_sites` test takes `WEBJIT_CDP`, refuses port 19222 and
browsers with existing pages, verifies all 13 page fixtures against real extraction
JavaScript, verifies a loopback robots/sitemap-index GET expansion (3 URLs / 2 templates), then
visits Apple, Wikipedia's Hello World page and MEGA.
All three appear with hydration or JSON-LD in `bench/results/census/sites.jsonl`.
Every context is disposed, including on assertion failures.

Acceptance in this worktree:

* `cargo build --release` — passed.
* `cargo test --workspace --release` — 203 passed, 0 failed, 79 ignored.
* `cargo clippy --workspace --all-targets -- -D warnings` — passed.
* `cargo fmt --all`; `cargo fmt --all --check`; `git diff --check` — passed.

Cargo emits the existing manifest warning that `webjit` and `wj` share
`cli/src/main.rs`. No jit/program source was changed. The `look` and compiler
adapters described above are integration points for their owning job, not installed
runtime behavior in this branch.

The complete live transcript, with every emitted signature and row count, is in
[SOURCES-LIVE.txt](SOURCES-LIVE.txt). One additional attempted census endpoint,
The Weather Network, returned Chrome `net::ERR_TOO_MANY_REDIRECTS`; it is not counted
as a successful acceptance site. No public-site sitemap crawling was performed;
sitemap transport/index expansion was verified on the loopback fixture.

* `WEBJIT_JIT=0 WEBJIT_CDP=http://127.0.0.1:46203 cargo test --release -p webjit-sources --test live live_three_census_sites -- --ignored --nocapture` — 1 passed, 0 failed: all 13 page fixtures plus sitemap-index transport, and all three census sites.

| Live acceptance site | Functions emitted | Total emitted rows |
| --- | ---: | ---: |
| https://www.apple.com/ | 48 | 85 |
| https://en.wikipedia.org/wiki/Hello,_world | 3 | 4 |
| https://mega.io/ | 10 | 10 |

Row totals count function outputs, including related/nested entities, not unique
real-world objects. This verifies extraction, not answer correctness.

With the isolated XDG directories, `target/release/webjit browser stop` and
`target/release/webjit browser status` both confirmed `owned browser stopped`.
