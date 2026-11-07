# Public-release engineering audit

Audit date: 2026-11-07. Base: `702fec97827ea82a16a148a068d35d4edf5b6948`, branch `audit`.
Scope: all Rust modules/manifests in `cli/` and `crates/*`, embedded Python/JS, tests, fixtures and relevant release/reference docs. No product changes.
Inventory: **10 crates, 34,729 Rust lines including tests/examples; 25,818 in `src/`**. References below are relative to this revision.
Severity: **blocker** = stop public release; **should-fix** = concrete correctness, reliability, privacy or maintenance debt; **nice** = lower-risk cleanup. Effort: S = hours, M = 1–2 days, L = several days. Estimates include focused regression coverage.

## Verified baseline and release decision

**Stop release for B1: JavaScript writes qualify for automatic read-only replay.** The remaining findings are independently actionable; passing tests do not negate B1.

| Verification | Observed result |
| --- | --- |
| `cargo build --release` | PASS; manifest warning that `webjit` and `wj` use the same `main.rs`; no dead-code compiler warnings. |
| `cargo test --workspace --release` | FAIL in `webjit-cdp::tests::unavailable_body_does_not_delay_a_run_for_the_command_timeout`, assertion at `crates/cdp/src/lib.rs:1031`; default fail-fast stopped later targets. |
| `cargo test --workspace --release --no-fail-fast` | PASS: **329 passed, 0 failed, 94 ignored**; includes 22 CLI tests executed twice for the two binaries. **307 distinct passing tests**, 86 distinct ignored tests. |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS, same manifest warning. |
| `cargo fmt --all -- --check` | PASS; check-only to preserve read-only scope. |
| `cargo +nightly udeps --version` | Unavailable: nightly exists, `cargo-udeps` is not installed. Build diagnostics plus `rg` caller checks used instead; no claim of complete dependency liveness. |
| `cargo test --release --test conformance -- --ignored --test-threads=4` | ABORT after four reported passes: a `get text` child returned empty stdout/stderr; cleanup panicked again and caused SIGABRT. Host also hit transient ENOSPC during this period; original child exit status was discarded, so its cause is unverified. See T2. |
| `cargo test --release --test conformance -- --ignored --test-threads=1` | PASS: **61 passed, 0 failed**, 461.74 s. All fixture browsers stopped; this does not establish parallel-run stability. |
| Isolated local browser reproductions | B1: first run POST count 1, saved `writes: []`, `look --task` POST count 2 and `replayed`. R1: malformed atlas/recordings panic, exit 101. U3: advertised `jsonld.Product()` produces `NameError`. All fixture browsers use worktree-local XDG directories and were stopped. |

Local evidence: `.audit-{build,tests,tests-full,clippy,fmt}.log`, `.local/audit/` and `.local/conformance/` (not release artifacts). No public-site acceptance, macOS execution, packet capture or fuzz campaign was performed.

## 1. Architecture and leftovers

Production dependencies, verified from `Cargo.toml` manifests (`Cargo.toml:3` enumerates members):

| Crate | Responsibility | Direct workspace dependencies |
| --- | --- | --- |
| `cli` / package `webjit` | CLI/MCP/hook orchestration, browser ownership and concrete `ChromeSurface`. | all nine libraries |
| `core` | Typed tree, targets/actions/effects, Surface/Tabs contracts, resolution and typed cells. | none |
| `cdp` | WebSocket transport, target/session attachment, JS evaluation, recording and legacy HTTP fetch. | none |
| `lift` | AX/DOM materialization, physical tables, compact rendering/completeness. | core, cdp |
| `settle` | JS/network readiness, native navigation barrier and profiling. | cdp |
| `program` | Monty execution, grounding, write/reuse contracts, SDK authorization and current HTTP fetch. | core, settle, cdp |
| `registry` | Parameterized Python capabilities, proof eligibility, binding and nearest retrieval. | core, program |
| `jit` | Recording-to-endpoint compiler, schema/naming/generation, platform publication and static exploration. | program, cdp |
| `sources` (Rust name `sources`) | Passive hydration/JSON-LD extraction, explicit sitemap discovery, snapshot catalog and weights. | core, cdp |
| `graph` (Rust name `graph`) | Structural page identity, observed transitions, bounded route retrieval and static seed crawl. | core, program, jit, sources |

```text
cli -> {core, cdp, lift, settle, program, registry, jit, sources, graph}
registry -> program -> {core, settle -> cdp, cdp}
jit -> {program, cdp}; lift -> {core, cdp}; sources -> {core, cdp}
graph -> {core, program, jit, sources}
```

No production dependency cycle and **no wholly unused crate** found. Dev-only links include program→registry, sources→jit/program and graph→cdp/lift/settle; distinguish these from the production DAG. Graph and sources are wired into ordinary `look`/`do`, not abandoned research crates (`cli/src/brief.rs:80`, `cli/src/program.rs:256`).

| ID | Severity / effort | Evidence and one-line cleanup |
| --- | --- | --- |
| A1 | nice / S | Zero Rust callers, including tests: `cdp/src/lib.rs:536` `json_endpoints`, `settle/src/lib.rs:204` `action_mark`, `jit/src/lib.rs:89` `site_origin`; `site_host` at :79 is only used by `site_origin`. Delete these public surfaces unless an external API commitment is documented. Paths here are under `crates/`. |
| A2 | nice / S | `crates/lift/src/lib.rs:884` `diff` has no workspace caller; `crates/jit/src/inline.rs:191` `prefetch_section` is only reexported/documented; `crates/program/src/sdk_fetch.js:1` has no `include_str!` or other workspace reference. Remove unused implementation and update its current docs, retaining historical benchmark evidence. |
| A3 | should-fix / M | `crates/sources/src/compile.rs:32` `ingest_metadata` and :40 `call` are tested adapters without runtime callers; `sources/src/lib.rs:135` `cost_class` is never consumed; `sources/src/weights.rs:132` credit has no product caller. Keep active extraction/retrieval, remove unused adapter/cost scaffolding and describe weights as priors until real credit wiring exists; see U3. |
| A4 | nice / S | No `tracing` reference in either `crates/cdp/src/` or `crates/lift/src/`, despite manifest dependencies at `cdp/Cargo.toml:15`, `lift/Cargo.toml:12`; workspace `globset` and `tracing-subscriber` declarations at `Cargo.toml:21,23` have no inheritors. Remove and rebuild; confirm with udeps when available. |

## 2. Largest files and functions: concrete boundaries

