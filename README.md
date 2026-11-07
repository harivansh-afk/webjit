# webjit

webjit is a browser for coding agents: the agent looks at a typed view of the page and writes one Python program per task. Successful programs replay against live pages, and observed site data calls compile into typed functions keyed by platform, with host-specific origins and checks.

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
webjit --json look https://example.com  # structured observation/replay status
```

webjit discovers an existing Chrome/Chromium or installs Chrome for Testing on first use. Linux arm64 users should install Chromium with their package manager and, if needed, set `WEBJIT_CHROMIUM` to its executable. Patched Chromium remains available through the Nix package or `webjit browser install --manifest <URL>`.

Optionally warm your local atlas from the sites you use: `webjit backfill plan`, then
`webjit backfill`. History stays local; this opt-in command uses background tabs,
GET-only requests, deadlines and a resumable manifest. It never runs on install or
from the hook. See [backfill options and limits](docs/BACKFILL.md).

## Quick start with Claude Code

```sh
claude mcp add webjit -- webjit mcp
claude
```

Ask: “Go to https://books.toscrape.com/, open A Light in the Attic, and report its full title and price.” The agent can inspect the page, then complete the task in Python:

```python
look(url="https://books.toscrape.com/", task=TASK)
do(task=TASK, program=r'''
click('link "A Light in the Attic"')
done({"title": read('heading'), "price": read_re(r'£\d+\.\d+')})
''')
```

`TASK` is the full prompt unchanged; these are MCP calls. A fresh task can also start with `do` and `navigate(url)`. Ask again with the same task to try live replay.

## How it works

- **Look:** return typed controls, text, data calls, available functions and route hints.
- **Do:** execute the agent's Python through `done(answer)` in a persistent Chrome tab.
- **Guards and readiness:** settle after actions, wait for checked conditions, and stop with a fresh brief when an assumption fails.
- **Grounding:** check answer facts against reads and guards; unverified answers return but are not saved for replay.
- **Replay:** run saved programs against current pages and data. Saved writes require explicit authorized reuse and checked write contracts.
- **JIT and platform atlas:** compile observed read calls locally, share function shapes across positively identified platforms, and check each host and response. webjit never calls a model provider.

## Run in your own Chrome

Chrome must already expose a local DevTools endpoint; an ordinary running browser cannot be attached.
`webjit browser attach http://127.0.0.1:9222`
Sessions use new background tabs sharing that profile's login, cookies and account authority. JS and SDK requests can act with those accounts.
`webjit browser detach` returns to the owned browser. See [attachment setup](docs/REFERENCE.md#attach-your-chrome).

## Optional Claude Code hook

`webjit hook install` prepares URL prompts before the agent's turn; add `--global` for user settings.
Read-only matches can replay in the hook; it never executes saved writes. Explicit write reuse needs `confirm_writes=True` and user authorization. Write contracts cover fills, selections, key actions and control clicks (including form submit buttons), plus program-issued non-GET/HEAD fetches and GraphQL mutations or unproven operations. Arbitrary JavaScript remains unclassified. Resolved HTTP(S) link clicks are navigation; page-initiated telemetry and polling do not turn navigation into a write. Contracts check the control's role/name and form association, then its observed effect. Explicit slot bindings update the corresponding request values and destination path/query values; unrelated page text, focus and autocomplete IDs are not target identity. Older hashed write contracts require a fresh recording.
`webjit hook uninstall` removes it. See the [hook reference](docs/REFERENCE.md#prompt-hook).

## Benchmarks

Real headless Claude Code with the same recorded model, `claude-opus-5-5`, in both arms. These samples used different task counts and runtime revisions; they are not a paired full-suite comparison. [Sources and method](docs/BENCHMARKS.md).

| Cold sample / arm | Pass | Median wall | Turns | Tokens | Cost estimate | Source |
|---|---:|---:|---:|---:|---:|---|
| Smoke, webjit | 30/30 | 8.047 s | 2 | 8,860.5 | $0.026 | [writes-fix](crates/program/WRITES_FIX_V1.md) |
| Smoke subset, agent-browser | 6/6 | 10.601 s | 3 | 20,515 | $0.043 | [loop-v5](bench/results/2026-11-06-loop.md#final-frozen-loop-v5) |
| Selected hard-site cohort, webjit | 24/35 | 50.530 s | 7 | 80,464 | $0.135 | [real-v1](bench/results/2026-11-06-omw-real-v1/report.md) |
| Selected hard-site cohort, agent-browser | 27/35 | 34.930 s | 9 | 89,715 | $0.113 | [real-v1](bench/results/2026-11-06-omw-real-v1/report.md) |

The requested full real-Chrome split (`omw-real-v2`) is unavailable in this checkout, so its medians and pass rate are pending results and judge, not inferred from the selected cohort. First-visit accuracy on unseen hard sites is level-to-behind step tools; comparison with screenshot agents remains unmeasured under this protocol. Matching read-only repeat visits replay with zero model calls inside webjit; the host may still spend turns and tokens. See [measured replay traces](bench/results/2026-11-06-loop.md#example-cold-and-warm-trace).

[Reference](docs/REFERENCE.md) · [Demo plan](docs/DEMO.md)

## License

[MIT](LICENSE)
