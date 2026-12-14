# webjit

webjit lets a coding agent turn a browser task into a reusable function.
For example, ask your agent to check a book’s price and save the task as
`book_price`. Next time, `webjit run book_price` gets the current price
without calling a model.

## How it works

1. The agent calls `look` to see the page and writes a Python program.
2. The agent sends the program to webjit with `do`. webjit controls Chrome and waits for the page to settle after each action.
3. webjit checks the answer against live data. If the agent named the function, webjit saves the program locally.

If a check fails during replay, webjit stops and shows the agent the current page.

## Get started

From the repo root, install with Rust and connect Claude Code:

```sh
cargo install --locked --path cli
webjit doctor
claude mcp add webjit -- webjit mcp
```

For Codex, use `codex mcp add webjit -- webjit mcp` instead.
webjit looks for Chrome or Chromium. On Linux arm64, set `WEBJIT_CHROMIUM`
to the path of your Chromium executable.

[Tool reference](docs/REFERENCE.md) · [Saved functions](docs/FUNCTIONS.md) · [Benchmarks](docs/BENCHMARKS.md) · [MIT](LICENSE)