Ten largest **production** Rust files (exclude test-only modules and examples). Splits preserve public reexports and behavior; do correctness work before moving it.

| File / line | Lines | Severity / effort | Proposed modules |
| --- | ---: | --- | --- |
| `crates/program/src/python.rs:1` | 1,780 | should-fix / L | `python/{chunks,values,dispatch,dom_reads,data_calls,runner}.rs`; keep Monty resume/deadline ownership in runner. |
| `crates/program/src/executor.rs:1` | 1,727 | should-fix / L | `executor/{state,navigation,observations,actions,guards,parallel}.rs`; actions owns retries and post-dispatch outcomes. |
| `crates/core/src/lib.rs:1` | 1,447 | nice / M | `tree.rs` Node/Tree/rendering, `target.rs` matching/canonicalization, `surface.rs` contracts/effects, `blocked.rs`, `paths.rs`; move :963–1406 tests alongside behavior. |
| `crates/cdp/src/lib.rs:1` | 1,155 | should-fix / M | `connection.rs` transport/pending requests, `browser.rs` targets/session cache, `page.rs` evaluation/native actor; move legacy fetch into the shared transport in D5. |
| `cli/src/browser.rs:1` | 1,106 | nice / M | `browser/{discovery,identity,state,lifecycle,doctor}.rs`; move CfT download alongside patched install under `browser_install/`. |
| `cli/src/surface.rs:1` | 1,052 | should-fix / M | `surface/{tree,actionability,input,data,tabs}.rs`; retain one cache/readiness owner; move hit-test/live tests beside relevant implementation. |
| `crates/lift/src/lib.rs:1` | 927 | should-fix / M | `ax.rs` parse/build, `dom.rs` bounded/subtree/frame material, `brief.rs` structure/render/completeness, `table.rs`. |
| `crates/program/src/sdk.rs:1` | 917 | nice / M | `sdk/{catalog,fingerprint,authorize,prelude,schema}.rs`; catalog validates disk format once before other modules operate. |
| `cli/src/program.rs:1` | 803 | nice / M | `program/{request,execute,replay,graph_observer,result}.rs`; typed results passed to CLI/hook/MCP, never parsed back from text. |
| `crates/program/src/sdk_fetch.rs:1` | 775 | should-fix / M | Separate `cookies`, `headers`, `response` and transport loop; move reusable HTTP mechanics into cdp, retain program write policy in program. |

Inclusive workspace top ten, to avoid hiding test/research size: python 1,780; executor 1,727; `crates/program/tests/executor.rs:1` 1,688; core 1,447; cdp 1,155; browser 1,106; `crates/program/src/sdk_fetch_tests.rs:1` 1,063; surface 1,052; `crates/jit/examples/census.rs:1` 950; lift 927. **nice / M**: split executor tests into reads/validation/navigation/reuse, fetch tests into cookies/redirects/auth/decoding/writes, and census into collection/report modules; they are executable coverage/research tools, not product dependencies.

Ten largest production function bodies, measured from `fn` line through closing brace (nested helpers count):

| Function / file:line | Lines | Severity / effort | Exact extraction |
| --- | ---: | --- | --- |
| `python_host_inner`, `crates/program/src/python.rs:723` | 718 | should-fix / L | Dispatch to DOM reads/actions, SDK calls, raw data calls, and completion handlers; one argument schema shared by validation/dispatch. |
| `act`, `crates/program/src/executor.rs:1068` | 376 | should-fix / L | `prepare_target`, `dispatch_once`, `retry_pre_dispatch`, `observe_effect`; explicitly track whether dispatch happened. |
| `execute`, `crates/program/src/sdk_fetch.rs:376` | 316 | should-fix / M | Cookie/header setup, checked redirect/auth state machine, bounded response decoder; preserve no-write-retry property. |
| `run_python`, `crates/program/src/python.rs:1443` | 275 | should-fix / M | Prelude initialization, feed/resume loop and outcome finalization; one deadline and one restoration path. |
| `fingerprint`, `crates/program/src/sdk.rs:48` | 238 | nice / M | Header/tag/path/JSON evidence collectors plus one conflict/score reducer. |
| `go`, `cli/src/main.rs:228` | 232 | nice / M | Command dispatch returns typed output; one final JSON/text/error renderer, including look/do. |
| `execute`, `cli/src/program.rs:381` | 213 | nice / M | Parse/validate request, select replay/fresh path, publish continuation/capability, build result. |
| `python_host`, `crates/program/src/python.rs:515` | 207 | should-fix / M | Before/after write contract and evidence recording around a smaller dispatch call. |
| `seed`, `crates/graph/src/seed.rs:292` | 206 | nice / M | Bounded GET queue, validated page collection and graph publication phases. |
| `fetch_options`, `crates/cdp/src/lib.rs:602` | 193 | should-fix / M | Delete duplicate loop after preserving `Page::fetch` adapter onto the canonical transport. |

Including tests/examples adds `cli/tests/conformance.rs:294` `conformance` (275 lines) and census `inspect` at :458 (206, tied with seed). **nice / M**: split conformance assertions by invariant; census inspection by source collector. Counts are lexical spans, not cyclomatic complexity.

## 3. Duplication and canonical homes

