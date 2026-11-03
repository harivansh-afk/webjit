# chromium-agent

Chromium 149.0.7827.114 with a Chrome-layer CDP `Agent` domain that calls the
existing renderer actor. Enable with `--enable-agent-protocol`; bdu opts in with
`BDU_ENGINE=agent`. The regular engine remains the default.

## Current verification

The patch applies to the nixpkgs 149 source. Chromium's own protocol generator
accepts the PDL and produces matching C++ backend signatures. Rust formatting,
strict Clippy, workspace tests (including three actor transport tests), and the
release bdu build pass. The repaired handler also passes an actual targeted Nix
compilation (`nix build .#chromium-agent-syntax -L --out-link result-agent-syntax`,
exit 0, completed 2026-11-03 00:50 UTC). It compiles 11,913 prerequisite steps
instead of linking the 56,367-step browser. Evidence is in
`results/handler-check.json`; the 94 KiB compiled object is
`/nix/store/xy2s9avh6129x68dhgbbl1nsgyxbkdij-chromium-agent-handler-check-149.0.7827.114/agent_handler.o`.

<!-- build:start -->
Pipeline stage: `verificationFailed`. Nix build succeeded in 9366 seconds; binary: `/nix/store/fghi2f4qwqd9x1f9a964mchx2bizc6kk-chromium-149.0.7827.114/bin/chromium`. Runtime acceptance is incomplete.
<!-- build:end -->

Stock Chrome 149 at port 19222 returned 1,185 bytes of annotated page content from
an owned disposable fixture (`results/stock-acceptance.json`). This confirms the
existing command on stock; confirmation on the patched binary is still pending.

## Build

The flake uses a separate `chromium-nixpkgs` input pinned to
`3e41b24abd260e8f71dbe2f5737d24122f972158`, the host's Chromium 149 revision.
The existing bdu nixpkgs input is unchanged. `default.nix` overrides the inner
`mkChromiumDerivation` through `newScope`, appends the patch to its existing
patches, and retains nixpkgs' runtime and sandbox wrapper.

```sh
# Cheap check: generate headers and compile the real handler translation unit.
nix build .#chromium-agent-syntax -L --out-link result-agent-syntax
nix build .#chromium-agent -L --keep-going 2>&1 | tee /tmp/chromium-agent-build-2.log
# Or run chromium/build.sh under nohup in a detached session.
```

`build.sh` records start/end UTC, build commit, elapsed seconds, exit code and
successful output in `/tmp/chromium-agent-build.{started,finished,commit,seconds,exit,output}`.
Rebuild 2 uses the prefix `/tmp/chromium-agent-build-2` for the log, PID, and
status files. `bash chromium/build.sh /tmp/chromium-agent-build-2` selects that
prefix; `uv run chromium/after-build.py --build-prefix /tmp/chromium-agent-build-2`
waits for that attempt only. The original log and 7,768-second failure record
remain intact. Full builds also compile `agent_handler.o` first, before the
remaining Chromium objects.

The first build failed at `/tmp/chromium-agent-build.log:92883` with
`no member named 'ActionResultCodeToString' in namespace 'actor::mojom'`, in
`AgentHandler::OnInvoked` (handler line 255). The generated enum helper is not
publicly declared. The fix includes `base/strings/to_string.h` and uses
`base::ToString(result->code)`, matching Chromium's own `actor/action_result.cc`.
The cheap check uses the actual nixpkgs compiler flags and generated headers,
not a substitute header or a standalone mock.
Expected outputs (evaluated derivations; **not completed binaries**):

- Wrapper: `/nix/store/fghi2f4qwqd9x1f9a964mchx2bizc6kk-chromium-149.0.7827.114/bin/chromium`
- Inner binary: `/nix/store/rizrvn522bff6ibw13y1zjrczfaha4k7-chromium-unwrapped-149.0.7827.114/libexec/chromium/chromium`

Source acquisition used `nix build nixpkgs#chromium.browser.chromiumDeps.src
--no-link --print-out-paths` (this nixpkgs revision has no `.browser.src`). The
1.3 GiB cached source archive is
`/nix/store/zj85ml9i1ygn4cvslp73a0718ijc5al1-source.tar.zstd`, extracted once to
`/home/rathi/chromium-src`. That copy is unmodified. No global config was changed.

