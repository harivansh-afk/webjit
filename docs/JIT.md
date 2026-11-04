# JIT API compiler: spec and experiment protocol

Written 2026-11-03 evening. Every worker on this builds against this file. Change the
file, not the plan in your head.

## Idea

The browser we own sees every request a page makes. Most sites load their content
through JSON endpoints (23 of 24 Easy-split homepages did). The executor marks every
action, so we know which click caused which request. From that we compile, per site,
a typed Python SDK whose functions are those endpoints, callable from a program with
the page's own cookies and headers. A task on a seen site then becomes one program that
calls the SDK and returns, with no navigation and no loading shells. The decision model
labels endpoints and fields at compile time and checks results at run time.

## Pieces and owners

| piece | lives in | owner job | depends on |
|---|---|---|---|
| Recorder: capture requests per session, attribute to actions, `bdu requests`, `requests()` and `fetch()` and `js()` host functions | crates/cdp, crates/settle, crates/program, cli | `jit-recorder` | nothing |
| Compiler: recordings → templates → schemas → typed SDK, labelled by the Decisions API, stored in the atlas | new `jit/` Python package (uv project) | `jit-compiler` | recording format below (collects its own recordings with a CDP script until the recorder lands) |
| Experiment harness: `jit` arm that gives the planner the SDK and runs its Python program | bench/ | `jit-experiment` | compiler output format below |
| Verifier: Decisions API checks for readiness and requirement proofs at return | cli/src/run.rs, new crates/verify | `jit-verifier` | nothing |

Ports: each job uses its own browser. 19223 is the owned browser (recorder). Scratch
browsers: compiler 19226, experiment 19227, verifier 19228, each launched with the
build-3 binary, a fresh persistent profile under /tmp/bdu-<job>/profile, Wayland, hidden
window, `--enable-agent-protocol`; see /tmp/bdu-agent-b3/launch.sh for the exact command.
Never touch 19222.

OpenAI key: `export OPENAI_API_KEY=$(cat /home/rathi/Documents/Git/computer-use/.openai-api-key)`.
Never print it, never commit it. Decisions API: `POST https://api.openai.com/v1/decisions`,
model `gpt-6-luna`, body `{model, input, questions:[{name,type:predicate|choice|score,...}]}`,
up to 400 questions per request, answers under `answers[]` keyed by question name.

## Recording format (JSONL, one object per request)

```json
{"session":"...", "origin":"https://www.bestbuy.com", "page_url":"...", "seq": 12,
 "action": {"index": 3, "kind": "click", "target": "button \"Open-Box\"", "mark_ms": 4210} ,
 "request": {"url":"...", "method":"GET", "headers":{...}, "post_data": null, "resource_type":"XHR",
             "initiator":"script|parser|other"},
 "response": {"status":200, "mime":"application/json", "headers":{...}, "body": "...", "body_truncated": false, "size": 18233},
 "timing": {"started_ms": 4290, "finished_ms": 4610}}
```

`action` is null for requests during the initial load. Bodies are kept for JSON and HTML
under 1 MiB, dropped otherwise with `body_truncated: true` and `size`. Headers drop
cookies and authorization values (replace with `"<redacted>"`); replay happens inside
the page so they are never needed outside it.

## Compiler output format

Per origin, `~/.local/share/bdu/atlas/<host>/`:

- `endpoints.json`: list of `{id, template:"/api/search?q={q}&condition={condition}",
  method, params:[{name,type,example,required,semantics}], response_schema (JSON schema
  inferred), semantics: "search|detail|list|suggest|config|telemetry|auth|other",
  data: true|false, safe: true|false, triggered_by:[action descriptions], examples:[...]}`
- `sdk.py`: generated typed Python with one function per data endpoint, a dataclass per
  response row type, docstrings with sample values, pagination helpers where learned.
  Function bodies call `fetch(url, method, body)` which the runtime executes inside the
  page. Nothing else is imported.
- `labels.json`: the Decisions API answers used (question, evidence hash, answer,
  probability) so labelling is reproducible and auditable.

Template rules: path segments that are all digits, UUIDs, 8+ hex chars, or vary across
two observations of the same shape become `{param}`; query keys are params; GraphQL
bodies template on `operationName` with `variables` as params. Two requests share a
template when path shape and query keys match.

## Experiment protocol (the only way results count)

Tasks: the 83 Easy-split tasks, plus the 30 medium+hard, same files as before. Browser:
build 3, agent protocol on, desktop viewport (BDU_VIEWPORT default). Model: Sonnet 5.5.
Judge: bench/judge.py with observations. Repeats: 2 minimum for any number that is
reported; 3 for a merge decision.