| ID | Severity / effort | Evidence → canonical home and fix |
| --- | --- | --- |
| D1 | should-fix / M | URL handling differs at `cli/src/ops.rs:22`, `prefetch.rs:113`, `hook.rs:197`, `program.rs:51`, `crates/cdp/src/lib.rs:24`, `registry/src/lib.rs:103`, `registry/src/nearest.rs:24`, `jit/src/lib.rs:79`, `sources/src/lib.rs:121`. Put HTTP URL/origin/site-key parsing in `core::url`; keep prompt extraction and CDP-endpoint validation separate callers. Registry's manual colon split mishandles userinfo/IPv6; reject dot-only filesystem components too (`registry/src/lib.rs:196`). |
| D2 | should-fix / M | Atomic/private writes differ at `cli/src/session.rs:64`, `browser.rs:76,364`, `prefetch.rs:20`, `crates/jit/src/ingest.rs:25`, `graph/src/store.rs:486`, `sources/src/weights.rs:159`, `program/src/sdk.rs:610`; registry writes directly. Canonical `core::storage` bounded JSON read/private atomic write with unique temp, fsync file+parent and cleanup; domain owners retain locking. |
| D3 | nice / M | Python literals/JSON helpers overlap at `crates/jit/src/lib.rs:25`, `jit/src/naming.rs:100`, `program/src/sdk.rs:654`, `program/src/sdk_prelude.py:9`, `jit/src/sdk_support.py:39`. Keep ABI-sensitive Python-compatible identity encoding in jit, one Python literal emitter in program, one embedded URL/body encoder; differential-test against existing goldens before consolidating. |
| D4 | should-fix / M | Target matching/canonicalization spans `core/src/lib.rs:691,825,916,1411`, `program/src/executor.rs:155,643,931,1022` and `cli/src/ops.rs:17,329`. Core owns matching tiers and candidate identities; program owns stale-ref history; CLI action commands should share write resolution/reporting rather than its more permissive read resolver. |
| D5 | should-fix / L | `crates/cdp/src/lib.rs:602` and `program/src/sdk_fetch.rs:376` implement different cookies, Set-Cookie, retry, decoding, redirect and GraphQL rules. Legacy transport is **live** via `sources/src/sitemap.rs:117`. Put a Session-trait-based process HTTP engine in cdp; keep GraphQL/write authorization in program; preserve Page::fetch as a read-only adapter so sources never depends on program. |
| D6 | nice / M | `cdp::Connection::connect` (:79), `cli/src/browser.rs:463,833`, `browser_install.rs:106` and the two fetch loops rebuild clients. Reuse one CDP discovery client, one download client, and pooled process-fetch clients with per-request timeout; preserve different proxy/redirect/trust policies instead of creating one universal client. |
| D7 | should-fix / M | Brief/page metadata assembly repeats at `cli/src/brief.rs:9`, `ops.rs:280`, `surface.rs:455`; hook :186 reparses a result string. Canonical typed page/result rendering in CLI brief/result modules; hook consumes structured result, compact tree rendering stays in lift. |
| D8 | nice / M | Readiness orchestration overlaps `cli/src/surface.rs:64,280,517`, `program/src/executor.rs:332,944,1602`, `settle/src/lib.rs:297`, `settle/src/navigation.rs:134`. Settle owns certificates/deadlines, surface owns bracketed reads, executor owns guard retries; remove duplicate settling only after round-trip measurements. Native and stock engines remain distinct mechanisms. |
| D9 | nice / M | HTML-to-data/table behavior overlaps `jit/src/ssr.rs:32`, `program/src/lift_html.js:1`, `lift/src/table.js:1`, `core/src/table.rs:6`; e.g. rowspan handling differs. Define one lifted-data contract and parity fixtures; keep native/ARIA physical table merge in core and SSR render adapters separate. |

## 4. Robustness, persistence and locks

| ID | Severity / effort | Finding → one-line fix |
| --- | --- | --- |
| R1 | should-fix / M | Malformed disk/input Values reach **mutable** JSON indexing and unchecked shapes: `jit/src/ingest.rs:124,134,169,214,238`, `jit/src/label.rs:106,121`, `jit/src/generate.rs:225`, `program/src/sdk.rs:315`. Reproduced `endpoints.json = [42]` and scalar JSONL records causing exit-101 panics; a 1,000,000-character route also panics on `CompiledTooBig` at `jit/src/ingest.rs:69`. Validate typed outer envelopes/record/endpoint shapes before mutation and return regex compilation errors, with path+record index+repair step. Ordinary immutable Value indexing often returns null; do not label all indexing as a panic. |
| R2 | should-fix / M | `crates/lift/src/lib.rs:421` recursively follows unvalidated AX child IDs with no cycle/depth budget; `bounded_ax` :385 indexes parents without bounds validation. Bound traversal depth/visits and validate parent indices, returning incomplete evidence instead of stack exhaustion or indexing panic. Browser output is normally well formed; corrupt peer/fixture behavior is untested. |
| R3 | nice / S | `graph/src/seed.rs:159` public `tree_from_html` expects URL validity; `cli/src/browser.rs:468` expects client construction. Return contextual Results at public input/resource boundaries; retain invariant-proven regex literal/Monty type/locked-state unwraps rather than mechanically replacing all test assertions. |
| R4 | should-fix / M | `registry/src/lib.rs:343,355` store/record use unlocked truncating writes; sessions serialize only one session, so two sessions can corrupt the same capability or lose counters. Use stable per-site flock, atomic replacement and saturating counters; report write failures instead of swallowing them. |
| R5 | should-fix / M | `cli/src/ops.rs:460` close bypasses session lock, removes in-memory state before checking endpoint, ignores target-close failure and deletes only session JSON; another process can lose its tab/session state after partially completing work. Lock close through the normal handoff, validate endpoint first, surface closure failures and remove all session sidecars. |
| R6 | should-fix / M | `cli/src/browser.rs:541` blocking flock in spawn_blocking survives cancellation; graph/source `lock_exclusive` calls (`graph/src/store.rs:427`, `sources/src/weights.rs:176`) block async callers. Use cancellable LOCK_NB acquisition like session :39/ingest :292; bounded waits name lock path/next step. |
| R7 | should-fix / M | `cli/src/ops.rs:129,222,227` refs/task/navigation sidecars truncate directly and load failures become missing state; `session.rs:36`, registry :219 silently skip invalid JSON. Atomic writes plus explicit corruption diagnostics; preserve corrupt originals and distinguish absent from unreadable/invalid. |
| R8 | should-fix / M | `jit/src/ingest.rs:44,50` reads entire arbitrary metadata/recordings; registry :219 does likewise; `sources/src/weights.rs:139` checks size only **after allocation**. Bound reads before allocation and cap total records/decoded data; share core reader, retain SDK's existing 8 MiB and graph's bounded-reader behavior. |
| R9 | should-fix / M | `program/src/executor.rs:200,222,295`, `python.rs:679,1457` accumulate host evidence, vars, events and ref history outside Monty's 64 MiB heap limit; repeated full reads can grow host memory until a load-scaled deadline. Enforce a total host-evidence budget and report incomplete/deopt before allocation exceeds it. |
| R10 | should-fix / M | `cli/src/ops.rs:15,110` retains every named MCP session/connection and extends ref memory indefinitely; session names are unbounded. Evict inactive handles/ref histories with a documented limit while preserving on-disk tab identity. |
| R11 | should-fix / M | `SurfaceError` is typed (`core/src/lib.rs:407`) but executor erases it to strings (:120), SDK returns strings, retries/failure_class inspect text (`executor.rs:1323`, `sdk.rs:638`). Preserve typed failure class and dispatch phase inside runtime/transport; format actionable text only at CLI/MCP boundaries. |
| R12 | should-fix / S | Cause+next-step is inconsistent: `cli/src/jit.rs:50` "JIT compiler timed out", `program/src/sdk.rs:483` "unknown SDK endpoint", `cli/src/surface.rs:798` "no option …", bare file IO from main :299. Add operation/path/target and a concrete retry/inspect/reset action without duplicating lower-level context. |