## Protocol and patch surface

`Agent.invoke` accepts exactly one target (`nodeId`, a DOM backend node id, or
integer `x,y` in local-root widget DIPs) and one action:

```json
{"nodeId":42,"action":{"click":{"button":"left","count":1}}}
{"nodeId":43,"action":{"type":{"text":"hello","mode":"replace","submit":false}}}
{"nodeId":44,"action":{"select":{"value":"b"}}}
{"x":100,"y":100,"action":{"scroll":{"dx":0,"dy":500}}}
{"nodeId":42,"action":{"dragAndRelease":{"nodeId":45}}}
{"x":100,"y":100,"action":{"mouseMove":{}}}
```

Type modes: `replace`, `prepend`, `append`. Click supports left/right and one/two
clicks. Scroll supports one nonzero axis per invocation, matching the actor;
diagonal and zero scrolls return invalid parameters. Drag destination uses the
same nodeId or x,y shape. Optional `frameId` is the CDP frame id, restricted to the
target tab's primary frame tree and routed to its renderer local root. Cross
process frames require the caller to supply frameId; bdu's existing ref model is
unchanged. No browser-side DOM click or injected input fallback is used.

The actor performs its existing target resolution, hit testing and revalidation.
In 149, its TOCTOU failure feature defaults off; the opt-in switch is propagated
to renderers and enables those existing failures. Optional
`observedTarget: {nodeId, bounds?: {x,y,width,height}}` supplies observation-time
identity/geometry. Without it, node actions still check live occlusion, but
coordinate actions have no observation identity to compare. Upstream geometry
mismatch checks still only journal their findings; this patch does not claim
stronger geometry validation than the actor implements.

Response: `{result,message,effect}`. `result` is the actual ActionResultCode name
(e.g. `kOk`, `kInvalidDomNodeId`); effect preserves
`requiresPageStabilization` and optional `executionEndTime` (monotonic seconds).
Script tools are outside this domain. bdu treats every non-kOk result as an error.
One outstanding invoke/wait is allowed per session; invocation has a 30-second
browser watchdog, cancels on timeout/session destruction, and reports renderer
disconnection. This interface should be used on tabs owned by the CDP client;
Chrome's renderer monitor is shared with the in-tree actor.

`Agent.waitStable {timeoutMs}` uses `CreatePageStabilityMonitor` and
`NotifyWhenStable`, with paint support, arming before an invoked action.
`timeoutMs` is a browser deadline (1..120000). Reasons are `monitorCompleted`,
`timeout`, `frameGone`. **The upstream void completion includes renderer timeout
and navigation, so monitorCompleted is not proof of strict quiescence.** The
actor races paint stability with network/main-thread idle; it does not require
all three. Upstream's minimum wait is **1 second**. In a browser explicitly launched
with `--enable-agent-protocol`, this patch removes that artificial minimum (zero);
all stability signals and the 4-second renderer timeout are retained. This also
applies to in-tree actor calls in the opt-in browser. Ordinary browsers keep the
upstream minimum. Under-20-ms quiet-page completion remains a measured target,
not a guarantee. Background delivery still requires
runtime verification; no input-delivery code is patched.

There is no `Agent.getPageContent` alias; use `Page.getAnnotatedPageContent`.
Trusted CDP clients and the switch are required for the new domain. The domain
is added to Chrome's protocol generation; the content-layer `/json/protocol`
schema may not advertise it, so bdu uses explicit opt-in rather than discovery.

Patch surface: **10 upstream files, +444/-3 lines** (`git apply --numstat`):

| Upstream file | Added | Removed |
| --- | ---: | ---: |
| chrome/browser/chrome_content_browser_client.cc | 1 | 0 |
| chrome/browser/devtools/BUILD.gn | 8 | 0 |
| chrome/browser/devtools/chrome_devtools_session.cc | 6 | 0 |
| chrome/browser/devtools/chrome_devtools_session.h | 2 | 0 |
| chrome/browser/devtools/inspector_protocol_config.json | 5 | 0 |
| chrome/browser/devtools/protocol/agent.pdl | 36 | 0 |
| chrome/browser/devtools/protocol/agent_handler.cc | 315 | 0 |
| chrome/browser/devtools/protocol/agent_handler.h | 57 | 0 |
| chrome/renderer/actor/page_stability_monitor_delegate.cc | 7 | 0 |
| chrome/renderer/actor/tool_base.cc | 7 | 3 |

