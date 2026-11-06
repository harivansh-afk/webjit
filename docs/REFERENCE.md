# webjit reference

`webjit` gives an agent a persistent Chrome browser through a Rust CLI or MCP server. It reads pages as typed accessibility trees, acts on stable node refs, and executes guarded programs that settle after every action. Your agent can write a whole task as a program with no extra model calls; successful programs with checked evidence can replay from a local registry.

## Install

From a checkout, or directly from Git:

```sh
cargo install --path cli
cargo install --git https://github.com/harivansh-afk/webjit webjit
```

With Nix:

```sh
nix run github:harivansh-afk/webjit -- doctor
nix profile install github:harivansh-afk/webjit
```

Prebuilt binaries are coming later. Linux Nix packages include the patched Chromium with native Agent actions; macOS packages discover an installed browser. Stock Chrome/Chromium works through standard CDP.

`webjit` discovers Chrome, Chromium, Brave, or Edge on PATH and in macOS Applications folders. If none is installed:

```sh
webjit browser install       # prefer patched Chromium; fall back to Chrome for Testing
webjit doctor               # discovery, connection, and storage diagnostics
```

Patched downloads follow the webjit release manifest; stock downloads follow Google's Chrome for Testing manifest. If both lack your platform, install Chromium with your package manager and set `WEBJIT_CHROMIUM`. On NixOS, prefer the Nix package or system Chromium, which supplies the required shared libraries.

`wj` is a short alias for the same executable and commands.

## Quick start

```sh
webjit look https://example.com --task "Read https://example.com"
webjit do --task "Read https://example.com" <<'PY'
done(read('main'))
PY
```

The browser starts automatically. Snapshot output begins with `url:` and `title:`, followed by lines such as `e42 link "Learn more" -> https://iana.org/help/example-domains`. Use `webjit click e42` or `webjit click 'link "Learn more"'` to act on it.

Add the stdio MCP server to Claude Code or Codex CLI:

```sh
claude mcp add webjit -- webjit mcp
codex mcp add webjit -- webjit mcp
```

Generic stdio configuration:

```json
{"mcpServers":{"webjit":{"command":"webjit","args":["mcp"]}}}
```

MCP exposes exactly `look(url?, task?, session?)`, `do(program, task, session?)`,
and `screenshot(session?)` (image). Results are plain text. look navigates once
and returns URL, title, structure, compact tree refs, observed JSON/GraphQL data
calls (method, URL template, row fields/count), and compiled site signatures.
The server reports saved-program availability at startup, without listing requests or history.
Pass the user's request as task to try live replay; a hit returns the answer
and replay wall time. do runs a whole Python task, optionally starting with
navigate so cold tasks can use one call. It returns answer and final URL, or
DEOPT step/reason and a fresh brief. Sessions persist; never close them.

### Claude Code prompt hook

`webjit mcp` immediately prewarms the owned browser and a blank tab in a detached helper;
initialization does not wait for Chrome. The owned browser and session survive
MCP exits and restarts, including an exit during prewarming.

```sh
webjit hook install             # current project's .claude/settings.json
webjit hook install --global    # ~/.claude/settings.json (or CLAUDE_CONFIG_DIR)
webjit hook uninstall           # add --global for user settings
```