Paths omitting `crates/` above denote that directory. Mutex poison unwraps in cdp/settle/profile are conditional on an earlier internal panic, not independently demonstrated input vulnerabilities.

Current lock order, checked by call sites:

```text
Ops: session flock -> browser lifecycle flock (lazy endpoint/start only)
     -> host .compile.lock (inline JIT, nonblocking), source lock OR graph lock
Detached ingest / seed / explore: host .compile.lock -> platform .compile.lock
Graph updates: one host OR platform graph.lock at a time; released before next
Sources: one sources.lock OR source-weights.lock at a time
Registry: no process lock; SDK disable files: process-local Mutex only
```

No reverse browser→session acquisition or proven lock-order deadlock found. Host/platform graph publication is two independent transactions. `program/src/sdk.rs:612` disable markers can race with compiler deletion across processes; **R13, should-fix / M**: serialize disable/re-enable under a stable per-endpoint lock, leaving host→platform order intact. Never unlink stable lock files as a cleanup mechanism.

### What actually prunes storage

| Store / source | Current policy | Finding / fix |
| --- | --- | --- |
| Runs, `cli/src/jit.rs:9,26` | Before creating a run, lexicographically prune directories to 19; new run makes 20. Successful detached ingest removes raw requests (`main.rs:257`). | **G1 should-fix / M:** no byte/age budget or active-run lock; concurrent creators can exceed cap or delete active ingest input. Serialize rotation, protect active runs, enforce age/bytes. |
| Atlas host endpoints, `jit/src/ingest.rs:231,247` | Last 512 endpoints; dedup examples/actions/origins capped to 20 on merges. Compiler logs retain 20 lines. | **G2 should-fix / M:** no total bytes/host count eviction; schema/sample bytes can exceed the loader's 8 MiB and freeze inline reads. Bound serialized catalog and prune least-recent endpoints/hosts. |
| Atlas retained JSONL, `jit/src/ingest.rs:349,382,421` | Normal ingest removes all retained history on success; retains last 20 files on failure. | **G3 should-fix / M:** manual `compile_all` retains imported recordings without count/byte pruning; impose the same private retry/retention policy. |
| Platform/disabled catalogs, `jit/src/platform.rs:72,137`, `program/src/sdk.rs:610` | Shared endpoints merge indefinitely; disabled markers removed when normal matching traffic succeeds. | **G4 should-fix / M:** cap shared catalog bytes/entries and expire obsolete markers/schema variants. |
| Registry, `registry/src/lib.rs:361,372` | Manual prune removes decodable ineligible entries; clear removes decodable entries; no age/count/byte pruning. | **G5 should-fix / M:** bounded per-site/global retention, quarantine malformed entries, and make clear/prune report actual deletion failures. |
| Graph, `graph/src/store.rs:16,435,455,458` | Each update evicts to 256 pages, 1,024 edges, 4 MiB; drops dangling edges; calls/page 32, fields 64. | Bounds exist. **G6 nice / S:** global host/platform directories still never expire; add to global atlas GC, preserving shared active graphs. |
| Sources/weights, `sources/src/compile.rs:479`, `sources/src/weights.rs:51,183` | Source snapshot replaced by full URL key; catalog/weight file rejects >32 MiB; weights decay over 30 days. | **G7 should-fix / M:** decay does not remove keys, full URL/query variants accumulate, and hitting the cap stops new writes. Evict old URL/host entries before reaching cap. |
| Screenshots, `cli/src/ops.rs:240` | Explicit CLI screenshot writes timestamped JPEG; no pruning. Program callback (`screenshot.rs:26`) captures/discards bytes; MCP returns image bytes, does not save a screenshot file. | **G8 should-fix / S:** rotate default output directory by bytes/age; never delete explicit user-chosen output files. |
| Browser/session/profile logs, `browser.rs:662`, `session.rs:73`, `settle/src/profile.rs:44,74` | Browser log appends forever; session clear leaves sidecars; profiler appends file and retains in-memory spans forever. Prefetch does cap logs to eight ×64 KiB (`prefetch.rs:78,155`). | **G9 should-fix / M:** rotate browser/profile logs, bound profiler records, and expire orphan session state. Browser profiles/download versions also need explicit disk accounting and user-controlled cleanup. |
| In-memory network, `cdp/src/recording.rs:123,237,254` | 2,048 rows/live-header keys, <1 MiB body and 32 MiB decoded bodies per connection. | Bounds exist. **G10 nice / M:** header/post-data bytes and detached session/frame maps lack equivalent aggregate limits; cap and retire them when targets detach. |

### Formats and migration

| Format / source | Version behavior | Finding / one-line fix |
| --- | --- | --- |
| Atlas endpoints/platform/disabled JSON, `program/src/sdk.rs:305`, `jit/src/ingest.rs:131` | Flat endpoint arrays and wrapped `{endpoints,origins}` accepted by loader; no schema version; generator rewrites in place. | **V1 should-fix / M:** version envelope, validate before merge, explicitly migrate known unversioned shapes and reject unknown future versions with repair guidance. |
| Registry, `registry/src/lib.rs:18,29,72` | `contract_version=3` is replay eligibility, not a full file-format version; missing fields fail closed as legacy; manual prune, no migration. | **V2 should-fix / M:** separate schema/evidence versions, retain fail-closed eligibility, and expose counts of stale/corrupt entries rather than silently ignoring them. |
| Graph, `graph/src/lib.rs:142`, `graph/src/store.rs:50,430` | `version=1`, `g1_` identities; load/update reject other versions; no migration. | **V3 nice / S:** document reset/export behavior and add future-version tests; rejection is already safe. |
| Sources and weights, `sources/src/compile.rs:13`, `sources/src/weights.rs:24` | Unversioned URL→brief map and host/platform observations; serde structure is the only compatibility gate. | **V4 should-fix / M:** version both envelopes and migrate current maps; bound and validate provenance/numeric weights before rank/update. |
| Generated SDK, `jit/src/generate.rs:330`, `program/src/sdk.rs:300` | Monty generation exists, but runtime reconstructs prelude from metadata; presence of `sdk.py` and one of two Monty filenames gates load. | **V5 nice / M:** define metadata as authoritative ABI, remove redundant artifact-presence gate/legacy filename once compatibility is explicit; avoid brittle SUPPORT substring replacement when generating Monty. |

