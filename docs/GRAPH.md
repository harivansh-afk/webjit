# Page-transition graph

`webjit-graph` (Rust import `graph`) turns an observed platform's navigation into
bounded, deterministic retrieval. It never calls a model, executes a retrieved
route, or prefetches a destination. Forgejo #60; speculative prefetch is #61 and
is outside this change.

## Page types

`graph::page_type(&Tree, Option<&str>) -> PageType` projects the typed tree into:

* a semantic landmark skeleton (semantic ancestry, ignoring generic wrappers);
* form control-role signatures, with search controls normalized to `query`;
* deduplicated repeated-row signatures, independent of row count and row text;
* a host-free URL path/query-key template;
* a mechanically inferred family: main page, search results, article, listing,
  product detail, login, or detail.

The SHA-256 identifier is `g1_<hex>` over a versioned JSON tuple of platform,
family, template and structural signatures. Accessible names, page contents,
values, refs, host, timestamps and counts do not enter it. Search/password names
are used only as categorical control signals. Sorting/deduplication makes counts
and incidental ordering immaterial. Generic pages preserve landmark ancestry;
MediaWiki and WordPress normalize content landmarks and result rows across theme
wrappers. MediaWiki's known text-size, width and color radio forms are theme
chrome even when a skin places them inside main; their English control signatures
are excluded. Other radio forms remain structural evidence. MediaWiki `Main_Page` and `MediaWiki` are the same main-page route family;
wiki article titles become `{title}`. Numeric identifiers, terminal slugs and
product/item identifiers become slots. Query values become slots except a small
set of page-semantic selectors such as `title=Special:Search`.

This is a coarse structural type, not full DOM identity. It intentionally merges
content variations and can split structurally different forms or URL families.
It does not promise equivalence across every theme, language, custom permalink
scheme or product version. Password and search detection are conservative English
signals. Available AX fields (`title`, `paragraph`, `url`) come from represented
heading/title, paragraph and link nodes; field presence is excluded from the hash.
No particular title or paragraph value is stored.

## Recording and atlas format

`Store::open(atlas)` supplies explicit-path variants for tests and callers.
The free functions use `webjit_core::atlas_dir()`.

```text
<atlas>/<host>/graph.json
<atlas>/.platforms/<platform>/graph.json
```

Each version-1 file is a JSON object:

```text
{
  version: 1,
  platform: "mediawiki" | null,
  pages: { <type-id>: {
    page_type: { id, label, url_template, landmarks, forms, repeated, fields },
    calls: [{ function, method, template, fields, source }],
    count, last_seen
  } },
  edges: [{ from, to,
    action: { kind, role, name_template, slot, submit, index, setup? },
    url_template, count, last_seen, evidence
  }]
}
```

`last_seen` is Unix seconds; counts are saturating observations, not success rates.
`source` is null for atlas HTTP functions or the existing source ID for hydration /
JSON-LD snapshots. Calls contain field names and signatures' function names, never
response rows, headers or credentials. `setup` retains up to eight preceding
slot-bearing fill/select actions when a later Enter/click crosses the page type.
The setup is in memory for the program, with a bounded pending map; entered values
never persist. Link names become `{title}`, fill values become `{query}`, select
values become `{value}`. Unrecognized control names become `{label}` and require
fresh resolution. Ref IDs never persist. Routes are suggestions, not replay grants.

The CLI executor factory installs `TransitionObserver` for direct Python execution,
registry replay and independent parallel navigation executors. The observer sees
actual before/after typed trees and effect reports at settled action boundaries.
Failed/no-effect actions do not add edges. Successful observed transitions remain
when a later program guard deopts. Cross-origin navigation observes its destination
but does not create a same-platform edge across origins. Blocked, partial and
pending-render trees are rejected. A graph-local guard excludes the ordinary
navigation announcement link "hCaptcha will be required" from CAPTCHA evidence;
challenge headings, controls, imperative links and other body text still fail
closed. This handles the MediaWiki.org policy banner without changing the core
runtime guard. Recorder failures are exposed in the action's
`graph_error`; they never repeat an already executed browser action. A final page
observation also covers read-only programs and late SDK calls.

