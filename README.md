# browser-dom-use

A browser for agents that pays the model once per task, not once per step.

`bdu` attaches to a running Chrome over the DevTools Protocol, reads the page as typed state
(role, name, value, href per element, with refs that are Chrome's own node ids), and runs the
model's whole program against that state: every action settles on quiescence, every guard is
checked against typed state, independent page reads run in parallel tabs, and the model is
re-entered only when a guard fails.

```
goal ─► brief (1.5k tokens) ─► one model call ─► program ─► executor ─► answer
                                                             ├ act + settle
                                                             ├ expect / read
                                                             └ deopt → one more call
```

## What makes it fast

- **One model call per task.** The model reads a 1.5k-token brief with a `structure:` line
  (landmarks, tables, lists, forms) and writes the whole program. The runtime executes it.
- **Statements run while the model is still writing.** Tool input is streamed line by line;
  navigations and settles overlap generation.
- **Guards instead of waits.** `expect` checks typed state after quiescence and waits up to
  ten seconds for content that arrives on a timer. A failed guard re-enters the model with the
  failed step, the reason, the values read so far and a fresh brief.
- **Independent page reads run in parallel tabs.**
- **Zero calls on repeats.** A program that succeeded first time is compiled into the
  registry with the goal's arguments as slots. The same goal, or the same goal with new
  arguments, replays with no model call. `bdu registry list|clear`.
- **Cookie banners and modal dialogs** with a plain dismissal button are closed once and the
  statement retried, with no model call.

## Use

Chrome must be running with `--remote-debugging-port=19222` (or set `BDU_CDP`). Every command
is a one-shot process: refs are Chrome's node ids, so there is no daemon to keep alive.

```sh
bdu open https://the-internet.herokuapp.com/login
bdu snapshot -i                                  # typed state with refs, 1.5k-token budget
bdu fill 'textbox "Username"' tomsmith           # target is one argument: role "name", or e42
bdu fill --submit 'textbox "Password"' secret    # Enter after typing; settles on quiescence
bdu click link "Logout"                          # click takes the target as words
bdu get text 'heading ""'                        # subtree as role "name" = value -> href lines
bdu run "log in as tomsmith and report the flash message"   # one model call writes a program
bdu program < steps.txt                          # execute a DSL program with no model
bdu program --lang py < program.py               # Python subset on Monty, no model
BDU_LANG=py bdu run "<goal>"                      # opt in to model-written Python
BDU_PROMPT=explore bdu run "<goal>"               # short exploring programs instead of whole-program (default: whole)
bdu --profile snapshot                           # span tree of where the milliseconds went
bdu snapshot --source apc                        # experimental Page.getAnnotatedPageContent lifter
BDU_LIFT=apc bdu run "<goal>"                     # same lifter for every observation; default ax
bdu --json ...                                   # machine output for agents
```

Python programs can loop, branch and format structured reads without a second model
call. The DSL stays the default. See [Python programs](docs/PYTHON.md) for host functions,
limits, incremental execution and the paired comparison.

## Layout

```
cli/             bdu: commands, Chrome-backed Surface, session file, profiler, run loop
crates/core      Tree, Node, Target, Stmt, Program, the Surface and Tabs traits, resolver
crates/cdp       DevTools transport: one WebSocket, flat sessions, events
crates/lift      page -> Tree (accessibility tree merged with link URLs and states), compaction
crates/settle    quiescence: in-page mutation/fetch instrumentation plus network trace
crates/program   terse program language parser and executor, parallel read segments
crates/model     Anthropic client with the single run_program tool
```

## MCP

`bdu mcp` serves typed browser tools over stdio until stdin closes. It uses the same
one-shot sessions and JSON results as the CLI. Chrome must already be running on
port 19222; set `BDU_CDP` to override it. Pass a `session` to keep tasks in separate tabs.

Claude Code:

```sh
claude mcp add bdu -- bdu mcp
```

Codex (`~/.codex/config.toml`):

```toml
[mcp_servers.bdu]
command = "bdu"
args = ["mcp"]
```

Tools: `run`, `program`, `open`, `snapshot`, `click`, `fill`, `select`, `key`,
`scroll`, `get_text`, `get_url`, `settle`, `close`. `run` uses the configured model;
`program` executes program text without one. `bdu skills get` prints the embedded
agent reference (also summarized in the MCP initialization instructions).

## Models

Anthropic is the default: set `ANTHROPIC_API_KEY` or `ANTHROPIC_AUTH_TOKEN`, with optional
`ANTHROPIC_BASE_URL` (default `https://api.anthropic.com`). For OpenAI-compatible Chat
Completions, set `BDU_PROVIDER=openai` and `OPENAI_API_KEY`; `OPENAI_BASE_URL` defaults to
`https://api.openai.com/v1`. OpenAI is also selected automatically when its key is set
and no `ANTHROPIC_*` variables are present. `BDU_PROVIDER=anthropic` forces Anthropic.

Set `BDU_MODEL` for either provider (`ANTHROPIC_MODEL` remains a fallback). Defaults are
`claude-opus-5-5` for Anthropic and `gpt-5-mini` for OpenAI. `BDU_MODEL_FAST` overrides the
fast model and otherwise follows the selected model. For example:

```sh
BDU_PROVIDER=openai BDU_MODEL=gpt-5-mini bdu --json run "Go to https://example.com and report the page heading"
```

## Screenshots

`bdu screenshot [--out file.jpg]` saves a viewport JPEG (quality 60, at most 1280 px wide) and prints its path. `--json` reports `{path, width, height, bytes}`. MCP exposes `screenshot` as an image tool.

Use DSL `screenshot` or Python `screenshot()` only when the brief cannot describe what matters (images, charts, icon-only controls, canvas). Capture happens immediately; images accompany the brief on the next model turn, including when a program ends without return. Two consecutive lookup/guard failures at the same step and target also attach a screenshot. `BDU_NO_SCREENSHOT=1` disables attachments; `BDU_SCREENSHOT_ALWAYS=1` attaches on every re-entry. JSON run results include `screenshots` and `screenshot_bytes`.

### Settle policy

By default bdu waits for document completion, no pending requests (except beacon,
ping, WebSocket, EventSource and media), and 200 ms without global DOM/network
activity, with a 5 s in-page cap. Requests are never excluded by host. New-document
navigation waits for commit + DOMContentLoaded and
one 300 ms content-stable window, with a hard 2 s cap. It does not wait for load
or drain images before handing off to the brief/actionability path. Pending Fetch/XHR
data requests share this same 2 s budget, so a stable loading shell is not quiet.
A capped handoff returns `quiet=false`; it does not assert navigation completed.
The next lift and URL/element guards inspect the current document. Geometry stability
uses quad reads, independent of animation-frame delivery.

`BDU_SETTLE_FAST=1` is **experimental**: it scopes mutation quiet to main content,
ignores head/ads/live tickers, and returns after 300 ms content stability even with
network activity, with a 1.5 s in-page cap. It can expose unfinished async results
(e.g. a Loading container) and reduce task accuracy on stock Chrome.
`BDU_SETTLE_MAX_MS` overrides the in-page cap in either mode.
`BDU_SETTLE_STRICT=1` overrides FAST, uses global/network quiet and additionally
requires frame delivery (or a hidden document). Strict navigation retains the
load-event barrier, with `BDU_NAVIGATE_MAX_MS` (30 s default), then global quiet.
Outside strict mode that variable can shorten, but cannot extend, the 2 s barrier.