## 5. Performance: named fixes

No speedup claims below are benchmarked. The algorithms/round trips are visible in source.

| ID | Severity / effort | Hot function / fix |
| --- | --- | --- |
| P1 | should-fix / M | `Executor::read` (`crates/program/src/executor.rs:1494`) resolves each indexed `read_all` match by a fresh full-tree scan; `python_host_inner` (`python.rs:1383`) repeats the loop to create Monty objects. O(matches × nodes), performed twice: resolve a match set once and build both representations from it. |
| P2 | should-fix / S | `lift::render` (`crates/lift/src/lib.rs:817`) clones each node **including descendants** and immediately clears children, quadratic on deep trees. Construct a shallow rendered node/borrowed line directly. |
| P3 | should-fix / M | `lift::completeness` (:670) scans brief lines/text for every tree node; `core::resolve` (`crates/core/src/lib.rs:691`), `canonical` (:1411), suggestions (:925) repeatedly normalize and index all nodes. Carry emitted-ref metadata from render; build one borrowed index/normalized candidate set per tree generation. |
| P4 | should-fix / M | `ChromeSurface::tree` (`cli/src/surface.rs:409`) clones the entire cached Tree before checking its stamp, then fresh_tree forces repeated lift; `python_host` :540/661 serializes/hashes full document multiple times per action. Check certificate before cloning; share one immutable generation and one pre/post digest for contracts, reports and graph. |
| P5 | should-fix / M | `ChromeSurface::find_css` (`surface.rs:489`) serially describes every node (N round trips). Run DOM.describeNode in batches of 32 and restore selector order before returning refs; retain verifiable backend identities. `bounded_ax` (`lift/src/lib.rs:344`) already batches 32 per-node AX calls: measure its call count before replacing that path. |
| P6 | should-fix / M | `Settler::mark_action/effect` (`settle/src/lib.rs:214,251`) repeatedly captures full outerHTML and separately reads location; surface/action/executor add more settle/tree calls. Return URL/effect/stamp in one evaluation and reuse post-action tree; keep pre-dispatch hit test and evidence fences. |
| P7 | should-fix / M | `Recording::requests` (`cdp/src/recording.rs:320`) reparses every body on every call; `brief::page` :35–65 constructs requests plus clones recorded rows for a second pass. Parse body once per completed row, expose borrowed/session-scoped summaries and filter before cloning. |
| P8 | should-fix / M | `Registry::nearest/bind/find` (`registry/src/nearest.rs:79,151`, `registry/src/lib.rs:235`) repeatedly read all JSON capabilities, clone before ranking and compile template regexes; nearest can repeatedly load SDKs for missing platform metadata. Cache/index by site/id and directory generation; validate/parse each entry once per request. |
| P9 | should-fix / M | `Store::route` (`graph/src/retrieval.rs:101,158`) scans all edges per BFS path and calls `Weights::weight` inside destination×term×call loops; each weight re-reads full JSON (`sources/src/weights.rs:82`). Load one weight snapshot and preindex adjacency/features per retrieval. |
| P10 | nice / M | `compile_host_local/templates` (`jit/src/ingest.rs:142`, `jit/src/template.rs:121,161,242`) use linear bucket/endpoint searches and repeatedly parse/lift responses; only inline path pre-lifts HTML (:51). Precompute decoded record material, hash-index endpoint/bucket keys, use sets for action/example dedup. |
| P11 | nice / S | `browser::doctor` (`cli/src/browser.rs:993`) recursively counts atlas, registry and entire data root separately, rescanning nested trees; synchronous --version has no deadline (:923). One traversal by category and a bounded version probe. |

## 6. Test health and conformance gaps

329 passing executions are **307 distinct tests**, not 329 independent scenarios. No line/branch coverage tool was run. Coverage below maps assertions and call paths, not a coverage percentage.

| Area | Distinct passing tests | Actually exercised / important omissions |
| --- | ---: | --- |
| CLI | 25 | 22 unit tests plus hook refusal, JIT CLI and MCP tool discovery; browser identity/lock helpers, hook parsing/settings and trailer formatting. Real ops/readiness/attach behavior is largely ignored-browser coverage. |
| core | 19 | Resolution/ambiguity/stale candidates, prose/block heuristics, typed values/table spans; no malformed/deep generated-tree stress or path-key confinement tests. |
| cdp | 15 | Fake WebSocket transport/native actor, connection errors/large frames, recording/redaction/limits; legacy Page HTTP fetch has only pure origin-policy coverage. |
| lift | 8 | AX fixture corpus plus six brief regressions and control-state unit test; live DOM/iframe/visibility extraction is conformance, not the saved corpus. |
| settle | 3 | NetState resource classes and native navigation state predicates; actual JS scheduler instrumentation, timer cancellation and late attach need browser tests. |
| program | 146 | 74 units (including HTTP tests with real loopback servers and mocked CDP), 54 fake-Surface executor cases, 17 write-contract cases, one Monty compatibility case. Strong SDK redirect/auth/decoding/write tests; no JS write-replay case, disk schema fuzzing or host-memory budget test. |
| registry | 9 | Parameterization, escaping/binding, proof/write metadata, deterministic ranking; no cross-process writers, ENOSPC/interrupted atomicity, oversized files or GC. |
| jit | 64 | Compiler/schema/generation goldens, safety/GraphQL, incremental/platform/inline behavior; no malformed outer Values, enormous dynamic route pattern, concurrent readers/partial bundle publication tests. |
| sources | 6 | Saved extraction fixtures, provenance/bounds/sitemap parsing/ranking and one weight-decay test; does not prove runtime-callable source functions or production credit updates. |
| graph | 12 | Structural identity/transition/routing, bounded loopback seed, source weights, actual fake-Surface executor observer and concurrent graph updates; no loaded traversal IO-count assertion. |

Zero direct tests of meaningful modules/paths: `cli/src/prefetch.rs:1` handoff/cancellation (existing hook test exits before it); `cli/src/graph.rs:25` command adapter; `cdp/src/budget.rs:14` scale/observe math; `settle/src/profile.rs:25` async span nesting; `jit/src/collect.rs:7` collector adapter and `jit/src/explore.rs:20` whole crawler (safe_link itself is tested); `lift/src/lib.rs:884` diff. `cli/src/ops.rs` has **zero colocated tests** but substantial ignored integration coverage. Graph page/retrieval/seed, all JIT compiler files, and source compile/page/sitemap have no colocated tests **but are covered by integration suites**; do not report them as untested modules.