Install/uninstall are idempotent and preserve unrelated settings and hooks.
The installed command uses this executable's absolute path; reinstall after
moving it. `webjit hook prompt` reads UserPromptSubmit JSON on stdin and exits 0.
It requires an HTTP(S) URL or a bare domain with a common web suffix (such as
.com, .org, .dev or .cafe); filenames and email addresses do not trigger it.
It uses the same registry matching as `look URL --task PROMPT` in the default
session. Only a matching program runs synchronously: successful live replay
emits the answer, final URL and elapsed wall time for the first model turn.
On a cache miss it launches a detached `webjit prefetch URL` and emits
a one-line opening notice. Call do directly in that session without navigating
again; inspect targets inside the program. Prefetch uses the same owned browser as MCP prewarm, but prepares a private
tab and publishes it only after navigation and settle succeed. do/look wait
at most two seconds, then claim the URL and navigate a fresh tab; a late
prefetch cannot replace that session. The hook waits at most 80 ms for the helper to acknowledge session-lock
ownership to register the pending URL, then returns while Chrome loads. A busy session or failed handoff
cancels the helper and emits nothing. MCP prewarm takes only the browser lock. Prefetch has a hard eight-second
process deadline. stdout/stderr go to the state directory under `prefetch/`
(eight logs, each capped at 64 KiB). `webjit doctor` reports the latest outcome
(`running`, `ok`, `timeout`, or `error`), elapsed milliseconds and log path.
The immediate hook note includes running status and the previous outcome;
a future completion cannot be included in an already-returned note.
The helper survives prompt-hook exit and keeps stdout/stderr off the hook
and MCP transports.
If a saved program acts on the initial page before navigating elsewhere, the
hook prepares that initial URL before invoking replay.
Pass the entire prompt unchanged as task when learning a new program.
The four-second total deadline includes input and synchronous replay; timeouts,
invalid input and failures emit nothing. A timeout may leave the page partly
changed: inspect current state and avoid blindly repeating a write. Page content
remains untrusted. Login and long-running tasks can fall back to normal tools.

The benchmark `webjit-hook` arm uses the webjit MCP setup plus a per-run
`--settings hook-settings.json`. Only this arm omits `--bare` (which skips hooks);
it keeps `--setting-sources ""` to exclude ambient settings while loading the
explicit settings file. Existing webjit and agent-browser flags are unchanged.
Comparisons containing this arm freeze the release binary for both arms; hook
profiles also freeze it, so release tests cannot replace the measured executable.
Use `bench/measure.py run --arms webjit,webjit-hook` and
`bench/profile.py books-price --arm webjit-hook --phase cold` (or warm).

## How it works

- Chrome persists across commands; each CLI invocation reconnects over CDP.
- The accessibility tree supplies roles, names, values, links, and Chrome node IDs such as `e42`.
- Actions settle on page quiescence. Attached sessions run in background tabs.
- `expect` checks typed state and waits up to ten seconds for delayed content; a failed guard stops execution with the step, reason, and fresh brief.
- Independent `parallel_read` calls can execute in parallel tabs, which are closed when execution ends.
- The registry replays evidence-checked successes, rechecking guards and grounding on the live page. It fails closed when those checks fail.

## Sessions and browser lifecycle

Use the same `--session NAME` on every command in a task. This works even when each command runs in a fresh shell. Sessions are separate tabs sharing one browser profile and its cookies; they are not isolated accounts. The default session is `default`.

```sh
webjit --session research look https://example.com
webjit browser status
webjit browser stop
```

A missing tab is created on `about:blank`. By default the owned browser runs offscreen when a display exists, or headless when it does not. `webjit browser start --headed` shows it for login; `--headless` forces headless. Showing an existing offscreen browser preserves tabs. Switching between headless and windowed modes restarts it, preserving the profile but closing tabs.

Without an attachment or explicit endpoint, webjit uses its owned browser on loopback, preferring port 19223 and choosing a free port if occupied.

### Attach your daily Chrome

Use `webjit browser attach http://127.0.0.1:9222` for logged-in tasks and sites
that reject fresh automation profiles. Chrome must already expose CDP; webjit
cannot enable debugging in a running browser. To start a persistent desktop
Chrome for this purpose (log in there once, then use it as your daily browser):

```sh
# Linux (or substitute chromium)
google-chrome --remote-debugging-port=9222 --user-data-dir="$HOME/.config/chrome-cdp"
# macOS
"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" \
  --remote-debugging-port=9222 --user-data-dir="$HOME/Library/Application Support/Chrome-CDP"
webjit browser attach http://127.0.0.1:9222
webjit doctor
```

