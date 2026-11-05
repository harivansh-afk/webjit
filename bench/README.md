# Browser head-to-head harness

Run from this worktree with Python 3.12+ and `uv`. The harness has inline script
metadata and only one third-party dependency, `anthropic`. It uses the installed
`agent-browser` 0.38.1. Chrome must already expose CDP on `127.0.0.1:19222`.
Set `ANTHROPIC_MODEL` to your Opus 5.5 model identifier and set either
`ANTHROPIC_API_KEY` or `ANTHROPIC_AUTH_TOKEN`, plus `ANTHROPIC_BASE_URL` if needed.
Credentials are inherited, never loaded into results. Do not commit environment files.

```sh
cargo build --release  # once; use cargo +nightly if the pinned toolchain fails
uv run --script bench/harness.py --arms webjit,ab-step,ab-batch --repeats 1 --tasks all --dry-run
uv run --script bench/harness.py --arms webjit,ab-step,ab-batch --repeats 1 --tasks dropdown,books-price
uv run --script bench/report.py
uv run ruff check bench
```

Development is limited to **two tasks, one repeat per arm**. Do not run the full
matrix during development. The following is the eventual full run command, not a
validation step (270 paid runs):

```sh
uv run --script bench/harness.py --arms webjit,ab-step,ab-batch --repeats 3 --tasks all
```

`--tasks` accepts `all` or comma-separated IDs. `--arms` accepts any subset of
`webjit,ab-step,ab-batch,browser-use,stagehand`. The default repeat count is 3. `--dry-run` prints every
planned triple, including those marked `skip`, without browser or model calls.
Results default to `bench/results/<UTC-date>.jsonl`; use `--results PATH` to choose
another file, and `uv run --script bench/report.py PATH [PATH ...]` to report it.
Several files merge into one table when they share the model and task definitions.
`--webjit PATH` can select another already-built release binary.

The three arms run serially in task/repeat/arm order:

- **webjit**: `WEBJIT_SESSION=bench WEBJIT_CDP=http://127.0.0.1:19222 webjit --json run "<goal>"`.
  Parses success, answer, calls, wall, tokens, env/model time and preserves the
  original JSON under `webjit`. `WEBJIT_MODEL_FAST` is forced to `ANTHROPIC_MODEL` so
  formatting also uses the same model. webjit is explicitly capped at 12 model calls.
  Its dedicated bench tab is closed at the end; it may bring that tab forward.
- **ab-step**: harness-written Anthropic loop with `shell(command)` and
  `done(answer)`. Exactly one command per turn, at most 25 commands and 26
  model calls (the last can only finish after exhausting the command budget).
- **ab-batch**: the same command vocabulary, but `script(lines)` supplies the
  entire script in the first model call. Each line is a shell-quoted
  `agent-browser` invocation. The harness parses lines with `shlex`, validates
  them, and runs sequential subprocesses with combined stdout, stopping on the
  first nonzero exit. No host shell, variables, pipelines or JS execute. The
  second call must use `done`; after a script error only, it may instead retry
  the script once and use the third call to finish. There are at most 25 commands
  across both scripts. Batch commands cannot adapt to intermediate stdout;
  CSS selectors work without refs from a previous observation.

Two open-source agents run as separate processes under `bench/arms/`, one process
per task. Browser Use attaches to the user's Chrome; Stagehand launches headless
Chromium and is not a valid real-site headline arm:

- **browser-use**: `bench/arms/browseruse_arm.py` (uv inline metadata, pinned
  `browser-use==0.13.14`). `Agent(task, llm=ChatAnthropic(model, base_url,
  auth_token or api_key, max_retries=0), browser=Browser(cdp_url=WEBJIT_CDP, keep_alive=True))`,
  `use_judge=False` (the judge is an extra grading call), `run(max_steps=25)` under a
  180 s `asyncio.wait_for`. The bench gateway rejects forced `tool_choice`, so the
  arm subclasses `ChatAnthropic` to take browser-use's existing `tool_choice: auto`
  path. `model_calls` counts every `ainvoke` attempt; `steps` is `number_of_steps()`.
