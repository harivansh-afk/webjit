# Scoped read readiness: 2026-11-03

Base: main `ae8b17b`. Worktree: `.worktrees/read-settle`, branch `read-settle`.
This experiment restores the fast settle implementation preserved at `bf215dc`
before the speed branch's fallback. Fast action quiet is default-on; navigation
uses DOMContentLoaded, 300 ms stable content and pending Fetch/XHR, capped at 2 s.
Action settle reuses its result for the executor's immediately repeated settle.

Readiness is a separate, default-on boundary (`BDU_READ_SETTLE=0` disables it).
Program reads (including all/lines/regex), text/target guards, CLI text retrieval
and model briefs wait for content readiness. URL-only guards do not wait.
A target read checks its target; whole-page reads and briefs use the largest
visible main, then the largest visible article/region/form landmark, then body.
Read-all waits on the lowest common DOM ancestor of every matched target, so
matches spanning multiple landmarks are covered by one scoped quiet window. Missing or replaced targets fall back to the main scope before
the executor resolves them again.

The boundary requires no visible busy text, skeleton/placeholder/spinner class,
spinner/progressbar role or aria-busy=true (including ancestors), 300 ms without
subtree mutations, and drainage of CDP Fetch/XHR started since the last action.
Images and pre-action requests do not hold the read boundary. On a 5 s timeout,
a program read/guard deopts with the reason. A failed brief returns only
`READ NOT READY` and its reason, excluding the shell. The deopt brief has its own
bounded readiness attempt. A timeout is never reported as content readiness.

## Protocol

Execution: `claude-sonnet-5-5`; judging: unchanged `bench/judge.py`
(`claude-opus-5-5`, judge-a is the primary gate). Registry replay disabled.
All real-site harnesses and their cleanup run inside
`flock /tmp/bdu-chrome-19222.lock` on the user's Chrome at 19222.
Headless Chrome supplies mechanism evidence only.

Tuned and held-out results are reported separately. The seed-23 sample was frozen
before any held-out run. Sampling uses the pinned Stagehand mirror from
`bench/omw.py`, official `level` (case folded), all thirty tuned IDs excluded,
sorted task IDs, then `random.Random(23).sample(pool, 10)`. There were 73 eligible
Easy tasks after exclusions. Source SHA256, exclusions and sampled IDs are in
[the sampling receipt](read-settle/sampling.json). Reference length is metadata,
not the sampling criterion.

Merge requires tuned >=6/10, held-out passes >= paired main, and median executor
environment time lower than main on both slices. The historical tuned reference
is 6/10 with median wall 23.709 s and env 10.524 s. Both main slices below are
freshly run using a binary rebuilt from the exact `ae8b17b` source.
No claim is made about the full Easy split or the overnight 80% headline gate.

The harness records literal `/proc/loadavg` at the start and end of every row
(`loadavg_start`, `loadavg_end`). Chromium compilation shares this host.
Candidate `bdu.tool_results` records each executor outcome (read variables,
reason and brief) for diagnosis, without changing the judge's evidence whitelist.
The exact-main binary predates this diagnostic and only exposes phases/deopts.
Executor `env_ms` excludes first navigation/settle and initial brief; these are
separately recorded in `bdu.phases`, and wall time includes them.

## Commands

From the assigned worktree, each implementation commit was pushed before tests.

```sh
uv run bench/sample_read_settle.py
cargo build --release
cargo test --workspace
uv run bench/headless_read_settle.py
cargo fmt --all -- --check
git diff --check
mkdir -p .baseline-main
git archive ae8b17b | tar -x -C .baseline-main
CARGO_TARGET_DIR="$PWD/target-baseline" cargo build --release --manifest-path .baseline-main/Cargo.toml
uv run bench/run_read_settle_gate.py
```

The runner records the exact harness/judge commands and each binary's SHA256 in
`docs/evidence/read-settle/*-commands.txt` and `*-binary.json`. It sets
`ANTHROPIC_MODEL=claude-sonnet-5-5 BDU_MODEL=claude-sonnet-5-5
BDU_CDP=http://127.0.0.1:19222 BDU_SESSION=read-settle-gate BDU_NO_REGISTRY=1`
and unsets policy overrides, prompt/language overrides and engine overrides.

## Mechanism verification

Workspace: 218 passed, 13 opt-in ignored. Six explicit headless tests passed:
data arriving after 600 ms; skeleton replaced by content; aria-busy toggling;
a permanent progressbar failing at the 5 s cap; and a scoped read ignoring
a different landmark's spinner plus hidden Loading text; and a read-all whose
second match is busy in another landmark.
[Raw headless log](read-settle/headless.txt).

The first workspace run exposed extra observations on fake surfaces whose
readiness method is a no-op. The readiness API now reports whether its wait
invalidated observations, preserving existing fake/static-surface caching.
The subsequent workspace run passed. A release build in flight across that API
edit saw mixed sources and failed compilation; the clean subsequent build is
the candidate binary, not that attempt.

## Gate results

The initial tuned comparison failed: fresh main 4/10 with median env 5.3935 s;
candidate 3/10 with median env 7.791 s. Held-out comparison is pending.
No merge decision has been made.

After tuned judging, the supervisor was replaced while its held-out harness was
still blocked on flock (no held-out task had started). The two held-out arms now
share one outer flock lease, including their judges, to avoid another long job
interleaving between arms. Exact command:

```sh
uv run bench/run_read_settle_gate.py --pair heldout-main heldout-branch
```

The initial failed lock acquisition is retained in the command receipt; it
produced no task rows and is not a benchmark attempt.
