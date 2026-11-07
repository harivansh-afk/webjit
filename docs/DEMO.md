# Side-by-side recording plan

Use one 3440×1440 screen. Put two equal Claude Code panes across the top, labelled webjit and agent-browser, with their Chrome windows below. Keep the same font size, model and prompt. Show an elapsed timer from prompt submission to final answer and a counter of Claude turns on each side. Count tool calls separately; a tool call is not a Claude turn.

Use the user's persistent, logged-in Chrome profiles with CDP already enabled. Give each arm its own profile and endpoint, log into the same account in both, and keep unrelated tabs out of the capture. Do not copy a live profile. The following are recording setup commands, not a benchmark already run.

```sh
# Start each once, then log into Canvas in both windows.
mkdir -p .local/demo
chromium --remote-debugging-port=9222 --user-data-dir="$PWD/.local/demo/chrome-webjit"
chromium --remote-debugging-port=9223 --user-data-dir="$PWD/.local/demo/chrome-ab"
```

Run each browser command from its own terminal. Use a model identifier accepted by the installed Claude Code; the commands below use the model recorded in the [existing measurements](../bench/results/2026-11-06-omw-real-v1/report.md).

Left pane, from the repo root:

```sh
mkdir -p .local/demo/webjit/{data,state,run}
export XDG_DATA_HOME="$PWD/.local/demo/webjit/data"
export XDG_STATE_HOME="$PWD/.local/demo/webjit/state"
export XDG_RUNTIME_DIR="$PWD/.local/demo/webjit/run"
webjit browser attach http://127.0.0.1:9222
cd .local/demo/webjit
webjit hook install
webjit skills get > guidance.md
claude --model claude-opus-5-5 --strict-mcp-config \
  '{"mcpServers":{"webjit":{"command":"webjit","args":["mcp"]}}}' \
  --tools '' --allowedTools mcp__webjit --permission-mode dontAsk \
  --setting-sources '' --settings .claude/settings.json --no-chrome \
  --append-system-prompt-file guidance.md
```

Right pane, from the repo root:

```sh
mkdir -p .local/demo/ab/{data,state,run}
export XDG_DATA_HOME="$PWD/.local/demo/ab/data"
export XDG_STATE_HOME="$PWD/.local/demo/ab/state"
export XDG_RUNTIME_DIR="$PWD/.local/demo/ab/run"
export AGENT_BROWSER_SESSION=webjit-demo-ab
agent-browser connect http://127.0.0.1:9223
cd .local/demo/ab
agent-browser skills get core > guidance.md
claude --model claude-opus-5-5 --strict-mcp-config '{"mcpServers":{}}' \
  --tools Bash --allowedTools 'Bash(agent-browser:*)' \
  --permission-mode dontAsk --setting-sources '' --no-chrome \
  --append-system-prompt-file guidance.md
```

Substitute the real Canvas course URL into this prompt, then paste the exact same text into both panes: “At https://canvas.its.virginia.edu/courses/COURSE_ID, open Assignments, inspect each assignment due next week, and list its title, due date, points and submission status with a link. Report missing dates or statuses explicitly.” Pick a course with visible assignments and verify the account can access it before recording. Keep names and grades outside the captured region. This task reads only; it does not authorize submission.

Public fallback: “At https://books.toscrape.com/, open the Travel category, inspect each book on its first page, and list the title, price and availability with a product link.” Use this exact prompt in both panes. Verify the returned rows against the site before using the take.

First beat: begin with empty demo registry/atlas storage and submit simultaneously. Show the agent writing a whole program and the step arm inspecting between actions. Aim to demonstrate fewer turns, but retain the actual counters and outcome if the run differs. Show repairs and failures; do not cut waiting out of the timer.

Second beat: start fresh Claude conversations with the same commands and submit the identical prompt again, preserving webjit's local storage and both browser profiles. Show hook replay, live page/data access and the answer. A read-only replay can reach the first model turn without tools; a miss or failed guard must be visible. Do not caption every repeat as guaranteed replay. Detach webjit afterward; leave the user's Chrome running.

The post can cite cold smoke medians of 8.047 s / 2 turns for webjit, from [writes-fix](../crates/program/WRITES_FIX_V1.md), and 10.601 s / 3 turns for agent-browser's smaller subset, from [loop-v5](../bench/results/2026-11-06-loop.md#final-frozen-loop-v5). Label their different task counts. The hook sample measured a warm median of 1 turn and 3.875 s, from [hook-v3](HOOK-V3.md#hook-v3-matrix); it did not measure this Canvas task. Put the actual recording times/turns beside those source-labelled benchmark numbers. Do not publish full-split real-Chrome numbers until its results and judges are available. Link [the benchmark limitations](BENCHMARKS.md) and state that first-visit accuracy remains level-to-behind the measured step baseline, with no comparable screenshot-agent score here.
