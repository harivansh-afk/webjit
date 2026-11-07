# Replay-gate verification

Worktree: `.worktrees/replay-gates`, based on `92e3087f`. Original benchmark logs and XDG state were read-only; verification used fresh state under this worktree's `.local/` and disposable stock Chromium, never port 19222.

## Behavior

- A complete successful fetch can ground its answer independently of unrelated page chrome. The empty `unverified:` failure was a separate whole-page blocker check, reproduced by a forum page mentioning “captcha.” Actual blocker failures now name the blocker; missing proof has its own message.
- DOM write identity uses the control's role/name and form association (including submission destination/method), instead of hashing the whole accessibility tree. Requested values and observed effects still have contracts. Explicit slot bindings update complete literal values and URL path/query components. Changed form destinations and unbound changed requests still fail before dispatch. Older hashed write contracts need a fresh recording.
- Resolved HTTP(S) link clicks are navigation and have no write contract, so catalogue title slots can change. Fills, selections, key actions and other control clicks remain guarded; arbitrary JavaScript remains unclassified.
- Page-generated POSTs remain observable but do not classify navigation or link clicks as writes. Program fetches use their runtime method/GraphQL classification, not the permission flag alone.

## Verification commands

From the worktree, with `CARGO_TARGET_DIR=$PWD/.local/build-cache` (an isolated copy of the existing build cache):

```sh
cargo build --release
cargo test --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
.local/build-cache/release/deps/conformance-d68cb0e9a52685f8 replay_gate --ignored --test-threads=1
.local/build-cache/release/deps/write_replay-ae1e101ebcd21178 --ignored --test-threads=1
git diff --check
```

The four `replay_gate_*` tests use only the loopback fixture server. They cover fetched JSON-list grounding, fill/submit with changing unrelated text and autocomplete IDs (including a new slot), a link click with a new title slot, and an on-load POST. The POST test explicitly enables network recording and asserts the POST was observed. Chromium tests remain ignored in the default suite and are run explicitly above.

The release build passed. The workspace release suite passed **501 tests**, with **148 ignored** and no failures. Clippy with warnings denied, formatting and `git diff --check` passed. The explicit conformance run passed **4/4**; the changed-form refusal test passed **1/1**, confirming two submissions and no third submission after the form destination changed. The ignored test executables above were produced by the workspace release test build.

Baseline failures were preserved in `.local/regressions-red-final.log` (fetch, fill, link) and `.local/post-regression-red.log` (the corrected POST fixture with recording enabled). The POST baseline reported `writes: ["navigate"]` while observing `non_get_request: true`; the fixed run still observed that request and reported no writes. Fixed results are in `.local/regressions-green.log`. Some fixture CLI stop calls exceeded the harness's five-second cleanup limit; the existing fallback successfully stopped their owned browsers.

The new form-association lookup adds one mock tree read. The existing executor test's expected count was updated from seven to eight; its checks that every read sees the post-fill value still pass.

## Live protocol

The exact Discourse, GitHub tags, Wikipedia and Books programs from the supplied report were recorded once in fresh `.local/live-jit/` state with network recording enabled (`WEBJIT_JIT=1`). Each command has its argv, stdout, stderr, exit code, elapsed wall time and parsed result saved under that directory. The runner is `.local/live.py`.

Each explicit cohort uses five invocations of:

```sh
webjit --json --session SITE do --reuse ID --task TASK
# Wikipedia adds --confirm-writes.
# New-slot cohorts add --args '{"p1":"Platypus"}' or '{"p1":"Soumission"}'.
```

Each automatic cohort uses five invocations of:

```sh
webjit --json --session SITE look URL --task TASK
```

A pass requires an actual successful replay; an observation or an incomplete result is not counted. Timings use the returned `wall_s`, with subprocess elapsed time reported separately where no replay result exists. These are warm browser runs on a shared host with substantial concurrent build load, not controlled performance comparisons.

Wikipedia is intentionally classified as fill/submit. Its automatic path cannot execute saved writes under the existing policy; explicit reuse includes `--confirm-writes`.

## Final live results

| Program | Explicit replay | Median `wall_s` | Automatic replay | Median `wall_s` of completed replays | Automatic median subprocess seconds, all five attempts |
|---|---:|---:|---:|---:|---:|
| Discourse newest topics | 5/5 | 11.394891 | 4/5 | 11.714254 | 12.021701 |
| GitHub Rust tags | 5/5 | 5.676603 | 5/5 | 4.126721 | 4.250704 |
| Wikipedia Aardvark | 5/5 | 18.362525 | 0/5 | — | 1.497956 |
| Wikipedia p1=Platypus | 5/5 | 19.763232 | 0/5 | — | 1.611137 |
| Books p1=Soumission | 5/5 | 1.947867 | 5/5 | 1.865104 | 1.950772 |

All **25 explicit replays passed**, with empty unverified lists. The changed-slot answers landed on `/wiki/Platypus` and `/catalogue/soumission_998/index.html`; Soumission returned `£50.10`.

The 5/5 target was **not met on every automatic path**:

- `discourse-auto-1` returned `kind: incomplete`, `reason: budget`: `Ops::observe` wraps automatic replay in the existing 15-second `HOST_CALL` observation limit. It supplied no `wall_s`; the four completed replays are the population for that column's median. This was not a grounding or write-contract failure. The other four automatic Discourse replays passed.
- Both Wikipedia automatic cohorts returned ordinary page observations, not replays. `program::replay` declines any capability with writes, and both programs correctly retain `fill, submit`. Explicit invocations passed with `--confirm-writes`. Changing that authorization policy is outside these four fixes.

No reported replay failure named any of the four repaired gates. The automatic observation deadline remains unchanged. Legacy capabilities should be re-recorded to replace their hashed write contracts and stale write classifications.

The final owned browser stop returned `running: false`. Logs and exact argv are in `.local/live-jit/*.json`; `.local/live.py` supplies the repeatable runner. No push, merge or PR was performed.
