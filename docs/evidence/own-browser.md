# Owned browser: Easy-slice page parity

## Setup

2026-11-03, Spark, patched Chromium 149.0.7827.114, headful Wayland
(`WAYLAND_DISPLAY=wayland-1`, `XDG_RUNTIME_DIR=/run/user/1000`). The persistent
`~/.local/share/bdu/profile` did not exist before this job. Only local data-URL
lifecycle fixtures preceded the real-site runs. Default ran first, native agent
second, sharing this profile (including cookies and caches); the second arm is
not an independent fresh-profile replicate. No commands in this job contacted
19222. The user's baseline is historical evidence, not a rerun.

Both arms use the runtime from `63056f8` (base `21d688c`), the same release
binary, Sonnet `claude-sonnet-5-5`, the 10 `easy` tasks in `bench/omw-tasks.json`,
12 model calls maximum, one repeat, 180-second task timeout, and
`BDU_NO_REGISTRY=1`. This is the tuned regression slice, not a held-out accuracy
or leaderboard result. The patched browser uses the existing busy-session
compatibility path, not the corrected persistent-session Chromium build.

Primary pass is `judge_a.verdict`, matching the supplied baseline's 6/10.
`bench/judge.py` also retains independent multistage judge B; the baseline has
4/10 under B. These are text judges using programs and final answers, not visual
WebJudge or independent confirmation of every claimed fact. A runtime's own
`success` is not a semantic pass. All ten rows, including execution failures,
contribute to medians and call totals. Captcha rows remain failures.

Every new raw and judged row contains full `/proc/loadavg` strings in
`loadavg_start` and `loadavg_end`. Concurrent Chromium compilation and other
benchmarks make wall-time comparisons descriptive, not an isolated engine
speed measurement. The supplied baseline has no load samples. Post-run
no-model page probes are supplementary observations with the now-warmed shared
profile, not replacements for benchmark outcomes.

## Commands

```sh
cargo build --release
WAYLAND_DISPLAY=wayland-1 target/release/bdu browser start
target/release/bdu browser status

BDU_CDP=http://127.0.0.1:19223 BDU_NO_REGISTRY=1 \
  BDU_SESSION=own-browser-default ANTHROPIC_MODEL=claude-sonnet-5-5 \
  uv run bench/harness.py --arms bdu --repeats 1 \
  --tasks-file bench/omw-tasks.json --levels easy \
  --bdu target/release/bdu --results bench/results/own-browser-default.jsonl
BDU_ENGINE=agent BDU_CDP=http://127.0.0.1:19223 BDU_NO_REGISTRY=1 \
  BDU_SESSION=own-browser-agent ANTHROPIC_MODEL=claude-sonnet-5-5 \
  uv run bench/harness.py --arms bdu --repeats 1 \
  --tasks-file bench/omw-tasks.json --levels easy \
  --bdu target/release/bdu --results bench/results/own-browser-agent.jsonl

target/release/bdu browser stop
uv run bench/judge.py bench/results/own-browser-default.jsonl
uv run bench/judge.py bench/results/own-browser-agent.jsonl
```

`BDU_ENGINE` is unset in the default arm; model credentials and gateway URL
are inherited without being printed or committed. No Chrome lock is needed
for this private 19223 browser. Launcher flags include `--enable-agent-protocol`
and `--disable-gpu-compositing` as well as the requested background-throttling,
window, profile, loopback CDP, and Wayland flags. Wayland compositors may ignore
window coordinates; an offscreen flag is not proof of hidden placement.

## Launcher validation

`cargo fmt --all --check`, `cargo test --workspace` (216 passed, six existing
integration tests ignored), `cargo clippy --workspace --all-targets -- -D warnings`,
`cargo build --release`, and
`BDU_CDP=http://127.0.0.1:19223 uv run --no-project python -m unittest discover -s bench -p 'test_*.py'`
(22 passed) succeeded on the benchmark revision. See
[recorded lifecycle commands and replies](own-browser-lifecycle.json) for
idempotent start, version/profile/tab status, implicit owned-CDP selection,
explicit unreachable-CDP override, native click/fill DOM readback, stop, stopped
status, restart with the same profile and a different PID, and rejection of
reserved port 19222 before network access. Failed explicit-CDP and reserved-port
commands in that record are expected negative checks.

## Results

| Task | User Chrome baseline | Owned default | Owned agent |
| --- | --- | --- | --- |
| Justice: Civil Division forms | PASS — Civil Division forms | PASS — Civil Division page | FAIL — Unfiltered DOJ forms |
| BBB: accreditation | FAIL — Captcha flagged | FAIL — Captcha flagged | FAIL — Captcha flagged |
| BoardGameGeek: Hotness | FAIL — Cloudflare | FAIL — Guessed URL: 404; root still Cloudflare | FAIL — Cloudflare; guessed URL: 404 |
| Weather Network: Calgary wind | PASS — Wind returned | FAIL — ERR_TOO_MANY_REDIRECTS | PASS — Wind returned |
| Thumbtack: electricians | PASS — Electricians returned | FAIL — Listing answer not independently supported | PASS — Electricians returned |
| Drugs.com: Eulexin interaction | PASS — Disease interaction | FAIL — General patient page | FAIL — General interaction index |
| Best Buy: open-box Samsung 8K | FAIL — Incomplete open-box filtering | FAIL — Incomplete open-box filtering | FAIL — Keyword results; open-box prices |
| UPS: flat-rate shipping | FAIL — No answer, 12-call cap | FAIL — Missing-page response | FAIL — Missing-page response |
| Apple: MacBook Air specs | PASS — Specs returned | PASS — Specs returned | PASS — Specs returned |
| Mayo Clinic: fever | PASS — Symptoms/causes returned | PASS — Symptoms/causes returned | PASS — Symptoms/causes returned |

