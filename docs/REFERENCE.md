# webjit reference

webjit gives the host agent persistent Chrome tabs, typed page views and guarded Python execution. The host chooses what to do and supplies the only model. webjit executes programs, checks evidence and compiles observed data calls locally.

## Setup

Use the [README installation instructions](../README.md#install-and-connect), then:

```sh
webjit doctor
claude mcp add webjit -- webjit mcp
# Or:
codex mcp add webjit -- webjit mcp
webjit skills get
```

`wj` is an alias of `webjit`. Stock Chrome/Chromium works through standard CDP. Browser discovery checks `WEBJIT_CHROMIUM`, a compiled Nix default, installed browsers, PATH and macOS application folders. With none available, webjit can install Chrome for Testing. Linux arm64 users should install system Chromium and set `WEBJIT_CHROMIUM` if needed. `browser install --manifest URL` installs a checksum-verified patched browser from an explicit manifest; the normal install uses Chrome for Testing.

Generic MCP configuration:

```json
{"mcpServers":{"webjit":{"command":"webjit","args":["mcp"]}}}
```

## MCP contract

The authoritative schemas and server instructions are in [mcp.rs](../cli/src/mcp.rs). Unknown fields are rejected. All tools accept optional `session`; it defaults to the server's `--session` value. Related calls must share that session.

| Tool | Fields | Result |
|---|---|---|
| `look` | Optional `url`, `task`, `session` | Page brief or live read-only replay answer. Omit URL to inspect the current page; scheme-less URLs use HTTPS. |
| `do` | Required `task`; optional `program`, `reuse`, `args`, `base`, `confirm_writes`, `session` | Answer, final URL and execution evidence; failed execution returns DEOPT step/reason and a fresh brief with the MCP error flag. |
| `screenshot` | Optional `session` | Viewport JPEG image plus URL text. |

`look` includes typed controls and refs, observed data calls, compiled `sdk:` signatures, source read recipes, reusable programs and `route:` suggestions when available. A route is guidance; resolve its slots from live page state. Text results have no structured-content wrapper.

Pass the full user request unchanged as `task`. Prefer a whole-task `do` beginning with `navigate(url)` for a fresh task. Use `look(url,task)` when inspecting first or trying replay. After look, continue the current page without navigating again. A replayed answer completes the task.

```python
look(url="https://books.toscrape.com/", task=TASK)
do(task=TASK, program=r'''
click('link "A Light in the Attic"')
done({"title": read('heading'), "price": read_re(r'£\d+\.\d+')})
''')
```

Here `TASK` is the full prompt; `look` and `do` are MCP calls, not Python host functions. `program` ends with a nonempty `done(answer)`. Structured answers are allowed. Include every requested field in that answer and use the returned answer in the host's final response.

Use `do(reuse="ID", args={"p1":"Dune"}, task=TASK)` to bind a saved program's string slots. `program` is optional with reuse. Use `do(program=FULL_REPLACEMENT, base="ID", task=TASK)` to link a full replacement to a saved capability. New source executes even when the task already has a saved program.

`confirm_writes` defaults to false. A saved program marked `[writes: ...]`, or with unknown legacy write metadata, needs `confirm_writes=True`. Set it only when the user explicitly requested those writes or has confirmed them. `look` and the prompt hook never execute saved write programs.

## Python host functions

The [embedded skill](../skills/webjit/SKILL.md) is the agent-facing contract. Python supports variables, loops, functions, comprehensions, imports and preloaded `re`, `json`, `math`, without shell or filesystem access.

```python
navigate(url)
click(target); fill(target, text, submit=False); select(target, value_or_text)
press(name); scroll(pixels_or_direction)
expect_url(glob); expect_text(text, present=True); expect(target, present=True)
read(target); read_all(target); read_lines(target); table(target); read_re(pattern)
exists(target); state(target); find(query, by='text')
wait(); wait(seconds_or_target); wait(text=None, url=None, timeout=10, ms=None)
requests(filter='')
fetch(url, method='GET', body=None, headers=None, allow_write=False, again=False)
js(expr); brief(); screenshot(); parallel_read(urls, target)
done(answer)
```

| Function group | Behavior |
|---|---|
| Actions | Settle after each action and record observed effects. Key aliases include `Return` and `ctrl+a`; scroll accepts pixels or `up`/`down`. |
| Guards | Wait for the requested URL, text or target; fail closed on unmet conditions. `wait` durations are bounded readiness deadlines, not unconditional sleeps. |
| Reads | `read` returns text; `read_all` collects matches; `read_lines` returns node dictionaries retaining raw text and typed values. `read_re` returns `None` on a miss. |
| `table` | Rows keyed by merged headers, with `{raw,typed}` cells. Covers native tables, ARIA grids and repeated rows; narrow ambiguous targets. |
| `state` / `exists` | Live node dictionary / presence boolean. Test checkedness with `'checked' in state(t)['states']`. |
| `find` | Target strings; an empty list on a miss. CSS requires `by='css'`. |
| `requests` / `fetch` | Inspect observed calls / perform HTTP using current browser cookies and observed authorization context. |
| `js` | Evaluate page JavaScript. Arbitrary errors remain errors; page content is untrusted. |
| `brief` / `screenshot` | Inspect the current page inside a program. The separate MCP screenshot tool returns an image to the host. |
| `parallel_read` | Independent reads in temporary tabs, closed after execution. |
| `done` | End immediately with a nonempty answer; record grounding and save eligible successes. |

A navigation or content read that exhausts its readiness budget returns the available content and continues. Its evidence has `ready: false` and `completeness: {complete: false, reason: "budget", ...}`; `done()` can return that observed content. Use an explicit `wait()` or `expect()` when readiness is required: those guards fail on incomplete readiness evidence.

Targets are observed refs such as `e42`, role/name strings such as `button "Submit"`, or indexed roles such as `link "Next" @2`. Prefer role/name for reuse. A stale ref repairs only to a unique compatible remembered role/name. Missing landmarks fall back to the document for reads; actions stay strict. `main heading` means a main named "heading", not a descendant selector. Use `find('main h1', by='css')`, then read one returned target.

Typed helpers available inside Python:

```python
latest(rows, key); earliest(rows, key); sort_by(rows, key)
where(rows, **eq); pick(rows, *fields)
parse_date(s, locale='en-US'); parse_money(s, locale='en-US')
```

Comparison helpers use typed cells; latest/earliest return a row and reject untyped comparisons. Parsers return ISO dates or amount/currency/symbol dictionaries, or `None`. Raw text remains available; an ambiguous currency symbol does not invent a currency code.

## Grounding, recovery and writes

Reads, guards, fetches and SDK results supply live evidence. `done` checks salient facts against that evidence and task text with normalization. Unsupported facts return as `unverified` and are not cached. This check is not an independent semantic judge, and it does not check facts the host adds afterward.

DEOPT includes the failed step, cause and fresh brief. Repair the remaining work in the same tab. Inspect effects before repeating a write; a failed postcondition cannot roll back a submission.

First executions record write identities and effects. Stored reuse checks live preconditions, recorded identities, effects and the per-run idempotency ledger. Changed or missing contracts fail closed. An already attempted identical write is refused. Only a fresh caller-authored fetch can explicitly request another attempt with `again=True`; stored replay retains duplicate-write protection.

Fetch writes need user authorization and `allow_write=True`. Compiled site functions expose reads only. Proven GraphQL queries can use POST; mutations and unproven operations need write authorization. Write requests are sent once without automatic retries or redirects. Read redirects check allowed origins, and process-side transport obtains current cookies through CDP, including HttpOnly cookies. No browser fetch patch is required. Results expose status, body, final URL, transport and truncation information; SDK calls reject truncated responses. Schema drift disables the affected host function until a fresh browser observation recompiles it.

## CLI

`webjit --help` lists the current surface. Global flags: `--cdp ENDPOINT`, `--session NAME`, `--json`, `--help`, `--version`. Put the timing flag `--profile` before the subcommand (for example `webjit --profile look URL`); `backfill --profile PATH` selects browser history instead. JSON selects machine-readable output, including `look` and `do`. A look has `kind: page`, `replay`, or `incomplete`; replay carries the current program fields (`success`, `answer`, `replayed`, `deopts`, observations and action outcomes). Every result has `ok`; execution failures exit nonzero. A delivered incomplete look observation keeps exit zero; inspect its completeness before making content claims. The prompt hook reads these fields, so answer text cannot masquerade as a replay marker.

| Command | Arguments / options |
|---|---|
| `look` | `[URL] [--task TASK]` |
| `do` | `[FILE|-] --task TASK [--reuse ID --args JSON --confirm-writes] [--base ID]`; file defaults to stdin. Reuse conflicts with file/base; args and confirmation require reuse. |
| `open` / `prefetch` | `URL`; open a session page / prepare and settle one. |
| `snapshot` | `[-i|--interactive] [--budget N] [--full] [--raw]` |
| `screenshot` | `[--out PATH]` |
| `click` / `fill` | `TARGET` / `[--submit] TARGET TEXT` |
| `select` / `key` / `scroll` | `TARGET VALUE` / `KEYS` / `[DY]` |
| `get` | `text TARGET`, `url`, or `title` |
| `settle` / `close` | Wait for quiet / close the session tab. Agents normally keep sessions open. |
| `program` | `[FILE] [--goal GOAL]`; execute Python without a model. |
| `explore` | `ORIGIN`; discover public same-origin data. |
| `doctor` / `mcp` / `skills get` | Diagnostics / stdio tools / embedded reference. |

### Browser lifecycle

```sh
webjit browser start                 # offscreen with a display, otherwise headless
webjit browser start --headed        # show for login
webjit browser start --headless
webjit browser status
webjit browser stop
webjit browser install
webjit browser install --manifest URL
```

The owned browser chooses a loopback endpoint and retains its profile. Switching between headless and windowed modes restarts it and closes tabs. Sessions share the profile's cookies and storage; they are separate tabs, not separate accounts. MCP starts a detached owned-browser prewarm when there is no explicit CDP override.

### Attach your Chrome

Chrome must already expose CDP. Start a dedicated persistent profile, log in there, then attach:

```sh
# Linux: substitute chromium if appropriate.
google-chrome --remote-debugging-port=9222 --user-data-dir="$HOME/.config/chrome-cdp"
# macOS:
"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" \
  --remote-debugging-port=9222 --user-data-dir="$HOME/Library/Application Support/Chrome-CDP"
webjit browser attach http://127.0.0.1:9222
webjit doctor
webjit browser detach
```

Use a non-default profile directory for remote debugging. An ordinary running browser without CDP cannot be attached. Omitting the endpoint tries local `DevToolsActivePort` files and then the conventional loopback endpoint; custom profiles usually require an explicit endpoint. `--cdp` / `WEBJIT_CDP` override saved attachment preferences. An unavailable attachment fails with recovery steps.

Attached sessions create background tabs sharing the existing profile. Reads, actions, settle and cookie-bearing fetch/SDK calls work there; focus emulation keeps the page active without selecting its tab. webjit closes only tabs it created. Detach and owned-browser stop leave external Chrome running. Foreground retry preferences are unsupported. Use an owned headed browser for manual login. Attached JS and SDK requests carry the profile's account authority.

### Prompt hook

```sh
webjit hook install                  # project's .claude/settings.json
webjit hook install --global         # user settings; respects CLAUDE_CONFIG_DIR
webjit hook uninstall                # add --global for user settings
webjit hook prompt                   # consumes UserPromptSubmit JSON on stdin
```

Installation preserves unrelated settings; reinstall after moving the executable. URL/domain prompts can replay read-only matches before the first turn. The hook refuses saved writes and identifies the program for authorized `do --reuse ... --confirm-writes`. Prompts without a recognized URL/domain do nothing.

On a miss the hook starts detached prefetch and returns an opening notice. Call do directly in that session without navigating again. Prefetch publishes its private tab only after success; do/look can take over after a bounded wait, and late helpers cannot replace the session. Timeouts/errors emit no partial answer. `doctor` reports the latest prefetch outcome and bounded log path. See [hook verification and deadlines](HOOK-V3.md).

### Registry, atlas, graph and sources

```sh
webjit registry list [SITE]
webjit registry nearest --site HOST --task TASK [-k N]
webjit registry prune [SITE]
webjit registry clear [SITE]
webjit do --reuse ID --args '{"p1":"Dune"}' --task TASK
webjit do replacement.py --base ID --task TASK
webjit jit ingest RECORDING --atlas DIR
webjit jit compile RECORDINGS_DIR --atlas DIR [--out DIR] [--host HOST]
webjit jit explore ORIGIN --atlas DIR
webjit graph seed --platform mediawiki
webjit graph seed --platform wordpress --host https://wptavern.com/
webjit graph route --scope mediawiki --from TYPE_ID --goal 'read first paragraph'
```

Brackets indicate optional arguments, not literal shell text. Atlas options default to local storage when omitted. There is no separate atlas or sources CLI command. Inspect available `site` functions through look and use them from Python. [The compiler](JIT-RUST.md) ingests observed JSON/HTML reads into host endpoints and shared positively fingerprinted platform shapes. Unknown platforms stay host-local. Static exploration uses bounded same-origin GETs without browser cookies or scripts. Normal programs learn dynamic sites through observed traffic.

[Sources](SOURCES.md) collect page-local hydration and JSON-LD snapshots during look. The sources section supplies executable `js(...)` or `read_lines('main')` recipes; snapshot labels are descriptions, and there is no hydration/jsonld callable namespace. Source rankings use priors until feedback is wired into the runtime. Sitemap discovery is an opt-in library facility, not a normal automatic crawl. [Graph](GRAPH.md) records observed transitions and retrieves route suggestions; it does not execute retrieved routes. Seed uses public static GETs and requires a positive platform fingerprint. Source/graph inspection must retain provenance; discovery URLs are not answer evidence.

## Environment and local data

| Variable | Meaning |
|---|---|
| `WEBJIT_CDP` | Explicit endpoint; overrides saved attachment and owned startup. |
| `WEBJIT_SESSION` | Default session, overridden by `--session`. |
| `WEBJIT_CHROMIUM` | Browser executable, overriding discovery. |
| `WEBJIT_JIT` | `0` disables recording and compilation; source snapshots and graph observations still persist during look. |
| `WEBJIT_NO_SCREENSHOT` | `1` disables program screenshot capture. |
| `WEBJIT_PROFILE_JSON` | Private JSONL timing output; rotate at 1 MiB with one `.1` backup. At most 4096 recent spans stay in memory. |
| `XDG_DATA_HOME`, `XDG_STATE_HOME`, `XDG_RUNTIME_DIR` | Override local storage/state/session roots. |
| `CLAUDE_CONFIG_DIR` | User settings directory for global hook installation. |

`WEBJIT_CHROMIUM_DEFAULT` is a build-time Nix setting. Installer-only variables are documented in the README. `doctor` performs read-only discovery, a two-second version/CDP probe, and one bounded storage traversal (10000 files / 300 ms). It reports install provenance, permission-based writability, filesystem free bytes, retained sensitive-data categories and detected corrupt/stale stores. `storage.complete=false` means accounting was cut short. It never starts Chrome or attaches a tab; schema inspection skips files above 2 MiB and reports them as unverified.

Data defaults to `~/.local/share/webjit` on Linux or `~/Library/Application Support/webjit` on macOS, unless XDG overrides it. State uses the platform state directory (or data/state fallback); session mappings use a private runtime directory keyed by the data root, with a private temporary fallback.

```text
<data>/profile/                    owned Chrome profile
<data>/registry/                   saved programs and evidence
<data>/runs/                       recordings and ingest diagnostics
<data>/atlas/<host>/               host endpoints, schemas and SDK artifacts
<data>/atlas/.platforms/<platform>/ shared platform shapes and graph
<data>/atlas/<host>/sources.json   page-scoped source snapshots
<data>/atlas/<host>/graph.json     observed page types and transitions
<data>/atlas/source-weights.json   host/platform source weights
<state>/browser.json               owned browser state
<state>/attachment.json            external endpoint preferences
<state>/browser.log                browser diagnostics
<state>/prefetch/                  bounded helper logs and outcomes
<runtime>/                        session mappings and locks
```

Post-program ingest runs in a detached instance of the executable. It cannot change the completed task's result. Successful ingest deletes raw recordings; failure diagnostics are retained under a bounded run limit. Profiles, registry programs, atlas snapshots and requested screenshots persist locally and can contain private site data.


Automatic `screenshot` output is private (directory 0700, files 0600). Its managed manifest retains at most 100 images, 64 MiB and seven days, pruning at the next automatic capture. Explicit `screenshot --out PATH` writes a private file and stays outside automatic retention, including paths inside the screenshot directory. Images expose unmasked viewport content. MCP screenshot images go to the host client; program screenshot captures are counted and discarded.

MCP keeps at most 32 inactive/reusable session handles in memory; evicting a handle preserves its on-disk tab mapping. Session names accept 1–96 bytes and persisted ref histories retain at most 2048 identities and 256 KiB of labels; labels above 4 KiB are omitted from repair history. Ref, task and navigation sidecars use bounded diagnostic reads and private atomic replacement. Preserve corrupt originals before repair/removal. `close` holds the session lock, checks the saved endpoint, confirms target closure and removes the session's sidecars; stable lock files remain in place.

Pristine empty tabs use a DOM-only observation, so pre-navigation graph capture does not activate Chrome’s full accessibility cache for the next document. Populated tabs retain AX semantics. A genuinely empty document is a complete observation and the brief says so explicitly; the document's own URL is already in the header, so a long or `data:` URL there never counts as omitted content. Observation limits fail incomplete: AX trees stop at 96 levels, 100000 nodes and 16 MiB of copied text. Visible inaccessible cross-origin frames (including out-of-process and sandboxed frames) make their containing scope incomplete with `reason=cross-origin`. Detached frames, frame budgets or invalid AX/DOM relationships also make document scope partial. Raw fixtures contain main-frame AX only, so raw snapshots remain incomplete when child frames exist. Read an accessible selected subtree to recover narrower evidence. Compact output carries coverage from emitted refs, including clipped labels/values, instead of treating a literal ellipsis in page content as truncation.

Readiness waits for document load and its event handlers, scheduled work, framework hydration, visible loading indicators and a native task and microtask drain with a visible-layout check. The scoped mutation generation must remain unchanged for 150 ms, followed by a native task and microtask drain. Idle callbacks remain tracked; decorative animation loops are observed through their DOM writes. An additional instrumentation animation frame can be throttled to 1 Hz in headless Chrome even with focus emulation, so read certificates do not wait for one; input geometry still uses actual rendering frames. The certificate checks the mutation generation with the same framework and busy-content guards. Data requests are a bounded cohort of navigation/action work, not a network-idle condition: navigation, DOMContentLoaded, input and explicit agent `js()` work open a 500 ms admission window for fetch/XHR, and each admitted data request fences readiness for at most 500 ms, including a response whose headers arrived but whose body never finishes. Autonomous fetch/XHR requests started after load handlers finish share a shorter 100 ms tail from load, so late advertising or analytics cannot extend the wait; autonomous post-load timeouts share that tail, and their callbacks still run and invalidate observations when they execute. Later background polls never enter the cohort; EventSource and WebSocket are background transports. Pending requests and scheduled callbacks gate readiness while they run, but only DOM/scope/input changes advance the content generation; a completed callback or request with no DOM effect cannot invalidate an accessibility capture (an expired fetch does restart the quiet interval, because its headers may still start a tracked body read). Parser/load-handler requests, response-body reads, document/script/style resources, input-owned data work and short initialization timer chains keep the whole cohort window rather than the tail; strict timers are bounded to two seconds each, timers scheduled at least two seconds ahead are housekeeping, and unchanged decorative loading markers expire after two seconds. Semantic `aria-busy` state and framework hydration still prevent completion. Worker-driven DOM changes invalidate the same mutation certificate as main-thread changes; worker bootstrap requests are not page-network blockers. Requests for a detached or swapped-out frame are retired from the parent session; accessible same-origin frame requests retain their network fence, and inaccessible frame content stays incomplete. Frame loads also invalidate the containing document certificate. On `Page.frameNavigated`, requests from that frame's old, known loader are retired (including abandoned favicon and JSONP script requests), while the incoming document, its scripts and styles, other frames and requests of unknown ownership keep their fences; same-document navigation retires nothing. Later DOM mutations invalidate the certificate and cached observations; readiness describes the current rendered state, not a guarantee that autonomous background content will never change.
