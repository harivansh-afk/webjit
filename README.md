# bdu

`bdu` gives an agent a persistent Chrome browser through a Rust CLI or MCP server. It reads pages as typed accessibility trees, acts on stable node refs, and executes guarded programs that settle after every action. Your agent can write a whole task as a program with no extra model calls; successful programs with checked evidence can replay from a local registry.

## Install

From a checkout, or directly from Git:

```sh
cargo install --path cli
cargo install --git https://git.harivan.sh/rathi/browser-dom-use bdu
```

With Nix:

```sh
nix run git+https://git.harivan.sh/rathi/browser-dom-use -- doctor
nix profile install git+https://git.harivan.sh/rathi/browser-dom-use
```

Prebuilt binaries are coming later. Linux Nix packages include the patched Chromium with native Agent actions; macOS packages discover an installed browser. Stock Chrome/Chromium works through standard CDP.

`bdu` discovers Chrome, Chromium, Brave, or Edge on PATH and in macOS Applications folders. If none is installed:

```sh
bdu browser install       # download current stable Chrome for Testing
bdu doctor               # discovery, connection, provider, and storage diagnostics
```

Downloads follow Google's platform manifest. If your platform is absent, install Chromium with your package manager and set `BDU_CHROMIUM`. On NixOS, prefer the Nix package or system Chromium, which supplies the required shared libraries.

## Quick start

```sh
bdu open https://example.com
bdu snapshot -i
bdu get text
```

The browser starts automatically. Snapshot output begins with `url:` and `title:`, followed by lines such as `e42 link "Learn more" -> https://iana.org/domains/example`. Use `bdu click e42` or `bdu click 'link "Learn more"'` to act on it.

Add the stdio MCP server to Claude Code or Codex CLI:

```sh
claude mcp add bdu -- bdu mcp
codex mcp add bdu -- bdu mcp
```

Generic stdio configuration:

```json
{"mcpServers":{"bdu":{"command":"bdu","args":["mcp"]}}}
```

MCP's primary whole-task tool is `program`: the host agent writes the DSL, and bdu executes it without another model or provider key. Tools are `open`, `snapshot`, `click`, `fill`, `select`, `press`, `scroll`, `get_text`, `get_url`, `title`, `screenshot`, `settle`, `program`, `run`, and `close`. Every tool accepts an optional session name; configure CDP once on the server command, rather than on each tool.

## How it works

- Chrome persists across commands; each CLI invocation reconnects over CDP.
- The accessibility tree supplies roles, names, values, links, and Chrome node IDs such as `e42`.
- Actions bring the session tab forward and settle on page quiescence. No fixed sleeps are needed.
- `expect` checks typed state and waits up to ten seconds for delayed content; a failed guard stops execution with the step, reason, and fresh brief.
- Independent read segments can execute in parallel tabs, which are closed when execution ends.
- The registry replays evidence-checked successes, rechecking guards and proofs on the live page. It fails closed when those checks fail.

## Sessions and browser lifecycle

Use the same `--session NAME` on every command in a task. This works even when each command runs in a fresh shell. Sessions are separate tabs sharing one browser profile and its cookies; they are not isolated accounts. The default session is `default`.

```sh
bdu --session research open https://example.com
bdu --session research snapshot -i
bdu --session research close
bdu browser status
bdu browser stop
```

A missing tab is created on `about:blank`. By default the owned browser runs offscreen when a display exists, or headless when it does not. `bdu browser start --headed` shows it for login; `--headless` forces headless. Showing an existing offscreen browser preserves tabs. Switching between headless and windowed modes restarts it, preserving the profile but closing tabs.

To attach elsewhere, use `bdu --cdp http://127.0.0.1:9222 open https://example.com`. Start that Chrome with `--remote-debugging-port=9222 --user-data-dir=/path/to/separate-profile`. Without an explicit endpoint, bdu uses only its owned browser on loopback, preferring port 19223 and choosing a free port if occupied.

## DSL reference

```sh
bdu program <<'EOF'
navigate https://example.com
expect link "Learn more"
read info = link "Learn more"
return The information link is {info}
EOF
```

One statement per line:

