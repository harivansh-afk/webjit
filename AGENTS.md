# webjit: rules for coding agents

webjit is a browser runtime for coding agents. The host agent (Claude Code, Codex, any MCP client) is the only model. It looks at a page, writes one Python program for the task, and webjit executes it in Chrome with settle after every action and guards that fail closed. Successful programs replay with no model; recorded data calls compile into typed per-site functions. webjit itself never calls a model provider.

## Build and test

- `cargo build --release` then `cargo test --workspace --release`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo fmt --all`.
- Tests must be hermetic: no network, no provider keys, no live model. Live browser tests are `#[ignore]` and take `WEBJIT_CDP`.
- Browser on this host: stock `chromium` on PATH. Never touch port 19222; it is Hari's daily browser.
- Isolate every live run so parallel jobs never share a browser or profile:
  `export XDG_DATA_HOME=$PWD/.local/data XDG_STATE_HOME=$PWD/.local/state XDG_RUNTIME_DIR=$PWD/.local/run` (create them; `.local/` is gitignored). The owned browser then picks a free port. Stop it with `webjit browser stop` when done.

## Conventions

- Rust 2021, small direct code, no new abstraction layers without a second caller. Delete rather than flag off.
- Errors reaching users name the cause and the next step.
- Commit on your branch with clear messages; do not push, merge, or open PRs. Do not edit files outside your job's scope; say so in your report if the job needs it.
- Report: what changed in behaviour, how you verified it (exact commands and results), and anything left undone. No chronology.
