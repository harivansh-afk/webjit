# Functions

A function is a typed, named callable stored for a host or a proven platform. Its origin can be a recorded API endpoint, published hydration/JSON-LD payload, or a successful agent program. All three use the same signature, return schema, documentation, sample, contract, statistics and retrieval surface. webjit never calls a model. The host model chooses a function inside its program or writes a fresh program. Every successful, evidence-checked program is ingested as a function. There is no cache lookup, automatic task match, or replay path in this design.

`webjit-functions` is additive and is **not wired into the CLI/runtime yet**. Existing registry/replay behavior stays in the old code until the follow-up described below. The crate implements descriptors, adapters, durable storage, retrieval and Python generation. It does not execute code, read live browser payloads, or send requests. Dependencies on JIT, program and sources use their current schema/compiler, write classification and provider/weight types. CDP supplies the existing header redactor. There is deliberately no dependency on registry or graph.

## Rust surfaces

- `from_endpoint(&Value) -> Result<Function>` reads endpoint metadata. Names use operation names or returned field names, never URL paths. API origins retain the endpoint ID; the existing SDK retains transport metadata and authorization. Missing response samples produce `None`, not invented rows. Unproven mutations fail closed at dispatch.
- `from_provider(&sources::Record) -> Result<Vec<Function>>` uses the passive sources compiler and JIT schema inference. Hydration/JSON-LD can expose multiple row sets. Sitemaps remain route discovery input. Provider calls will re-extract the live payload and validate its schema; a saved row is illustrative, never a returned answer.
- `from_program(task, source, slots, write_kinds, &ProgramEvidence, effect_reports)` records the Python body, originating task sentence, typed literal slots, grounding summary and observed effects. Its semantic name uses the task and read fields. The runtime supplies the current URL/platform, actual successful result and page-type IDs. Missing current runtime evidence leaves a descriptor unproven. `write_kinds` unions caller metadata with static and observed classification; empty caller metadata cannot erase observed writes. Program source and contracts are never executed here.
- `Store::open(atlas)` reads/writes functions and imports registry. `Store::catalog(url)` loads a retrieval snapshot. `Catalog::new(functions, trusted_host_platforms)` also supports an explicitly assembled snapshot. `Catalog::rank(url, task, page_type, k)`, `more(url, task, query, k)`, `brief_section(url, task, page_type, max_chars)` and `prelude(url)` are pure retrieval/render operations. `prelude_for` accepts the same task/page context as ranking. `at_time` freezes ranking time for reproducible evaluation.

The runtime owns extraction of task literals into `Param { slot: Some(Slot { literal }), .. }`. New bodies retain the literal; migrated bodies retain whole string placeholders such as `'{p1}'`. Slot binding must rewrite complete AST literal expressions, preserving surrounding code, never use string replacement. Program task text is documentation, not a regex invocation template.

## Disk format and retention

Each file is a JSON envelope:

```json
{
  "format_version": 1,
  "functions": [{
    "id": "stable_identity",
    "name": "read_price",
    "kind": "program",
    "scope": {"host": "books.example"},
    "signature": {"params": [{"name":"query","type":"str","slot":{"literal":"Dune"}}]},
    "returns": {"rows":{"type":"object","properties":{"price":{"type":"number"}}}},
    "docstring": {"summary":"Read a book price", "task":"Read Dune price"},
    "sample": {"price":10},
    "contract": {"pre_guards":{"price":"read"},"post_effect":[],"write_kinds":[],"idempotency":"read_only","proven":true},
    "stats": {"successes":1,"failures":0,"last_success":100,"created":100,"uses":0,"last_used":null},
    "origin": {"kind":"program","source":"done(read('main'))","evidence":{},"effect_reports":[],"registry":null},
    "page_types":[], "disabled_on_hosts":[], "source_weight":1.0
  }]
}
```

The abbreviated evidence above illustrates serialization, not sufficient production proof. Kinds are `api`, `published`, `program`. Origins are tagged `endpoint` (ID), `provider` (source, payload pointer, source page URL), `program` (source/evidence/reports, optional verbatim legacy metadata). Returns are `rows` with JSON Schema or `scalar` with a `Type`. Parameter types are `any`, `null`, `bool`, `int`, `float`, `str`, `list`, `object`. An omitted `default` means required; an explicit JSON null is a real null default, represented by `Some(Value::Null)` and preserved on round-trip. Idempotency is `read_only`, `guarded`, or `unknown`: effect guards do not make a write safe to repeat.

