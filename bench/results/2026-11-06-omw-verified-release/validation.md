# OMW Easy development validation

This is the fixed four-task development sample, not a full-split frontier result.
Tasks were selected before the first attempt: Civil Division forms, Mayo Clinic
fever symptoms/causes, Calgary wind speed, Best Buy open-box Samsung 8K TVs.
No outcome-based task replacements or exclusions. Both arms, cold, one repeat,
one worker, stock headless Chromium. The manifest records tool versions, source
and guidance hashes, task definitions, and the release hash. OMW now freezes the
release executable in label-local state and uses those same bytes for guidance,
MCP execution and cleanup. The current release and snapshot hashes are verified
against the manifest after execution.

Commands (from the `omw` worktree):

```sh
cargo build --release
cargo test --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
uv run --script bench/test_measure.py
ruff check --isolated --select E4,E7,E9,F bench/measure.py bench/judge.py bench/test_measure.py
git diff --check
uv run --script bench/measure.py run --suite omw-easy --dry-run
uv run --script bench/measure.py run --suite omw-easy --tasks 828c2d98616a9478d5864d847d5a1b28,23204728192da9f73197a613d9681c18,2207bb4f21786690cfed20b37253fb8b,271b36efd4346721b5542488ff997042 --phase cold --repeats 1 --label omw-verified-release
uv run --script bench/measure.py judge bench/results/2026-11-06-omw-verified-release.jsonl
uv run --script bench/measure.py report bench/results/2026-11-06-omw-verified-release.jsonl
```

Build, Rust tests, Clippy, formatting, nine hermetic Python tests, core Python
lint and whitespace checks pass. Rust test output: 162 passed, 0 failed,
9 ignored across test binaries/doc-test groups (includes the CLI's two binary
targets). Build emits the existing warning that `cli/src/main.rs` belongs to both
`webjit` and `wj`. Dry run schedules **332 = 83 tasks × 2 arms × 2 phases × 1
repeat**. The recovered task file is byte-identical to `0b42c15`.

An optional unrestricted Ruff style probe (`ruff check` on the three active
Python files) reports 57 findings, chiefly keyword `dict(...)` calls and import
ordering, plus existing harness warnings; its broader formatting changes were
left outside this focused change. The scoped correctness lint above passes.

The earlier `2026-11-06-omw-verified` attempt is superseded and retained unjudged.
Running release tests concurrently replaced its executable, violating its
recorded hash. It was stopped after six terminal attempts, during Best Buy;
its owned browser was stopped. The entire matrix was restarted unconditionally
after build checks, under this new label. These development timings can still
reflect other jobs on the host; they are not unloaded latency measurements.

Resume checks passed: the standalone `judge` command made **0 new judge calls**;
repeating the exact `run` command printed **8 SKIP** entries and made **0 agent
or judge calls**. All 8 saved judgments are valid and match their evidence and
judge-source hashes. All **105** tool calls have matching recorded results.
Both agent arms and every judge used `claude-opus-5-5`; each judge transcript
confirms no tools and no MCP servers. Current release and frozen copy both match
manifest SHA-256 `49d61358c62b6ccb66d7582a2931868b6513fe1401a90ef46fba320a4ee099ec`.
No worktree browser remains after cleanup.

## Report

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit | cold | 1/4 (25%) | 35.662 | 9.500 | 70574.000 | 0.110 | — |
| agent-browser | cold | 3/4 (75%) | 34.532 | 10.000 | 127600.000 | 0.129 | — |

Errors: 0. Medians include failures; unavailable metrics are omitted.
All recorded attempts count; no CAPTCHA, blocked or impossible-task exclusions. Agent metrics exclude judging.
| Arm | Phase | CAPTCHA / blocked | Impossible | Missing / errored judge |
|---|---|---:|---:|---:|
| webjit | cold | 1/4 | 0/4 | 0/4 |
| agent-browser | cold | 1/4 | 0/4 | 0/4 |

## Representative judge rationales

### Pass: Calgary wind, webjit

[Saved judgment](2207bb4f21786690cfed20b37253fb8b-1-webjit-cold.judge.json)

The task has three key points: go to theweathernetwork.com, reach Calgary, Alberta's weather, and read the current wind speed.

1. Visit the site: Step 1 opened the Calgary URL directly and failed with ERR_TOO_MANY_REDIRECTS. Step 3 then opened https://www.theweathernetwork.com/ successfully, landing on /en. The snapshot in step 5 shows the homepage, which includes a 'Calgary AB, Canada' recent-location link.

2. Reach Calgary, AB: In step 6 the agent clicked that link, and the URL became /en/city/ca/alberta/calgary/current. In step 7 the page text confirms 'Calgary, AB Current Weather', 'Updated 6 minutes ago', and '8°C Partly cloudy'.

3. Read the current wind speed: Step 7 shows the 'Today's Conditions' section with 'Wind 9 km/h SW Gust: 14 km/h'.

The final answer reports 9 km/h from the southwest with gusts to 14 km/h. This matches the observed values. The other details in the answer also appear in the observation: 8°C, feels like 6°C, the Yellow Warning for wind, and the 'Strong winds may hinder travel Friday' note.

The initial redirect error was recovered from, and no execution error remains.

### Fail: Best Buy, webjit

[Saved judgment](271b36efd4346721b5542488ff997042-1-webjit-cold.judge.json)

The task has four key points: (1) use bestbuy.com, (2) Samsung TVs, (3) 8K resolution, (4) open-box condition, and the result should show browsable open-box Samsung 8K TV listings.

- Steps 1-7: The agent opened bestbuy.com and searched 'Samsung 8K TV'. Step 12 showed 7 results in TVs, all new Samsung 8K models (QN990F and QN900F).
- Steps 16-22: The agent searched 'open box samsung tv' (131 results) and clicked the '8K (4320p)' checkbox; the URL shows the verticalresolution_facet.
  - Step 19 showed the Open-Box condition button as 'disabled, pressed'.
  - Steps 20 and 22 found no product links, but the header still read '(131)', which contradicts an empty result set. This suggests the results had not rendered rather than that there were none.
- Steps 25-28: The agent searched '8k samsung tv' and clicked the Open-Box condition filter. Step 28 confirms the filter is active (URL condition_facet=Open-Box, button [pressed], quick filter 'Condition Open-Box' [checked]).
  - However, waiting for 'Samsung - ' product text timed out after 12s with an execution error.
  - The snapshot showed no product list while the heading still read '"8k samsung tv" in TVs (7)'.
  - Earlier, in step 25, only 4 product links rendered despite a count of 7, which shows rendering lag on this site.
- No 8K Samsung open-box listing was ever observed, and an empty state such as 'No results' was never observed either.

The filtered URL was reached, but the evidence about what it contains is contradictory (count 7 or 131 versus no listings) and the final check ended in a timeout error. The agent's conclusion that none are available is therefore not reliably supported, and no open-box Samsung 8K TVs were actually browsed.