Arms:
1. `ui`: current main, Python or DSL as merged.
2. `jit-cold`: no atlas; the program may use `requests()` and `fetch()` after its first
   action; SDK compiled during the run is not available to it.
3. `jit-warm`: atlas compiled from one prior `ui` run on the site; SDK signatures in the
   brief; program may call the SDK.

Report per arm: judge A, judge B, median wall, browser time, calls, tokens, and the share
of tasks answered without any navigation after the first load. Gate for merging the
SDK into the default brief: `jit-warm` judge B not below `ui`, median wall at least 30%
lower, on three repeats.

## Safety rules that the compiler and runtime enforce

- Replay only GET, HEAD, and GraphQL queries (not mutations) and POSTs labelled `safe`
  by the decision model with probability above 0.9 and no `write` semantics. Everything
  else goes through the UI.
- **Policy revision (compiler second pass, 2026-11-03):** first-party means observed
  in the task page's own traffic, not same-origin. SDK calls may use any HTTP(S)
  origin observed in that page/session, including API, CDN data, graph, weather
  and search providers. Replay preserves recorded non-sensitive app headers and
  uses browser credentials. The runtime checks the recorded page origin. On a
  browser advertising `Agent.getCapabilities.supportsFetch`, SDK reads use
  `Agent.fetch` in that page's storage partition and network isolation context,
  without renderer CORS enforcement. Other browsers use in-page Fetch with
  `credentials: include` and recorded mode/referrer where representable.
  Unobserved origins, including redirect destinations, are rejected before
  transmission on both paths. The write-safety rule above is unchanged.
- Schema validated on every call; mismatch is a deopt with the reason, never a silent
  empty result.
- The atlas is per user data directory; nothing is shared between users.

## What compounds

Every UI run records; every recording improves the atlas; every atlas makes the next
run on that site one call. The verifier keeps that honest. The policy model later learns
from programs that call SDKs, which are shorter and more regular than click scripts.

## Compiler second-pass output extensions

Task captures preserve every page target and retain generic captures as `<host>.generic.jsonl`.
`observed_origins` is the per-task replay allowlist. HTML navigation endpoints use
`response_format: "html-lift"`; the host-provided `lift_html` helper uses selectolax
to produce `{title, headings, links:[{text,href}], tables:[rows], text_blocks}` from
the main landmark. Its schema and fields receive the same Decisions labels as JSON.
Pagination metadata records observed cursor transitions, offsets or growing size
limits; the compiler does not invent continuation semantics without evidence.

Oversized HTML keeps `body: null` and `body_truncated: true`. The temporary collector
may additionally retain `body_lifted_format: "bdu-main-v1"` and `body_lifted` (under
1 MiB), computed directly from the response before dropping the raw bytes. This
preserves SSR content without relaxing the raw-body recording cap. Offline replay
uses that exact lift; a live host still fetches and lifts the actual HTML.

### Compiler third-pass interface and evaluation

Public SDK names combine the labelled endpoint semantic with a path/operation
resource noun, with numeric collision suffixes. Parameter labels provide readable
names while metadata retains original wire names. Each public function documents
purpose, parameter examples, row field samples and recorded UI action attribution.
Each atlas includes `sdk_brief.md` and a `--target monty` dictionary-row variant
(`sdk.monty.py`, a `site` namespace returning lists of dictionaries). The runtime
loads this prelude in Python mode; see `docs/PYTHON.md` for routing and evidence.

Answerability is now automatic: enumerate recorded argument tuples and a Decisions
choice of goal search terms, replay exact recordings, join listing/detail calls
when a returned link connects them, and ask a predicate about all requested facts.
Keep every candidate and API exchange. Endpoint `answerable` records the best
`{function,args,p}`; report p >= 0.90 alongside the old hand check. This is recorded
information sufficiency, not live replay success or a calibrated probability.

### Experimental warm-first path

`BDU_WARM_FIRST=1 bdu --json run "Go to https://example.com/ and ..."` tries
live SDK answerability after initial navigation and registry replay, before planning,
when the session host has generated functions. It is **off by default**. A rejected,
failed, or timed-out attempt falls through to the existing planner. The measurement
bridge uses `uv run --project jit jit answer` against the existing session; it must
return within 20 seconds (12 before the fire-rate experiment). An accepted candidate then receives one separate phrasing
call, capped at 30 seconds; a failed phrasing call falls back to planning. Acceptance
requires live rows graded at p >= 0.90 and completed phrasing. It does not use recorded
rows as answers. `BDU_JIT_PROJECT` can override the build checkout's JIT project path.