| ID | Severity / effort | Test-health finding / fix |
| --- | --- | --- |
| T1 | should-fix / S | `crates/cdp/src/lib.rs:1031` compares elapsed work against a newly recomputed global latency/load budget; failed first run, passed rerun. Capture a stable budget and use deterministic timeout/recording completion assertions; isolate process-global latency measurements between concurrent tests. |
| T2 | should-fix / M | `cli/tests/conformance.rs:212,224,255` discards child exit status then panics while decoding; Drop calls the same panic-producing path. Observed double panic aborted all remaining tests and left owned browsers. Preserve signal/status and artifact paths, use non-panicking cleanup with an independent stop fallback, and isolate case failures. |
| T3 | should-fix / M | `cli/tests/conformance.rs:193`, `write_replay.rs:27` hardcode `chromium`; macOS Chrome discovery is broader (`browser.rs:294`). Add a documented browser override and executable preflight; headless conformance needs **no Xvfb**. For CDP-dependent suites, supply explicit disposable headless launch/XDG/stop recipe; do not run all ignored tests against one shared session. |
| T4 | should-fix / M | `.github/workflows/ci.yml:28` runs default tests only; all **61 conformance tests** stay ignored. Add a separate pinned-stock-browser offline conformance job and retain failure artifacts; keep public-site/native-patched acceptance in opt-in jobs. |
| T5 | nice / S | `crates/program/tests/monty_compat.rs:22` expects ≥12 installed user atlases; public-network tests require external sites/credentials-free but mutable content (`jit/tests/solid_browser.rs:147,368`, `sources/tests/live.rs:120`). Classify local-corpus, disposable-local-browser, public-network, and user-atlas tests explicitly; ship fixtures for local acceptance. |
| T6 | should-fix / M | Default tests include subprocesses inheriting environment (e.g. `cli/tests/jit.rs:17`) and PID-only temporary roots (`registry/src/lib.rs:517`, `program/tests/writes.rs:292`). Clear runtime/profile/proxy overrides where relevant and use unique task-local roots with cleanup; assert tests cannot read/write a real user's atlas. |

Manifest has **55 cases**: I1=21, I2=13, I3=9, I4=6, I5=6 (`cli/tests/fixtures/conformance/manifest.json:1`); six supplementary tests make the browser target 61.

| Invariant | Existing evidence | Gap and checkable addition (all **should-fix / M**) |
| --- | --- | --- |
| I1: requested content retrievable | 500 table rows, 750 list entries, large article/DOM tail, same-origin iframe, open shadow DOM, pagination. | **T7**, `cli/tests/conformance.rs:578`: add deep/nested and inaccessible cross-origin frames, virtualized/recycled rows and nested shadow roots; assert explicit incomplete scope or exact recovered tail. |
| I2: observe rendered state | Hydration replacement/schedulers, delayed redirect, loading shells, XHR filters, disabled controls. | **T8**, :658: add late attachment with preexisting callbacks, worker-driven updates, event-stream loss, navigation during stamp/lift and perpetual unrelated timers; never certify stale data. |
| I3: incomplete cannot prove absence/count | Partial tree/brief, unrendered collection, load-more, numbered pagination, genuine empty page. | **T9**, :600: add alternative/localized count wording, empty intermediate pages/cursor pagination and scoped reads followed by site-wide counts; assert scope-aware incompleteness. |
| I4: unsupported answer facts identified | Hidden/unread content, unrelated proof, no-read answer, known factual tokens. | **T10**, :614 and `grounding.rs:139`: lexical grounding misses arbitrary lowercase claims and does not prove relationships between matched numbers/entities. Add contradicted/recombined facts and transformed table answers; describe the contract as lexical evidence checks, never semantic truth verification. |
| I5: ineffective/blocked action cannot succeed | Overlay/disabled/preventDefault/reverted fill/select plus transient obstruction. | **T11**, :617 and `program/src/write_kinds.rs:51`: add arbitrary JS/aliased calls, intercepted popup/new-tab actions, dispatch timeout after server commit and cancelled cleanup; assert one dispatch and no automatic write replay (B1). |

## 7. Configuration and UX

| ID | Severity / effort | Evidence → fix |
| --- | --- | --- |
| U1 | should-fix / S | `cli/src/main.rs:52` --verbose is parsed but never read; main always prints full anyhow chains (:212). Remove the flag or implement distinct normal/detailed rendering with a meaningful test. |
| U2 | should-fix / S | `browser foreground on/off` only persists/displays a preference (`browser.rs:84,525`); `session::attach` passes `!external` (:83), never that preference. Reference :157 admits this, CLI help promises retries. Remove the no-op command or finish the documented foreground/restore flow; do not silently change attach focus behavior. |
| U3 | should-fix / M | `cli/src/brief.rs:93,100` renders source signatures from `sources/src/compile.rs:439`, but runtime FUNCTIONS (`program/src/python.rs:17`) and SDK prelude expose no hydration/jsonld namespace. Reproduced `jsonld.Product()` NameError. Render source descriptions with an executable current read recipe until an actual adapter is implemented; do not advertise callable functions. |
| U4 | should-fix / M | `cli/src/main.rs:286,320` look/do return text early regardless of global --json; `program` honors it. Route typed outputs through one renderer; define JSON for look including replay/deopt, and update hook to consume it. |
| U5 | should-fix / S | `cli/src/hook.rs:187` recognizes **prefix** `replayed (`; `ProgramResult::text` writes answer first then replay marker (`program.rs:180`). Existing context test uses an obsolete synthetic string. Parse structured result, add hook test using actual ProgramResult output. |
| U6 | nice / S | `jit explore --cdp/--goal` are accepted (`cli/src/jit.rs:68`) then ignored as `_cdp/_goal` (`jit/src/explore.rs:20`); top-level --cdp is also irrelevant to this static crawl. Remove obsolete options and document static behavior; reject unknown/missing JIT flags instead of windows-based silent parsing (:42). |
| U7 | should-fix / S | `program/src/sdk.rs:425,445` emits send_origin/referrer; new transport always sends Origin/full base Referer (`sdk_fetch.rs:501`), legacy transport also ignores them. Implement an explicit typed header/referrer policy or remove dead options; see S3. |
| U8 | nice / M | Doctor (`browser.rs:916`) reports discovery/CDP/features/paths/bytes/prefetch but no writability, free space, browser install provenance, stale/schema-invalid stores or retained-sensitive-data categories. Add bounded read-only checks and actionable diagnostics; never auto-start an attached tab during diagnosis. |
| U9 | should-fix / M | First browser command on macOS with no browser triggers CfT download (`browser.rs:654,833`) then headed offscreen launch because macOS implies display (:600); `mcp::serve` also prewarms (:170). Download progress is lost in MCP prewarm stderr. Add an offline-tested macOS discovery/install/first-tool scenario and expose actionable install failure to the first tool call. Actual macOS launch was not tested here. |
| U10 | should-fix / S | `prefetch.rs:204` discards the boolean settle result and publishes outcome ok; `WEBJIT_JIT=0` prevents network recording/JIT but look still writes source snapshots and graph (`brief.rs:81,111`). Require settle success for prefetch publication and document the JIT switch's narrow meaning; it is not a persistence/privacy off switch. |

