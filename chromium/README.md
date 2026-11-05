# chromium-agent

## Fused Agent.act runtime acceptance (2026-11-03)

Patch 0002 applied cleanly over 0001 in `/home/rathi/chromium-build/src`.
The incremental build passed in **104.54 s wall time** (233.29 s user,
26.11 s system), **37 Ninja steps**, using the sibling's unchanged captured
Nix dev environment and `./chromium/dev-build.sh`. PDL/config edits regenerate
protocol headers, rebuilding DevTools consumers, session/browser integration and
debugger API in addition to the handler; archives and the ThinLTO Chrome relink
follow. It did not rebuild the full 56,436-step tree. Exact output is in
`results/incremental-act-build.log`; command and patch hash are in
`results/incremental-act.json`.

The dev binary `/home/rathi/chromium-build/src/out/Release/chrome` passed native
and fused acceptance on a fresh headless profile at **19231**. Nine consecutive
`Agent.act` calls on one hidden fixture session covered five trusted clicks,
repeated typing, selection, and navigation. Every single reply contained
`result=kOk`, message, effect, final URL, nonempty full APC, native stability and
navigation outcomes. Independent DOM readbacks verified `isTrusted=true`, hidden
delivery and action effects; APC contained post-click and destination text.
Two subsequent waits on the same session also passed.

Five samples per method/page; medians measure the CDP call(s), including reply
transfer. Both methods use the same target, action and persistent session on each
page; order alternates. Preparation (node lookup and native wait) and independent
DOM checks are outside timing. The fixture button changes text; the live
example.com paragraph receives a trusted click without navigating. These are
local process measurements, not model or accuracy benchmarks. The three-message
path does not include the fused navigation fence.

| Page (hidden) | Agent.act median ms | invoke + waitStable + APC median ms | Trusted / nonempty APC |
| --- | ---: | ---: | --- |
| Owned fixture button | 13.463 | 14.727 | 5/5 each method |
| https://example.com/ paragraph | 13.938 | 14.626 | 5/5 each method |

All 20 timed actions were trusted and hidden with nonempty APC; every fused reply
matched the independently read final URL. Fixture APC was 1081 bytes and live APC
3060 bytes. Complete timed replies (including APC) and raw samples are in
`results/incremental-act-acceptance.json`. The owned browser was stopped, its
profile removed, and 19231 is available. Ports 19222 and 19223 were not accessed.

Two setup/test failures were resolved without changing the Chromium patches:
the raw Nix ELF initially trapped in `SetuidSandboxHost::GetSandboxBinaryPath`
because it lacked `CHROME_DEVEL_SANDBOX`; the launcher now supplies the packaged
wrapper's value with sandboxing retained. The live-page check initially assumed
an h1, which example.com no longer has; it now clicks the actual paragraph.
Partial failure evidence is retained in `results/incremental-act-first-*.json`.

Rebased onto main `70192c3`, retaining its build-3 default, native engine selection
and capped-settle handling. Validation commands:

```sh
uv run chromium/incremental-act.py --accept-only
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
git diff --check
```

Workspace tests: 239 passed, 9 explicitly ignored; native/fused browser
acceptance ran separately. The store/default browser remains build 3 (0001 only);
this verifies 0002 in the dev tree, not a new Nix release or promotion. PR #4
remains open. See [incremental.md](incremental.md) for the exact handler edit,
rebuild and acceptance loop; the sibling's unchanged dev script is retained here.


<!-- overnight:start -->
## Overnight native-path work (2026-11-03)

Build 3: `complete`; log `/tmp/chromium-agent-build-3.log`.
Nix exit `0`, wall time **11477 s**.
Native acceptance passed: repeated waits and repeated actions use one persistent session; hidden click/type/select, stale/occluded target rejection and patched APC all passed.
Morning switch binary: `/nix/store/xbxz077kh6zk5hkxi0qalnba3b2bv8zv-chromium-149.0.7827.114/bin/chromium` (native-accepted build 3).

Patch 0002 handler compile: `passed`; log `/tmp/chromium-agent-act-syntax.log`.
Compile exit `0`; object `/nix/store/3sd5sbs4rshgphi219zhs3h333944zwr-chromium-agent-handler-check-149.0.7827.114/agent_handler.o`.
Build 4: `notStarted: build 3 native acceptance was after 05:30 UTC`. The gate is build-3 native acceptance before **05:30 UTC (Spark time)**, plus a passing 0002 compile check.

