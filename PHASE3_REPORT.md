# Phase 3 release report

Completed on `slim`; no push. Phase 4 is untouched.

Commits: `b3fadb4` merges the upstream rename and adds `wj`; `df37247` restores
JIT; `f134dfa` makes Python the sole language. The final validation commit fixes
issues exposed by live tests and records this report.

## Product changes

Restored `jit/`, the CDP recorder, session recording/ingest, the typed SDK runtime,
`webjit_core::sdk_brief`, Decisions client/routing, warm-first, `explore`, and the
Python `requests` host function. `fetch` and `js` remain available. Trajectories,
the separate loop guard, APC, prompt variants, benchmark directories, evidence
archives, and Chromium research scripts/results remain removed. The visible
bot/login-wall stop remains in the default run loop.

The binary embeds the compiler source and lockfile, excluding tests, then extracts
it under `<data>/jit/<content hash>`. Extraction is locked; execution uses
`uv run --project <extracted directory> jit ...`, with no runtime source-checkout
path. `doctor` reports uv, actual Python version, Decisions availability, atlas
path/size, browser status, and data/state/runtime paths.

Warm-first is enabled by default. Missing uv/key or failed ingest emits one stderr
line without failing the user's task. Successful ingest deletes raw recordings.
Runs retain the newest 20; atlas raw retries, compile history, examples, label
cache, and endpoint count are bounded. Recording is capped at 2,048 requests and
32 MiB of response bodies per connection. The atlas keeps typed metadata rather
than accumulating successful raw recordings.

Python now calls typed primitives directly: the text parser, statement program
executor, and DSL prompts are gone. Shared action/settling, guard waits, target
resolution, navigation policy, dialog dismissal, screenshots, and evidence checks
remain. Target-string parsing lives in `target.rs`; Python controls flow and values.
`parallel_read(urls, target)` preserves bounded independent reads. `done(answer)`
ends the task; Python `return` exits a function whose result can be passed to `done`.

The registry stores Python with escaped literal slots and checks fresh proofs on
replay. Input slots come from fill/select/find/site-call arguments, not requirement
labels or fixed answer text. Legacy contracts are ineligible. Resolved ref literals
in target arguments become role/name targets for a fresh document. Live validation
also fixed whitespace around registry slots and preserved structured `read_lines`
values, including hrefs, in evidence.

## Verification

All commands ran in this worktree:

| Command | Outcome |
| --- | --- |
| `cargo build --release` | Passed; both `webjit` and `wj`. |
| `cargo test` | 134 passed, 0 failed, 10 ignored entries. |
| `cargo clippy --all-targets -- -D warnings` | Passed. |
| `cargo fmt --check` | Passed. |
| `uv run --project jit pytest jit/tests -q` | 77 passed, 1 subtest passed. |
| `nix eval .#packages.aarch64-linux.webjit.drvPath` | Passed; Chromium was not built. |
| `nix eval .#packages.aarch64-darwin.webjit.drvPath` | Passed; no Linux Chromium dependency. |

Cargo emits its manifest notice that both binary targets share `main.rs`, as requested.
The default test total includes both binary targets. Live tests were explicitly
run against a disposable headless browser with JIT disabled and provider keys
removed; the screenshot test supplies local mock providers.

All five required live commands passed:

```sh
cargo test -p webjit --test mcp mcp_stdio_smoke -- --ignored --nocapture
cargo test -p webjit --test screenshots viewport_jpeg_and_program_reentry -- --ignored --nocapture
cargo test -p webjit --test actionability actionability_and_effects -- --ignored --nocapture
cargo test -p webjit --test speed click_below_fold_uses_document_coordinates_for_hit_test -- --ignored --nocapture
cargo test -p webjit --bin webjit navigation_policy_and_error_landings -- --ignored --nocapture
```

Two additional live commands passed:

```sh
cargo test -p webjit --test python_reads live_python_control_reads -- --ignored --nocapture
cargo test -p webjit --bin webjit embedded_compiler_runs_without_checkout -- --ignored --nocapture
```

The compiler test extracts into a temporary data directory and runs ingest from
outside the checkout. The compatibility fixture also passes Monty compilation.

