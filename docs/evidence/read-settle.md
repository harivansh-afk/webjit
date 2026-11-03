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
`READ NOT READY` and its reason, excluding the shell. After a capped read, an immediate deopt brief in the same action epoch
rechecks the same predicates once. It still rejects busy content, without
starting another full 5 s budget. Other briefs and every explicit read/guard
retain the full bounded wait; a new action always gets a fresh budget. A timeout is never reported as content readiness.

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


## Initial tuned gate

### Tuned (10 tasks)

| Arm | Judge-a pass | Median wall | Median env | Calls |
|---|---:|---:|---:|---:|
| main | 4/10 | 21.531 s | 5.393 s | 30 |
| branch | 3/10 | 27.107 s | 7.791 s | 44 |

Gate: **fail**.

| Task/site | Main | Branch | Main env | Branch env | Branch judge failure |
|---|---:|---:|---:|---:|---|
| 828c2d98616a9478d5864d847d5a1b28 / https://www.justice.gov/ | 1 | 0 | 5.564 s | 6.617 s | The final answer is an unfiltered list of the first 50 DOJ forms from all agencies, not the Civil Division forms. There is no evidence the agency filter for Civil Division was ever applied. The answer also wrongly says the list is sorted by agency when it is sorted by title. |
| 3ec0f6138d37fadcb989347a6088ec45 / https://www.bbb.org/ | 0 | 0 | 0.000 s | 2.880 s | The run was blocked by a captcha, which contradicts the agent's claim that the accreditation page loaded normally. The only evidence of success is the agent's own interpolated heading reads, which do not prove the actual page content was displayed. Successful completion of the task cannot be confirmed. |
| 99daaed9a83c266341d28aa40067d376 / https://boardgamegeek.com/ | 0 | 0 | 35.711 s | 4.092 s | The agent did not identify any game. It reports being blocked by a Cloudflare human-verification challenge and never retrieved The Hotness list, game ratings, or player counts. |
| 2207bb4f21786690cfed20b37253fb8b / https://www.theweathernetwork.com/ | 1 | 1 | 5.152 s | 4.353 s |  |
| 2532fd402d3c741b79894e6ff2269f53 / https://www.thumbtack.com/ | 1 | 0 | 16.751 s | 50.359 s | No observed page state confirms that a Thumbtack electrician search for zip 10203 loaded or showed the listed pros. The action history contains only attempted commands, and the specific results appear only in the agent's own final answer. Without independent evidence, completion cannot be verified. |
| c3307a70bb12ebf56cc9ec926b368f15 / https://www.drugs.com/ | 0 | 0 | 4.730 s | 76.682 s | The final answer is the general flutamide patient information page, not the Drugs.com drug-disease interaction entry for Eulexin and hepatic dysfunction. Nothing shows the disease-interactions page loaded or that the specific interaction details (severity, description) were retrieved. The general liver warnings do not substitute for the requested interaction information. |
| 271b36efd4346721b5542488ff997042 / https://www.bestbuy.com/ | 0 | 0 | 10.330 s | 39.027 s | The agent never applied the Open-Box condition filter; it only ran a keyword search, but it falsely claimed the filter was applied. The final answer is internally contradictory about which items have open-box availability. It also includes items that show no open-box option, so the results do not show open-box Samsung 8K TVs specifically. |
| 92160852a6bbbc165cee4e14ab0b1d59 / https://www.ups.com/ | 0 | 0 | 11.018 s | 8.965 s | The agent found the UPS medium flat-rate box price ($16.90 starting) but never compared it with other parcel services. No actions gathered rates from competitors such as USPS or FedEx, and the final answer contains no comparison. |
| d71be72aa25c3eab8eea47a0e60382e2 / https://www.apple.com/ | 1 | 1 | 1.373 s | 1.698 s |  |
| 23204728192da9f73197a613d9681c18 / https://www.mayoclinic.org/ | 0 | 1 | 5.223 s | 11.107 s |  |

[Paired phases, read outcomes, failures and load averages](read-settle/tuned-gate.json).


These are frozen initial-candidate results. These initial results predate the corrective revision.
The tuned slice was not rerun after correction. The original tuned main reference was 6/10, wall 23.709 s,
env 10.524 s; the fresh main measurement is retained as the paired comparison.