Paths share the existing atlas convention: `<atlas>/<host>/functions.json` beside endpoints, or `<atlas>/.platforms/<platform>/functions.json` beside platform endpoints. `core::url` normalizes host identity (www/IDNA/IPv6) and rejects unsafe keys; a platform key is one confined component. Userinfo URLs are refused at callable/retrieval boundaries. Platform identity is read for the exact current origin from `<host>/platform.json`, only if not conflicted. Host identity deliberately omits port, like the shared atlas; transport must still enforce exact origins.

`core::storage::read_json_bounded` distinguishes absence from corrupt/oversized files. Missing files start empty; missing, old or future format versions error with a repair step without replacing the original. `core::storage::write_private_atomic` provides private, fsynced replacement. Directories are 0700 and files/locks 0600. Stable per-scope `.functions.lock` files use nonblocking flock: contention returns an explicit retry error, never a waiter in an async task. Lock holders serialize read/modify/write of counters and entries; files are never truncated in place. Symlinked function-store ancestors are rejected.

Defaults are 5,000 functions and 16 MiB per host **and per platform**. Ordinary upserts evict least recently used functions by `last_used`, falling back to `last_success`, then `created`; uses and ID break ties deterministically. Failed calls update LRU too. Counters saturate. Updating a descriptor keeps its usage statistics and host-disable state. Ranking and viewing do not count as use. A runtime call records its final outcome with `Store::record`. This cap is per scope, not a claim of a globally bounded atlas directory count.

Samples use the slice 3 publication policy: redact credential-shaped keys, named parameter values, bearer/basic credentials, recognizable key/JWT prefixes, URL userinfo/fragments/credential query and path values, nested JSON strings and form bodies. Header handling reuses CDP's redactor; script targets and credential route templates are scrubbed and schema annotations are removed, matching the compiler publication boundary. Numeric/bool placeholders retain their types. Ordinary data remains real, including potentially private content: this is credential redaction, not comprehensive PII detection. A program's private executable body, original task and evidence must remain intact so migration is lossless; they are not shared automatically with other hosts/platforms. Platform promotion requires an explicit proof/publication step. Endpoint optional defaults and provider page URLs are scrubbed at ingestion as well. Schema properties retain their names.

## Registry import

`Store::import_registry(registry_root)` stages existing `<root>/<host>/*.json` entries. The source registry is never changed or deleted. Each function retains the complete original capability in `origin.registry`, including platform, base links, language/version metadata, proof, templates, parameters and counters. The program body keeps its slot placeholders; the task template becomes documentation. Legacy file identity gives an idempotent imported ID. Current runtime proof and current registry schema/evidence/contract versions are required for `proven`; missing/old proof is retained as unproven, never silently dropped. Missing old write metadata stays `unknown`. Future or malformed metadata errors explicitly, with its path.

All scopes are preflighted against count/byte caps. Import refuses eviction and tells the caller to increase limits, so the default retention policy cannot silently discard capabilities during migration. Scope writes are atomic; a filesystem failure can leave completed scopes, and rerunning is safe. Reimport keeps existing imported functions and their newer call statistics. There is no execution during import and no regex goal matching. Deleting registry is a follow-up only after a successful migration report and read-back.

## Deterministic ranker

The snapshot builds term postings and weighted document lengths once. This is an index over function descriptors, not a cache of task outcomes. Timing excludes disk IO, JSON parsing, index construction and source-weight loading. The benchmark includes URL parsing, tokenization, scope selection, BM25, all boosts, top-k selection, cloned return values and explanation strings.

Tokenization lowercases Unicode alphanumeric terms, splits punctuation/underscores, removes a small fixed stop list and HTTP URL words, and lightly stems `ies`, `ing`, `ed`, `ches`, `shes`, and plural `s`. Query tokens are deduplicated and sorted. Indexed term weights: name 3, schema/parameter field names 2, summary 1, task sentence 1. JSON field iteration and IDs are sorted for deterministic results. No embeddings, model calls, or automatic matcher are involved.

For term frequency `tf`, document length `dl`, corpus mean length `avgdl`, corpus size `N` and document frequency `df`:

```text
idf = ln(1 + (N - df + 0.5) / (df + 0.5))
B = sum(idf * tf * 2.2 / (tf + 1.2 * (0.25 + 0.75 * dl / avgdl)))
score = 500*tier + 100*B/(10+B)
      + 2*min(ln(1+successes), 8)
      - 4*min(ln(1+failures), 8)
      + 4/(1 + age_in_seconds/(30*86400))  [only with last_success]
      + 5*[page_type matches] + 2*source_weight
      - 2000*[disabled on current host]
```

Same-host functions have tier 2; functions of the current trusted platform have tier 1. Other host functions are excluded. If neither host functions nor a trusted platform are known, only published **platform** descriptors can be suggested at tier 0; foreign host data/programs never leak through fallback. These unknown-platform suggestions still require live platform verification before dispatch. Scope dominates normal lexical/statistical boosts; the disable penalty intentionally sinks an entry below enabled scopes. A disabled entry is also rejected by dispatch. The ranker does not claim that a high score establishes proof or current applicability.

Source weights start with sources priors (`hydration=1`, `json_ld=.9`, with existing metadata-entity demotion). `Store::catalog` reads one immutable `Weights::snapshot` and applies its host/platform historical multiplier. No weights are read during rank. Imported historical weights are ranking hints, never grounding. Page-type IDs are opaque strings from `graph::PageType.id`, so graph stays outside the dependency graph. Ties use ID. Top-k selection is linear plus sorting k entries; only returned entries are cloned and explained. `more` adds its query to the current task without widening scope.

## Rendering and runtime boundary

One section replaces the current collection of suggestions:

```text
functions:
  site.read_price(query:str) -> rows{price:float}  # Read a book price  [program, n3 uses]
    sample: {"price":10}
```

The complete section is character-budgeted, including whitespace, header and one real row for the first function. An entry is omitted whole when it cannot fit. No partial Python signature or truncated JSON is emitted. No stored sample produces no sample line. Stable duplicate-name aliases are generated once over the catalog and used by both rendering and Python, independent of task ranking. Function names remain semantic; aliases only disambiguate collisions.

`prelude_for` exposes the same ranked `site.<name>` methods and `functions(query, k=8)`. Methods dispatch `_functions_call(id, args)`; search dispatches `_functions_search(query, k)`. `prelude(url)` uses an empty task and 32 entries as a default. Missing parameters use a private non-JSON sentinel; actual defaults/types are enforced by Rust `Function::bind`. The host must register these functions with Monty and capture the trusted current task/site/catalog. Search returns function descriptions with callable IDs; wiring must install any newly selected methods using the same stable aliases (or provide an ID-based callable in the returned handle).

`Runtime::{api, provider, program}` receives the complete function, bound arguments and contract. `dispatch` validates identifiers, parameter names/types/defaults, host/platform ownership, current proof and host-disable state before choosing the appropriate trait method. Implementations must enforce authorization and pre-guards before any action, response/grounding checks and post-effects after actions, sticky caught-guard failures, depth/memory/time budgets shared with the caller, and no retry after a dispatched write. API uses the SDK's existing authorized transport, provider reads current browser data, and program runs its literal-bound body inside the same Executor authority. The trait does not implement any of these effects. A failed contract returns to the model; it never falls through into an unguarded execution.

## Exact follow-up wiring plan