- **stagehand**: `bench/arms/stagehand_arm.ts` (`@browserbasehq/stagehand` 3.7.3 via
  `bench/arms/package.json`; run `bun install` there once; the harness runs the script
  with `node`, since Stagehand's CDP setup hangs under bun). `new Stagehand({env:
  "LOCAL", localBrowserLaunchOptions: {headless, executablePath}, model: {modelName:
  "anthropic/<model>", apiKey, baseURL}})`, then `agent({model}).execute({instruction,
  maxSteps: 25})` under a 180 s race. Model calls and tokens are counted on the wire
  by wrapping `fetch`, including cache creation that Stagehand's summary omits.
  Stagehand 4.x is a client for the hosted Stagehand API and cannot run locally.

The harness passes `{goal, model, max_steps: 25, timeout_s: 180, chromium,
chromium_args, out}` as JSON, kills the process group after 240 s, and copies the
arm's own result object under `browser_use` / `stagehand`. `BENCH_CHROMIUM`
overrides the Chromium binary (default: `chromium` on PATH), `BENCH_NODE` the node
binary. Both arms get `--ozone-platform=headless --password-store=basic`.

Both agent-browser arms attach to the same Chrome as webjit with
`--cdp http://127.0.0.1:19222 --pin-tab --namespace eval-omw --session <task-id>`.
Each run creates a temporary working directory containing an empty
`agent-browser.config.json`, passes it explicitly with `--config`, and removes
inherited `AGENT_BROWSER_*` overrides. The session is bootstrapped with
`open about:blank` (first contact creates its own pinned tab) or, when a session
left over from an earlier run points at a closed tab, with `tab new about:blank`.
`tab close` (agent-browser) or `webjit close` runs in `finally`, including on
interruption; cleanup errors are recorded and the attached Chrome's page-target
count is stored before and after each run as `pages_before`/`pages_after`.
Session cleanup is outside the measured time.

Commands are `open`, `snapshot -i`, `click`, `fill`, `press`, `get text`, `get url`,
`wait --load networkidle`, and `scroll`. Select dropdowns with keyboard keys.
Only public HTTPS hosts on port 443 may be opened (no loopback, private
addresses or credentials in URLs). No model receives
expected answers. SDK automatic retries are disabled. Tool choice is left at the API default: this
model rejects forced `any`/`tool` choice; the prompt and response validation enforce
one permitted tool per turn. Each command has a 60s
subprocess timeout, model calls 180s, and webjit as a whole 900s.

## Judging and measurements

`bench/tasks.json` contains 30 goals with `expect` lists. Success requires normal
agent completion **and every case-insensitive substring in `expect` to occur in
the final answer**. Failures and missing substrings are recorded, not discarded.
This is deliberately a lightweight answer check, not a semantic judge or an
independent verification of actions. Live tasks use stable field labels (for
example `points` or `open pull requests`) instead of volatile counts. These
checks can accept an incorrect live value or partial answer; static facts can
also become stale. Check raw answers before drawing conclusions. The release
version in the original PyPI task is a dated expectation and needs maintenance.
Dialogs, authenticated sites and bot-wall workarounds are out of scope.
Unavailable public sites remain failures; the headline challenge policy below
excludes captcha/bot-wall tasks from pass denominators.

`wall_s` starts immediately before invoking the arm (before the first command
or model call) and ends at the final answer/failure, including model time and
launch overhead. webjit's internal wall is also retained as `webjit_wall_s`.
Input tokens include cache reads and cache creation, matching webjit's accounting;
output tokens are summed directly from usage. Agent-browser `env_ms` measures
its command subprocesses, `model_ms` measures API calls. webjit's native env time
covers executor actions and may exclude initial navigation; do not compare it
as if it covered precisely the same boundary. Agent-browser traces preserve
tool inputs, observed stdout and responses for auditing, without API headers.
Early webjit process failures may expose no usage JSON: token/call zeroes then mean
unreported usage, not proof that no billable request occurred.

Each completed run is appended as one JSON line and flushed with `fsync`.
Resuming skips existing `(task, arm, repeat)` triples, including failed runs.
A partial final line from an interrupted write is discarded on resume; other
malformed lines are errors. Existing records must match the selected model and
task definitions; use a new results file for changed tasks or a fresh experiment.
A worktree-local lock prevents simultaneous harness runs sharing bench sessions.

The report prints per-task median wall, success count/recorded runs, median
calls and median input/output tokens for each arm. Failures remain in medians.
TOTAL sums the per-task medians, with aggregate success counts; missing arms
are shown as missing. This is not the median of a whole-suite repeat.

The comparison has an important caveat: **agent-browser arms use an agent loop
and prompts written for this harness, while webjit uses its own agent loop**.
Browser configuration, warm caches, fixed arm order, prompts and startup cost
also differ. This measures these implementations, not an intrinsic tool ranking.
Two development tasks do not establish performance across the 30-task suite.

## External benchmarks

`bench/omw.py` samples 30 Online-Mind2Web tasks (10 per `reference_length`
tier, seed 7) into `bench/omw-tasks.json`; `bench/webbench.py` samples 40
WebBench READ tasks with distinct starting URLs into
`bench/webbench-read-tasks.json`. Both files use the task schema above without
`expect`, so the harness records `success: null` and leaves the verdict to
`bench/judge.py`. `--tasks-file PATH` selects such a file, `--skip-write`
marks tasks whose goal contains a purchase, booking, ordering, sign-up, login,
posting, submission, checkout or add-to-cart verb as `skipped` without starting
a browser or model, and `--timeout S` caps each run. `judge.py RESULTS` writes
`RESULTS.judged.jsonl` with two fail-closed verdicts per row; `report.py
--judged RESULTS` prints the per-level table and the judge agreement rate.
See the "External benchmarks" section of `docs/BENCH.md` for the recorded run.

## Task inventory