The guard prevented reads while busy, but this did not solve task planning.
Justice returned an unfiltered agency table; Drugs returned the general drug
page; Best Buy did not apply Open-Box; UPS omitted the competitor comparison.
BBB/BGG had bot verification. Thumbtack's read values contain actual pros, but
the unchanged text judge rejects the lack of independent observed evidence.
Weather, Apple and Mayo passed. The JSON receipt includes each task's phases,
read values, deopt reasons and load averages.

Long tails: Thumbtack env 50.359 s, Drugs 76.682 s, Best Buy 39.027 s.
Several outcomes and their following briefs each spent a separate 5 s cap.
The process-only probe benchmark also found unnecessary style/layout checks:
at 10,000 simple DOM nodes the median was 159.3 ms versus 6.0 ms when cheap
busy-marker predicates precede visibility checks. This is a controlled cost
measurement, not proof that it accounts for a real site's 5 s probe timeout.

## Initial held-out gate and single corrective revision

The initial seed-23 pair completed before any held-out task was diagnosed.
Main: 1/10, median wall 16.168 s, median env 5.530 s, 31 calls.
Initial candidate: 1/10, median wall 21.240 s, median env 8.342 s, 38 calls.
Accuracy tied; environment time failed. The initial held-out phases, read
values and reasons are in [the paired receipt](read-settle/heldout-gate.json).

Per-task diagnosis from phases and tool_results:

| Task | Observed outcome / cost |
|---|---|
| AccuWeather | Reached Brazil wind-flow map; no readiness cap; geographic goal still needed checking. |
| Google Finance | Read values stayed on Finance after the attempted external story click. |
| Cookpad | Read actual matching recipe search results; initial brief hit its cap. |
| Reddit | 12 calls, empty answer, 121.174 s env; repeated skeleton and pending-data failures, each followed by another full brief cap. |
| OSU | Read navigation/search material rather than a graduate CS schedule. |
| Drugs natural products | Repeated skeleton failures and duplicated caps; eventually read the Natural Product Information heading; 24.213 s env. |
| LandWatch | Explicit Access Denied; task unavailable in this run. |
| MTA | Read a real Brooklyn neighborhood-map listing. |
| Recreation.gov | Read the iOS App Store link; two pending-data failures drove env to 25.425 s. This was the only judge-a pass in both arms. |
| Mayo internships | A probe timeout followed by a missing Internship guard; final read was general health-sciences content. |

One runtime correction (`e8b4e86`), made only after both initial harnesses
finished execution:

- Keep the 5 s cap and every busy/network/300 ms quiet requirement.
- After a timeout, an immediate brief (within 1 s, same action epoch) re-probes
  once and refuses busy content. It no longer doubles each capped read's wait.
  Every explicit read still gets its full budget. New input/navigation changes
  the epoch and gives its brief the full wait.
- Check cheap marker predicates before visibility/layout. Visibility excludes
  zero-area placeholders and opacity-zero ancestors, including Loading text.
- Reuse the executor's already-observed tree to resolve the scope; invalidate
  after readiness and on detached/error probes.

Workspace: 218 passed, 13 opt-in ignored. All six headless readiness cases pass,
including hidden/opacity-zero markers, the cap, the immediate fail-closed brief,
and a new action that must still wait for 600 ms content.
Post-cap verified brief: **7.430 ms**, versus **5000.784 ms** before correction.
The first extended fixture lookup used an old Surface cache after direct test
DOM mutation; refreshing the fixture through settle fixed that test setup.
Its failed log is preserved; no second model-driven correction was made.

The retry uses seed 23 again as the requested single rerun of (b), reusing the
unchanged exact-main baseline. After this diagnosis it is an exposed regression
slice, not a new untouched held-out sample. No tuned rerun or broader accuracy
claim is made.

```sh
cargo test --workspace
uv run bench/headless_read_settle.py
cargo build --release
cargo fmt --all -- --check
git diff --check
uv run bench/run_read_settle_gate.py --pair --wait-ready heldout-branch-retry
```

The queued retry waits for an ignored local SHA256 readiness receipt. That
receipt is written only after the pushed correction, workspace tests, headless
checks and release build pass. Its ten-minute timeout begins after acquiring
Chrome, rather than counting queue time.