Run JSON and harness rows include `warm_attempted`, `warm_accepted`, and `warm_ms` (total candidate and phrasing time); `warm_candidate_ms` and
`warm_phrase_ms` separate the two phases, and `warm_audit_dir` identifies their evidence;
accepted runs add `warm: {function, args, p}` and selected live rows as trace
observations. `warm_decisions` retains Decisions usage separately from planner and
phrasing token counters. A timed-out child may not return usage counters.

`jit answer --session NAME` borrows an already navigated session without opening,
navigating, or closing it. The 38-task measurement keeps one session per site and
closes all of them at completion. Standalone answers own and close their session;
the open phase now permits ten seconds. `bdu open` waits for DOMContentLoaded plus
300 ms, capped at ten seconds, instead of depending on a shorter caller deadline.

Fetch policy includes the current page origin, the site's atlas `observed_origins`
(or endpoint `origins`, or a wrapper `{origins, endpoints}`), and requests recorded
from the page during the run. SDK flags do not disable the atlas origin policy.
Host replay requests are identified separately and cannot authorize their own
refused redirect destinations. Redirects are paused and checked before transmission
using CDP network request identity on the in-page path. The native path validates
redirects in the browser loader before following them; browser credentials still
apply, while renderer CORS does not.

Reproduction and measured rollout recommendation: `bench/results/warm-first/report.md`.

### Fetch replay correction

`Agent.fetch` is enabled only by the existing `--enable-agent-protocol` switch.
The runtime uses capability advertisement, and falls back only when the capability
is absent; native HTTP/network failures never silently retry a second request.
The command returns status, non-sensitive response headers, and a body capped at
4 MiB, with a 10-second network deadline. Cookies and Authorization are never
copied from recordings. Cookie authentication uses the page's browser session;
JavaScript-managed bearer authorization is not synthesized. Navigation/document
GETs omit the Origin header; cross-origin CORS fetches derive it from the actual
page. A recorded `same-origin` mode further narrows the permitted origins.

Standalone answerability retries a failed site root once at an actually recorded
same-origin GET document (for example a locale entry point). Borrowed warm-first
sessions still do not navigate. Frozen atlas metadata is not regenerated.

Cause evidence, two 38-task repeats, the 83-task split, and exact commands are in
`docs/evidence/fetch-fix.md`. The warm-first default remains off.

### Automatic atlas accumulation

After `bdu run` returns, including a returned run error, the persisted recording
is handed to a detached `jit ingest` process. `BDU_ATLAS=0` disables this step.
The worker partitions by HTTP(S) page host, retains records in
`<atlas>/<host>/recordings/`, and serializes updates with a per-host file lock.
Previously retained recordings are retried after compilation failures. Known
template IDs keep their labels and public function/parameter names; new templates
receive labels, with exact-evidence cache reuse after retries. Successful new
schemas, examples and observed origins merge into the atlas. Files are replaced
atomically, with `sdk.py` published last as the initial-readiness marker.

Each persisted run receives `atlas.log` and `atlas.json`; each host also receives
`compile-runs.jsonl`. Reports include compile duration, new endpoints, label
questions, usage and estimated label cost. A compilation failure does not change
the task answer. Abrupt process termination before the run returns cannot execute
this post-run hook.

The usual atlas root is `BDU_ATLAS_DIR` or `~/.local/share/bdu/atlas`.
`BDU_ATLAS_WRITE_DIR` optionally separates compilation output from the read atlas
for experiments that freeze inputs at repeat boundaries. The JIT source project
can be supplied through `BDU_JIT_PROJECT`.

Warm candidates include generated HTML lifts, typed goal argument choices in one
batched Decisions request, and detail calls linked by fresh listing identifiers
or matching URLs. Unspecified values retain recorded examples. The sufficiency
predicate, p >= 0.90 acceptance gate, best-candidate decision and phrasing gate
remain unchanged. Replay safety and origin restrictions still apply.

Label evidence sent to Decisions is bounded independently of the retained schema,
and batches obey both question-count and input-size limits. Completed template
labels are cached even if a later endpoint fails. Cache replay applies annotations
only, preserving freshly inferred parameter types and examples. The manual
`jit compile` entry point uses the same locked incremental writer as automatic
updates.

### Fire-rate experiment: coverage, sequences and document proof

