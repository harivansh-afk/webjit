# Traffic → typed SDK compiler

Python 3.12 uv project. From `jit/`, run `uv run jit collect-tasks`,
`uv run jit compile ../bench/results/recordings`, and `uv run jit report`.
From the worktree root, use `uv run --project jit jit ...` and explicit recording/output paths.

The collector connects **only** to loopback CDP port **19226**. Start build 3 with
`/tmp/webjit-agent-b3/launch.sh`'s flags, replacing its profile with
`/tmp/webjit-jit-compiler/profile` and port with 19226; use
`WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000`. It enforces a desktop
1280×900 viewport. The fresh scratch profile contains no user's logged-in sessions.
`--host HOST` retries one of the first 12 distinct Easy hosts. `collect-tasks`
runs the task goal through a binary built from current main, with Sonnet 5.5,
`WEBJIT_CDP=http://127.0.0.1:19226`, `WEBJIT_NO_REGISTRY=1`, and the desktop viewport.
It attaches at the browser level to all page targets and their frames, enables
Network per target, and records DOM action markers and navigations. The adjacent
`.task.json` contains the exact command, planner programs/result, target count,
recorder diagnostics and timings. A successful planner result is not proof of an
SDK answer. The binary hash/source commit are in `bench/results/recordings/build.json`.

The generic collector remains available as `jit collect`; its first-pass captures
are preserved as `<host>.generic.jsonl` and `.generic.actions.json`. Retry attempts
are retained under `task-attempts/`. All browser runs are sequential on the owned
port. `--max-calls` defaults to 12; Recreation.gov was also retried with 24 calls.

Requests include redirects and loading failures. JSON/HTML response bodies below
1 MiB are retained; other bodies remain explicitly truncated. Durable buffering
preserves bodies across renderer swaps. Oversized HTML may retain an additional
`body_lifted` main-content object under 1 MiB, computed from the response before
its raw bytes are discarded. This preserves the original raw-body cap. Cookie,
authorization, token and secret headers are redacted. Final captures end after a
bounded two-second post-planner drain plus outstanding response-body retrievals.

## Compiler

`template.py` normalizes IDs, UUIDs and hex segments, varying literal route slots,
query-key sets and GraphQL operation names. Varying literal inference requires a
shared static anchor and at most one differing literal column; it avoids merging
unrelated routes differing in multiple columns. Repeated query values remain lists.
Genson merges successful response schemas, including optional and nullable fields.

`label.py` batches at most 400 questions (API limit 400), classifies every endpoint,
response field path and parameter, and stores probabilities plus raw answers.
Each endpoint's evidence includes its template, up to two observed request examples,
schema and a truncated sample of the inferred content rows. Mixed responses count
as readable data when any user-facing content is present, even alongside config. Single observations are not duplicated to
invent a second example. Large request bodies are capped at 6000 characters in the
model evidence; recordings retain the original request body.

`generate.py` emits typed functions, dataclasses and labelled raw-field paths.
The SDK imports **nothing**. Its embedding host must supply `fetch(url, method,
body)`, `jit.ssr.lift_html`, and Python's `dataclasses.dataclass` in its execution namespace. Fetch must
return decoded JSON or an HTML string and enforce the recorded origin allowlist,
including redirects. This permits observed API/CDN/provider origins; it is not a
CORS bypass or proof that an offline replay will work live. The runtime must use
the page context and its own observed request headers/credentials. Body is a JSON string or the recorded POST string. Standard
Python replay is supplied by `fake_runtime.py`; adapting the restricted Rust program
interpreter is handled by the Monty target and the webjit Python runtime.

The SDK validates every response against its inferred schema and raises `Deopt`
on mismatches or GraphQL error payloads. It URL-encodes parameter values, rejects dot-path traversal, rejects
unobserved-origin endpoints and GraphQL mutations/ambiguous persisted operations, and
requires a safe probability **above** 0.9 for ordinary POST. GET/HEAD and parsed
GraphQL queries follow the spec's method allowlist. Auth, telemetry, config and
write classifications are never emitted. Endpoints include `generated` and
`not_generated_reason` for review. Token/cursor expiration can still cause deopts.

For JSON, the content object arrays take precedence over filter/facet arrays for the inferred row set; nested objects flatten
into typed fields. Semantic-name collisions get suffixes. HTML navigation/fetch endpoints return a
single typed page row with `title`, `headings`, `links`, `tables`, and `text_blocks`.
Selectolax/Lexbor lifts the main landmark and resolves links; merged table cells
are expanded, and a consolidated text block preserves div/span-only values.

Pagination supports integer pages/offsets, observed cursor hand-offs (including
nested GraphQL variables), and observed growing-size prefixes. Cursor loops and
changed growing-size prefixes deopt; helpers are bounded. A single size value
still does not establish a continuation protocol. Cursor and growing-size behavior
is tested with fixtures; this task corpus did not exercise those transitions.

`fake_runtime.py` matches the exact method, normalized URL/query and JSON body.
It never falls back to unrelated responses or live networking. `reporting_v2.py`
executes **every** generated function using recorded arguments, emits
`replay.json`, and combines those results with explicit hand assessments. Every yes case has an
executed `proof.py` sequence and complete `proof.json` rows pinned to the cited
request sequence IDs. The first-pass table stays below the new table in the report.

Atlas files are written to `~/.local/share/webjit/atlas/<host>/` and copied under
`bench/results/atlas/`. The latter also contains exact Decisions audits and replay
rows; it is the review copy for these public, anonymous scratch recordings.

