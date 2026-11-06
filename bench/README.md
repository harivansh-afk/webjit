# Claude Code browser benchmark

One real headless `claude -p` process per task/arm/phase/repeat. No model SDK,
synthetic agent loop. Smoke uses substring checks; Online-Mind2Web uses a strict
Claude Code evidence judge. Requires `uv`, authenticated `claude`, stock
`chromium`, and this checkout's `target/release/webjit`:

```sh
cargo build --release
npm i -g agent-browser  # uses your npm user prefix
uv run --script bench/measure.py run --dry-run
uv run --script bench/measure.py run --tasks dropdown,checkboxes,books-price --label smoke-verified
uv run --script bench/measure.py report bench/results/2026-11-06-smoke-verified.jsonl
# Full matrix (not run during implementation):
uv run --script bench/measure.py run --repeats 2 --label full
```

`--arms webjit,agent-browser`, `--tasks id,id` (default `all`), `--repeats N`,
`--phase cold|warm|both`, `--label NAME`, `--dry-run`, and `--parallel N` are run
flags. Defaults: both arms, 30 tasks, one repeat, both phases, label `smoke`, one
worker. Parallelism is only across tasks; each task's repeats and cold/warm pair
remain sequential. Parallel runs measure contended latency; use 1 for comparison.

Results append to `bench/results/<UTC-date>-<label>.jsonl`. Repeating the command
on the same date skips every recorded terminal attempt, including failures.
Use a new label to retry failures. Alongside it, a directory stores verbatim
Claude stdout JSON, stderr, the exact guidance supplied to each arm, and a
manifest (task definitions, versions, source commit and release-binary SHA-256).
Each row records the exact argv and artifact paths. State lives in
`.local/bench/<date>-<label>/`; retain it to resume or run `--phase warm`
separately after cold with the same task/arm/repeat selection. A changed plan,
version or binary requires a new label. A lock prevents concurrent writers to
one label. Corrupt/truncated JSONL fails visibly rather than silently losing rows.
Dry runs list every scheduled invocation, marking completed ones `SKIP`, without
starting Claude or a browser or requiring installed tools.

## Metrics and judge

| Column | Meaning |
|---|---|
| Pass | Passed runs / recorded attempts, including execution failures |
| Median wall (s) | Harness clock around Claude startup through process exit; includes browser startup, excludes harness preparation and cleanup |
| Turns | Claude's `num_turns`, including tool interaction turns as defined by the CLI |
| Tokens | Sum of input, output, cache-read input and cache-creation input tokens; cache tokens are not free or newly generated tokens |
| Cost ($) | Claude's `total_cost_usd` estimate, not an invoice or subscription charge |
| Consistency | With >=2 repeats, share of tasks passing in every repeat; missing repeats fail consistency |

