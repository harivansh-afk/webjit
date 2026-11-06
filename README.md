# webjit

A browser for coding agents that gets faster every visit.

The agent sends one Python program per task instead of one command per step; every action waits for the page to settle and every assumption is checked. A task that worked once replays with no model calls, and a site visited once gets a compiled API the next visit calls directly.

![Time, token use, and accepted-answer accuracy for webjit and other browser agents](docs/benchmark.png)

Second visit = live calls to a previously compiled site API; 30 Online-Mind2Web Easy tasks, with the same model, judge and browser for Browser Use and Stagehand; agent-browser used a separate 30-task smoke set; accuracy is conditional on accepted answers. Measured Nov 3–5, 2026. [Method](docs/benchmark.html).

## Install and connect

```sh
cargo install --git https://github.com/harivansh-afk/webjit webjit
webjit doctor
claude mcp add webjit -- webjit mcp
codex mcp add webjit -- webjit mcp
webjit look https://example.com
```

```sh
nix run github:harivansh-afk/webjit -- doctor
```

## How it compares

In step mode, agent-browser makes one shell call per step and the agent re-reads the page each time. Browser Use and Stagehand send screenshots or large page dumps to a model at each step. webjit takes one brief, returns one program, and compiles on success.

## How it works

- **Brief:** show the agent the page’s controls, text and links in a compact view.
- **Program:** let the agent write the whole task in Python, including its final answer.
- **Settle and guard:** wait after actions, then check that the page matches the program’s assumptions.
- **Compile and replay:** save successful programs with checked evidence; matching tasks replay without model calls.
- **Site API on the second visit:** compile the site’s recorded data calls into typed functions, call them with the session’s cookies, and check fresh rows before answering.

## Agent loop

MCP exposes `look`, `do`, and optional image `screenshot`. Use
`look(url, task)` for a compact brief, then `do(program, task)` for the whole
Python task ending with `done(answer)`. Or make a single `do` call starting with
`navigate(url)`. Pass the user's request as `task`; matching successes replay
live automatically. Reads and guards ground the answer without declarations.
Sessions persist; never close them. Briefs include observed data calls and any
compiled `site` functions.

CLI: `webjit look [URL] [--task T]` and `webjit do [FILE|-] --task T`.

## Reference

See the [reference](docs/REFERENCE.md) for Python host functions, CLI commands, MCP tools, configuration and layout. `webjit skills get` prints the agent-facing reference.