Agent settle now performs native wait, an event-driven navigation fence, then native wait again when navigation was observed. The fence accepts main-frame load, same-document navigation, or DOMContentLoaded plus 300 ms without page/network activity. It caps at 2 s and reports a cap as `stable=false`. It does not inject the old settle script.

Controlled navigation regression passed: fast navigation returned complete; a 3.5 s streaming document hit the 2 s barrier cap at 2000.6 ms and returned `quiet=false` while still loading. This is the deliberate bounded-timeout behavior, not a false stability claim.

**Build 2: compatibility baseline**, 5 samples/site; medians in milliseconds. Both sites use real buttons/links, no model. These are mechanism checks, not OMW accuracy or controlled speed claims; host load and live-site responses were not controlled.

| Site | Combined settle ms | Invoke ms | Invoke + settle ms | readyState complete | Barrier caps | Fresh-session workarounds |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| hn-top | 135.323 | not sampled | not sampled | 5/5 | 0 | 5 |
| justice.gov | 26.573 | not sampled | not sampled | 5/5 | 0 | 5 |

**Build 3: native persistent-session path**, 5 samples/site; medians in milliseconds. Both sites use real buttons/links, no model. These are mechanism checks, not OMW accuracy or controlled speed claims; host load and live-site responses were not controlled.

| Site | Combined settle ms | Invoke ms | Invoke + settle ms | readyState complete | Barrier caps | Fresh-session workarounds |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| hn-top | 718.752 | 15.797 | 734.549 | 5/5 | 0 | 0 |
| justice.gov | 1005.361 | 24.408 | 1028.294 | 5/5 | 0 | 0 |

The fixed native path is slower after clicks than the build-2 compatibility baseline: HN now waits for the destination load (5/5 barrier reasons `load`); Justice takes about 1 s inside native stability with no navigation barrier needed. Detaching the build-2 compatibility session discarded its pre-armed paint monitor, so that baseline does not measure equivalent semantics. Already-quiet build-3 medians are 1.064 ms (HN) and 1.087 ms (Justice); the under-20-ms quiet-page target holds, but after-click waits exceed it.

Patch 0002 adds `Agent.act` with the same target/action fields as invoke. One CDP reply includes the actor result/message/effect, final acted-frame URL, actionable APC bytes, stability reason and navigation-barrier outcome. Browser WebContents navigation/load/resource signals fence navigation, with a 300 ms DCL quiet fallback and 2 s cap; native stability runs again afterwards. APC is collected through the same delegate API as Page.getAnnotatedPageContent. A navigation racing APC invalidates that snapshot and re-arms the fence.

The payload is a **full page APC protobuf**, including the acted frame; it is not a subtree delta. Incremental APC, animation/raster exemption and prerender remain later ranked work. The fused command is isolated in the `chromium-agent-act` Nix output (0001 + 0002); `chromium-agent` remains build 3 (0001 only). Fused runtime now passes in the persistent dev tree; see the acceptance section above. A full Nix build-4 release remains unbuilt.

Morning command: `./chromium/run-patched.sh`, after closing normal Chrome yourself. Rollback: close it normally and run `./chromium/run-patched.sh --stock`. The script was staged, not run. Normal profile is `/home/rathi/.config/chromium`, profile `Default`; discovery used the running IPv4 Chrome arguments/open descriptors and a lock-protected read of `/json/version`. No profile was copied or modified, and 19222 was not driven or stopped.

Commands: `nix build .#chromium-agent -L --keep-going`; `nix build .#chromium-agent-syntax -L --cores 6 --out-link result-agent-act-syntax`; native acceptance `uv run chromium/verify.py --samples 5`; combined timing `WEBJIT_ENGINE=agent WEBJIT_CDP=http://127.0.0.1:19231 WEBJIT_AGENT_NAVIGATION_BARRIER=1 target/release/examples/latency <url> <selector> 5`. Fused build, only after the gate: `nix build .#chromium-agent-act -L --keep-going --out-link result-act`.

<!-- overnight:end -->

Overnight build 3 started 2026-11-03 04:03 UTC with the callback ownership fix,
PID `2842262`, log `/tmp/chromium-agent-build-3.log`. Spark time in this environment
is UTC; the build-3 native-acceptance cutoff for starting build 4 is 2026-11-03 05:30 UTC.