## Runtime and measurements

```sh
./result/bin/chromium --headless --remote-debugging-port=19231 \
  --user-data-dir=/tmp/chromium-agent-profile --enable-agent-protocol about:blank
uv run chromium/verify.py
BDU_ENGINE=agent BDU_CDP=http://127.0.0.1:19231 BDU_NO_REGISTRY=1 \
  target/release/bdu --json open https://the-internet.herokuapp.com/dropdown
BDU_ENGINE=agent BDU_CDP=http://127.0.0.1:19231 BDU_NO_REGISTRY=1 \
  target/release/bdu --json snapshot -i
# Use a ref from the snapshot for click/fill/select one-shot checks.
uv run chromium/compare.py --engine stock
uv run chromium/compare.py --engine agent
cargo run --release -p bdu-settle --example latency > chromium/results/stock-latency.json
BDU_ENGINE=agent BDU_CDP=http://127.0.0.1:19231 \
  cargo run --release -p bdu-settle --example latency > chromium/results/agent-latency.json
uv run chromium/report.py
```

The comparison runner sets `ANTHROPIC_MODEL=claude-sonnet-5-5`,
`BDU_MODEL_FAST=claude-sonnet-5-5`, and `BDU_NO_REGISTRY=1`, isolates each task's
session, and closes owned tabs. Results append durably and resume by task ID.
Use a fresh output file to rerun a task. It never loads or prints secrets.

<!-- results:start -->
One run per task, Sonnet 5.5, registry disabled. Pass requires bdu success and every expected answer fragment (same criterion as bench/harness.py). These are model-dependent samples, not statistical estimates.

| Task | Stock pass | Stock wall s | Stock env ms | Agent pass | Agent wall s | Agent env ms |
| --- | --- | ---: | ---: | --- | ---: | ---: |
| dropdown | PASS | 4.462 | 522 | pending | — | — |
| checkboxes | PASS | 6.426 | 802 | pending | — | — |
| form-multi | PASS | 7.943 | 881 | pending | — | — |
| add-remove | PASS | 9.426 | 976 | pending | — | — |
| dynamic-loading | PASS | 7.474 | 3012 | pending | — | — |
| httpbin-form | PASS | 70.825 | 623 | pending | — | — |
| hn-top | PASS | 16.939 | 4983 | pending | — | — |
| books-next | PASS | 4.496 | 723 | pending | — | — |

Settle latency uses 20 samples per condition on a disposable fixture, the actual `bdu_settle::Settler`, and the same action mark that `ChromeSurface::settle` applies. Timing excludes click dispatch and connection setup.

| Engine | Already quiet median ms | After click median ms |
| --- | ---: | ---: |
| stock | 220.348 | 219.272 |
| agent | pending | pending |
<!-- results:end -->

The detached `after-build.py` runner waits for Nix, launches only the resulting
headless browser, checks native CDP and bdu one-shot actions, measures settle, and
runs the agent half of the comparison. It records `results/pipeline.json`, stops
the browser it starts, refreshes this report, and commits/pushes generated evidence
only if the branch and HEAD have not changed during the wait. Its process log is
`/tmp/chromium-agent-after-build-2.log`. A failed acceptance check stops the model
comparison; inspect the status before rerunning. Immediately before model runs,
the runner checks the Heroku dropdown URL. If unavailable, it defers the five
Heroku tasks and runs a fresh stock/agent comparison on `hn-top`, `books-next`,
`wiki-search`, `ddg-search`, and `github-prs`, recorded in separate
`results/non-heroku-{stock,agent}.jsonl` files. The comparison runner also accepts
an explicit `--tasks id,id,...` list.

## Local checks

Run after committing/pushing changes:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release
patch --dry-run -p1 -d /home/rathi/chromium-src < chromium/patches/0001-agent-cdp-domain.patch
```

The protocol generator was additionally run with `use_embedder_types=true` using
Chromium's `third_party/inspector_protocol/code_generator.py`, the new PDL and the
Agent entry in `inspector_protocol_config.json`. Its outputs are ignored under
`.generated/`; editable scratch patch copies are ignored under `.patch-src/`.
