# Hook v3 verification — 2026-11-06

Prefetch no longer holds the session lock while starting Chrome, attaching, navigating or settling. It prepares an unpublished tab. A short locked transaction publishes the tab only after success. do/look wait at most two seconds for that transaction; on failure or expiry they revoke publication permission, close the speculative tab with a bounded CDP call, and navigate a fresh session tab themselves. The extra cleanup allowance is at most 100 ms. Normal page navigation remains subject to the browser/network's own timing; the two-second limit is the speculative wait, not a guarantee that an arbitrary website responds within two seconds.

The helper has a 7.8-second work deadline (leaving time for cleanup) and an independent eight-second process watchdog. This also covers a blocking browser-start lock worker and runtime shutdown. Session locks now use cancellable nonblocking flock polling. The MCP session cache must match both endpoint and target ID, so publishing a new tab cannot leave do/look attached to an earlier cached page.

stdout/stderr are drained into state-directory `prefetch/*.log`: at most eight retained logs, each capped at 64 KiB. Logs identify the endpoint, target, attachment/navigation stage and final outcome. `webjit doctor` includes structured outcome, milliseconds, URL and log path. The immediate hook note reports `running` and the previous outcome/milliseconds. It cannot report this run's future completion without blocking; doctor/logs report that completion.

## Failure diagnosis and reproduction

V2 saved the default session's `about:blank` target before attachment/navigation and held its lock through all preparation. Any helper error before navigation left that published blank tab in place, with no consumer recovery. The helper's errors were discarded. The first do then inherited the failed tab after waiting for the unbounded helper.

A local CDP proxy dropped exactly the first `Page.navigate` command, leaving all other CDP traffic unmodified. Against the preserved v2 binary, do waited **30.068 s** and returned a step-1 `about:blank` deopt. Against v3, the same fault completed successfully in **2.146 s** on a fresh target. Its log recorded `consumer took over after two-second wait`. This reproduces and fixes the failed-prefetch/blank-publication mechanism. The historical 136-second incident has no helper log, so the particular Chrome command that originally stalled cannot be recovered; we do not claim that the injected fault was its exact upstream trigger or that two browsers were started.

A forced 12-second first HTTP response exposed an additional problem in the initial implementation: helper cleanup waited for the same session lock held by the fallback operation. The unfinished speculative request could delay a fresh request to the same URL. Cleanup now closes the speculative target independently of that lock, and the consumer can close it without waiting for the helper. The corrected page-only stall test completed all three attempts within **2.2877 s**. An earlier version of this fixture also delayed the first favicon response, producing an unrelated settle delay; that evidence is retained separately.

## Verification commands

All work ran on `hook`, rebased onto `main` at `fa62c26`, in `/home/rathi/Documents/Git/webjit/.worktrees/hook`. All live runs used separate worktree-local XDG data/state/runtime directories and owned browsers; port 19222 was untouched.

```sh
cargo build --release
cargo test --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
cargo fmt --all -- --check
git diff --check
uv run --script bench/hook_stress.py --label hook-v3-verified
uv run --script bench/hook_stress.py --external --label hook-v3-verified
uv run --script bench/hook_stress.py --stall-first --count 3 --label hook-v3-verified-stall
uv run --script bench/hook_faults.py --binary .local/bench/2026-11-06-hook-v2/webjit --baseline --label hook-v2-navigation-fault
uv run --script bench/hook_faults.py --label hook-v3-verified-fault
uv run --script bench/hook_faults.py --deadline --label hook-v3-verified-deadline
uv run --script bench/measure.py run --tasks dropdown,checkboxes,books-price,dynamic-loading,form-multi,wiki-table --arms webjit,webjit-hook --label hook-v3
uv run --script bench/profile.py books-price --arm webjit-hook --phase cold
uv run --script bench/profile.py books-price --arm webjit-hook --phase warm
```

Stress tests start hook prompt and MCP initialization/prewarm concurrently on each fresh profile, then immediately send do after receiving the hook note. They select Option 2 and verify the live value and URL. p99 uses the nearest-rank definition (the maximum for 30 or 10 samples). The local server is hermetic; the public-site stress and model benchmarks are explicitly live tests.

## Stress and diagnostics results

| Test | Passed | p99 / maximum do wall |
|---|---:|---:|
| Fresh local browser + hook + MCP prewarm + immediate do | 30/30 | 1.4337 s |
| Fresh live dropdown browser + hook + MCP prewarm + immediate do | 10/10 | 1.9083 s |
| Local first page response stalled for 12 s | 3/3 | 2.2877 s |

All had zero about:blank deopts and successful owned-browser cleanup. In the earlier retained stress run, two live-site attempts exercised takeover rather than successful prefetch, completing in 2.4383 and 2.5570 s. The final live-site run completed all prefetches successfully; the injected faults explicitly check takeover on the final binary.

The no-consumer dropped-navigation test exited in **7.835 s**, recorded `timeout` at **7802 ms**, and logged the exact URL/target/navigation stage. The separate repeated-error check retained exactly eight logs after twelve failed preparations; doctor reported `error / 1007 ms`, and the next hook note included that previous outcome. The maximum observed log was 510 bytes; the implementation's drain caps each log at 65,536 bytes.

