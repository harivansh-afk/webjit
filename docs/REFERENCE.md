# webjit reference

The host agent supplies the only model. webjit observes Chrome, executes Python,
grounds results and stores callable functions locally.

## Five tools

| MCP tool | CLI | Result |
|---|---|---|
| `look(url?,task?,session?)` | `webjit look [URL] [--task T]` | Live matching read-task result, or current page and one functions hint after URL/title. |
| `do(task,program,session?)` | `webjit do [FILE|-] --task T` | Explicit Python execution, answer and evidence. |
| `functions(site?,query?)` | `webjit functions [--site HOST] [--query Q]` | Full ranked descriptors: signatures, docs, samples, stats and candidate status. |
| `run(name,params?,session?)` | `webjit run NAME [--params JSON]` | Live grounded answer or rows and evidence. |
| `screenshot(session?)` | `webjit screenshot [--out PATH]` | Viewport JPEG. |

Unknown MCP fields fail validation. Browser tools share `session`; CLI uses
`--session NAME`. Pass the user's full request unchanged as `task`. `--json`
returns structured CLI status, including `success`, observations and function
call events. A failed execution names its cause and returns a DEOPT with fresh
context. An incomplete observation says why; retrieve the remainder before
claiming a count or absence.

Start with look. Its only memory section is `functions: name(...) -> type`,
at most eight host-then-platform entries with one sample row for the first.
With task, look replays a matching proven read program under its stored contract;
a returned answer completes the task. Without a match it observes the page.
Prefer run for an explicit named function, or write a whole-task do. After an
observation, continue without navigating again.

```python
# MCP calls; TASK is the complete user request.
look(url="https://books.toscrape.com/", task=TASK)
do(task=TASK, program=r'''
click('link "A Light in the Attic"')
done({"title": read('heading'), "price": read_re(r'£\d+\.\d+')}, save="book_details")
''')
# A later request:
look(url="https://books.toscrape.com/", task=TASK)
run(name="book_details")
```

## Saving and calling

`done(answer, save="semantic_name")` explicitly names a successful program.
The function contains its whole program, goal-literal slots with typed defaults,
write classification, effect contract, grounding summary and real example.
Programs without save remain candidates below named functions. Unverified
answers return with diagnostics and cannot publish named functions. Publication
failure never repeats a completed action.

`functions(site, query)` exposes the full ranked list. Omit site for the local
inventory. Parameters use the displayed signature. Inside Python,
`site.book_details(p1="Dune")` and `functions("price")` use the same catalog and
dispatch as run. Names are stable aliases; IDs disambiguate duplicate names.
Saved samples are never returned as live answers.

Endpoint functions use direct process HTTP with current session cookies, then
in-page fetch on auth failure, transport error or schema drift. The next run
starts at the tier that worked. Data-only program functions use process HTTP without loading a document
(`replay_mode: "http"`). Other program functions execute their guarded Python
in the same executor authority, sharing the caller's deadline, depth and memory
budget. Failed nested guards remain failures even when caught in Python.
Writes require the task to request the operation; supply that task in look
before run. A dispatched write is never retried or resent by a lower tier.
Unproven endpoint mutations require a fresh authorized program.

Compilation retains unused endpoints as candidates. Only data dependencies of
a grounded answer promote endpoints to hints. Program-issued fetches retain task/resource names such as latest_topics;
other endpoints use operation or returned field names. Hydration and JSON-LD are passive
candidate sources; graph page identities assist ranking.

## Python

The [embedded skill](../skills/webjit/SKILL.md) lists the host functions and target
syntax. Python supports variables, loops, functions, comprehensions and
re/json/math imports with no shell/filesystem. done ends immediately with a
nonempty string or JSON answer. read/read_lines/table observe live data;
expect guards wait and fail closed. Actions settle before the next host call.
fetch returns `{status, headers, body, text, json}`: body is parsed JSON when
available, otherwise text; text is the raw string and json the parsed value or
None. json.loads accepts an already parsed dict/list unchanged.
Fetch writes need `allow_write=True` and the user's requested action.

## Browser and storage

```sh
claude mcp add webjit -- webjit mcp
codex mcp add webjit -- webjit mcp
webjit doctor
webjit skills get
webjit browser start --headed
webjit browser stop
```

### Attach your Chrome

Start Chrome with remote debugging and a dedicated profile, then
`webjit browser attach http://127.0.0.1:9222`. An ordinary browser without CDP
cannot be attached. `webjit browser detach` returns to owned mode. Background
session tabs share that profile's cookies/account authority; existing tabs are
preserved. `WEBJIT_CDP` overrides saved attachment. `WEBJIT_CHROMIUM` selects an
installed Chrome/Chromium binary. `WEBJIT_SESSION` selects the default session.

Data is local under the platform webjit data directory. XDG_DATA_HOME,
XDG_STATE_HOME and XDG_RUNTIME_DIR can isolate an entire run. Functions live in
`atlas/<host>/functions.json` and `atlas/.platforms/<platform>/functions.json`.
Files are private atomic replacements with stable scope locks. Calls record
success/failure/use counters and the working tier. Default retention is 5,000
functions / 16 MiB per scope. `WEBJIT_JIT=0` disables recording compilation.
Profiles, functions, source snapshots and screenshots may contain private site
data; no model provider is contacted by webjit.

On first use, existing stored capabilities are imported with
`functions::Store::import_registry`, read back, then marked migrated. Original
files are retained. Old/missing proof stays unproven; malformed/future metadata
fails with a repair step. Task matching uses this same store; there is no registry command or prompt hook.
The hook was removed because prefetch alone needed a second session lifecycle
without contributing to explicit function selection.

Diagnostic browser primitives, compiler, backfill and graph maintenance commands
remain available for local fixtures/maintenance; agent workflows use the five
tools above. See [release acceptance](CONFORMANCE.md) and
[function contracts](FUNCTIONS.md).
