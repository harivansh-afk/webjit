# Online-Mind2Web: matched competitors, 2026-11-03

bdu no replay, judge A: **2/20**, below browser-use (4/20) and below stagehand (3/20).

bdu no replay, judge B: **4/20**, above browser-use (0/20) and above stagehand (2/20).

bdu default, judge A: **2/20**, below browser-use (4/20) and below stagehand (3/20).

bdu default, judge B: **3/20**, above browser-use (0/20) and above stagehand (2/20).

All 30 checked-in tasks, one scored trial per task/arm/variant, configured Sonnet `claude-sonnet-5-5` (bdu executor and formatting), Opus `claude-opus-5-5` through unchanged `bench/judge.py`. No task exclusions; both cart tasks were attempted, and bot walls/ineligible runs remain failures in the denominator. Medium + hard therefore has 20 tasks, versus 18 in the earlier skip-write run. This previously used sample is not a new held-out set or a full-benchmark score.

| Level | Arm | Pass A | Pass B | Median wall | Median calls / steps | Median tokens (in + out) | Total tokens (in / out) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| easy | bdu no replay | 6/10 | 6/10 | 26.11s | 4 / — | 30,337.0 | 477,185 / 11,922 |
| easy | bdu default | 4/10 | 2/10 | 17.29s | 1.5 / — | 10,535.5 | 268,030 / 7,810 |
| easy | browser-use | 3/10 | 0/10 | 58.46s | 5.5 / 6.5 | 114,710.5 | 1,219,062 / 39,372 |
| easy | stagehand | 5/10 | 1/10 | 22.76s | 8 / 7 | 80,458.5 | 845,363 / 15,209 |
| medium | bdu no replay | 1/10 | 3/10 | 74.22s | ≥8 / — | ≥93,171.5 | ≥1,411,886 / ≥23,412 |
| medium | bdu default | 1/10 | 2/10 | 68.28s | ≥7.5 / — | ≥81,473.0 | ≥1,240,557 / ≥19,316 |
| medium | browser-use | 2/10 | 0/10 | 75.46s | 9 / 10 | 202,452.0 | 1,932,746 / 43,061 |
| medium | stagehand | 2/10 | 2/10 | 38.55s | 13 / 14 | 107,318.0 | 1,251,767 / 15,882 |
| hard | bdu no replay | 1/10 | 1/10 | 70.65s | 12 / — | 189,419.0 | 1,767,519 / 33,562 |
| hard | bdu default | 1/10 | 1/10 | 70.65s | 12 / — | 189,419.0 | 1,767,519 / 33,562 |
| hard | browser-use | 2/10 | 0/10 | 80.88s | 10 / 11 | 210,048.5 | 2,027,441 / 62,714 |
| hard | stagehand | 1/10 | 0/10 | 48.96s | 13.5 / 18.5 | 159,323.5 | 1,761,820 / 24,380 |

Calls are LLM invocations; Browser Use steps are package-reported agent steps, while Stagehand's reported step field is returned action count, including its final done action, **not** the internal maxSteps counter. Configured caps: Browser Use `max_steps=12`, Stagehand `maxSteps=12`, bdu default `max_calls=12`. A step may execute multiple actions or additional internal model calls; the caps are approximate parity, not identical work units. Agent tokens include cache reads and cache creation plus output; judge usage is recorded separately and excluded from these arm totals. Counts and usage are reported rather than billed usage; interrupted calls may lose usage. Medians include all attempted failures. If bdu exits without JSON, calls/tokens are unknown and recorded as zero by the harness; affected resource medians/totals are marked ≥ as lower bounds. Browser Use exposes no per-call latency.

