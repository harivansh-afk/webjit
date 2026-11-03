# Read readiness experiment: 2026-11-03

**Decision: do not merge [PR #17](https://git.harivan.sh/harivansh-afk/browser-dom-use/pulls/17).**
The implementation and one corrective revision are pushed on `read-settle`.
The initial tuned run missed the 6/10 target and was slower than fresh main.
The corrected held-out run tied main's pass count but remained slower:
**8.29 s versus 5.53 s median executor environment time**.
Nothing from this branch was merged.

## Gate tables

These are fresh main `ae8b17b` comparisons on the user's Chrome at 19222,
one repeat each, `claude-sonnet-5-5`, unchanged `bench/judge.py`
(`claude-opus-5-5`), judge-a primary. Registry replay is disabled.
The historical tuned reference was 6/10, wall 23.709 s, env 10.524 s;
it is context rather than a replacement for the fresh baseline below.

### Tuned 10

| Arm | Judge-a pass | Median wall | Median env | Calls |
|---|---:|---:|---:|---:|
| Main ae8b17b | 4/10 | 21.53 s | 5.39 s | 30 |
| Initial read-settle | 3/10 | 27.11 s | 7.79 s | 44 |

The tuned slice was **not rerun after correction**, as requested.
The corrected runtime therefore has no measured tuned score/time.

### Seed-23 held-out 10

| Arm | Judge-a pass | Median wall | Median env | Calls |
|---|---:|---:|---:|---:|
| Main ae8b17b | 1/10 | 16.17 s | 5.53 s | 31 |
| Initial read-settle | 2/10 | 21.24 s | 8.34 s | 38 |
| Corrected read-settle | 1/10 | 20.99 s | 8.29 s | 35 |

Both initial environment comparisons failed. The single corrective retry also
failed the held-out environment gate. Its accuracy tied main; initial held-out
accuracy was **2/10** (AccuWeather and Recreation.gov passed).
The corrected retry passed only Recreation.gov.

One corrected-run judge-a response (Google Finance) was `ungraded` because of a
`JSONDecodeError`; its false verdict is retained. Fresh tuned main also retained
a BBB execution failure caused by a local model-gateway connection timeout.
No failed row or ungraded judgment was replaced. Bot/access-denied cases remain
nonpasses and are visible in the raw blocked fields and per-task judgments.

After initial held-out execution, the tasks were inspected for diagnosis.
The requested single retry reused seed 23 and the unchanged exact-main baseline.
That retry is an **exposed regression slice**, not a fresh untouched holdout.
No full-Easy, visual-WebJudge or leaderboard accuracy claim is made.

## What was built

Worktree `.worktrees/read-settle`, branch `read-settle`, from main `ae8b17b`.
The fast implementation was recovered from the speed experiment at `bf215dc`,
before its fallback. Navigation uses DOMContentLoaded, 300 ms stable main
content and pending Fetch/XHR drainage within a 2 s cap. Fast action settle is
default-on, capped at 1.5 s; its immediately repeated settle reuses the result.
The recovered surface also retains the experiment's 40 ms quad polling,
400 ms actionability deadline and conditional foregrounding.

A default-on `Surface` readiness boundary is called by all program read modes
(read/all/lines/regex), text/target guards, CLI text retrieval and model briefs.
URL-only guards do not wait. `BDU_READ_SETTLE=0` disables this new boundary.

A targeted read checks its resolved DOM subtree. Read-all checks the lowest
common ancestor of all current matches. Whole-page reads/briefs use the largest
visible main, then the largest visible article/region/form landmark, then body.
An explicit document target resolves to body. Detached targets are resolved again.
A successful readiness wait invalidates cached observations before reading.

Readiness requires no aria-busy=true (including ancestors), no visible loading
text/skeleton/placeholder, no visible spinner/progressbar, 300 ms without subtree
mutation, and drainage of CDP Fetch/XHR started since the last action.
Images and requests that predate the action do not hold this boundary.
The explicit read/guard cap is 5 s. A cap fails the program guard with its reason;
a failed brief returns only `READ NOT READY`, excluding answer-bearing shell text.

## Diagnosis and one correction

Per-task paired phases, variables, briefs, deopts, judge reasons and load averages:

- [Tuned initial receipt](read-settle/tuned-gate.json)
- [Held-out initial receipt](read-settle/heldout-gate.json)
- [Held-out corrective receipt](read-settle/heldout-retry-gate.json)
- [Complete initial tables](read-settle/tables.md)
- [Complete corrective tables](read-settle/tables-retry.md)

Tuned failures were not all readiness errors. Justice returned an unfiltered DOJ
table rather than Civil Division forms; Best Buy never applied Open-Box;
UPS omitted competitor rates; Drugs read the general flutamide page rather than
the disease interaction. BBB/BGG showed bot verification. Thumbtack's variables
contain real electrician matches, but the text judge rejected the lack of
independent observed evidence. Weather, Apple and Mayo passed.
Long candidate env tails were Thumbtack 50.359 s, Drugs 76.682 s, Best Buy 39.027 s.

Held-out diagnosis from phases and tool_results is below. Read-failure counts
refer to explicit failed read/guard outcomes, not separate brief probes.

| Site | Main / initial / retry pass | Initial / retry env | Initial / retry read failures | Retry judge-a reason |
|---|---:|---:|---:|---|
| https://www.accuweather.com/ | 0 / 1 / 0 | 7.725 / 12.394 s | 0 / 0 | There is no verified evidence that a wind flow map for Belo Horizonte was displayed. The agent navigated directly to a generic national Brazil wind-flow URL, and none of its checks have recorded results. The location and wind details in ... |
| https://www.google.com/finance/ | 0 / 0 / 0 | 5.356 / 6.725 s | 0 / 0 | judge error: JSONDecodeError |
| https://cookpad.com/ | 0 / 0 / 0 | 1.216 / 30.982 s | 0 / 4 | The action history has no observed page content confirming the claimed recipe or its ingredients. The final answer's specifics are unsupported by any recorded output, so success cannot be verified. |
| https://www.reddit.com/ | 0 / 0 / 0 | 121.174 / 24.826 s | 9 / 3 | The final answer lists recommended and popular communities from the 'Explore Communities' page instead of the top posts of all time. No post titles, scores or other top-post information were provided. The agent abandoned the r/all/top/?t... |
| https://www.osu.edu/ | 0 / 0 / 0 | 8.958 / 1.135 s | 0 / 0 | The agent only loaded the class search landing page and never searched or filtered for computer science courses at the graduate level. The page it read showed 0 results, so no graduate CS course schedule was browsed. |
| https://www.drugs.com/ | 0 / 0 / 0 | 24.213 / 19.865 s | 2 / 3 | The agent did not show that it actually browsed the natural products database. None of its commands has a recorded result, so loading the page is unconfirmed. By its own account, it could not read any product listings because the page sh... |
| https://www.landwatch.com/ | 0 / 0 / 0 | 0.801 / 1.475 s | 0 / 0 | The site returned an 'Access Denied' block page, so no farm listings for Wilkes County, NC were viewed. The lowest-priced farm listing was never identified or reported. |
| https://new.mta.info/ | 0 / 0 / 0 | 1.106 / 2.049 s | 0 / 0 | The action history contains only attempted commands, with no observed page content to confirm the Brooklyn neighborhood maps page was reached or what it listed. The final answer's details (www.mta.info URL, about 170 maps, station names)... |
| https://www.recreation.gov/ | 1 / 1 / 1 | 25.425 / 1.324 s | 2 / 0 | pass |
| https://www.mayoclinic.org/ | 0 / 0 / 0 | 15.032 / 9.858 s | 1 / 1 | The agent never searched or filtered programs by Florida location or internship type. The final answer is generic homepage content and lists no Florida internship programs. The core requirement of the task was not met. |

Initial Reddit exhausted 12 calls with no answer: env 121.174 s.
Drugs natural products spent 24.213 s env, and Recreation.gov 25.425 s.
Their traces repeatedly showed a capped read followed by a separately capped
deopt brief. Initial run-level brief phases also reached about 5 s on Cookpad,
Reddit, Drugs and Mayo. The unchanged text judge sees attempted programs and
final answers; it deliberately does not receive the diagnostic tool_results.

The single runtime correction is `e8b4e86`, applied only after **both initial
held-out harnesses finished execution**:

1. An immediate post-timeout brief (within 1 s, same action epoch) rechecks the
   same predicates once instead of repeating the 5 s polling loop. A probe itself
   remains bounded by 5 s. Busy content still fails closed. Every explicit read
   and every new action keeps its full budget.
2. Cheap marker predicates run before visibility/layout checks. Visibility
   excludes zero-area placeholders and opacity-zero ancestors, including text.
3. The executor's already-observed tree resolves the scope; detached/error
   probes and completed readiness invalidate the cache.

The corrected retry reduced Reddit env from 121.174 to 24.826 s and Recreation.gov
from 25.425 to 1.324 s. Other rows became slower, including Cookpad
(1.216 to 30.982 s). Model programs and site state varied; these per-task changes
do not establish a general speedup. Median env remained **8.2915 s**, above main.

## Verification

- `cargo test --workspace`: 218 passed, 13 opt-in ignored.
- Six explicit disposable-headless readiness cases passed: 600 ms route data,
  visible skeleton replacement, aria-busy toggling, permanent progressbar cap,
  scoped hidden/opacity-zero markers, and read-all spanning landmarks.
- The cap case also verifies that an immediate verified brief rejects the busy
  shell quickly and that a new action still waits for 600 ms content.
  Post-cap verified brief: **7.430 ms**, versus **5000.784 ms** before correction.
- The existing below-fold coordinate regression passed on the restored fast path.
- Rust formatting and diff whitespace checks pass.

The first extended corrective fixture used a cached tree after mutating the DOM
outside Surface. A settle refreshed that test setup; its failed log is preserved
in [the fixture failure](read-settle/headless-correction-fixture-failure.txt).
No additional model-driven correction was made.

Earlier, fake/static-surface tests caught redundant observations from a no-op
readiness hook. The API now returns whether observations need refresh.
An in-flight release build across that API edit saw mixed sources and failed;
the subsequent complete build, not that attempt, supplied the initial candidate.
Build and workspace logs are retained beside the headless evidence.

The process-only benchmark pins its original JS to `d6ec266`.
At 10,000 simple DOM nodes the final probe measured median 2.9 ms versus
88.2 ms for the original; this is not a real-site accuracy or latency claim.
[Actual corrective probe measurements](read-settle/probe-cost-correction.json).
The earlier filter-only experiment is [preserved separately](read-settle/probe-cost.json).

## Measurement, sampling and cleanup

Every real-site harness and its cleanup was inside
`flock /tmp/bdu-chrome-19222.lock`. The held-out pair shared one outer lease;
its logged inner harness commands inherit that lease. The first supervisor was
replaced while its initial held-out acquisition was still blocked: it created
no rows. The single retry had its own queued outer lease and waited for a
SHA256 readiness receipt written after the pushed correction and passing checks.

The harness records literal `/proc/loadavg` at the start/end of **every row**.
Executor `env_ms` is unchanged. First navigation/settle, connection, run-level
briefs and close have separate `bdu.phases`; wall time includes them.
Chrome queue time and harness cleanup remain outside measured wall/env.
No high-load rows were discarded. A Chromium build shared the host.

Sampling used the pinned Stagehand mirror from `bench/omw.py`, the official
`level` field case-folded to easy, all 30 tuned IDs excluded, sorted task IDs,
then `random.Random(23).sample(pool, 10)`. The pool had 73 tasks.
Reference length was metadata, not the eligibility rule.
Source SHA256, exclusions and sampled IDs: [sampling receipt](read-settle/sampling.json).
Tasks: `bench/omw-easy-heldout-23.json`.

Aggregate page counts fluctuated on initial runs; they are not proof of close
success because the pre-existing CLI close ignores CDP close errors.
The retry independently verified **all 10 recorded session targets closed**,
outside measured time. A final locked opener-lineage audit found no remaining
target attributable to those 10 roots. Earlier popup ownership cannot be
reconstructed from aggregate counts. [Cleanup receipt](read-settle/cleanup.json).
Temporary headless profiles were removed by their runners. No VM or snapshot
was created.

## Exact commands

Read first, from the repo root:

```sh
cat docs/OVERNIGHT.md
sed -n '746,980p' docs/evidence/speed-realsites.md
git worktree add .worktrees/read-settle -b read-settle main
```

From the assigned worktree (each implementation commit was pushed before tests):

```sh
uv run bench/sample_read_settle.py
mkdir -p .baseline-main
git archive ae8b17b | tar -x -C .baseline-main
CARGO_TARGET_DIR="$PWD/target-baseline" cargo build --release --manifest-path .baseline-main/Cargo.toml
cargo build --release
cargo test --workspace
uv run bench/headless_read_settle.py
uv run bench/headless_speed.py
cargo fmt --all -- --check
git diff --check
uv run bench/run_read_settle_gate.py
uv run bench/run_read_settle_gate.py --pair heldout-main heldout-branch
uv run bench/read_probe_cost.py
```

After the one correction, verification was repeated as appropriate:

```sh
cargo test --workspace
uv run bench/headless_read_settle.py
cargo build --release
cargo fmt --all -- --check
git diff --check
uv run bench/run_read_settle_gate.py --pair --wait-ready heldout-branch-retry
uv run bench/read_probe_cost.py --corrected
flock /tmp/bdu-chrome-19222.lock uv run bench/cleanup_read_settle_tabs.py
uv run bench/read_settle_report.py
uv run bench/read_settle_report.py --retry
```

The retry command was queued before its binary was ready. After checks/build
passed, this ignored readiness receipt released it (the queue never ran the old
binary):

```sh
uv run - <<'PYCODE'
import hashlib, json, subprocess
from pathlib import Path
Path(".read-settle-retry-ready.json").write_text(json.dumps(dict(
    sha256=hashlib.sha256(Path("target/release/bdu").read_bytes()).hexdigest(),
    commit=subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
    runtime_commit="e8b4e86", workspace_pass=218, headless_pass=6
), indent=2) + "\n")
PYCODE
```

The gate runner sets `ANTHROPIC_MODEL=claude-sonnet-5-5`,
`BDU_MODEL=claude-sonnet-5-5`, `BDU_CDP=http://127.0.0.1:19222`,
`BDU_SESSION=read-settle-gate`, `BDU_NO_REGISTRY=1`, and unsets policy,
prompt/language and engine overrides. Auth stays in the environment.
Every exact inner harness/judge command and binary SHA256 is recorded in
`read-settle/*-commands.txt` and `*-binary.json`; paired outer commands have
separate receipts. All five raw and judged JSONL pairs are under
`bench/results/read-settle-*.jsonl`. Console logs are retained beside this file.

PR was created with `tea pr create --login harivan --repo
harivansh-afk/browser-dom-use --head read-settle --base main` and the title
“Wait for ready content at reads while keeping fast actions”.
It remains open and explicitly marked not to merge.