```text
navigate URL
click TARGET
fill TARGET = "text" [submit]
select TARGET = "value"
key Enter
scroll 800
expect url GLOB
expect [!]text "substring"
expect [!]TARGET
read VAR = TARGET
read all VAR = TARGET
read lines VAR = TARGET
read VAR = /regex/
find VAR = text "query"
find VAR = css "selector"
wait text "substring"
wait url GLOB
fetch VAR = "/api/data"
js VAR = "document.title"
screenshot
return answer with {VAR} placeholders
```

Targets are `e42`, `role "name"`, `"name"`, or `role "name" @2` for the second match. Names match exactly first, then by case-insensitive substring. Refs survive across calls while their nodes survive; take a fresh snapshot after navigation. `read lines` includes refs and hrefs; `{VAR}` can also target a previously read element. `fetch` is a same-origin GET with page credentials and refuses redirects. `js` executes with page privileges; use it within the authorized task.

For a replayable program, supply `--goal` (or MCP's `goal`) and explicitly prove requirements:

```sh
bdu program --goal 'https://example.com report the information link' <<'EOF'
require report the information link
navigate https://example.com
read info = link "Learn more"
return The information link is {info} proved r1=info
EOF
bdu registry list
```

Requirements are numbered `r1`, `r2`, etc. Cite non-empty reads or passing guards (`g1`, `g2`, etc.) in `proved`. Goal-bearing programs require this evidence; ordinary `program` calls may omit it. Include the site URL in goals for reliable replay across starting pages. `registry clear [site]` deletes entries; `registry prune [site]` removes legacy entries lacking valid proof.

`bdu screenshot [--out file.jpg]` captures a JPEG. `--json` gives machine-readable output; `--profile` prints timing spans to stderr; `--verbose` adds execution details and full error context. `bdu skills get` prints the agent reference shipped with the binary.

## Autonomous run

```sh
export ANTHROPIC_API_KEY=...
bdu run 'Go to https://example.com and report the information link'
```

`run` asks a provider to write a program, streams statements during generation, and re-enters on guard failure. Visible bot/login walls stop the loop with an actionable error. `--max-calls N` bounds model calls; `--no-registry` bypasses replay and storage.

Anthropic is the default. OpenAI-compatible Chat Completions is selected with `BDU_PROVIDER=openai`, or automatically when only `OPENAI_API_KEY` is configured. `program` and step-by-step tools need no provider key. Replayable `run` successes require a first-try evidence-checked return.

## Configuration

| Variable | Purpose |
| --- | --- |
| `BDU_CDP` | Explicit Chrome DevTools HTTP endpoint; disables auto-start. |
| `BDU_SESSION` | Default session name, overridable by `--session`. |
| `BDU_CHROMIUM` | Browser executable; overrides all discovery. |
| `BDU_MODEL` | Provider model; otherwise uses the provider default. |
| `BDU_PROVIDER` | `anthropic` or `openai`. |
| `BDU_NO_SCREENSHOT` | `1` disables automatic/program screenshot attachments. |
| `ANTHROPIC_API_KEY` / `ANTHROPIC_AUTH_TOKEN` | Anthropic authentication. |
| `ANTHROPIC_BASE_URL` / `ANTHROPIC_MODEL` | Optional endpoint and fallback model. |
| `OPENAI_API_KEY` / `OPENAI_BASE_URL` | OpenAI-compatible authentication and optional endpoint. |

`BDU_CHROMIUM_DEFAULT` is a **build-time** setting used by the Linux Nix package, not a runtime override. Discovery order is explicit executable, compiled default, downloaded Chrome, PATH, then macOS application folders.

Data lives under `~/.local/share/bdu` on Linux (`XDG_DATA_HOME`) or `~/Library/Application Support/bdu` on macOS. Browser state and its diagnostic log use the state directory; session mappings use the runtime directory, with a private temporary-directory fallback. `doctor` prints exact paths and sizes. Normal runs create no recordings or per-run logs: only successful registry entries and explicitly saved screenshots persist, alongside the browser profile/state.

## Layout

```text
cli/              CLI, MCP, browser lifecycle, sessions, Chrome-backed execution
crates/core/      Typed tree, targets, statements, Surface and Tabs traits
crates/cdp/       CDP transport and page primitives
crates/lift/      Accessibility lifter, compaction, regression corpus
crates/settle/    Quiescence and native navigation settling
crates/program/   DSL parser and guarded executor
crates/model/     One system prompt and streaming provider clients
crates/registry/  Local evidence-checked program replay
skills/bdu/       Embedded agent reference
chromium/         Nix derivation and optional Agent protocol patches
```