Default bdu replayed 7 registry entries: `828c2d98`, `2207bb4f`, `c3307a70`, `d71be72a`, `23204728`, `2c20d87a`, `b9225088`. These runs made zero model calls; they are defaults results, not evidence of Sonnet reasoning. The no-replay variant replaces every replay/attempted-replay row with an unconditional `BDU_NO_REGISTRY=1` run, keeping all other actual no-replay rows. Competitor rows are shared between variants; these are not independent repeats. All seven replayed default runs exported zero tool-result traces, so judge B lacked page observations on those bdu runs too.

## Per-task matrix

Cells are A/B; ✓ pass, ✗ fail (including incomplete runs). R marks default registry replay. Full goals/IDs and per-row `/proc/loadavg` are in the raw JSONL.

| ID | Level | Task | bdu no replay A/B | bdu default A/B | Browser Use A/B | Stagehand A/B |
| --- | --- | --- | --- | --- | --- | --- |
| `828c2d98` | easy | Justice Civil forms | ✓/✓ | ✗/✗ R | ✗/✗ | ✓/✗ |
| `3ec0f613` | easy | BBB accreditation | ✗/✗ | ✗/✗ | ✓/✗ | ✓/✓ |
| `99daaed9` | easy | BGG two-player game | ✗/✗ | ✗/✗ | ✗/✗ | ✗/✗ |
| `2207bb4f` | easy | Calgary wind | ✓/✓ | ✓/✗ R | ✗/✗ | ✓/✗ |
| `2532fd40` | easy | Thumbtack electricians | ✓/✓ | ✓/✓ | ✗/✗ | ✓/✗ |
| `c3307a70` | easy | Eulexin interactions | ✓/✓ | ✗/✗ R | ✓/✗ | ✗/✗ |
| `271b36ef` | easy | Best Buy open-box TVs | ✗/✓ | ✗/✓ | ✗/✗ | ✗/✗ |
| `92160852` | easy | UPS shipping comparison | ✗/✗ | ✗/✗ | ✗/✗ | ✗/✗ |
| `d71be72a` | easy | MacBook Air specs | ✓/✓ | ✓/✗ R | ✗/✗ | ✗/✗ |
| `23204728` | easy | Fever symptoms/causes | ✓/✗ | ✓/✗ R | ✓/✗ | ✓/✗ |
| `d730f4ff` | medium | REI hiking shoe/review | ✗/✗ | ✗/✗ | ✗/✗ | ✗/✗ |
| `5d542a7e` | medium | CVPR most cited paper | ✗/✗ | ✗/✗ | ✗/✗ | ✗/✗ |
| `0e42c3a7` | medium | Maps gas/review sort | ✗/✗ | ✗/✗ | ✗/✗ | ✗/✗ |
| `2c20d87a` | medium | IRS 2022 Form 8843 | ✗/✓ | ✗/✗ R | ✗/✗ | ✗/✗ |
| `b9225088` | medium | Chronicle faculty jobs | ✗/✗ | ✗/✗ R | ✓/✗ | ✓/✓ |
| `b320c68b` | medium | Zelda walkthrough | ✓/✓ | ✓/✓ | ✓/✗ | ✗/✗ |
| `207e933d` | medium | Ohio City apartments | ✗/✓ | ✗/✓ | ✗/✗ | ✗/✗ |
| `636b07af` | medium | Macys evening bags | ✗/✗ | ✗/✗ | ✗/✗ | ✗/✗ |
| `2c8ef01a` | medium | Costco Mac Studio cart | ✗/✗ | ✗/✗ | ✗/✗ | ✗/✗ |
| `fb7b4f78` | medium | Discogs submissions | ✗/✗ | ✗/✗ | ✗/✗ | ✓/✓ |
| `c801d1c9` | hard | Steam VR reviews | ✗/✗ | ✗/✗ | ✗/✗ | ✗/✗ |
| `1ab384fb` | hard | PhET nuclear decay | ✗/✗ | ✗/✗ | ✗/✗ | ✗/✗ |
| `367d843c` | hard | Houston condo filters | ✓/✓ | ✓/✓ | ✗/✗ | ✗/✗ |
| `824eb7bb` | hard | Kohls swimsuit | ✗/✗ | ✗/✗ | ✗/✗ | ✗/✗ |
| `fcf4952d` | hard | Used V8 BMW | ✗/✗ | ✗/✗ | ✗/✗ | ✓/✗ |
| `c39d6c24` | hard | Ahri final skin | ✗/✗ | ✗/✗ | ✓/✗ | ✗/✗ |
| `199be0b5` | hard | Macys gift-card cart | ✗/✗ | ✗/✗ | ✗/✗ | ✗/✗ |
| `f707d765` | hard | Petfinder rabbits | ✗/✗ | ✗/✗ | ✗/✗ | ✗/✗ |
| `1223b075` | hard | Multiplication quiz | ✗/✗ | ✗/✗ | ✗/✗ | ✗/✗ |
| `442a450e` | hard | Chase 401(k) calculator | ✗/✗ | ✗/✗ | ✓/✗ | ✗/✗ |