## Fresh-user and MCP acceptance

With a temporary HOME, every XDG variable unset, browser/CDP/session overrides
unset, and no owned browser for that HOME, these release-binary commands passed:

```sh
webjit doctor
webjit open https://example.com
webjit snapshot -i
webjit click 'link Learn more'
webjit get text
webjit program --goal 'Log in at https://the-internet.herokuapp.com/login and report the secure heading'
webjit close
webjit browser stop
webjit browser start
webjit mcp
webjit browser stop
```

The Python input was three lines:

```python
require('login confirmed'); navigate('https://the-internet.herokuapp.com/login'); fill('textbox Username', 'tomsmith'); fill('textbox Password', 'SuperSecretPassword!', submit=True)
expect_text('You logged into a secure area!'); text = read('heading Secure Area')
done(text, proved={'r1':'read1'})
```

CLI and MCP both returned `answer="Secure Area"`, `success=true`,
`url="https://the-internet.herokuapp.com/secure"`, and `model_calls=0`.
The first call had `replayed=false`; the second had `replayed=true`. MCP used its
own goal/session, so both its initial execution and replay were exercised.

The stdio smoke sent initialize, initialized notification, tools/list, program,
and close. All tool parameters have schema descriptions. Snapshot text begins
with URL/title and is present as text content. All disposable browsers were stopped.

| MCP tool | First description sentence |
| --- | --- |
| `open` | Open a URL in the session tab and wait for the page to settle. |
| `snapshot` | Read the page URL, title, and typed accessibility tree with stable eNN node refs. |
| `click` | Click a ref (e42) or role and name. |
| `fill` | Fill a target; submit presses Enter after typing. |
| `select` | Select an option by value or label. |
| `press` | Press Enter, Tab, or Control+a. |
| `scroll` | Scroll the page by pixels. |
| `get_text` | Read structured text from the page or a target subtree. |
| `get_url` | Read the page URL. |
| `title` | Read the current page title. |
| `screenshot` | Capture the viewport as a JPEG image (at most 1280 pixels wide). |
| `settle` | Wait until the page is quiet. |
| `program` | Execute a whole-task Python program written by you, the host agent, without another model or provider key. |
| `run` | Run a goal autonomously using a configured provider key. |
| `close` | Close the session tab. |

## Environment inventory

Audited with `rg -n 'WEBJIT_[A-Z_]+' -o --glob '!target' | sort -u`.
Only these eight names survive; provider authentication/endpoint variables retain
their standard Anthropic/OpenAI names.

| Variable | Why it remains |
| --- | --- |
| `WEBJIT_CDP` | Explicit browser endpoint, disabling owned-browser auto-start. |
| `WEBJIT_SESSION` | Persistent tab selection across fresh shells and worker calls. |
| `WEBJIT_CHROMIUM` | Explicit browser executable override. |
| `WEBJIT_CHROMIUM_DEFAULT` | Compile-time Linux Nix browser path; not a runtime override. |
| `WEBJIT_MODEL` | One configurable generation/phrasing model. |
| `WEBJIT_PROVIDER` | Anthropic or OpenAI-compatible generation/phrasing transport. |
| `WEBJIT_NO_SCREENSHOT` | Opt out of automatic/program screenshot attachments. |
| `WEBJIT_JIT` | `0` disables recording, compilation and warm-first together. |

The old-name tracked-source audit has no matches.

## Limits and decisions for review

- Paid warm-first smoke was skipped: both requested API-key variables were absent. An Anthropic auth token was present, but `OPENAI_API_KEY` was absent, so Decisions labelling/grading could not be exercised. No live warm-hit claim is made.
- macOS runtime behavior is untested; the Darwin derivation evaluates. No Chromium build/download-channel work was started.
- Post-run ingest is awaited for up to 90 seconds, nonfatally, so the next visit can see the new atlas and failures can be reported. This adds optional cold-task latency.
- Parallel Python reads are explicit through `parallel_read`, replacing the old implicit statement-segment scheduler.
- Registry proof validation is deterministic provenance checking; live warm rows additionally go through Decisions. It does not make a paid verifier call for every ordinary program.