## Historical build-2 verification

**Built Chromium 149 works with a webjit compatibility path. The native persistent
session protocol was broken in build 2. Build 3 fixes it and passed native
acceptance; see the overnight results above.** Manual verification was performed on 2026-11-03, after the automated
runner stopped at acceptance. [PR #4](https://git.harivan.sh/harivansh-afk/webjit/pulls/4).

Build 2 succeeded in **9,366 s**. Its binary is
`/nix/store/fghi2f4qwqd9x1f9a964mchx2bizc6kk-chromium-149.0.7827.114/bin/chromium`.
`/tmp/chromium-agent-build-2.log` is the build log. The first build's now-fixed
compile error and 7,768-second failure are preserved in `results/build-1-failure.json`.

## Morning switch (staged; not executed)

After closing the normal Chrome yourself, run `./chromium/run-patched.sh`.
It selects the store binary only after native acceptance has passed, reuses
`/home/rathi/.config/chromium` / `Default`, and preserves Wayland, gnome-libsecret,
accessibility and session-restore flags. It refuses to launch while 19222 or the
profile singleton is in use. It does not copy or modify profile files itself,
kill Chrome, or remove singleton files. The eventual normal Chrome launch will
use the existing profile as requested. `--print` only displays the staged command.

To go back, close the patched Chrome normally and run
`./chromium/run-patched.sh --stock`. This launches the captured stock wrapper with
the same profile and original flags. Do not run stock and patched Chrome against
that profile concurrently. The script was staged and shell-checked, never launched.

## Raw protocol: registered, but one completed request per session

A fresh headless patched profile ran on **19231**, and a separate fresh stock
headless profile ran on **19232**. The user's 19222 browser was not used for these
measurements. Both `/json/version` endpoints reported `Chrome/149.0.7827.114`;
launch paths, flags, profiles and process IDs are in `results/manual-browsers.json`.
The version string itself does not distinguish the patch; successful Agent calls do.
Both owned test browsers were stopped and their temporary profiles removed after
measurement; the commands below start fresh instances.

On the live `https://example.com/` page (title `Example Domain`), the first raw
`Agent.waitStable {"timeoutMs":3000}` returned:

```json
{"reason":"monitorCompleted"}
```

A second command on that same session, whether `Agent.waitStable` or
`Agent.invoke`, returned this exact protocol error:

```json
{"code":-32000,"message":"Agent request in progress"}
```

On an owned HTML fixture, raw `Agent.invoke` click/type/select each succeeded on
a fresh session. A click returned this result shape (the monotonic timestamp
varies):

```json
{"result":"kOk","message":"","effect":{"executionEndTime":1259055.326239,"requiresPageStabilization":true}}
```

Independent DOM readbacks confirmed: one click, `event.isTrusted === true`, input
value `hello`, and selected value `b`. The fixture was **hidden** behind another
tab (`document.hidden === true`) during these actions, so hidden click/type/select
were delivered. `Page.getAnnotatedPageContent` also returned a nonempty protobuf
on this patched binary. Exact requests, replies, IDs and readbacks are in
`results/manual-raw.json`; reproduce with `uv run chromium/manual-raw.py`.

The error is a callback ownership bug in `AgentHandler::OnInvoked`,
`OnInvokeFailed` and `OnStable`: `std::move(member)->sendSuccess(...)` does not
move ownership out of the member. The completed callback stays non-null, so the
next request hits the busy guard. The patch now moves each callback into a local
`unique_ptr` before replying. The historical build-2 binary contains the old behavior; build 3 fixes it.
`verify.py` now explicitly checks repeated waits on the same session so a future
build cannot pass acceptance with this bug.

**At that preceding build-2 check, no third build had started; build 3 is now
tracked in the overnight section above.** Only
`chrome/browser/devtools/protocol/agent_handler.cc` changed upstream for this
repair. To use persistent sessions with one invoke/wait round trip, rebuild
`nix build .#chromium-agent -L --keep-going` with the current patch, then run the
native acceptance script. Nix will rebuild Chromium for the changed patch; the
existing store binary is immutable. At the time of that preceding check, the ownership fix was only dry-apply
checked; its current build-3 status is above. The earlier handler compile check
in `results/handler-check.json` verified build 2's source, not this repair.

## webjit: clicks and fills verified with effect reports

webjit first tries the existing session. Only the exact pre-dispatch busy error
above enables a compatibility path: attach a fresh session, send the Agent
command, then detach. It never replays a successful action, an actor failure, or
a lost/timeout reply. Subsequent calls on that Page use three round trips rather
than one. A unit test covers the transition and checks the exact command sequence.
A rebuilt fixed browser will retain the direct path without this fallback.

One-shot click/fill/select JSON now includes the actor's full `{result,message,
effect}` and `sessionWorkaround` flag. On live Heroku login, manual webjit commands
confirmed all of the following (`results/manual-bdu-login.json`):

- `open` and `snapshot -i` exposed Username, Password and Login refs.
- Clicking Username moved actual DOM focus to `#username`.
- Filling Username set its actual value to `tomsmith`; filling Password set its value.
- Clicking Login reached `/secure`, displaying `You logged into a secure area!`.
- Each action reported `kOk`, `requiresPageStabilization:true`, a monotonic
  execution timestamp, and `sessionWorkaround:true`.