Product knobs verified in source: WEBJIT_CDP/SESSION, WEBJIT_CHROMIUM, XDG_DATA_HOME/STATE_HOME/RUNTIME_DIR, WEBJIT_JIT, WEBJIT_NO_SCREENSHOT (program captures only), WEBJIT_PROFILE_JSON, CLAUDE_CONFIG_DIR, PATH and display variables. WEBJIT_CHROMIUM_DEFAULT is **compile-time**, WEBJIT_BUILD_VERSION is build-generated. No dead runtime BDU_* variable or bdu crate/module found. `wj` is an intentional executable alias (`cli/Cargo.toml:11`); old `bdu` names occur in historical `bench/reference/0b42c15/README.md:12` and judge/comparison artifacts, not the current runtime. **U11 nice / S**: label archival commands clearly; retain historical evidence rather than renaming recorded results.

## 8. Security and data flow

No model-provider client, telemetry exporter or autonomous model call found in the ten crates. MCP returns content to its **host client**, which can send it onward; local-only webjit execution does not make host model use private.

| What leaves / when | Source and boundary |
| --- | --- |
| Browser navigation, actions, page JS/subresources | `cli/src/surface.rs:634`, `crates/cdp/src/lib.rs:499,565`; ordinary browser traffic, including arbitrary host-authored js(). Browser traffic is not restricted to process-fetch allowlists. |
| Process fetches with live cookies/headers and optional bodies | `program/src/sdk_fetch.rs:376,491`, legacy `cdp/src/lib.rs:602`; HTTP(S), no URL userinfo, allowed origins checked before requests and redirect hops. Current fetch strips credentials on cross-origin redirects, never retries writes; a same-origin browser-fetch fallback exists at :694. |
| Explicit exploration/graph seed | `jit/src/explore.rs:20`, `graph/src/seed.rs:292`; additional process GETs on the selected origin, fixed budgets, no script execution or browser credentials. Seed has default public hosts (`cli/src/graph.rs:29`). |
| Sitemap/robots opt-in discovery | `sources/src/sitemap.rs:113,162`; bounded same-origin process GET via legacy Page::fetch; ordinary `look` passes discovery=false. |
| Browser installation, including automatic first-run fallback | `cli/src/browser.rs:838,864`, `browser_install.rs:89,168`; CfT metadata/archive hosts, or explicitly supplied manifest/asset location. This is extra outbound traffic beyond page browsing and data APIs. |
| CDP | Browser discovery GET plus WebSocket; explicit endpoint accepts remote HTTP(S) (`browser.rs:94`), server-provided WebSocket URL trusted (`cdp/src/lib.rs:79`). Owned browser binds loopback; attached/explicit endpoints are a separate trust boundary. |

| ID | Severity / effort | Security finding → fix |
| --- | --- | --- |
| B1 | **blocker / M** | `program/src/write_kinds.rs:51` omits js(), runtime `python.rs:1023` executes arbitrary JS outside before/after-write contracts, `cli/src/program.rs:605`/hook :149 auto-replay when writes is empty. Reproduced local POST replay without confirmation. Mark runtime JS use/unknown host-call effects non-auto-replayable, reject uncontracted JS on stored replay **before dispatch**, and bump replay eligibility to invalidate existing unclassified entries; static call-name scanning alone misses aliases. |
| S1 | should-fix / M | `cdp/src/recording.rs:63,186,218,311` hashes sensitive headers but stores full URLs/query strings, post_data, HTML/JSON bodies and action targets; `jit/src/template.rs:259` retains response samples/examples, `crates/jit/src/naming.rs:158` copies values into generated docstrings; failed/imported recordings persist (G3). Add a documented sensitive-data policy and bounded raw retention, redact credential-shaped URL/body fields before durable publication, and avoid copying raw examples into shared platform params. Header hashing is not body redaction. |
| S2 | should-fix / M | Registry stores verbatim task/program/slot examples with ordinary umask-based file/dir modes (`registry/src/lib.rs:300,343`); screenshots use ordinary mode (`cli/src/ops.rs:255`). These can contain passwords/private page text. Create private roots/files (0700/0600), repair owned existing permissions and document explicit screenshot/export sensitivity. Runs are 0700, atlas JIT hosts 0700, source/graph atomic data files 0600; do not claim all storage is world-readable. |
| S3 | should-fix / M | `program/src/sdk_fetch.rs:502` sends **full page URL** as Referer even to allowed foreign origins, bypassing browser referrer policy; cookies/auth are intentionally exported from CDP (:494,437). Apply same-/cross-origin referrer policy, strip fragment/userinfo and sensitive query data; prove with a two-origin loopback test. |
| S4 | should-fix / M | Patched manifest helper accepts HTTP despite HTTPS/file-only help (`browser_install.rs:61`); its untrusted manifest supplies both hash and executable. CfT download has no independent digest (`browser.rs:833`). Reject remote plaintext/HTTPS downgrades, bound archive/download sizes and document what is authenticated; checksum equality with an HTTP-supplied hash is not authenticity. |
| S5 | should-fix / M | Attach shares the user's real browser profile/cookies/storage (`session.rs:83`, `surface.rs:590`); JS and SDK HTTP can act with that authority, and explicit CDP can be remote. Fresh owned tabs and background focus emulation limit tab disruption, **not account privilege**. Make this trust/authority boundary prominent in attach help/doctor; preserve no-adoption/no-external-browser-stop tests. No exploit of unrelated existing tabs was observed. |
| S6 | should-fix / M | `browser.rs:94` accepts arbitrary remote CDP endpoints; `Connection::connect` trusts returned WS URL. For default/local discovery enforce loopback host/WS agreement; explicitly authorized remote endpoints require a clear separate mode/trust statement. Don't silently treat a local HTTP endpoint as proof its advertised WebSocket is local. |