Medians include failed runs when the metric is available; absent metrics are
omitted. Rows also retain `duration_ms` (Claude's timing), tool-call count
(assistant `tool_use` blocks, including attempted/denied calls), each token
category, model(s), available/used tools, MCP connection status, permission
denials, final answer, missing substrings, and error. Raw transcripts retain
tool inputs/results. Browser/tool errors recovered by Claude remain in those
transcripts; `error` covers process, JSON parsing and isolation validation.
Cleanup failures are recorded separately in `cleanup_warnings`; they cannot turn
a completed task into an execution error. Each invocation has a 600-second timeout.

The smoke judge reproduces `0b42c15:bench/harness.py`: a completed, error-free run
passes only if **every** `expect` string is a case-insensitive substring of the
final answer. This is a weak smoke check: it cannot prove an action occurred,
validate changing counts, or distinguish a correct result from an answer that
merely repeats the goal. It does not inspect screenshots or grade factual truth.

## Isolation and tool guidance

- Both arms get exactly the same user prompt and inherit the same model/auth
  environment; neither supplies `--model`. The actual model is recorded from
  Claude's JSON, and fallback/multi-model routing is rejected.
- `--bare --setting-sources '' --disable-slash-commands` excludes user/project
  settings, CLAUDE.md discovery, installed skills/plugins, hooks, and auto-memory.
  Each invocation also gets an empty working directory, private HOME and XDG
  config/state/runtime paths, and `--no-session-persistence --no-chrome`.
  Inherited `CLAUDE*`, `WEBJIT_*`, `AGENT_BROWSER_*` and XDG variables are cleared
  before setting owned paths. Authentication must work through the environment;
  bare mode does not read a subscription login/keychain. This host's inherited
  Anthropic authentication environment works with bare mode.
- Webjit uses `--strict-mcp-config` with only this checkout's absolute release
  binary running `mcp`; `--tools ''` removes all built-in tools. Only webjit MCP
  calls are allowed; autonomous `run` is removed and model-provider keys are
  blanked in the server environment. The host Claude remains the sole model.
- Agent-browser uses strict empty MCP config, `--tools Bash`,
  `--allowedTools 'Bash(agent-browser:*)'` and `--permission-mode dontAsk`.
  Other shell commands cannot prompt for approval. WebFetch/WebSearch and all
  MCP servers are unavailable. Available tools are checked from the transcript.
- Guidance is the complete installed `agent-browser skills get core` and the
  release binary's `webjit skills get`, respectively, appended to the system
  prompt. Agent-browser can load its additional official references through
  the allowed CLI. See [agent-browser skills](https://agent-browser.dev/skills)
  and [Claude bare mode](https://code.claude.com/docs/en/headless#start-faster-with-bare-mode).
- Every task/repeat/arm has independent data and every phase has a fresh
  browser profile, session, HOME and XDG state/runtime directory. Warm webjit
  preserves learned data (registry/atlas/recordings) from its own cold run while
  removing Chromium's profile. Cold resets all its pair's data. Agent-browser
  also gets a fresh session/profile each phase, so warm is a symmetric second
  attempt rather than a claimed replay mechanism. Browsers start on demand and
  are stopped after each invocation, including errors. No attachment or port
  19222 is used. Both use stock Chromium, headless.
  Agent-browser's socket directory is the short `.local/ab` path, with a unique
  hashed session name, to stay within Linux's Unix socket path limit.

These are CLI permission/config isolation guarantees, not an OS security sandbox
against malicious websites or an agent deliberately overriding session flags.
Managed Claude policies and inherited provider/model environment still apply.
Network/site changes, bot walls, model nondeterminism, provider caching and host
load affect results. Cold means empty **webjit** storage, not an empty provider
prompt cache. Warm measures what Claude chooses to do with retained storage;
it does not guarantee registry replay or an atlas hit. Without provider keys,
optional webjit model-backed atlas labelling is unavailable. Do not compare
medians across different models, versions or parallelism without accounting for
those differences.

## Headed stock Chrome arms

`--arms webjit-real,agent-browser-real` launches stock `chromium` without headless,
WebDriver, enable-automation, sandbox-disabling or anti-detection flags. Both
arms attach to an explicit harness-owned loopback CDP endpoint on a free port;
port 19222 is rejected. The window is 1440×1000. Only profile, CDP, window size,
Ozone display selection and first-run/default-browser prompt suppression flags
are supplied. Webjit uses `webjit browser attach <endpoint>` and its normal
background tabs; agent-browser uses `agent-browser connect <endpoint>` before
Claude starts. No automatic discovery can select a daily browser.

The harness uses the invoking user's Wayland session when `WAYLAND_DISPLAY`
exists, otherwise X11 when `DISPLAY` exists (including `XAUTHORITY`). With neither,
`Xvfb` must be on PATH: each invocation starts a private server using
`-displayfd`, `-screen 0 1440x1000x24 -nolisten tcp -noreset`. Ozone explicitly
selects X11 so a host wrapper's Wayland default cannot override the private
server. Display choice, browser argv, endpoint and profile are recorded. Browser
startup and attachment are included in wall time; cleanup is excluded. The
browser and private display are stopped and reaped after every invocation,
escalating TERM to KILL after five seconds if needed.

Each real arm keeps its own profile at
`.local/bench/<date>-<label>/profiles/<arm>/` for the entire label, including
across cold tasks and warm attempts. Cookies/consent/cache persist within that
arm; profiles are never copied between arms or from a personal browser. Cold
still resets the task's learned webjit data. Per-arm locks prevent simultaneous
access to one profile. `--parallel 2` permits the two arms to run concurrently,
while each arm's tasks run sequentially. Task order and profile history can
therefore affect results. These are initially clean headed profiles, not a
user's preauthenticated everyday profile. The original headless arms retain
their per-task, per-phase fresh profile behavior.

```sh
uv run --script bench/measure.py run --suite omw-easy \
  --tasks <comma-separated-IDs> --arms webjit-real,agent-browser-real \
  --phase cold --repeats 1 --parallel 2 --label omw-real-v1
uv run --script bench/measure.py report bench/results/2026-11-06-omw-real-v1.jsonl
uv run --script bench/measure.py run \
  --tasks dropdown,checkboxes,books-price,dynamic-loading,form-multi,wiki-table \
  --arms webjit-real,agent-browser-real --phase cold --parallel 2 --label real-smoke-v3
```

Hermetic lifecycle regression (requires the release build):
`uv run --script bench/test_browser_stop.py`. It creates an isolated owned-process
fixture that ignores SIGTERM, verifies SIGKILL and state clearing, and reaps it.

## Recovered tasks

All 30 task IDs, goals and substring lists came from
`git show 0b42c15:bench/tasks.json`. One goal changed: `pypi` now visits the
explicit `httpx/0.28.1/` release page and asks for **that release**, instead of
asking for the latest version while expecting a fixed `0.28.1` / `2024-12-06`.
All `expect` lists are unchanged; no tasks were dropped. The pinned itoa task's
one optional normal dependency (`no-panic`) and Wikipedia's Hello, world contents
headings were checked against their source pages and retained. Other live-site
expectations are smoke checks, not a guarantee that sites will remain unchanged.

Hermetic harness checks: `uv run --script bench/test_measure.py`.

The committed `2026-11-06-smoke-verified` run covers `dropdown`, `checkboxes`
and `books-price`: 12/12 passed, zero harness errors, default model
`claude-opus-5-5`, Claude Code 2.1.319, agent-browser 0.41.2. All returned
webjit program results reported `replayed: false`; these warm measurements
show second visits, not demonstrated registry replay speedups. The initial
socket-path setup failure was corrected before this recorded matrix.

## Online-Mind2Web Easy

`--suite smoke|omw-easy` defaults to `smoke`; its prompts and substring scoring
are unchanged. `omw-easy` uses all **83** official Easy tasks recovered verbatim
from `0b42c15:bench/omw-easy.json`. There are no expected answers. Each arm gets
the task goal verbatim, with the same arm guidance, isolation, phase handling,
model selection and 600-second timeout as smoke. The default label is the suite
name. OMW freezes a hash-checked copy of the current release executable under
its label's state directory so concurrent rebuilds cannot mix binaries within a
sample; guidance, MCP and cleanup all use that copy. No tasks are skipped because of their wording or website.

```sh
# 83 tasks × 2 arms × 2 phases × 1 repeat = 332 planned invocations:
uv run --script bench/measure.py run --suite omw-easy --dry-run
# Three repeats for consistency (996 agent invocations plus judging):
uv run --script bench/measure.py run --suite omw-easy --repeats 3 --label omw-full
# Resume missing/error judgments without running any browser agents:
uv run --script bench/measure.py judge bench/results/2026-11-06-omw-verified-release.jsonl
# Explicitly replace all judgments, including valid verdicts:
uv run --script bench/measure.py judge bench/results/2026-11-06-omw-verified-release.jsonl --force
uv run --script bench/measure.py report bench/results/2026-11-06-omw-verified-release.jsonl
```

OMW runs append agent rows before judging, then automatically judge all saved
rows once agent execution finishes. The row's initial `pass: false` is pending;
`report` resolves its current saved judgment. A crash during judging does not
lose agent runs. `judge` skips valid, unchanged judgments, retries judge errors,
and invalidates judgments when the row, raw transcript, judge implementation/prompt, model or
observation limit changes. `--force` re-judges all rows. Running a changed agent
plan still requires a new run label. Run and judge share the results lock.

The strict text judge is `claude -p --model claude-opus-5-5`, with bare mode,
empty user/project settings sources, no skills, no tools, strict empty MCP,
no Chrome integration, no session persistence, and a temporary private HOME,
working directory and XDG directories. Its actual model, absence of available
or called tools, and absence of MCP connections are checked from the transcript.
Managed Claude policy and inherited provider credentials still apply. Judge
input is sent through stdin; it never enters an agent/browser session.

For **both** arms, the judge receives the task, final answer, execution status,
and every assistant `tool_use` in chronological order from the saved verbose
Claude JSON. Tool inputs are complete; each matching tool result is limited to
12,000 text characters with an explicit truncation flag. MCP text blocks are
flattened before applying the same cap used for shell output; JSON wrappers and
escaped newlines do not consume an extra observation budget. Missing results remain
explicitly empty. Image data is omitted and marked; this is not a visual judge.
The judge must identify every task requirement and cite observed evidence that
it was met: filters applied, pages opened, requested values read. Attempted
commands, plausible answers and success claims alone cannot pass. Missing or
ambiguous evidence fails. The five-field JSON verdict is validated strictly:
`verdict`, `reasoning`, `failure_reason`, `reached_captcha`, `impossible_task`.
Malformed responses and judge execution/isolation errors fail closed, are
reported as missing/errored judgments, and can be retried. Each judgment has a
300-second timeout. A successful judgment cannot override an agent error.

Beside each `<run>.json` transcript are `<run>.judge.json` (validated verdict,
source hash, status, model, argv, judge metrics), `.judge.input.json` (exact
bounded evidence), `.judge.stdout.json` and `.judge.stderr`. Verdict writes are
atomic. Judge cost/usage/wall are stored separately from agent metrics.

OMW reports include **every recorded attempt** in pass denominators; CAPTCHA,
bot walls, unavailable sites, impossible tasks and agent/judge failures are
never excluded. CAPTCHA/blocked and impossible flags are also counted separately
by arm/phase; unknown flags on missing/error judgments remain unknown, with their
count shown. Medians include failures and omit absent measurements, as for smoke.
Consistency is the share of selected tasks passing **every** planned repeat;
missing repeats fail consistency, and one-repeat runs show `—`.

The recovered historical [judge](reference/0b42c15/judge.py),
[protocol](reference/0b42c15/README.md) and
[competitor evidence](reference/0b42c15/competitors-omw.md) are reference material,
not the active implementation. Their shared-browser/exclusion rules do not apply.
This harness is a conservative text-only WebJudge-style adaptation, not the
official screenshot-based WebJudge protocol or a calibrated leaderboard score.
The [four-task development sample](results/2026-11-06-omw-verified-release/validation.md)
does not establish frontier performance;
that requires the full public split, repeats, and an explicitly comparable protocol.