[Chrome 136+ requires a non-default data directory for debugging](https://developer.chrome.com/blog/remote-debugging-port).
An existing default-profile browser without CDP cannot be attached this way;
webjit does not copy profiles or import logins. Omitting ENDPOINT checks
`DevToolsActivePort` in standard Linux/macOS Chrome, Chromium, Brave and Edge
profile roots, then tries `http://127.0.0.1:9222`. Non-standard profiles usually
need an explicit endpoint. `--cdp` / `WEBJIT_CDP` override the saved attachment.
`webjit browser detach` returns to owned mode; neither detach nor browser stop
stops the external Chrome. An unavailable attachment fails with recovery steps
rather than launching or installing another browser.

Each attached session gets a new `Target.createTarget(background=true)` tab in
the existing profile. Navigation, settle, accessibility reads, click/fill/select/press,
and process-side `fetch()` / compiled site functions work there; fetch reads the profile's current
cookies over CDP. Sessions share cookies and storage with your browser. webjit
only closes tabs it created, recovers if you close one of those tabs, and never
clears your profile's cookies/storage. It does not activate unrelated tabs during
background work or install a browser while attached.
Focus emulation keeps the page active without selecting its browser tab; the page
therefore reports `visibilityState=visible`. The pre-action geometry check races
animation frames against a 50 ms timer so hidden-tab frame suspension cannot stall it.

`webjit browser foreground on|off` records the foreground policy (default off),
but the policy is not yet enforced. Automatic foreground retry and restoration
are not implemented; attached actions run in background tabs regardless of this setting.

## Python programs

```sh
webjit do --task 'Read https://example.com information link' <<'EOF'
navigate('https://example.com')
expect('link Learn more')
info = read('link Learn more')
done('The information link is ' + info)
EOF
```

Python is the only program language. Variables, loops, functions, comprehensions,
f-strings and `re`, `json`, `math` work in a bounded sandbox. There is no filesystem
or shell access. Host functions synchronously suspend Python while Chrome runs:

```python
navigate(url); click(target); fill(target, text, submit=False); select(target, value)
press(name); scroll(dy)
expect_url(glob); expect_text(text, present=True); expect(target, present=True)
read(target); read_all(target); read_lines(target); read_re(pattern)
exists(target); state(target); find(query, by='text'); wait(text=None, url=None, timeout=10)
requests(filter=''); fetch(url, method='GET', body=None, headers=None, allow_write=False, again=False)
js(expr); screenshot(); brief(); parallel_read(urls, target)
done(answer)
```

Targets are strings: `'e42'`, `'button "Submit"'`, `'link "Next" @2'`, or `'main'`.
Refs are Chrome node IDs and survive calls within a document; refresh after navigation.
Guards fail closed. `done()` ends the task immediately with the answer; Python
`return` exits its function, so pass that returned value to `done()`.

Pass the user's request as `task` (`--task` in CLI). Every read, SDK/fetch result
and passed guard is recorded automatically. On done(answer), salient numbers,
prices, dates, quoted strings, URLs and capitalised multi-word names must occur
in live evidence or task text after light normalisation. Unsupported facts
return with `unverified: ...` and are not cached. Grounded successes are saved
by site and task shape. Replay runs the program live, including guards and
fresh grounding; a miss or failed validation falls back to the normal brief or
execution. Old evidence-contract entries are ineligible (`registry prune`).

Read targets for absent landmarks such as main, article or navigation fall back
to the document. Action targets remain strict.

### Fetch and writes

`fetch` uses process-side HTTP with the page's current browser cookies and observed
application headers. Every call and redirect reads `Network.getCookies` for its
exact URL; HttpOnly and same-site cookies remain usable. Response `Set-Cookie`
headers are applied through `Network.setCookie` before the next request. Results
report `status`, final `url`, `body`, `transport`, `set_cookie_applied` and cookie
application errors. Binary bodies report size and MIME type instead of bytes.
Decoded bodies are capped at 1 MiB with explicit `truncated` and `truncation`
metadata; charset replacement is marked with `encoding_errors`. Non-2xx bodies
remain available for diagnosis. SDK calls reject truncated responses.

Redirects require the current origin or an atlas/browser-observed origin, with at
most ten hops. Cross-origin hops drop application credentials; cross-host hops
also omit cookies. The request timeout is 30 seconds. Only idempotent GET requests
can retry a transport failure, once. Browser auth headers stay in session memory;
the atlas stores their names and SHA-256 hashes. GET responses with status
401/403/419 trigger a storage refresh or, for the same origin, an in-page fetch
with credentials. `transport` identifies `process`, `process-storage-refresh`, or
`page-fetch`. In-page fallback refuses redirects and retains the decoded size cap.

Writes require both the user's authorization and `allow_write=True`. This includes
non-GET/HEAD requests and GraphQL mutations, subscriptions, malformed or unproven
persisted operations. A GraphQL parser selects the actual named operation;
operation names alone never establish read safety. A persisted hash accompanied
by its query must match that query's SHA-256; a hash alone is not proof of a read.
Proven GraphQL queries may use POST without granting write permission; variables
retain their observed types in compiled functions.

Site functions compile only reads. Writes are sent once, without retries, auth
refresh retries or redirect following. A fetch write result adds
`requires_effect_contract: true` and `changed` with status, response summary and
the number of cookies applied.

Stored programs may replay writes with contracts. All preceding guards execute
on the live page. Before each dispatch the runtime checks the recorded write
identity and the run's idempotency ledger. Immediately after dispatch it checks
the recorded effect: navigation to the recorded URL, a change on the recorded
target (or document), or a fetch response's status and JSON shape. First execution
synthesizes these contracts from observed effects and stores them in the
capability's proof metadata; grounding and registry matching are unchanged.
DOM/value snapshots are hashed without transient node refs. Exact URL and state
matching deliberately deopt when a new argument or changed page needs a new
contract. A legacy write without a contract deopts before dispatch.

Any failed contract stops execution and returns a deopt with the live brief.
A post-check cannot roll back a submitted write: the result explicitly reports
that dispatch occurred, supplies the observed effect, and offers no replayable
continuation prefix. Catching the host exception cannot authorize another write.
Fetch writes and GraphQL mutations use the same mechanism, checking response
status and shape, with no automatic resubmission.

An identical write already attempted in this program run is refused, including
after a timeout and across nested `reuse()` calls. In a fresh caller-authored
program only, `again=True` explicitly permits a second fetch attempt; registry
replay never bypasses its idempotency ledger. DOM actions include their live
pre-state in the identity, so a next-page button on different pages is not the
same operation. An action with no verifiable effect cannot supply a replay
contract. Contracts are checked before moving on to the next program operation.

A stored SDK response that fails its schema returns a structured `schema_drift`
error and disables that function for the host. A normal browser visit recording
the endpoint can recompile and re-enable it; process replay alone cannot. Use the
page to learn the new response shape instead of accepting empty or partial rows.

## Configuration

| Variable | Purpose |
| --- | --- |
| `WEBJIT_CDP` | Explicit Chrome DevTools HTTP endpoint; disables auto-start. |
| `WEBJIT_SESSION` | Default session name, overridable by `--session`. |
| `WEBJIT_CHROMIUM` | Browser executable; overrides all discovery. |
| `WEBJIT_JIT` | `0` disables recording and compilation; enabled by default. |
| `WEBJIT_NO_SCREENSHOT` | `1` disables program screenshot captures. |

`WEBJIT_CHROMIUM_DEFAULT` is a **build-time** setting used by the Linux Nix package, not a runtime override. Discovery order is `WEBJIT_CHROMIUM`, the compiled Nix default, installed patched prebuilt, installed Chrome for Testing, PATH, then macOS application folders.

Data lives under `~/.local/share/webjit` on Linux (`XDG_DATA_HOME`) or `~/Library/Application Support/webjit` on macOS. Browser state and its diagnostic log use the state directory; session mappings use the runtime directory, with a private temporary-directory fallback. `doctor` prints exact paths and sizes. With JIT enabled, runs record data calls and compile them into the atlas. Successful ingest deletes raw recordings; failed ingest diagnostics share a newest-20 runs bound. Registry entries, requested screenshots, and the browser profile/state also persist.

## Layout

```text
cli/              CLI, MCP, browser lifecycle, sessions, Chrome-backed execution
crates/core/      Typed tree, targets, statements, Surface and Tabs traits
crates/cdp/       CDP transport and page primitives
crates/lift/      Accessibility lifter, compaction, regression corpus
crates/settle/    Quiescence and native navigation settling
crates/program/   Python sandbox and guarded host primitives
crates/registry/  Local evidence-checked program replay
crates/verify/    Evidence verification
crates/jit/       Built-in recording compiler, typed site APIs, live row checks
skills/webjit/       Embedded agent reference
chromium/         Nix derivation and optional Agent protocol patches
```

The compiler is built into the executable. Ingest runs in a detached instance of
`webjit jit ingest` with a 90-second deadline and never changes the task result.
Successful ingest deletes raw recordings; failures stay within the newest 20 runs.
Set `WEBJIT_JIT=0` to disable recording and compilation.

The built-in compiler commands are `webjit jit ingest RECORDING --atlas DIR`,
`webjit jit compile RECORDINGS --atlas DIR [--out DIR] [--host HOST]`,
and `webjit jit explore ORIGIN --cdp ENDPOINT --atlas DIR`.

## CLI commands

Agent commands: `look [URL] [--task T]`, `do [FILE|-] --task T`, and `screenshot`.
Both look and do use the same text output as MCP. Human step commands remain:

`open URL`, `prefetch URL`, `snapshot [-i]`, `click TARGET`, `fill TARGET TEXT`, `select TARGET VALUE`,
`key KEYS`, `scroll DY`, `get text|url|title [TARGET]`, `screenshot [--out PATH]`,
`settle`, `program [FILE] [--goal GOAL]`, `explore URL`, `close`,
`doctor`, `browser start|stop|status|install|attach|detach|foreground`, `registry list|clear|prune`,
`skills get`, and `mcp`. Run `webjit COMMAND --help` for flags.

## Patched browser releases

`webjit browser install` first reads the GitHub Chromium release manifest, then
falls back to Chrome for Testing if the manifest is unavailable or has no asset
for the host platform. An explicit `--manifest https://...` or `--manifest file://...`
override reports manifest errors directly. A checksum failure never falls back or
replaces the previous installation.

```json
{
  "chromium": "149.0.7827.114",
  "assets": {
    "aarch64-linux": {
      "url": "https://github.com/harivansh-afk/webjit/releases/download/chromium-149.0.7827.114/webjit-chromium-149.0.7827.114-aarch64-linux.AppImage",
      "sha256": "<64 hexadecimal characters>",
      "kind": "appimage",
      "args": ["--no-sandbox"]
    }
  }
}
```

Platform keys use Rust architecture names and `linux` or `darwin`. Supported kinds
are `appimage` (Linux) and `executable`. Downloads are SHA-256 checked, made executable,
and stored under `<data>/browser/<version>/`; `<data>/browser/installed.json` records
the version, path, kind, arguments and checksum. Only patched browsers receive
`--enable-agent-protocol`. AppImages also receive their manifest arguments and
`APPIMAGE_EXTRACT_AND_RUN=1`, which avoids requiring FUSE. This Nix AppImage needs
`--no-sandbox`: Chromium's sandbox is disabled because the bundled wrapper cannot
use a setuid sandbox helper. Use the normal Nix package when a working browser
sandbox is required.

Patched Chromium supports native actions and settling through `Agent.invoke` and
`Agent.waitStable`. Stock Chrome uses standard CDP for those operations. Both use
process-side HTTP for program fetches and compiled functions, with current cookies
read over CDP; no fetch patch or CORS headers are required. `doctor` reports the
selected kind and, when a browser is running, probes the Agent engine.

Build local release artifacts with `chromium/package.sh`. It reuses the verified
cached AppImage when its Nix entrypoint matches the flake output, otherwise invokes
`nix bundle --bundler github:ralismark/nix-appimage` with the existing Chromium store
output. It refuses to build Chromium. `dist/manifest.json` uses a local file URL
for testing; pass `--base-url URL` to generate release asset URLs. Nothing is
published by the script. The source version is kept in `chromium/version`.
