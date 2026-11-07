# Functions

A function is a typed callable owned by a host or a verified platform. The host
agent chooses named calls; look with a task can also replay a matching proven
read program. webjit never calls a model provider.

## Saving and candidates

`done(answer, save="semantic_name")` stores the current canonical Python program,
its originating task, typed goal-literal slots, write kinds, grounding summary,
observed effects, return shape and sample. The name is chosen by the agent.
Unsaved successes are candidates, ranked below named functions. Unsupported or
unverified answers cannot publish a named callable; persistence diagnostics do
not repeat a completed action.
Completed read-only link prefixes retain their observed contracts across a
repair, so the final save keeps the navigation as well as the repaired reads.
Actual writes, unknown effects and partly executed action statements cannot
become repair prefixes. A rejected save explains the cause and next step.

Recorded endpoints become advertised functions only when their rows flow into a
grounded answer. Executed data calls are linked by source position through
assignments and the done expression. Unused traffic, a status-only answer,
overwritten values and unsupported control flow do not promote endpoints.
Conservative lineage can leave useful data as candidates for later inspection.
Program fetches preserve task/resource compiler names; other endpoint names
derive from operations or response fields. Passive
hydration/JSON-LD extraction produces candidates; saved sample rows are never
live return values. Sitemaps remain route discovery input.

## One surface

MCP and CLI expose look, do, functions, run and screenshot. See
[REFERENCE](REFERENCE.md) for fields and examples.

Every look places one bounded hint immediately after URL/title:

```text
functions: hn_top_story() -> rows{points:int,title:str,url:str}, search(q:str) -> rows{title:str,url:str}
  sample: {"points":42,"title":"A real recorded title","url":"https://example.test/"}
```

At most eight entries appear, with one sample for the first. Long samples use a
bounded, explicitly marked excerpt; the full sample remains in functions(). Host scope precedes
its trusted platform. Candidates and unproven/disabled functions are omitted.
There are no other memory menus in the brief. The full functions list includes
ranked candidate status, signatures, docstrings, sample rows, contracts and stats.

Inside Python, `site.<name>(...)` and `functions("query")` use the same catalog
as run. The prelude installs all scoped aliases, so search results from this
site are immediately callable. Names are stable across task ranking; IDs resolve
collisions. An unknown/ambiguous cross-site name requires a look at the site.
A unique name can bootstrap a fresh session from its recorded start URL.

## Rust boundary

`webjit-functions` implements descriptors, adapters, binding, storage, ranking
and Python generation. It depends on existing program evidence/write types,
JIT schema inference and passive source adapters. It does not execute code or
send requests.

- `from_endpoint(&Value)`, `from_provider(&Record)` and
  `from_program(task, source, slots, write_kinds, &ProgramEvidence, effects)`
  normalize origins into one `Function` format.
- `goal_slots` extracts typed literal defaults from the task/program.
  `bind_program` rewrites complete AST literals. Quotes/newlines remain values;
  no textual code substitution or goal regex is involved.
- `Store::open(atlas)`, `upsert`, `load`, `all`, `catalog`, `record` and
  `remember_tier` own durable descriptors and statistics.
- `Catalog::{rank,more,brief_section,descriptions,prelude_for,resolve}` share
  aliases and host/platform scope. Lookup/ranking does not count as use.
- `Runtime` has an associated output and `api/provider/program` methods.
  `dispatch` validates descriptors, proof, exact current platform, parameter
  names/types/defaults and disabled hosts before invoking it. CLI's planner
  implements this trait and supplies the existing executor with a bound plan.
- `program::FunctionLibrary` injects trusted catalog planning and outcome
  recording without a program-to-functions dependency cycle. MCP run and
  Python site methods use that same boundary and executor.