Platform identity comes from the existing passive fingerprint and exact-origin
`platform.json`; positive conflicts fail closed. Unknown platforms remain host
local. Shared graph files contain neither host origins nor action-name examples.
The existing atlas compiler still owns endpoint publication.

Calls join only requests observed on that exact page URL with matching origin,
method, path pattern, query keys and known platform selector examples. Host and
shared platform endpoints are both consulted. Source functions join only the exact
page's `sources.json` snapshot; discovery-only sitemap functions are excluded.
The CLI's post-ingestion `Store::refresh(records)` completes joins after asynchronous
JIT compilation. Recording rows carry `graph_page_type` tags; untagged historical
records join only when their path template identifies one existing type. Refresh
never invents a page type from a request.

Each host/platform file is capped at 256 page types, 1,024 edges and 4 MiB, with
32 calls/type and 64 AX fields/type. Oldest/least-observed types and edges are
pruned; dangling edges are removed. Readers reject oversized or malformed files
with a restore/remove instruction. Each file uses an advisory process lock,
0600 temporary file, fsync and atomic rename. Readers see an entire old or new
snapshot. Host and platform files are separate atomic updates, not a multi-file
transaction. Files remain local atlas state, not checked-in training data.

## Retrieval and weights

```rust,ignore
let store = graph::Store::open(&atlas);
let from = graph::page_type(&tree, Some("mediawiki"));
let paths = store.route("mediawiki", &from.id,
    "find the page about X and read its first paragraph")?;
// Same APIs using the default atlas:
let paths = graph::route("mediawiki", &from.id, "first paragraph")?;
let section = graph::brief_section(&tree.url, &goal, 700)?;
```

`route` accepts a platform ID or host name. Host graphs merge missing shared
platform types/edges while retaining local observations. Breadth-first search
explores at most 2,048 candidates, four actions (including setup), without cycles,
and returns at most eight distinct destinations. Tokens are case-folded Unicode
alphanumeric words with a fixed stop list. `find` adds `search`; `read` adds
`paragraph`. The article label also indexes `page`, `read` and `paragraph`, so
incidental paragraphs on search results do not outrank the article for reading
goals. For paragraph/read goals, search is a waypoint signal rather than a
destination-label match. Generic task verbs (`read`, `find`, `first`, `page`) do not score matches
in endpoint function names or URL templates; actual field matches still count.
For a destination:

```text
score = (4 * matching label tokens
       + 4 * sum(best field/function/template evidence weight per goal token)
       + 3 if a search route matches a search/find goal)
       / (1 + 0.15 * action count)
```

AX fields and observed HTTP calls have weight 1. Source fields/functions reuse
`sources::Weights::weight` directly: the same census prior, host/platform
contributions and 30-day decay documented in [SOURCES.md](SOURCES.md). The graph
does not create a second weight file or award grounding credit for retrieval.
Equal scores sort by path length, type IDs and actions, deterministically. Missing
or disconnected start types return no paths. Matching is lexical, not semantic
reasoning or a guarantee that a particular X has a result.

Each `Path` returns page IDs, labels, the full action sequence with slot names,
destination fields, recorded calls, score and per-edge evidence. `brief_section`
uses the current URL's known host/platform template to locate the start type and
renders the top two whole route lines within the Unicode character budget:

```text
route: main page -> search results -> article via fill searchbox Search {query} + Enter; click link {title}; fields: paragraph, title
```

On a first host visit, its authoritative fingerprint must already be published in
`platform.json` for the URL-only brief helper to reuse the shared graph. A caller
with a freshly fingerprinted tree can call `Store::route(platform, type_id, goal)`
immediately. The helper neither infers software from a hostname nor navigates.

## Look brief integration

`cli/src/brief.rs::page(surface, goal)` appends reuse suggestions after SDK and
sources, then up to two `route:` lines within 240 Unicode characters. It observes
the fresh typed tree and calls `Store::brief_from` with that exact structural ID,
so URL-template ambiguity cannot select a different start type. Passive platform
publication happens first, allowing the first look on a new host to reuse seed
routes. Blocked/incomplete trees never get route suggestions.

The supplied task drives scoring; without a task, `find read paragraph` is the
default discovery goal. Only scores >= 2.5 appear: one full-strength lexical
match survives the maximum path penalty, but a search waypoint bonus alone does
not. Lines that do not fit are omitted whole. Routes remain suggestions whose
slots must be resolved against fresh page state, never automatic replay grants.

