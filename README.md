# webjit

webjit is a browser runtime for coding agents. Look at a page, finish the task in Python, and save it with an explicit name. The next visit shows one functions hint; the agent chooses a live call by name. webjit never calls a model provider.

## Install and connect

macOS arm64 and Linux x86_64/arm64 (prebuilt binaries, SHA256 verified):

```sh
curl -fsSL https://raw.githubusercontent.com/harivansh-afk/webjit/main/install.sh | sh
```

Installs `webjit` and `wj` to `~/.local/bin`; add it to your `PATH`. Set `WEBJIT_VERSION=0.1.0` to pin a release or `WEBJIT_INSTALL_DIR` to choose a directory (pass these to `sh` when piping).

Or build from source with Rust:

```sh
cargo install --locked --git https://github.com/harivansh-afk/webjit webjit
```

Or use Nix:

```sh
nix profile add github:harivansh-afk/webjit
# Without installing:
nix run github:harivansh-afk/webjit -- doctor
```

Connect your agent:

```sh
webjit doctor
claude mcp add webjit -- webjit mcp
codex mcp add webjit -- webjit mcp
webjit look https://example.com
webjit --json look https://example.com  # structured observation status
```

webjit discovers an existing Chrome/Chromium or installs Chrome for Testing on first use. Linux arm64 users should install Chromium with their package manager and, if needed, set `WEBJIT_CHROMIUM` to its executable. Patched Chromium remains available through the Nix package or `webjit browser install --manifest <URL>`.

Optionally warm your local atlas from the sites you use: `webjit backfill plan`, then
`webjit backfill`. History stays local; this opt-in command uses background tabs,
GET-only requests, deadlines and a resumable manifest. It never runs on install or
automatically. See [backfill options and limits](docs/BACKFILL.md).

## Quick start with Claude Code

```sh
claude mcp add webjit -- webjit mcp
claude
```

Ask: “Go to https://books.toscrape.com/, open the first book, and report its full title and price.” The agent can inspect the page, then complete the task in Python:

```python
look(url="https://books.toscrape.com/", task=TASK)
do(task=TASK, program=r'''
click(find('article h3 a', by='css')[0])
done({"title": read('heading'), "price": read(find('p.price_color', by='css')[0])}, save="book_details")
''')
```

`TASK` is the full prompt unchanged; these are MCP calls. On a later visit,
`look` shows a `book_details` signature in its `functions:` hint. Use `run(name="book_details")`
to get a fresh grounded result. `functions(site="books.toscrape.com", query="book")`
returns signatures, docs, sample rows and call statistics. Programs can also call
`site.book_details(...)` and search with `functions("book")`.

The MCP surface is exactly **look, do, functions, run, screenshot**. CLI mirrors it:

```sh
webjit look https://books.toscrape.com/ --task "$TASK"
webjit do task.py --task "$TASK"
webjit functions --site books.toscrape.com --query book
webjit run book_details --params '{}'
webjit screenshot
```

Actions settle, guards fail closed, and answers carry live evidence. Unsaved
successes remain candidates below named functions. Endpoint recordings only
become hints when their data contributed to an answer. Functions enforce their
contracts; session HTTP falls back to page fetch, and programs replay live.
A saved write requires a task requesting it and is never resent on failure.

## Run in your own Chrome

Chrome must already expose a local DevTools endpoint; an ordinary running browser cannot be attached.
`webjit browser attach http://127.0.0.1:9222`
Sessions use new background tabs sharing that profile's login, cookies and account authority. JS and SDK requests can act with those accounts.
`webjit browser detach` returns to the owned browser. See [attachment setup](docs/REFERENCE.md#attach-your-chrome).

## Benchmarks

The latest named-function gate (Sonnet) remains red: cold **7/8**, warm **6/8**,
two warm function calls, and pooled median warm tokens **34.7% higher**. PyPI
challenged the release page. See [the full wiring results](docs/WIRING.md).

Real headless Claude Code with the same recorded model, `claude-opus-5-5`, in both arms. These samples used different task counts and runtime revisions; they are not a paired full-suite comparison. [Sources and method](docs/BENCHMARKS.md).

| Cold sample / arm | Pass | Median wall | Turns | Tokens | Cost estimate | Source |
|---|---:|---:|---:|---:|---:|---|
| Smoke, webjit | 30/30 | 8.047 s | 2 | 8,860.5 | $0.026 | [writes-fix](crates/program/WRITES_FIX_V1.md) |
| Smoke subset, agent-browser | 6/6 | 10.601 s | 3 | 20,515 | $0.043 | [loop-v5](bench/results/2026-11-06-loop.md#final-frozen-loop-v5) |
| Selected hard-site cohort, webjit | 24/35 | 50.530 s | 7 | 80,464 | $0.135 | [real-v1](bench/results/2026-11-06-omw-real-v1/report.md) |
| Selected hard-site cohort, agent-browser | 27/35 | 34.930 s | 9 | 89,715 | $0.113 | [real-v1](bench/results/2026-11-06-omw-real-v1/report.md) |

The requested full real-Chrome split (`omw-real-v2`) is unavailable in this checkout, so its medians and pass rate are pending results and judge, not inferred from the selected cohort. First-visit accuracy on unseen hard sites is level-to-behind step tools; comparison with screenshot agents remains unmeasured under this protocol. Repeat visits support explicit named calls and guarded automatic read replay through look with the same task. Historical measurements in the linked reports describe their recorded runtime revisions.

[Reference](docs/REFERENCE.md)

## License

[MIT](LICENSE)