```sh
WEBJIT_ENGINE=agent WEBJIT_CDP=http://127.0.0.1:19231 WEBJIT_SESSION=agent-manual-login \
  target/release/webjit --json open https://the-internet.herokuapp.com/login
WEBJIT_ENGINE=agent WEBJIT_CDP=http://127.0.0.1:19231 WEBJIT_SESSION=agent-manual-login \
  target/release/webjit --json snapshot -i
# Use current refs from that snapshot:
WEBJIT_ENGINE=agent WEBJIT_CDP=http://127.0.0.1:19231 WEBJIT_SESSION=agent-manual-login \
  target/release/webjit --json click e2
WEBJIT_ENGINE=agent WEBJIT_CDP=http://127.0.0.1:19231 WEBJIT_SESSION=agent-manual-login \
  target/release/webjit --json fill e2 tomsmith
```

The compatibility path drops the invoke session's paint monitor when detaching;
wait creates a new monitor after the action. These are **compatibility results**,
not validation of the intended single-session, pre-armed monitor design.

## Comparison and settle latency

One fresh run per engine/task, Sonnet 5.5 for all model calls,
`WEBJIT_NO_REGISTRY=1`; no registry replays occurred. Agent used 19231 and stock used
19232. The agent needed 18 model calls total, stock 10; wall time therefore is not
an isolated engine-speed comparison. Environment time is webjit's own `env_ms`.
Pass means webjit completed and its answer contains every existing task expectation,
matching `bench/harness.py`; it is not an independent semantic grading system.

<!-- results:start -->
| Task | Agent pass | Agent wall s | Agent env ms | Stock pass | Stock wall s | Stock env ms |
| --- | --- | ---: | ---: | --- | ---: | ---: |
| dropdown | PASS | 4.082 | 103 | PASS | 2.830 | 516 |
| checkboxes | PASS | 15.624 | 409 | FAIL | 3.183 | 754 |
| form-multi | PASS | 9.482 | 2261 | PASS | 3.241 | 835 |
| add-remove | PASS | 3.528 | 157 | PASS | 5.399 | 1005 |
| dynamic-loading | PASS | 10.354 | 211 | PASS | 9.333 | 2996 |
| httpbin-form | PASS | 5.244 | 1440 | PASS | 3.615 | 615 |
| hn-top | PASS | 19.358 | 1282 | PASS | 14.526 | 1940 |
| books-next | FAIL | 2.811 | 257 | PASS | 4.944 | 763 |

Medians in milliseconds, 5 samples per condition:

| Site | Condition | Agent command only | Agent with session attach/detach | Stock injected settle |
| --- | --- | ---: | ---: | ---: |
| hn-top | already quiet | 1.170 | 2.797 | 220.450 |
| hn-top | after click | 181.205 | 182.295 | 931.595 |
| justice.gov | already quiet | 0.683 | 1.316 | 221.321 |
| justice.gov | after click | 18.914 | 19.946 | 2418.263 |
<!-- results:end -->

Both engines passed **7/8**. No CDP error occurred in either failed task:

- Agent `books-next`: answer lacked `In Her Wake` and `12.84`. Its generated
  program read `list @3`, the category navigation, rather than the books.
- Stock `checkboxes`: answer lacked `checkbox 1: checked` and
  `checkbox 2: unchecked`; it returned only `text "checkbox 1"` /
  `text "checkbox 2"`. Reading the form's lines omitted checkbox state.