## Decisions wire format and audit

The actual endpoint is `POST https://api.openai.com/v1/decisions`, model
`gpt-6-luna`. Load `OPENAI_API_KEY` from the user-provided key file in the shell;
no key is written to any artifact. Only the Authorization header contains the key.

Unlike an underspecified question sketch, the wire request uses `instructions`,
not `question`, and `choices` contains objects with `value`, not bare strings.
Predicates return `probability`, not a boolean. Choices return `choice`, an array
of per-value `probabilities`, and separate `confidence`; labels.json preserves
all three and uses the probability of the chosen value. Refusals fail closed.

Every **exact request and response JSON body used** is stored together, without
HTTP authorization headers, in
[`bench/results/atlas/<host>/decisions/batch-*.json`](../bench/results/atlas/).
These files also record HTTP status and monotonic round-trip latency. `labels.json`
contains each question, its endpoint-local evidence hash, typed answer,
probability and raw answer. Audit names include time and request hash so reruns
preserve prior costs, including failed requests. The report lists every batch.

Sources checked November 3, 2026:
[Decisions guide](https://developers.openai.com/api/docs/guides/decisions),
[API reference](https://developers.openai.com/api/reference/resources/decisions/methods/create),
[Luna pricing](https://developers.openai.com/api/docs/models/gpt-6-luna).
Estimates use input usage, cache reads and writes; output is free on Decisions.
They do not establish billed cost or regional processing premiums.

## Verification

Commit and push changes before tests, per the task's repository rules:

```sh
uv run --project jit python -m unittest discover -s jit/tests -v
uv run --project jit jit report
git diff --check
```

See [report.md](report.md) for per-site failures, exact signatures, replayed rows,
hand assessments and all API latencies. The task runs collect training/evaluation evidence; no repeated-arm benchmark or
UI/jit speedup claim is made. Stop only the owned scratch browser when finished:

```sh
pkill -f '[c]hromium.*--user-data-dir=/tmp/webjit-jit-compiler/profile'
```

Concrete successful wire exchange: [batch-0000-1793728153144627826-afda832f31d10d09.json](../bench/results/atlas/cookpad.com/decisions/batch-0000-1793728153144627826-afda832f31d10d09.json). Both full request and full response bodies are in this file.

## Third pass: planner briefs and automatic answerability

`uv run --project jit jit evaluate` regenerates both SDK variants for the 12 Easy
and six arbitrary captures, builds candidates, replays them, and evaluates their
rows with Decisions. It reuses exact request-hash audit caches; set OPENAI_API_KEY
for new requests. `jit report` renders the saved automatic summary without API calls.
The copied arbitrary task file is `bench/results/recordings-arbitrary/tasks.json`.

Functions use endpoint semantics plus path/operation resource nouns, numeric
collision suffixes, and semantic parameter names. Every function documents its
purpose, raw parameter mapping/examples, output fields/samples (300 characters
per sample), and known triggering action. `sdk_brief.md` exposes only this public
interface, without embedded schemas or implementation helpers.

`jit compile RECORDINGS --target monty` emits `sdk.monty.py`: dictionary rows,
methods on `site`, JSON-decoded metadata, and host-recorded SDK evidence. `jit evaluate` emits it alongside
`sdk.py` and compares replay results. This checks Python execution of the restricted
source shape; execution by Rust's Monty interpreter is not established here.
The host still supplies `fetch` and `lift_html` for HTML.

Candidates include all distinct recorded arguments per function, a Decisions choice
over goal noun-phrase candidates for search queries, and linked listing/detail
sequences when returned links identify a recorded detail endpoint. Replay misses
are retained with probability zero. Each successful candidate gets a predicate
requiring all task facts and constraints. Evidence includes rows up to 900,000
characters with an explicit truncation flag; full replay rows remain in the audit.
`answerable` in each endpoint is its best candidate's `{function,args,p}`;
`answerability.json` contains the site-wide best candidate and all candidates.
For sequences, function names are joined with ` -> ` and args are ordered argument
lists; the `calls` field retains executable individual calls. The report uses a
predeclared p >= 0.90 threshold, alongside the previous hand assessment. These
probabilities are model judgments, not calibrated success rates or live replay proof.

## Live answer arm

```sh
uv run --project jit jit answer --goal "Report the top story and points" \
  --site https://news.ycombinator.com/ --cdp http://127.0.0.1:19226 --phrase
```

`answer` uses the site's existing atlas, at most eight candidate sequences and a
40-second total deadline. It shares offline argument enumeration and recorded
listing/detail links, chooses a goal noun with Decisions, ranks candidates by
fixed lexical overlap with function coverage, and executes real `site` calls via
`webjit --json program --lang py`. Recorded rows only establish the candidate graph;
only live done() output is graded or phrased. The root is opened in a bootstrap
Python program before candidate programs, so webjit loads the correct site's prelude.
Each successful candidate receives a Decisions predicate; a choice selects among
the top three plus abstention (the API requires at least two choices).

`--phrase` makes at most one Sonnet 5.5 Messages call using ANTHROPIC_* credentials,
without tools or browsing. OPENAI_API_KEY supplies Decisions authentication.
`--atlas`, `--binary`, and `--audit` override the atlas root, webjit executable, and
program/API audit directory. JSON output includes live rows, p, actual SDK call
telemetry, failed candidates, wall time, token usage and planner_calls=0.
The 38-task arm and historical-control comparison live in `bench/jit_answer.py`
and `bench/results/jit-answer-report.md`; failed/time-limited runs remain included.
