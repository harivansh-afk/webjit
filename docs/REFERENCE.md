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
webjit doctor               # discovery, connection, provider, and storage diagnostics
```

Patched downloads follow the webjit release manifest; stock downloads follow Google's Chrome for Testing manifest. If both lack your platform, install Chromium with your package manager and set `WEBJIT_CHROMIUM`. On NixOS, prefer the Nix package or system Chromium, which supplies the required shared libraries.

`wj` is a short alias for the same executable and commands.

## Quick start

```sh
webjit open https://example.com
webjit snapshot -i
webjit get text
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

MCP's primary whole-task tool is `program`: the host agent writes Python, and webjit executes it without another model or provider key. Tools are `open`, `snapshot`, `click`, `fill`, `select`, `press`, `scroll`, `get_text`, `get_url`, `title`, `screenshot`, `settle`, `program`, `run`, and `close`. Every tool accepts an optional session name; configure CDP once on the server command, rather than on each tool.

## How it works

- Chrome persists across commands; each CLI invocation reconnects over CDP.
- The accessibility tree supplies roles, names, values, links, and Chrome node IDs such as `e42`.
- Actions bring the session tab forward and settle on page quiescence. No fixed sleeps are needed.
- `expect` checks typed state and waits up to ten seconds for delayed content; a failed guard stops execution with the step, reason, and fresh brief.
- Independent `parallel_read` calls can execute in parallel tabs, which are closed when execution ends.
- The registry replays evidence-checked successes, rechecking guards and proofs on the live page. It fails closed when those checks fail.

## Sessions and browser lifecycle

Use the same `--session NAME` on every command in a task. This works even when each command runs in a fresh shell. Sessions are separate tabs sharing one browser profile and its cookies; they are not isolated accounts. The default session is `default`.

```sh
webjit --session research open https://example.com
webjit --session research snapshot -i
webjit --session research close
webjit browser status
webjit browser stop
```

A missing tab is created on `about:blank`. By default the owned browser runs offscreen when a display exists, or headless when it does not. `webjit browser start --headed` shows it for login; `--headless` forces headless. Showing an existing offscreen browser preserves tabs. Switching between headless and windowed modes restarts it, preserving the profile but closing tabs.

To attach elsewhere, use `webjit --cdp http://127.0.0.1:9222 open https://example.com`. Start that Chrome with `--remote-debugging-port=9222 --user-data-dir=/path/to/separate-profile`. Without an explicit endpoint, webjit uses only its owned browser on loopback, preferring port 19223 and choosing a free port if occupied.

## Python programs

```sh
webjit program <<'EOF'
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
requests(filter=''); fetch(url, method='GET', body=None, headers=None, allow_write=False)
js(expr); screenshot(); brief(); parallel_read(urls, target)
require(label)
done(answer, proved={'r1': 'read1'})
```

Targets are strings: `'e42'`, `'button "Submit"'`, `'link "Next" @2'`, or `'main'`.
Refs are Chrome node IDs and survive calls within a document; refresh after navigation.
Guards fail closed. `done()` ends the task immediately with the answer; Python
`return` exits its function, so pass that returned value to `done()`.

For registry replay pass `program --goal 'Read https://example.com information link'`.
Declare each constraint with `require(label)` and cite fresh evidence in `done`:
`r1`, `r2`, ... are requirement IDs, `read1`, `read2`, ... are host read IDs,
`sdk1`, ... are live SDK results, and `g1`, ... are passed guards. Python variable
names are not evidence IDs. Cached Python binds goal slots as escaped string
literals and rechecks every proof against the live page. Legacy entries are pruned
with `webjit registry prune`.

## Autonomous run

```sh
export ANTHROPIC_API_KEY=...
webjit run 'Go to https://example.com and report the information link'
```

`run` asks a provider to write a program, streams statements during generation, and re-enters on guard failure. Visible bot/login walls stop the loop with an actionable error. `--max-calls N` bounds model calls; `--no-registry` bypasses replay and storage.

Anthropic is the default. OpenAI-compatible Chat Completions is selected with `WEBJIT_PROVIDER=openai`, or automatically when only `OPENAI_API_KEY` is configured. `program` and step-by-step tools need no provider key. Replayable `run` successes require a first-try evidence-checked return.

## Configuration

