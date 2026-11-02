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
bdu program < steps.txt                          # execute a program with no model
bdu --profile snapshot                           # span tree of where the milliseconds went
bdu --json ...                                   # machine output for agents
```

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
