# Native readiness gate — 2026-11-03

**Do not merge: the latency condition failed.** Readiness reduced re-entries and
empty/loading read traces, with judge B unchanged, but added 2.544 s to median
environment time. The allowed increase was 1 s. Judge A also fell by one task.

| Metric | Main native | Readiness native | Condition |
| --- | ---: | ---: | --- |
| Tasks | 10 | 10 | Same checked-in easy tasks |
| Re-entries | 62 | 52 | Fewer: pass |
| Empty/loading read traces | 2 | 1 | Diagnostic |
| Judge A | 6/10 | 5/10 | Diagnostic: regressed |
| Judge B | 4/10 | 4/10 | Not lower: pass |
| Median wall | 28.269 s | 28.404 s | Diagnostic |
| Median environment | 3.5625 s | 6.1060 s | At most 4.5625 s: **fail** |
| Ineligible | 1 | 1 | Same BoardGameGeek access wall |
| Incomplete agent runs | 2 | 2 | Counted as failures |
| Judge errors | 0 | 0 | Both judge scripts exited 0 |

On eligible tasks, A is 6/9 versus 5/9 and B is 4/9 versus 4/9.
The table's judge denominators retain all ten tasks so the gate uses a fixed
set. This is one regression pass per arm on a known ten-task slice, not a
held-out accuracy result. Browser profile state and live sites were not reset
between arms; model and judge sampling remain sources of variance.

## Implementation

Only the native engine's settle changes. After the first `Agent.waitStable`,
the navigation fence waits for main-frame load or DCL plus 300 ms quiet, capped
at 2 s. It then requires document complete (bounded at 2 s), drains Fetch/XHR
started since the action (1.5 s cap), and always runs a final native wait with a
500 ms timeout. Request completion/failure ends pending Fetch/XHR; a cache
notification alone does not. Late requests, document replacement, lost events,
and any capped stage cannot produce a positive quiet result. The existing
one-shot outcome retention from PR #24 remains intact.

Both engines use a separate explicit-read hook for DSL/Python `read`,
`read all`, `read lines`, text/target guards, and CLI text reads. Empty content,
ARIA busy content, and spinner/loading-only content wait on subtree mutations
for a shared 3 s deadline. Subtree replacement also wakes lookup. Missing AX
targets use the main DOM subtree as the readiness probe. Lookups re-run on a
fresh snapshot; normal resolver messages remain on missing targets. Existing
targets that stay busy fail as a lookup. `BDU_READ_READY=0` disables the hook.
Stock action settling is unchanged. No `chromium/` files changed.

## Mechanism verification

No model calls: private build-3 headless Chrome on **19239**, tested once with
`BDU_ENGINE=agent` and once with `BDU_ENGINE=cdp`. Both pass the fixture covering:

- A streaming document whose content arrives after 600 ms.
- Main/list reads, all/lines reads and text/target guards with content arriving
  600 ms after settle, even with unrelated navigation text already present.
- A list rendered from a delayed XHR after a button click.
- Content arriving within the surface's 500 ms snapshot cache window.
- An unresolved progressbar: lookup fails at the shared 3 s cap.

The cache-window regression failed on `f0301d9` and passed after `ca9990b`.
Workspace tests, strict Clippy, formatting and diff checks pass. The disposable
headless browser and its profile were removed. The benchmark browser stays up.

## Provenance and commands

Main binary: `f02398269b74cc3c6fbb3635225c6ce48613f82a` (later than `75bc69b`).
Readiness binary: `ca9990b` (later changes only add evidence).
Both use build 3 at **http://127.0.0.1:19225**, forced native engine,
`claude-sonnet-5-5`, registry disabled, one full pass of the same tasks, and the
main harness's per-port lock. Judge: `bench/judge.py`, `claude-opus-5-5`.
Port 19222 was never driven. Binary SHA256s are in every archived result row:

- Main: `b0ef711f95ff98ffde50d901001a413a232439882b81fa8b77c85190eb333b64`
- Readiness: `9564b3324bce4e729886fb109680401d9596039031a571c7515bbb79a69c7640`

An initial four-task partial branch arm was stopped after discovering the
cache-window race. It is excluded entirely; the final branch arm restarted all
ten tasks with a newly frozen binary. That partial is retained locally at
`/tmp/native-readiness-gate/superseded-partial.jsonl`.

Run from the `native-readiness` worktree (credentials inherited from the
environment; never printed):