| Variable | Purpose |
| --- | --- |
| `WEBJIT_CDP` | Explicit Chrome DevTools HTTP endpoint; disables auto-start. |
| `WEBJIT_SESSION` | Default session name, overridable by `--session`. |
| `WEBJIT_CHROMIUM` | Browser executable; overrides all discovery. |
| `WEBJIT_MODEL` | Provider model; otherwise uses the provider default. |
| `WEBJIT_PROVIDER` | `anthropic` or `openai`. |
| `WEBJIT_JIT` | `0` disables recording, compilation, and warm-first together; enabled by default. |
| `WEBJIT_NO_SCREENSHOT` | `1` disables automatic/program screenshot attachments. |
| `ANTHROPIC_API_KEY` / `ANTHROPIC_AUTH_TOKEN` | Anthropic authentication. |
| `ANTHROPIC_BASE_URL` / `ANTHROPIC_MODEL` | Optional endpoint and fallback model. |
| `OPENAI_API_KEY` / `OPENAI_BASE_URL` | OpenAI-compatible authentication and optional endpoint. |

`WEBJIT_CHROMIUM_DEFAULT` is a **build-time** setting used by the Linux Nix package, not a runtime override. Discovery order is `WEBJIT_CHROMIUM`, the compiled Nix default, installed patched prebuilt, installed Chrome for Testing, PATH, then macOS application folders.

Data lives under `~/.local/share/webjit` on Linux (`XDG_DATA_HOME`) or `~/Library/Application Support/webjit` on macOS. Browser state and its diagnostic log use the state directory; session mappings use the runtime directory, with a private temporary-directory fallback. `doctor` prints exact paths and sizes. With JIT enabled, runs record data calls and compile them into the atlas. Successful ingest deletes raw recordings; failed ingest and warm diagnostics share a newest-20 runs bound. Registry entries, requested screenshots, and the browser profile/state also persist.

## Layout

```text
cli/              CLI, MCP, browser lifecycle, sessions, Chrome-backed execution
crates/core/      Typed tree, targets, statements, Surface and Tabs traits
crates/cdp/       CDP transport and page primitives
crates/lift/      Accessibility lifter, compaction, regression corpus
crates/settle/    Quiescence and native navigation settling
crates/program/   Python sandbox and guarded host primitives
crates/model/     One system prompt and streaming provider clients
crates/registry/  Local evidence-checked program replay
crates/verify/    OpenAI Decisions routing and verification
crates/jit/       Built-in recording compiler, typed site APIs, live row checks
skills/webjit/       Embedded agent reference
chromium/         Nix derivation and optional Agent protocol patches
```

The compiler is built into the executable. Ingest runs in a detached instance of
`webjit jit ingest` with a 90-second deadline and never changes the task result.
Without `OPENAI_API_KEY`, it saves an unlabelled atlas; warm answers abstain with a
no-key reason. Later ingest with a key labels those endpoints. Warm answers use
Decisions to check fresh rows and the configured provider to phrase accepted rows.
Successful ingest deletes raw recordings; failures stay within the newest 20 runs.
Set `WEBJIT_JIT=0` to disable recording, compilation, and warm-first.

The built-in compiler commands are `webjit jit ingest RECORDING --atlas DIR`,
`webjit jit compile RECORDINGS --atlas DIR [--out DIR] [--host HOST]`,
`webjit jit explore ORIGIN --cdp ENDPOINT --atlas DIR`,
`webjit jit answer --goal GOAL --site URL --cdp ENDPOINT --atlas DIR`, and
`webjit jit phrase --input RESULT_JSON`.

## CLI commands

`open URL`, `snapshot [-i]`, `click TARGET`, `fill TARGET TEXT`, `select TARGET VALUE`,
`key KEYS`, `scroll DY`, `get text|url|title [TARGET]`, `screenshot [--out PATH]`,
`settle`, `program [FILE] [--goal GOAL]`, `run GOAL`, `explore URL`, `close`,
`doctor`, `browser start|stop|status|install`, `registry list|clear|prune`,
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

Patched Chromium supports native actions and settling. The supplied base build
has `Agent.invoke` and `Agent.waitStable`; `Agent.fetch` requires the additional
fetch patch and otherwise uses guarded in-page fetch. Stock Chrome uses standard
CDP fallback and lacks all three native capabilities. `doctor` reports the selected
kind and, when a browser is running, probes the Agent engine.

Build local release artifacts with `chromium/package.sh`. It reuses the verified
cached AppImage when its Nix entrypoint matches the flake output, otherwise invokes
`nix bundle --bundler github:ralismark/nix-appimage` with the existing Chromium store
output. It refuses to build Chromium. `dist/manifest.json` uses a local file URL
for testing; pass `--base-url URL` to generate release asset URLs. Nothing is
published by the script. The source version is kept in `chromium/version`.