Every ordinary `do` and registry replay installs the existing executor observer;
record joins retain the session's rows plus the observed transition URLs, including
independent parallel tabs; final observations use their own session's rows. The browser regression
checks increasing effect counts after two ordinary executions and an unseeded look route.
Read-only runs still observe their final page, and a later deopt retains earlier
successful effects. The skill encourages route use and typed table comparisons.

## Seed command

```sh
webjit graph seed --platform mediawiki
webjit graph seed --platform wordpress
webjit graph seed --platform mediawiki --host https://www.mediawiki.org/wiki/MediaWiki
webjit graph route --scope mediawiki --from g1_<hash> --goal 'read first paragraph'
```

Default source hosts are those in the platform acceptance transcript:
`https://en.wikipedia.org/wiki/Main_Page` and `https://wptavern.com/`.
Other platforms require `--host` and positive fingerprint evidence.

Seed uses static HTML GETs with an explicit webjit User-Agent, with scripts disabled, no browser profile/cookies,
no POST, same origin including port, no credentials, and the exact existing
`webjit_jit::explore::safe_link` denied-operation filter. Redirect hops are
independently checked and each consumes a request. Only GET search forms are
probed, using fixed task-independent queries (`Rust language history` for
MediaWiki, `Rust` otherwise). The longer MediaWiki probe avoids its exact-title
redirect, which would skip search results. Form hidden values are sent
only through the checked GET URL. Search probes and links inside main are given
priority so dense homepages do not consume the budget before result pages.

Limits: 30 GET attempts including errors/redirects, 128 pending candidates,
4,096 candidate transitions, 1 MiB decoded response, 50,000 typed nodes and depth
128, five seconds/request and
120 seconds crawl time. The later bounded local atlas compilation is separate
from the crawl deadline. Partial successes retain explicit URL/error diagnostics;
zero fingerprinted pages fails with a next step. No challenge bypass is attempted.
WordPress themes without generator markers can advertise a same-origin
`<link rel="https://api.w.org/">`. Its JSON API index is fetched within the same
30-request budget and passed to the existing fingerprint; it is never treated as
a page type. Seed fails unless collected evidence positively identifies the
requested platform. The compiler joins lifted page data to the discovered types. Only links/forms
whose destination was actually loaded become edges. These edges carry
`evidence: static_get`, never fabricated browser effect reports; ordinary executed
program edges carry `evidence: effect`.

## Verification

Hermetic fixtures cover content/host/ref/count stability, distinct page families
and forms, real executor effect boundaries including a later deopt, setup slots,
exact-page endpoint joins, deferred publication, route ranking with source weights,
corruption, atomic updates/concurrent counts, pruning, and same-origin GET seed
transport with denied links, POST forms and an off-origin redirect.

The ignored test `seed_mediawiki_then_route_on_another_host` takes `WEBJIT_CDP`,
refuses port 19222 and existing content tabs, seeds Wikipedia, then loads only
the MediaWiki.org main page in a disposable browser context. It requires retrieval
whose top result reaches an article through search, with paragraph fields, the
shared graph unchanged and no target
host graph. It disposes its context even on errors.

Live commands, observed results and final acceptance checks are recorded in
[GRAPH-LIVE.txt](GRAPH-LIVE.txt). Speculative prefetch (#61),
automatic route execution, and universal cross-theme/locale classification remain
outside this implementation.

Original graph acceptance (before brief integration): `cargo build --release` passed; `cargo test --workspace --release`
passed (312 passed, 0 failed, 87 ignored);
`cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all`,
`cargo fmt --all --check` and `git diff --check` passed. The ignored MediaWiki
cross-host test passed separately (1 passed). The owned browser was stopped and
status confirmed `running: false`. Cargo retains the pre-existing manifest warning
that `webjit` and `wj` share the CLI entry point.

Brief integration acceptance and exact commands are recorded in
[GRAPH-WIRING-LIVE.txt](GRAPH-WIRING-LIVE.txt), including 61/61 serial conformance,
6/6 cold + 6/6 warm smoke on the final unchanged binary (`graph-wire-verified`),
the fresh-data route, and the separate unresolved
cross-title replay check. The MCP contract is 3,955 bytes.