```sh
# Freeze main from a source archive; main checkout remains on main.
mkdir -p /tmp/native-readiness-main /tmp/native-readiness-gate
git archive f023982 | tar -x -C /tmp/native-readiness-main
cargo build --release --manifest-path /tmp/native-readiness-main/Cargo.toml --target-dir /home/rathi/Documents/Git/browser-dom-use/target
cp /home/rathi/Documents/Git/browser-dom-use/target/release/bdu /tmp/native-readiness-gate/main-bdu

# Tests require a disposable headless build-3 Chrome with Agent enabled at 19239.
BDU_CDP=http://127.0.0.1:19239 BDU_ENGINE=agent cargo test -p bdu --bin bdu readiness_tests -- --ignored --nocapture
BDU_CDP=http://127.0.0.1:19239 BDU_ENGINE=cdp cargo test -p bdu --bin bdu readiness_tests -- --ignored --nocapture
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
git diff --check
cargo build --release
cp target/release/bdu /tmp/native-readiness-gate/readiness-bdu

BDU_CDP=http://127.0.0.1:19225 BDU_ENGINE=agent BDU_NO_REGISTRY=1 BDU_SESSION=native-readiness-main ANTHROPIC_MODEL=claude-sonnet-5-5 uv run bench/harness.py --tasks-file bench/omw-tasks.json --levels easy --arms bdu --repeats 1 --bdu /tmp/native-readiness-gate/main-bdu --results /tmp/native-readiness-gate/main.jsonl
BDU_CDP=http://127.0.0.1:19225 BDU_ENGINE=agent BDU_READ_READY=1 BDU_NO_REGISTRY=1 BDU_SESSION=native-readiness-branch ANTHROPIC_MODEL=claude-sonnet-5-5 uv run bench/harness.py --tasks-file bench/omw-tasks.json --levels easy --arms bdu --repeats 1 --bdu /tmp/native-readiness-gate/readiness-bdu --results /tmp/native-readiness-gate/readiness.jsonl
uv run bench/judge.py /tmp/native-readiness-gate/main.jsonl
uv run bench/judge.py /tmp/native-readiness-gate/readiness.jsonl
uv run --python 3.12 python docs/evidence/native-readiness/summarize.py docs/evidence/native-readiness/main.judged.jsonl.gz docs/evidence/native-readiness/readiness.judged.jsonl.gz
```

The private Chrome fixture was launched with:

```sh
/nix/store/xbxz077kh6zk5hkxi0qalnba3b2bv8zv-chromium-149.0.7827.114/bin/chromium --headless --ozone-platform=headless --password-store=basic --no-first-run --no-default-browser-check --remote-debugging-address=127.0.0.1 --remote-debugging-port=19239 --user-data-dir=/tmp/bdu-native-readiness-chrome --enable-agent-protocol about:blank
```

## Trace metrics and retained evidence

Re-entries count **every** trace entry with `returned_to_model=true`.
Empty/loading counts are per trace: a variable assigned by a `read` in that
program is empty/loading-only, or a read-stage lookup reports no elements of
that role on the page. Cumulative `(none)` before any read and action-stage
lookup failures are excluded. These are conservative text diagnostics, bounded
by the recorded/truncated trace; they are not the older 83-task run's metric.
The exact implementation is [summarize.py](native-readiness/summarize.py).

Full judged rows retain original run metrics, traces and both verdicts:
[main](native-readiness/main.judged.jsonl.gz),
[readiness](native-readiness/readiness.judged.jsonl.gz).
[Summary JSON](native-readiness/summary.json) includes per-task metrics and
judge statuses. Both archives passed a credential scan before staging.

Each cell below is main / readiness. Verdicts: 1 pass, 0 fail.

| Task | Re-entries | Judge A | Judge B | Environment s |
| --- | ---: | ---: | ---: | ---: |
| `828c2d98616a9478d5864d847d5a1b28` | 9 / 5 | 1 / 1 | 1 / 1 | 8.623 / 8.521 |
| `3ec0f6138d37fadcb989347a6088ec45` | 2 / 2 | 0 / 0 | 0 / 0 | 0.506 / 0.556 |
| `99daaed9a83c266341d28aa40067d376` | 11 / 11 | 0 / 0 | 0 / 0 | 3.526 / 7.013 |
| `2207bb4f21786690cfed20b37253fb8b` | 2 / 0 | 1 / 1 | 1 / 1 | 3.599 / 2.109 |
| `2532fd402d3c741b79894e6ff2269f53` | 2 / 4 | 1 / 1 | 1 / 1 | 9.081 / 17.410 |
| `c3307a70bb12ebf56cc9ec926b368f15` | 2 / 4 | 0 / 1 | 0 / 0 | 1.837 / 5.199 |
| `271b36efd4346721b5542488ff997042` | 11 / 6 | 1 / 0 | 1 / 0 | 10.672 / 21.087 |
| `92160852a6bbbc165cee4e14ab0b1d59` | 10 / 8 | 1 / 0 | 0 / 0 | 14.964 / 12.693 |
| `d71be72aa25c3eab8eea47a0e60382e2` | 11 / 11 | 0 / 0 | 0 / 0 | 1.736 / 2.126 |
| `23204728192da9f73197a613d9681c18` | 2 / 1 | 1 / 1 | 0 / 1 | 1.423 / 4.553 |