Endpoint dispatch binds each value once with location-aware encoding, applies
existing SDK origin/method/body authorization and validates the complete response
schema before projecting rows. It uses CDP's existing process HTTP engine with
session cookies, then in-page fetch on failure/drift/auth rejection. The working
tier is persisted per function. Incompatible process responses cannot rewrite
an existing browser-observed schema during later compilation. Data-only program functions use the HTTP plan without a document; other
programs run their guarded body live. Exact task templates bind whole literal
slots and structured contract identities. Authenticated writes never run through
automatic look replay.
Provider calls extract current page payloads and validate the stored row shape.

Nested programs share the caller's tab/authority, wall deadline and cumulative
host evidence budget, with depth capped at eight. Child reports/evidence survive
return to the parent. Stored assertions and failed contracts stay failed even
when caught. A child cannot replace the parent's expected write contract.
Saved writes need a task requesting the operation; run takes the last explicit
task from look/do in that session. Read-only tasks cannot authorize external
writes. A dispatched write is entered in the shared ledger before sending and
is never resent on a lower tier. Endpoint mutations without proof require a
fresh authorized program.

## Storage and migration

The versioned JSON envelope holds `functions: [...]`; each descriptor contains
`id`, `name`, `named`, `evidence_linked`, kind/scope/signature/returns/docstring,
sample, contract, stats, origin, page types, disabled hosts and source weight.
`named` and `evidence_linked` default false for old descriptors. Stats include
successes/failures/uses, timestamps and optional working `tier`.

Paths are `<atlas>/<canonical-host>/functions.json` and
`<atlas>/.platforms/<platform>/functions.json`. Host keys normalize www, IDNA and
IPv6; transport grants still require exact origins. New endpoint compilation
uses those canonical keys; SDK reads retain a fallback for legacy raw-host
artifacts. Userinfo URLs are refused at dispatch. Platform identity is for the
exact current origin and must not be conflicted.

Directories are 0700; files and stable scope locks are 0600. Writes are fsynced,
atomic replacements. Nonblocking flock returns an explicit retry on contention.
Symlinked function-store ancestors, corrupt/oversized envelopes and unsupported
format versions fail without overwriting the original. Defaults are 5,000
functions and 16 MiB per scope. LRU uses last-used, last-success, then creation;
counters saturate, and upserts preserve use/disable state and published status.

On first use, `Store::import_registry(legacy_root)` imports existing capabilities,
reads back the result and writes a migration marker. Original files are never
changed or deleted. Legacy source, templates, parameters, platform/base metadata,
proof and counters are retained verbatim in `origin.registry`. Old/missing proof
stays unproven. Malformed/future entries fail explicitly with their path.
All scopes are staged and preflighted against caps; import never evicts data.
It is idempotent across interrupted runs and preserves newer usage counters.
The registry crate, commands and prompt hook have been removed. Automatic
read replay is implemented over the unified store, including unnamed candidates;
candidates still do not appear in the functions hint.
Prefetch alone did not justify maintaining another session handoff lifecycle.

Samples use existing credential redaction, including nested payloads and URL
credentials; schema property names remain. This is not general PII removal.
Private executable bodies, original tasks and evidence remain local and intact.
Platform publication requires positive proof; host programs are not shared.

## Ranking and verification

The snapshot indexes Unicode terms with weighted name (3), schema/param fields
(2), summary/task (1). BM25 is normalized to a bounded lexical score. Scope adds
1000 for host or 500 for trusted platform; named functions add 200. Success,
failure, recency, page-type and source weights refine the order. Disabled hosts
receive a 2000 penalty and are rejected at dispatch. Ties use stable IDs.
`more` augments the task query without widening scope. `at_time` freezes time.

Hermetic tests cover binding/injection, migration, caps/locks/privacy, ranking,
hint budgets, lineage, nested contracts and transport policy. Local-browser
acceptance verifies live named calls and writes. Release and benchmark results
for this wiring are recorded in [WIRING](WIRING.md); historical
additive-crate test results are not live runtime acceptance.