## Environment and limitations

All arms attach to the same existing bdu-owned headful Chromium on `http://127.0.0.1:19223`; 19222 was never used. The existing easy baseline was allowed to exit, polling every 120 seconds. Initial browser: `Chrome/149.0.7827.114 port=19223 profile=/home/rathi/.local/share/bdu/profile tabs=3 pid=3716311`. Final browser: `Chrome/149.0.7827.114 port=19223 profile=/home/rathi/.local/share/bdu/profile tabs=3 pid=3716311`. Initial execution was interleaved bdu → Browser Use → Stagehand; repairs and cache controls ran later on this same browser. The shared profile, fixed order, live sites and repeated goals can affect outcomes. No clean-profile randomization or independent repeat is claimed.

Browser Use 0.13.14 uses `Browser(cdp_url=..., keep_alive=True)` with default vision/thinking/planning and internal judging/cost calculation disabled. Stagehand 3.7.3 uses `localBrowserLaunchOptions.cdpUrl` after HTTP-to-WebSocket discovery, an explicit fresh page, Node, and its default DOM agent. Neither competitor launched Chromium. The harness attempted target cleanup after each task. One Stagehand Apple row recorded a transient `URLError`; that historical error is retained. Final reconciliation closed 13 extra benchmark targets while preserving the three earliest explicitly recorded target IDs. Cleanup was then hardened and unit-tested against targets disappearing mid-close. Only the count was captured before the first task, so identity preservation is verified against the early snapshot rather than a pre-run ID list. The original browser PID remains running with three pages; no competitor process remains. No competitor prompts were tuned.

The main binary was rebuilt externally twice during execution. Every bdu row from a different hash was rerun unconditionally against a frozen copy of the main binary: **22 replacements**, not outcome-selected. All final bdu rows have SHA-256 `00ca6268c6a4b47c9cad94ab1289385a0fc9738a04164542e0391253e72392ed`. Main ref when that copy was frozen: `5e71eeef03d131357c76be3d0345eb44c03cc082` (initial ref was `98999eaacf27c4210f618e4dec1886aab61407a7`). This tests the newer evidence-return implementation, not the older bdu behind the historical 1/18; it cannot explain that historical score by itself. Default bdu settings are reported separately from the registry-disabled control, which changes only replay eligibility. The eight unchanged-artifact rows and all actual no-replay rows are reused as documented above.

Judge A receives task, action history and final answer. Judge B additionally receives bounded host-recorded page observations **only for bdu**; competitors have action parameters/status/URLs but no additional page-content whitelist. This is asymmetric evidence and limits framework-quality inference. Neither judge uses screenshots. These conservative text adaptations are not the official visual WebJudge, a calibrated leaderboard score, or an isolation of model versus judge quality. Judge implementation SHA-256: `8fb24492188c070f423d88ac040afd9086e86daf4f09c39e5a184e6ea2cb3dc0`. Criteria/model were not changed between arms.