When a goal asks to **open, download, view or read a document**, a listing link is
not sufficient. Fetch its target and include extracted PDF text or the HTML lift
in the sufficiency question and final observations. If fetching, parsing or
content extraction fails, reject and fall back to UI. Linked fetches use GET,
browser cookies, the observed-origin allowlist, a 4 MiB cap, and reject redirects.
No external HTTP client or authentication workaround is used for document bodies.

Warm candidates can follow up to two rounds of fresh, goal-ranked links. Fixed
detail URLs are valid edges, too. The fire-rate experiment raises the candidate
budget from 12 to 20 seconds to cover traversal; phrasing remains capped at 30.
The p >= 0.90 threshold remains unchanged. Sort and filter choices include observed
wire values; malformed recorded numeric tuples are skipped rather than aborting
the entire site.

First-contact exploration below replaces the synchronous post-run single-detail
capture. The standalone detail-capture implementation remains available, but the
run hook no longer calls it.

Accepted goals that explicitly ask to open, browse or view a page/document must
also navigate to the fetched target. If that navigation fails, the warm attempt
rejects. Background reading alone cannot prove that the requested page was opened.

### First-contact exploration

`bdu explore <origin>` learns public site coverage in an owned background target.
After `bdu run`, the detached atlas worker also explores a site on first contact;
`BDU_EXPLORE=0` disables this automatic step. `BDU_ATLAS=0` disables the complete
post-run worker. Neither exploration nor labelling is awaited by the task.
The browser must remain alive for detached workers to finish. Concurrent workers
use a nonblocking per-host lock and reuse `<atlas>/<host>/explore.json` once present.
Explicit exploration returns that report again on an already explored host.

The crawl has a 25-load budget and 90-second deadline, excluding compilation and
bounded cleanup. Same-document control actions count conservatively against the
load budget, and document requests are separately capped. It surveys the home
page, samples two or three searches where an identifiable search control exists,
loads up to three structurally ranked result links, visits navigation sections,
tries native select filters/sorts, and follows observed pagination links. All
steps are best effort within the shared budget. Suggestions, navigation labels
and goal phrases supply queries; at most one Decisions choice selects a bundle.
There is no planner. Unknown non-read requests are blocked; proven GraphQL queries
and exact previously labelled safe POSTs retain the SDK replay policy. Creation,
authentication, purchase and subscription links are excluded.

Recordings preserve action attribution, remain assigned to the original task
origin across canonical redirects, and enter the existing locked incremental
compiler. The per-site report includes charged pages, document count, crawl time,
endpoint counts before/after, query-choice usage, label questions and estimated
cost, blocked requests, errors and cleanup. A per-run `worker-done.json` marker
allows benchmark drivers to wait outside task latency before freezing an atlas.
Native select controls and GET search forms are supported; arbitrary custom
widgets, opaque cursor buttons and reliable first-result recognition remain
limitations. Partial crawls are reported and cached, not silently retried.

At most two independent warm candidate programs run concurrently; each has its own recording and audit entry. Chained reads remain ordered, and page navigation happens only after candidate selection.

Fresh listing rows are ranked for the goal entity before binding detail IDs or
URLs. Explicit goal dates can use observed ISO, compact-date or Unix timestamp
filter formats. The p >= 0.90 grade, final decision choice, document-content rule,
phrasing gate remain unchanged. Successful HTML detail reads now carry document proof only when body text or tables are present; link-only listings cannot satisfy document goals. Open, browse and view goals also require successful navigation to the fetched page. See
`docs/evidence/explore.md` for measurements and rollout status.

### Inline exploration experiment

`BDU_EXPLORE_INLINE=1` starts exploration on a cold host immediately after the
initial page settles, concurrently with briefing/planning. Its owned background
target has a 12-load/40-second crawl budget and refuses attachment to the task's
target. It never navigates or focuses the task tab. Each page snapshot triggers
background incremental compilation; GET/HEAD endpoints with schemas can publish
while labels are pending. Public function/parameter names remain stable when
labels complete. Other pending methods cannot generate replay functions.

The existing warm-first path runs before planning on an existing atlas, and again
before each planner re-entry when current atlas functions are available. Decision
p >= 0.90, document proof, requested navigation, and phrasing remain required.
`inline_warm_attempted`, `inline_warm_accepted`, and `inline_warm_audits` count and
retain the mid-run attempts independently of the initial warm attempt.

A task lifetime marker and parent-process watcher cancel crawling on return or
termination, independently of compilation. The worker closes its owned target
and records a target-list cleanup check. The task recording still feeds the same
locked host atlas after completion. Inline mode suppresses redundant detached
post-task exploration. The flag remains off by default; experiment evidence and
limits are in `docs/evidence/explore-inline.md`.