On an already-cached MCP session, a new hook target was read by do in **0.115 s** and by look in **0.107 s**. A stalled prefetch followed by look recovered in **2.098 s**. Thus both tool entry points use the new saved target and bounded takeover.

The first draft of cleanup failed its adversarial test (one timeout and a 13.5225 s completed attempt); it was fixed before the final stress set and matrix. A subsequent fixture delayed favicon as well as the page and measured 4.3296 s on its first trial; limiting the injected delay to the intended page yielded the page-only test above. These diagnostic results are retained, not substituted into the final measurements.

Build, release tests, Clippy (`-D warnings`), formatting and diff checks all exited 0. Tests: **197 passed, 0 failed, 78 ignored**, counting duplicate webjit/wj targets. The existing Cargo warning about shared main.rs remains. Python syntax checks passed for the three regression scripts and the existing measure/profile harnesses. Ignored live Rust tests were not enabled; the explicit browser regressions above supplied live coverage.

Holding the browser-start lock for the entire helper lifetime also produced a clean timeout: process exit **7.831 s**, recorded **7803 ms**, and no late browser launch after releasing the lock. The session lock does not retain canceled blocking waiters.

Raw stress results, helper logs, fault transcripts, timeout outcomes and cache checks are in [the result directory](../bench/results/2026-11-06-hook-v3/). The scripts preserve evidence and reject reuse of an existing stress label.

Takeover cancellation covers the entire speculative operation, including browser endpoint resolution/startup before a target exists. The draft's cancellation watcher began only after creating the tab; a controlled browser-lock test showed that a consumer claim at two seconds left that helper alive until 7.848 s. The final watcher surrounds the entire operation. The draft six-task matrix and profiles are retained under `2026-11-06-hook-v3-initial` rather than discarded. That diagnostic matrix passed 24/24 (plain/hook cold medians 9.927/8.688 s, hook warm median one turn). Its cold profile measured 140.849 s: 139.23 s before the first tool, 0.44 s in the tool, and a successful answer. The helper log, read while it ran, had already reported `ok / 1696 ms`. Thus that separate delay was before tool execution; it was not a 140-second prefetch or session-lock hold. The initial warm profile was 4.028 s, one turn.

The final startup-claim regression exits in **2.011 s** (recorded **2006 ms**, `error: consumer took over after two-second wait`), compared with **7.848 s** before moving cancellation around startup. Both runs kept the browser-start lock held, revoked the pending token at two seconds under the session lock, and verified no late browser launch after release. Reproduce with `uv run --script bench/hook_startup.py`; `--baseline` asserts the former deadline-only behavior.

## Hook-v3 matrix

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit | cold | 6/6 (100%) | 11.552 | 2.000 | 6957.500 | 0.023 | — |
| webjit | warm | 6/6 (100%) | 8.466 | 2.000 | 7087.500 | 0.023 | — |
| webjit-hook | cold | 6/6 (100%) | 6.758 | 2.000 | 15154.000 | 0.043 | — |
| webjit-hook | warm | 6/6 (100%) | 3.875 | 1.000 | 7318.000 | 0.033 | — |

Errors: 0. Medians include failures; unavailable metrics are omitted.

Cold hook median is 4.794 s (41.5%) below plain cold; warm hook median is one turn. All 24 attempts passed the harness checks. These are six tasks with one repeat per phase, not a statistical guarantee of model latency or an independent factual audit. The harness flags and task prompts were unchanged. As before, only the hook arm omits `--bare` and passes its isolated `--settings` file while retaining `--setting-sources ""`.

| Task | Plain cold s / turns | Hook cold s / turns | Plain warm s / turns | Hook warm s / turns |
|---|---:|---:|---:|---:|
| dropdown | 7.031 / 2 | 3.876 / 2 | 4.728 / 2 | 3.374 / 1 |
| checkboxes | 8.642 / 2 | 4.774 / 2 | 9.646 / 2 | 3.525 / 1 |
| books-price | 4.075 / 2 | 3.878 / 2 | 7.285 / 3 | 3.927 / 1 |
| dynamic-loading | 14.463 / 2 | 8.743 / 2 | 23.546 / 3 | 14.035 / 3 |
| form-multi | 22.733 / 3 | 8.962 / 3 | 10.356 / 2 | 3.822 / 1 |
| wiki-table | 15.900 / 3 | 8.884 / 3 | 6.526 / 2 | 11.840 / 3 |

## Books profiles and reproducibility

| Hook books profile | Wall s | Setup + model s | Tool s | Turns | Pass |
|---|---:|---:|---:|---:|---|
| cold | 5.225 | 4.50 | 0.29 | 2 | yes |
| warm | 7.033 | 6.77 | 0.00 | 1 | yes |

Cold's first do returned 195 characters with no deopt. Warm answered without tools. Setup + model includes Claude/MCP/hook startup, rather than measuring inference alone. The raw transcripts and timelines are preserved beside the matrix.

Claude Code 2.1.319 (Claude Code); Chromium 149.0.7827.114; model `claude-opus-5-5`. Frozen release SHA256: `0e63416f83f0bff174f55b8607ad05561677a2790f5b7bed66e9aa2a6567efa6`. The frozen and current release binaries matched after the final profiles. The manifest records the base commit plus the binary/guidance hashes used before committing the implementation.