Start one-minute load (model-control rows): range 2.43–39.80, median 22.47. Both start/end `/proc/loadavg` strings are saved per row. Judging overlapped execution on completed rows. Wall includes process startup and model/site/host contention; no unloaded latency claim. Initial run began 2026-11-03T06:13:58Z; completion including controls/judging: 2026-11-03T08:10:58Z.

## Failures and infrastructure

Before measuring, fixed CDP attachment, Stagehand WebSocket discovery, configurable step cap, action-history export and cleanup of newly created targets. The first two Stagehand rows omitted tool arguments; both were rerun unconditionally, replacing their originals. Browser Use retains its gateway auto-tool-choice compatibility fix; secrets remain environment-only. All 337 Stagehand model requests in the final dataset returned HTTP 200; there were no install/auth/version failures. The post-run cleanup-only fix is recorded separately from the benchmark implementation hashes. Malformed judge responses are retried only where ungraded, preserving already valid A/B verdicts; excluded technical judgments are retained. Setup/auth/version defects and technical judge failures are repaired rather than counted as task failures; site/action timeouts remain scored failures.

- bdu no replay: 1 execution error(s). `5d542a7e`: Error: action failed: CDP Accessibility.getFullAXTree did not answer within 30s
- bdu default: 1 execution error(s). `5d542a7e`: Error: action failed: CDP Accessibility.getFullAXTree did not answer within 30s
- browser-use: 1 execution error(s). `0e42c3a7`: timeout after 180 s
- stagehand: 0 execution error(s).

Representative judge disagreements: on Chronicle, B accepted the applied-filter evidence but rejected the answer because it said two jobs while mixing in a third sponsored New York biology listing. On IRS, A lacked proof the PDF opened while B accepted the host observations. Browser Use passed the Chase calculator under A, but B rejected it for lack of observed inputs/result; Stagehand's BMW result has the same A-pass/B-fail evidence issue. These show both genuine answer-selection failures and judging-input limitations.

Unfinished runs (agent did not finish or returned no answer): bdu no replay 10/30, bdu default 10/30, Browser Use 2/30, Stagehand 17/30. Nine no-replay bdu runs exhausted all 12 calls without completing; the remaining unfinished bdu run is DBLP's CLI/CDP error. Incomplete runs fail closed before Opus grading. Completed answers can still fail semantic requirements.

All-task totals: bdu no replay: 8/30 A; bdu no replay: 10/30 B; bdu default: 6/30 A; bdu default: 5/30 B; browser-use: 7/30 A; browser-use: 0/30 B; stagehand: 8/30 A; stagehand: 3/30 B.

## Historical commands and evidence

Execution used benchmark source `3ab8e37` (file hashes in provenance), before integrating newer main changes. The merged tree retains main's later Browser Use tab isolation, cleanup-time accounting and internal endpoint locks. Those changes were not retroactively applied to these measurements. To repeat this exact protocol, pin that benchmark source and the frozen bdu artifact; the commands below record what ran. On current main, omit the outer `flock`, because the harness now takes the same endpoint lock internally.

From `.worktrees/competitors-omw`, existing `ANTHROPIC_BASE_URL` / `ANTHROPIC_AUTH_TOKEN` in the environment; no credentials in commands or logs:

```sh
# Dependencies: run in bench/arms
bun install --frozen-lockfile
# Before using Chrome, poll this every 120 seconds until empty:
pgrep -f 'harness[.]py --tasks-file omw-easy[.]json'
# From the main checkout:
target/release/bdu browser status
# Only if absent (not needed this night):
# WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000 target/release/bdu browser start

# Back in the assigned worktree:
export BDU_CDP=http://127.0.0.1:19223 BDU_SESSION=competitors-omw
export BENCH_MAX_STEPS=12 ANTHROPIC_MODEL=claude-sonnet-5-5
export WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000
flock /tmp/bdu-chrome-19223.lock uv run --script bench/harness.py \
  --tasks-file bench/omw-tasks.json --arms bdu,browser-use,stagehand \
  --repeats 1 --timeout 180 --results bench/results/competitors-omw.jsonl \
  --bdu ../../target/release/bdu
# Freeze the main artifact (do this before a fresh run to avoid the rebuild repair):
mkdir -p target/release
cp --reflink=auto ../../target/release/bdu target/release/bdu
# Artifact replacements, selected only by binary hash:
flock /tmp/bdu-chrome-19223.lock uv run --script bench/harness.py \
  --tasks-file bench/omw-tasks.json --arms bdu --tasks 828c2d98616a9478d5864d847d5a1b28,3ec0f6138d37fadcb989347a6088ec45,99daaed9a83c266341d28aa40067d376,2207bb4f21786690cfed20b37253fb8b,2532fd402d3c741b79894e6ff2269f53,c3307a70bb12ebf56cc9ec926b368f15,271b36efd4346721b5542488ff997042,92160852a6bbbc165cee4e14ab0b1d59,d71be72aa25c3eab8eea47a0e60382e2,23204728192da9f73197a613d9681c18,d730f4ff450da1bd60a836163736ef6a,5d542a7ec1fa142ba73cc87d970caf39,0e42c3a73f2aece1f854e0ba55b7c8b0,2c20d87a046fadcb6ff07ee877bfbf37,b922508886ded315c9835457a6eb43ea,824eb7bb0ef1ce40bfd49c12182d9428,fcf4952d2a1d80ea505c555c3c3b54e7,c39d6c245f8243993e707d54d2f4acec,199be0b54a436daee74247971fc684ee,f707d765bca668830745d20807d7bee6,1223b07536a87e0170ff87cbbebd1d3c,442a450e696a96085257db6297891a4d \
  --repeats 1 --timeout 180 --results bench/results/competitors-omw-binary-repair.jsonl \
  --bdu target/release/bdu
# Stagehand history-export replacements:
flock /tmp/bdu-chrome-19223.lock uv run --script bench/harness.py \
  --tasks-file bench/omw-tasks.json --arms stagehand --tasks 828c2d98616a9478d5864d847d5a1b28,3ec0f6138d37fadcb989347a6088ec45 \
  --repeats 1 --timeout 180 --results bench/results/competitors-omw-history-repair.jsonl \
  --bdu target/release/bdu
# Replace affected keys unconditionally; retain superseded rows; judge defaults.
uv run --script bench/judge.py bench/results/competitors-omw.jsonl
# Preserve default JSONL and judged JSONL before the cache control.
BDU_NO_REGISTRY=1 flock /tmp/bdu-chrome-19223.lock uv run --script bench/harness.py \
  --tasks-file bench/omw-tasks.json --arms bdu --tasks 828c2d98616a9478d5864d847d5a1b28,2207bb4f21786690cfed20b37253fb8b,c3307a70bb12ebf56cc9ec926b368f15,d71be72aa25c3eab8eea47a0e60382e2,23204728192da9f73197a613d9681c18,2c20d87a046fadcb6ff07ee877bfbf37,b922508886ded315c9835457a6eb43ea \
  --repeats 1 --timeout 180 --results bench/results/competitors-omw-uncached-repair.jsonl \
  --bdu target/release/bdu
# Replace only cache-affected keys; remove their prior judgments and resume:
uv run --script bench/judge.py bench/results/competitors-omw.jsonl
uv run --with pytest python -m pytest bench/test_harness.py bench/test_judge.py -q
git diff --check
```

Canonical model-control evidence: `bench/results/competitors-omw.jsonl` and `.judged.jsonl`. Literal defaults: `competitors-omw-default.jsonl` and `competitors-omw-default.judged.jsonl`. Provenance includes source hashes, artifact hash and exact replaced task IDs. Separate binary/history/cache repair files and superseded raw/judge files preserve the audit trail. Legacy per-task exports are omitted to avoid overwriting historical artifacts. These remain single-sample slice results.