All task cells use judge A. A successful listing or page load alone does not imply the requested filters, interaction details or answer were established.

| Arm | Judge A | Judge B | Median wall s | Median env s | Model calls total (median/task) | Runtime completed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| User Chrome baseline | 6/10 | 4/10 | 23.709 | 10.524 | 49 (4) | 9/10 |
| Owned default | 3/10 | 3/10 | 17.697 | 5.751 | 22 (1.5) | 9/10 |
| Owned agent | 4/10 | 3/10 | 21.297 | 7.968 | 29 (2) | 10/10 |

Runtime completion only means the program returned, including 404 text. The default-arm Weather Network failure reports zero calls and zero env time; excluding that row, its median wall is 19.444 s. No row was silently removed from the main comparison. The arms differ in programs and call counts, so this is not an isolated native-action speed test.

### Host load per task

One-minute load average at start → end; full one/five/fifteen-minute values and runnable-process counts are retained in every new JSONL row. Baseline load was not recorded.

| Task | Owned default | Owned agent |
| --- | ---: | ---: |
| Justice | 42.26 → 48.42 | 62.44 → 57.18 |
| BBB | 48.42 → 45.54 | 57.18 → 54.61 |
| BoardGameGeek | 45.54 → 43.29 | 54.61 → 44.69 |
| Weather Network | 43.29 → 43.03 | 44.69 → 45.75 |
| Thumbtack | 43.03 → 42.53 | 45.75 → 43.79 |
| Drugs.com | 42.53 → 41.19 | 43.79 → 44.89 |
| Best Buy | 41.19 → 51.76 | 44.89 → 56.89 |
| UPS | 51.76 → 62.14 | 56.89 → 57.18 |
| Apple | 62.14 → 64.77 | 57.18 → 56.61 |
| Mayo Clinic | 64.77 → 62.44 | 56.61 → 53.12 |

## Page-access conclusion

The owned browser did **not** reproduce exact task behavior or accuracy. Its
first Weather Network navigation failed with `ERR_TOO_MANY_REDIRECTS` while the
user baseline succeeded; the agent arm and the post-run homepage probe then
succeeded on the same persistent profile. This is the only new site-access
failure observed. It is transient or profile-state dependent in these samples,
not evidence of a persistent additional bot wall.

No site demonstrated a persistent owned-only bot wall, and no site demonstrated
a user-Chrome-only wall that the owned browser consistently cleared. BBB flags
a captcha on the accessible accreditation form in all three arms; that signal
must not be confused with proof that the whole site is inaccessible. The BBB
homepage loads normally. BoardGameGeek's root still shows Cloudflare
“Performing security verification” in the native arm and the post-run probe,
matching the user baseline. The default arm's guessed `/curated/hotness` URL
returns a 404; that does not establish access to the real Hotness list. UPS's
homepage loads, but both owned agents navigate to a missing page; these are
navigation/task failures, not demonstrated bot blocks. Best Buy pages and
open-box prices load, but semantic filtering requirements still fail when the
judge marks them as unmet.

**Move routine benchmarks to the owned browser on 19223, and establish a new
baseline there.** It provides usable public-site access without occupying the
user's browser, with the same observed persistent security-wall set on this
slice. Do not carry the user's 6/10 score forward as an owned-browser baseline,
and do not claim equal accuracy or a native-engine speedup from this run. The
fresh-profile redirect and lower judged pass show why a separate baseline is
necessary. Ten tuned tasks, one pass per arm, a warmed second arm, historical
baseline evidence, and high variable host load do not establish broad site or
accuracy equivalence. No authenticated-site parity was tested.

The browser was stopped after the task arms and after the supplementary probes;
there are no remaining owned-profile Chromium processes. The persistent profile
is retained intentionally. Launcher acceptance, not the experiment score, gates
this change.

## Artifacts and final integration

- [User Chrome baseline](../../bench/results/omw-easy-main-today.judged.jsonl),
  unchanged SHA256 `1f5961e99a7a24e6b8fde1e45bf54d5f970222c9d62e53a03d43cd4326863f77`.
- [Owned default](../../bench/results/own-browser-default.judged.jsonl) and
  [owned agent](../../bench/results/own-browser-agent.judged.jsonl); corresponding
  unjudged `.jsonl` files preserve executor output independently of grading.
- [Post-run page probes](own-browser-pages.json): all ten entry URLs, no model
  calls, explicit 19223 connection, shared warmed profile. Full snapshots were
  captured; retained text is capped at 12,000 characters per page with original
  length and truncation recorded. Only BoardGameGeek's entry page shows a wall.
- [Launcher acceptance](own-browser-lifecycle.json) includes original debug and
  integrated release commands, negative checks and native DOM readbacks.

Benchmark binary SHA256:
`b6338e16dd5d7190be2421a13b825d26c474d5652c6dd54d58ebc7abf4804405`.
Current main `ae8b17b` was subsequently merged in `819e621`; runtime changes from
that other work were not silently substituted into the benchmark arms. The
integrated release was rebuilt and start/idempotent-start/status/native
fill/snapshot/close/stop/stopped-status acceptance repeated successfully.
Final local validation used the same commands above: 217 Rust tests passed,
seven existing integration tests remained ignored, 26 offline Python tests
passed, and formatting, Clippy with warnings denied, and release build passed.
No ignored tests requiring the user's browser were run. No launcher acceptance
failure remains; the redirect error and all semantic failures remain in the
results. There were no judge API errors or ungraded rows.