1. Add the functions dependency to CLI and decide runtime ownership without a program→functions→program dependency cycle. A CLI-owned adapter can implement `Runtime`; program receives a small injected callable interface, like the current `ReuseRegistry` boundary. The new crate currently depends on program for `WriteKind`/classification/evidence compatibility. Moving those DTOs into core is an optional later dependency cleanup, not part of this additive change.
2. In `cli/src/brief.rs::page`, keep tree/data collection, passive source collection, `platform::observe_at`, inline JIT compilation and graph observation. Convert newly compiled endpoint JSON with `from_endpoint` and passive records with `from_provider`, then upsert by scope. Load `Store::catalog(tree.url)`, pass task and observed `PageType.id` into `brief_section`, and append one `functions:` section with a single shared budget. Delete the current SDK (`webjit_jit::brief_section`), `sources:`, registry `reuse:`, graph `route:` and raw `data:` endpoint suggestion sections; retain the actual page structure and collected data for grounding. JIT's `FunctionBrief` is a compilation result adapter, not the persisted format. Do not infer endpoint metadata from its display signature; read the compiled endpoints once. Use core canonical host keys consistently when integrating existing endpoint/platform loaders; migrate legacy raw-host directory aliases such as `www.` before relying on colocation.
3. In `cli/src/ops.rs::Ops::look` (the existing `look` implementation), remove `registry.find` and automatic saved-program execution. `look` observes and ranks only. In `cli/src/hook.rs`, remove the saved-program interception/replay path and reuse notices. Hooks may surface a brief but never invoke a selected function automatically.
4. In `cli/src/program.rs::execute` and executor construction, remove `DoOptions.reuse/base/args` fast paths and old `registry` plumbing. A do request always contains an explicit model-written program; selecting a saved function means that program calls `site.name(...)`. Inject the trusted task, current URL/platform and function catalog. After a successful evidence-checked program, build `ProgramEvidence` from the actual result, final grounding proof, effects and graph page types; derive whole-literal goal slots, call `from_program`, upsert, and record call outcomes through `Store::record`. A persistence failure is diagnostic, never a reason to repeat an already dispatched action. Preserve all current write authorization and effect checks.
5. In `crates/program/src/python.rs::FUNCTIONS`, `python/dispatch.rs::{arguments, python_host, python_host_inner}`, and `python/runner.rs::run_python`, register `_functions_call`/`_functions_search`, feed `Catalog::prelude_for` after the ordinary host prelude, and resolve function IDs against the trusted snapshot. Search calls `Catalog::more` with a bounded k and installs the returned aliases. Track nested call effects at runtime, including aliases; never trust static scanning alone. Use the existing SDK's `_sdk_start`/authorization/fetch/result machinery for API calls, not a new HTTP client. Provider reads use fresh collection and schema validation, not source-store rows. Program calls bind whole AST literals, install pre/post write contracts, share budgets/depth and propagate sticky contract/grounding failures. `program/src/reuse.rs` supplies useful budget/restore invariants but its replay/reuse interface is deleted after replacement. Existing low-level guards remain.
6. Run `Store::import_registry` with explicit registry and atlas roots, inspect counts/unproven diagnostics, read back imported IDs, and preserve originals until verified. Remove `crates/registry` and its workspace/dependency entries, registry CLI/MCP commands and tests, `reuse()` host registration and prelude support, CLI replay branches, hook replay, and replay-specific reports/options/docs. Remove obsolete JIT/source/registry/graph brief renderers when caller checks show no consumers. Keep endpoint compilation/SDK transport, passive providers/weights, graph page identity and observation; these supply functions rather than parallel user-facing menus.
7. Acceptance for wiring: `look` performs zero function invocations; all three kinds are visible/callable through one namespace; successful fresh programs become functions; wrong hosts/platforms, unknown params, legacy proof, disabled hosts, stale targets and changed effects fail closed before prohibited dispatch; writes are never retried; nested calls cannot reset limits or disguise effects; `functions("...")` returns callable results within current scope. Run offline local-browser fixtures with isolated profiles and hermetic unit tests. This crate's unit tests do not establish live browser/runtime acceptance.

## Validation

The criterion-free `ranking_5000_functions_timing` test runs 30 warmups and 101 measured `rank` calls over 5,000 realistic descriptors, k=8, with median and p95 printed. Release builds require median below 1 ms; debug builds print timing without a threshold. Run `cargo test -p webjit-functions --release ranking_5000_functions_timing -- --nocapture` for the measured result. Workspace build/tests, clippy with warnings denied, and formatting are required before the additive commit. All tests are offline and use temporary roots, without user atlas or browser access.

Verified on Spark (aarch64), 2026-11-07:

| Command | Result |
| --- | --- |
| `cargo build --release` | PASS |
| `cargo test --workspace --release` | PASS: 470 passed, 0 failed, 136 ignored; includes CLI tests for both binary targets. All 16 new functions tests passed. |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS |
| `cargo fmt --all` and `cargo fmt --all -- --check` | PASS |
| `cargo test -p webjit-functions --release ranking_5000_functions_timing -- --nocapture` | PASS: median **77.9 microseconds**, p95 **84.8 microseconds** for 5,000 functions, k=8. |

The existing duplicate `webjit`/`wj` main-file manifest warning remains. Live browser execution is intentionally unverified until runtime wiring.