Cookie/auth-header **values** live in memory/CDP and are redacted in recording headers; Chrome's persistent owned/attached profiles still contain browser-managed cookies and storage. Session continuation/ref files can contain task text and accessible values; screenshots expose the viewport without content masking. Program screenshot() currently captures/discards bytes; explicit CLI saves JPEG and MCP emits it to the client. Graph structural templates omit most content values but source catalogs retain rows and full page URLs; weights contain provenance/observations, not answer text. No assertion of complete secret scrubbing or forensic/network isolation is warranted.

## Execution plan: eight slices, ordered by value

File ownership is exclusive, including colocated tests/new modules. No two slices edit the same existing file. Correctness fixes precede structural moves within each slice. Root `Cargo.toml`/`Cargo.lock` belong to slice 2; other owners send dependency requests there. New shared APIs are additive: agree on `core::url` parsed HTTP/origin/site-key helpers and `core::storage::{read_json_bounded, write_private_atomic}` before consumer integration; domains retain locks/version policy. Parallel implementation can use existing wrappers until the shared helper commit lands, then each owner updates only its own callers.

1. **Runtime replay/write boundary — L.** Own `crates/program/src/{executor.rs,python.rs,validation.rs,write_contract.rs,write_kinds.rs,reuse.rs,grounding.rs,target.rs,glob.rs,lib.rs,prelude.py}` and new executor/python modules; `crates/program/tests/{executor.rs,writes.rs}`; `cli/src/program.rs` and its navigation/reuse test modules. Deliver B1, R9/R11 runtime portion, P1/P4, runtime splits. **Finish:** local JS POST saves as non-auto-replayable; look/hook and stale capabilities dispatch zero JS writes; aliases/nested reuse cannot bypass; existing 146 program tests plus new regressions pass; no post-dispatch retry.
2. **Shared state primitives and registry — L.** Own `crates/core/**`, `crates/registry/**`, root manifests/lockfile. Deliver shared bounded/private atomic IO and URL identity, R4, G5, V2, registry side of D1–D4/P3/P8/S2; remove unused workspace deps. **Finish:** concurrent processes preserve counts and valid JSON, interrupted/oversized/corrupt reads are diagnostic, dot-path/userinfo/IPv6 keys stay confined, old proof eligibility fails closed, disk use respects tested registry caps.
3. **Compiler/atlas integrity and retention — L.** Own `crates/jit/**`, `cli/src/jit.rs`. Deliver R1 compiler shapes, G1–G4, V1/V5, P10 and compiler portion S1; prune unused JIT APIs. **Finish:** `[42]` endpoints/scalar records return path+index errors without panic or overwriting originals; successful/import/retry runs honor byte/count caps and active-run locks; current goldens and incremental ABI tests pass; public artifacts omit credential-shaped examples.
4. **CDP and process transport — L.** Own `crates/cdp/**`, `crates/program/src/{sdk_fetch.rs,sdk_fetch_tests.rs,sdk.rs,replay.rs,sdk_prelude.py,sdk_fetch.js}` and new transport/catalog modules; `program/tests/monty_compat.rs`. Deliver D5/D6, SDK side R1/R8/R13, S3/S6, T1, SDK splits. **Finish:** one HTTP engine serves CLI and sitemap adapter with 41 existing fetch cases plus two-origin Referer/no-downgrade tests; all write retries remain forbidden; malformed SDK files are errors; fake CDP locality tests pass; unused SDK JS deleted.
5. **Browser/session lifecycle — M.** Own `cli/src/{browser.rs,browser_install.rs,session.rs,prefetch.rs}` and new browser modules. Deliver cancellable browser locking, safe publication, U2/U9/U10 prefetch portion, S4/S5 lifecycle/help, browser part G9. **Finish:** cancelled blocked start/status leaves no flock waiter, failed settle never publishes ready, install accepts only authorized schemes, first-run fake macOS paths/download errors produce next steps, external tabs/process remain untouched.
6. **Sources and graph storage/retrieval — M.** Own `crates/sources/**`, `crates/graph/**`, `cli/src/graph.rs`. Deliver A3, G6/G7, V3/V4, P9, graph/source locks and source-side legacy fetch adapter compatibility. **Finish:** old catalogs migrate or reject safely, GC evicts before caps, one retrieval reads weights once, graph limits/concurrency tests stay green; no unused adapter masquerades as an executable runtime feature. Preserve active source collection/graph wiring.
7. **Observation, surface and CLI contract — L.** Own `crates/lift/**`, `crates/settle/**`, remaining CLI production files (`ops.rs,brief.rs,hook.rs,main.rs,mcp.rs,screenshot.rs,surface.rs,profile.rs,build.rs`), `cli/Cargo.toml`, `cli/examples/**`, README/reference/skill docs. Deliver R2/R5/R7/R10, P2–P7/P11, U1/U3–U8, screenshot/profiler retention and private output; use slice 1's typed result API. **Finish:** JSON look/do is valid and hook recognizes real replay output; source section gives executable reads; close is serialized/accurate, frames/deep trees fail incomplete, compact output avoids recursive cloning, no advertised no-op flags; current corpus/control tests and selected offline browser tests pass.
8. **Release acceptance/harness — M.** Own `cli/tests/**` (including conformance fixtures), `.github/workflows/**`, `tests/**`, `bench/conformance_under_load.sh`, `docs/CONFORMANCE.md`. Deliver T2–T11 harness/integration coverage; request unit cases from each owning slice rather than editing their files. **Finish:** stranger can run all 61 stock-headless cases with a browser override and no Xvfb/provider/public network; deliberately killed/failed child reports signal and cleans up without aborting siblings; CI runs offline conformance and attaches artifacts; add JS auto-replay and scope/dispatch regressions.

Merge order for shared interfaces: slices 1/2 additive contracts first, then consumer integrations; all other work can proceed concurrently within ownership. Final integrator runs `cargo build --release`, `cargo test --workspace --release`, clippy with `-D warnings`, fmt check, offline conformance and separate macOS first-run/attach acceptance. Keep public-network/native-patched acceptance explicitly separate. No push, merge or release is authorized by this audit.