The first ten recreate the ten-use-case section of `docs/BENCH.md`, with goals
from `/tmp/ab-bench/tasks2.json` (also cross-checked against the host Chrome task
file where overlapping). The earlier ledger's Canvas task is not in this public,
login-free suite. Expected text comes from the public pages and checked-in page
corpus; live field labels are explicitly requested where needed.

| IDs | Task |
| --- | --- |
| hn-top | HN top story, points and first comment |
| wiki-search | Wikipedia search and opening sentence |
| ddg-search | DuckDuckGo first three titles |
| dropdown | Select Option 2 |
| checkboxes | Check first, uncheck second |
| dynamic-loading | Start and wait for Hello World |
| gh-repo | GitHub stars, release and language |
| pypi | Current httpx version and release date |
| mdn | flatMap description and return value |
| form-multi | Login, then select on another page |
| inputs | Set number input to 42 |
| dropdown-one | Select Option 1 |
| checkboxes-both | Check both checkboxes |
| add-remove | Add twice, delete once |
| books-price | Find A Light in the Attic price |
| books-category | Travel category book count |
| books-next | Next-page first title and price |
| books-stock | Product UPC and available count |
| quotes-first | First quote and author |
| quotes-tag | First inspirational quote and author |
| wiki-contents | Hello world table of contents |
| wiki-table | Python purpose and first release year |
| docs-version | Pinned serde crate version |
| docs-dependencies | Pinned itoa normal dependency count |
| mdn-parameters | flatMap parameters and callback arguments |
| httpbin-form | Submit demo form, read echoed fields |
| hn-newest | Newest page first story title and URL |
| github-language | CPython primary language |
| github-prs | CPython open PR count |
| pypi-version | Pinned httpx release version |

## Development validation notes

The initial four agent-browser requests received HTTP 400 before generating a
response: Opus 5.5 rejects forced `tool_choice: any`/`tool`. One additional
request reproduced the same rejection to capture its diagnostic. All five
rejected requests are retained in
`results/2026-11-02-request-rejections.jsonl` (no reported token usage).
After removing forced tool choice, only those four agent-browser trials were
retried, with the same two tasks and repeat 1. The two webjit trials were retained.
The dated main results file contains the corrected six-run development sample;
the rejection log documents the setup failure separately.

## Headline Easy split and shared Chrome

`uv run bench/omw.py --mirror` writes **83 official Easy tasks** to
`bench/omw-easy.json`, selected by the dataset `level` field. The old 30-task
reference-length sample remains a separate smoke suite.

Every task in the harness acquires `flock /tmp/webjit-chrome-<port>.lock` before
browser setup, holds it through cleanup, and releases it before the next task.
The port comes from `WEBJIT_CDP` (19222 by default). All other workers touching the
same port must use this same lock, including one-off commands. Waiting for the lock is outside task wall time. Idle MCP servers are
exempt. Browser Use now attaches to this same Chrome with `keep_alive=True`;
it uses the identical `ANTHROPIC_MODEL`. `--competitor browser-use` selects it.
No headless real-site accuracy results are valid for the headline run.

Headline commands (Sonnet 5.5 agent; Opus 5.5 judge):

```sh
ANTHROPIC_MODEL=claude-sonnet-5-5 WEBJIT_SESSION=bench-easy83 WEBJIT_NO_REGISTRY=1 uv run bench/harness.py --tasks-file bench/omw-easy.json --arms webjit --repeats 3 --results bench/results/easy83-final.jsonl
uv run bench/judge.py bench/results/easy83-final.jsonl
uv run bench/report.py --judged bench/results/easy83-final.jsonl
```

webjit is explicitly capped at 12 calls. Challenge reports (`blocked`, captcha/bot-wall
answer text, or judge-b `reached_captcha`) tag a run `ineligible` and force both
verdicts false. The report excludes the whole task/arm pair if any repeat is
ineligible, lists reasons, and retains ordinary execution/judge errors as failures.
Wall medians cover all attempted rows. Usage and env medians use reported measurements from successful and failed runs; a timed-out CLI with no JSON has unknown usage, never a measured zero. The table shows usage coverage. Browser Use environment time is unreported.
Repeat agreement reports unanimous tasks and pairwise judge-b verdict agreement;
one-repeat runs have no agreement estimate. The judge is the existing conservative
text-only adaptation, not official visual WebJudge.

Browser Use reports teardown duration separately; headline wall includes process
startup and browser attachment but subtracts teardown, matching webjit's cleanup
boundary. Its CDP session is stopped after owned tabs close, leaving Chrome alive.

Harness locking follows the selected browser and results file. The browser lock is
`/tmp/webjit-chrome-<port>.lock`, using the port in `WEBJIT_CDP` (including WebSocket URLs).
Each results file has a sibling `.<filename>.harness.lock`; set `HARNESS_LOCK` to
choose a shared or custom lock. Different results files and CDP ports can run
concurrently from one checkout. Runs targeting the same browser remain serialized.