Replaying those exact programs without a model and reading the DOM independently
confirmed that the stock checkboxes were `[true,false]` and the agent had reached
`/catalogue/page-2.html`, whose first book was `In Her Wake`, priced `£12.84`.
The failed grades are retained; backend effects do not repair the model answers.
See `results/manual-failure-readback.json` for this diagnostic replay.

Latency uses real site interactions: the first HN story's comments link
(`a[href^="item?id="]`), and Justice's “Here's how you know” banner toggle
(`button[aria-controls="gov-banner"]`). Each of 5 samples reloads the source,
waits for document load plus an unmeasured 500 ms, and performs an unmeasured
initial settle. Click dispatch is excluded from settle timing. Stock uses the
actual `webjit_settle::Settler`, including ChromeSurface's action mark.
Agent command-only timing excludes session attach/detach; the adjacent column
includes them, matching the steady-state compatibility path.

**These settle guarantees differ.** On HN, Agent returned `monitorCompleted`
while the destination document was still `loading` in **5/5** after-click samples;
stock returned with `complete` in **5/5**. On Justice, the banner was expanded and
the document was `complete` for both engines in all after-click samples. Neither
`monitorCompleted` nor a fast response proves all page activity has finished.
The quiet-page command latency was below 20 ms, but the intended strict
“act and fully settle in one round trip each” goal is not achieved by build 2.

## Reproduce

Start two disposable headless browsers (ports default to loopback):

```sh
agent_profile=$(mktemp -d /tmp/chromium-agent-manual-XXXXXX)
stock_profile=$(mktemp -d /tmp/chromium-stock-manual-XXXXXX)
/nix/store/fghi2f4qwqd9x1f9a964mchx2bizc6kk-chromium-149.0.7827.114/bin/chromium \
  --headless --ozone-platform=headless --password-store=basic \
  --remote-debugging-port=19231 --user-data-dir="$agent_profile" --enable-agent-protocol about:blank
# In another terminal:
/run/current-system/sw/bin/chromium --headless --ozone-platform=headless --password-store=basic \
  --remote-debugging-port=19232 --user-data-dir="$stock_profile" about:blank
curl localhost:19231/json/version
uv run chromium/manual-raw.py
# Use new output paths to avoid resuming the recorded runs:
uv run chromium/compare.py --engine agent --endpoint http://127.0.0.1:19231 --output /tmp/agent-comparison.jsonl
uv run chromium/compare.py --engine stock --endpoint http://127.0.0.1:19232 --output /tmp/stock-comparison.jsonl
cargo build --release -p webjit-settle --example latency
WEBJIT_ENGINE=agent WEBJIT_CDP=http://127.0.0.1:19231 target/release/examples/latency https://news.ycombinator.com 'a[href^="item?id="]' 5
WEBJIT_ENGINE=stock WEBJIT_CDP=http://127.0.0.1:19232 target/release/examples/latency https://news.ycombinator.com 'a[href^="item?id="]' 5
WEBJIT_ENGINE=agent WEBJIT_CDP=http://127.0.0.1:19231 target/release/examples/latency https://www.justice.gov 'button[aria-controls="gov-banner"]' 5
WEBJIT_ENGINE=stock WEBJIT_CDP=http://127.0.0.1:19232 target/release/examples/latency https://www.justice.gov 'button[aria-controls="gov-banner"]' 5
uv run chromium/report.py
```

Model-backed comparisons above are explicitly requested benchmarks. The raw,
latency and failure-readback checks do not call a model. All 16 model runs and
per-sample latency observations are preserved under `results/manual-*`.

## Patch and build surface

The flake pins a separate `chromium-nixpkgs` input to
`3e41b24abd260e8f71dbe2f5737d24122f972158` for Chromium 149; webjit's nixpkgs input is
unchanged. `default.nix` appends the patch to the inner `mkChromiumDerivation`
through `newScope`, retaining the runtime/sandbox wrapper. Full builds compile
`agent_handler.o` first. Source is extracted, unmodified, under
`/home/rathi/chromium-src` from `chromium.browser.chromiumDeps.src`; no global
configuration was changed.

Current upstream patch: **10 files, +445/-3 lines**:

| Upstream file | Added | Removed |
| --- | ---: | ---: |
| chrome/browser/chrome_content_browser_client.cc | 1 | 0 |
| chrome/browser/devtools/BUILD.gn | 8 | 0 |
| chrome/browser/devtools/chrome_devtools_session.cc | 6 | 0 |
| chrome/browser/devtools/chrome_devtools_session.h | 2 | 0 |
| chrome/browser/devtools/inspector_protocol_config.json | 5 | 0 |
| chrome/browser/devtools/protocol/agent.pdl | 36 | 0 |
| chrome/browser/devtools/protocol/agent_handler.cc | 316 | 0 |
| chrome/browser/devtools/protocol/agent_handler.h | 57 | 0 |
| chrome/renderer/actor/page_stability_monitor_delegate.cc | 7 | 0 |
| chrome/renderer/actor/tool_base.cc | 7 | 3 |

`--enable-agent-protocol` enables the trusted-client Chrome-layer domain,
propagates to renderers to enforce existing TOCTOU failures, and removes the
actor's artificial one-second minimum wait in that opt-in browser. Normal
browsers retain it. The actor races paint stability against network/main-thread
idle and has its own 4-second timeout. Its void completion also covers renderer
timeout/navigation; the API deliberately calls the reason `monitorCompleted`.
`timeout` and `frameGone` are browser-side reasons.

`invoke` accepts nodeId or integer widget-DIP x,y, optional CDP frameId, and one
of click (left/right, count 1/2), type (replace/prepend/append, optional submit),
select(value), one-axis scroll(dx,dy), dragAndRelease(nodeId or x,y), mouseMove.
Optional observedTarget supplies nodeId and widget-DIP bounds. Without it,
coordinate calls have no observation identity to validate; node calls still
hit-test live occlusion. Upstream geometry mismatch checks only journal findings.
No `Agent.getPageContent` alias was added. No JavaScript input fallback is used.
Script tools and a full browser-side navigation/load settle are outside the patch.

Rust validation after the compatibility/effect-report changes:
`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
`cargo test --workspace`, `cargo build --release`. Two existing integration tests
remain ignored. The C++ ownership repair is only dry-apply checked:

```sh
patch --dry-run -p1 -d /home/rathi/chromium-src < chromium/patches/0001-agent-cdp-domain.patch
# Not run after the ownership repair:
nix build .#chromium-agent-syntax -L --out-link result-agent-syntax
nix build .#chromium-agent -L --keep-going
```

## Current-main integration (2026-11-03)

[PR #23](https://git.harivan.sh/harivansh-afk/webjit/pulls/23) merged the build-3 default and native engine selection independently. Attach probes Agent once; `WEBJIT_ENGINE=cdp` forces the original path. Existing effect observation instrumentation is retained. Build-2 busy-session compatibility is removed from current code; historical results above retain its costs and limitations. PR #4 is rebased on current main and retains the Chromium patches, build expressions and mechanism evidence. The latency example now measures persistent native sessions; use the historical revision for reproducing build-2 compatibility timings.

## Incremental fused-command runtime validation

The sibling `chromium-incremental` worker is priming `/home/rathi/chromium-build`.
`uv run chromium/incremental-act.py` polls its latest three commits and handoff
report every 10 minutes. It waits for a successful measured one-file rebuild,
restored source, native acceptance and stopped owned browser before applying
0002. It then runs `chromium-incremental/chromium/dev-build.sh` (the frozen Nix
**development environment**, no `nix build`), and tests a fresh headless profile
on 19231. The fused test checks five trusted hidden clicks, repeated type/select,
navigation, nonempty APC in each single reply, and repeated waits on one session.
No ports 19222–19225 are used.

Runtime is pending the handoff. Status: `chromium/results/incremental-act.json`;
handoff log `/tmp/chromium-agent-act-handoff.log`; incremental build log
`/tmp/chromium-agent-act-incremental.log`. The direct native transport and default
are already merged in PR #23. PR #24 preserves the first native write settle
outcome so a capped navigation remains `quiet=false` for one-shot commands.
`results/default-b3-smoke.json` records automatic Agent and forced-CDP
click/fill/select with actual trusted-click/value/selection readbacks.
`results/navigation-current-main.json` records a fast complete navigation and a
slow streaming document returning `quiet=false` in 2,050 ms while loading.
The rebased workspace tests, strict Clippy, fmt and diff checks passed.
