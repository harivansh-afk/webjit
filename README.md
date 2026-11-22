# webjit

A browser runtime for coding agents. The agent looks at a page once, finishes the task in one Python program, and webjit saves it as a named function. The next visit calls the function instead of browsing again. webjit never calls a model itself.

## Benchmarks

Real headless Claude Code against [agent-browser](https://github.com/vercel-labs/agent-browser), both arms 6/6 on the same tasks ([loop-v4](bench/results/2026-11-06-loop.md#frozen-loop-v4)):

| Repeat visit | webjit | agent-browser | |
|---|---:|---:|---:|
| Tokens | 4,602 | 20,550 | **4.5× fewer** |
| Cost | $0.012 | $0.041 | **3.4× cheaper** |
| Wall time | 6.5 s | 10.0 s | **35% faster** |
| Model turns | 2 | 3 | |

A saved function replays with no model at all: Discourse's five newest topics take **0.34 s** over HTTP with no page load (cold run: 2.66 s, 5/5 exact) ([night report](bench/results/2026-11-07-night/REPORT.md)). On the harder 10-site Sonnet matrix webjit still uses **half the tokens** of agent-browser. All runs and their caveats are in [docs/BENCHMARKS.md](docs/BENCHMARKS.md).

## Install

```sh
curl -fsSL https://raw.githubusercontent.com/harivansh-afk/webjit/main/install.sh | sh
```

This works on macOS arm64 and Linux x86_64/arm64, and verifies SHA256. You can also use `cargo install --locked --git https://github.com/harivansh-afk/webjit webjit` or `nix run github:harivansh-afk/webjit`.

```sh
webjit doctor
claude mcp add webjit -- webjit mcp   # or: codex mcp add webjit -- webjit mcp
```

webjit uses your installed Chrome/Chromium. If it finds none, it installs Chrome for Testing. On Linux arm64, set `WEBJIT_CHROMIUM` to point at your distro's Chromium.

## How it works

The MCP tools are `look`, `do`, `functions`, `run` and `screenshot`:

```python
look(url="https://books.toscrape.com/", task=TASK)
do(task=TASK, program=r'''
click(find('article h3 a', by='css')[0])
done({"title": read('heading'), "price": read(find('p.price_color', by='css')[0])}, save="book_details")
''')
# next visit: run(name="book_details")
```

Actions settle before the next step runs, guards fail closed, and every answer carries live evidence. A saved write runs only when the task asks for it, and it is never resent after a failure. To reuse your own logins, run `webjit browser attach http://127.0.0.1:9222` against a Chrome that has DevTools enabled.

[Reference](docs/REFERENCE.md) · [Backfill](docs/BACKFILL.md) · [MIT](LICENSE)
