# Prior art and pain: agent-browser tools, Chromium's in-tree actor, and what a faster browser interface needs

Date: 2026-11-02. Primary sources only: GitHub issues read with `gh`, source files read from the repos' `main` branches, Chromium read from the `chromium/chromium` GitHub mirror, papers from arXiv. No browser automation was run.

Issue counts are from `gh issue list --state open --limit 400` on 2026-11-02, bucketed by a case-insensitive regex over titles (so a title can land in several themes, and silent-but-real bugs with vague titles are undercounted). Closed-issue samples are capped at 300-400 by the API.

## 1. Summary table: pain themes by tool

| Theme | agent-browser (279 open) | browser-use (179 open) | stagehand (107 open) | playwright-mcp (2 open, 400 closed sampled) | Representative |
|---|---|---|---|---|---|
| Snapshot size / token cost | 26 | 23 (DOM extraction, context) | 14 (a11y tree, extract) | 15 closed on tokens/size | ab #2094, #1351, #2096; pw-mcp #1329, #1274, #1654 |
| Stale refs / wrong element / false success | 7 stale + 44 click/fill correctness | 22 (index, element not found, reports success) | 12 (act/observe/xpath) | pw-mcp #1167 "Execution context was destroyed" | ab #1922, #1892; bu #5438, #5964, #6068; sh #2486 |
| Timing / waits / flakiness / hangs | 27 | 15 | 4 | pw-mcp #1065, #1798 | ab #1713, #1660, #2083; bu #4579, #5067; sh #2982 |
| Iframes / shadow DOM | 12 | 2 | 4 | - | ab #1696, #1784, #2153, #2246; bu #5817; sh #2693, #3240 |
| Dialogs / popups / auth challenges | 6 | 19 (dialog, popup, tab, window) | - | tracked as "modal state" | ab #1769; bu #4208, #5529 |
| Auth / CDP connect / profile | 65 | 27 | 15 | pw-mcp #1402, #1571, #1480 (extension mode) | ab #1319, #1193, #1762; bu #4688, #5048 |
| Daemon / session lifecycle | 58 | - | - | pw-mcp #1307, #1140 | ab #1371, #1939, #2122 |
| Speed / latency | 5 explicit | 15 | 4 | - | ab #1859 (9.5 s first screenshot), #2146 (5 s per click in background tab); bu #5747, #5363 |
| Platform / packaging (Windows, macOS signing, ARM) | 52 | ~10 | - | pw-mcp #1234 | ab #382, #1729, #1593 |
| LLM / model / provider plumbing | - | 34 | 23 | - | bu #4327, #4786; sh #1573, #999 |

Reading of the table: the two biggest buckets everywhere are (a) the connection and process-lifecycle layer (daemon, CDP attach, profiles, Windows) and (b) actions that report success without doing anything. Token cost is the loudest *user-reported* complaint for the MCP-shaped tools (playwright-mcp, agent-browser-over-MCP) and the dominant *maintainer-side* engineering theme for browser-use.

## 2. vercel-labs/agent-browser

Repo: https://github.com/vercel-labs/agent-browser. Rust daemon (`cli/src/native/*.rs`) speaking raw CDP to Chrome, CLI and MCP front-ends, skills for coding agents.

### How snapshots and refs work (from source and docs)

- `cli/src/native/snapshot.rs` (`take_snapshot`): calls `Accessibility.enable` then `Accessibility.getFullAXTree` per frame and keys every node on `backendDOMNodeId`. Refs are allocated from a `ref_map` keyed on `(session_id, frame_id, backend_node_id)` ("durable refs"). Iframes are recursed by resolving the iframe's frame id through `DOM.describeNode {backendNodeId, depth: 1}` (`resolve_iframe_frame_id`).
- Non-ARIA interactivity is recovered with an injected JS scan, `find_cursor_interactive_elements`: `getComputedStyle(el).cursor === 'pointer'`, `onclick`, `tabindex`, de-duplicating elements that only inherit `cursor:pointer` from a parent; hidden form inputs inside such elements are promoted (`promote_hidden_inputs`).
- Docs, `docs/content/docs/snapshots.mdx`: "Surviving DOM elements retain their refs across snapshots and same-document updates. Replacing an element or navigating its page or iframe invalidates its refs without recycling IDs." Fallback: "If the node was replaced, agent-browser falls back to the one element with the same role and name, but only when the ref was unique in its snapshot. When duplicates make the match ambiguous, the action fails without acting." Filters: `-i` interactive only, `-c` compact, `-d` depth, `-s` CSS scope; "MCP snapshots default to interactive". Iframes: "Only one level of iframe nesting is expanded. Cross-origin iframes that block accessibility tree access and empty iframes are silently omitted." `screenshot --annotate` overlays `[N]` labels that map to `@eN` (set-of-marks).
- Click path, `cli/src/native/element.rs`: `resolve_element_center` uses `DOM.getBoxModel`, `DOM.scrollIntoViewIfNeeded` (or JS `scrollIntoViewIfNeeded(true)` in same-process frames), then an injected `elementFromPoint` blocker check that returns "Element '{}' is covered by <{}> at its click point, so the input would land on that element instead. Dismiss or interact with the covering element first", plus `:disabled` and "outside the viewport" checks; `cli/src/native/actions.rs` then sends `Input.dispatchMouseEvent`. `fill` uses `Input.insertText` / `Input.dispatchKeyEvent`. README (`README.md`, "Clicks fail early when another element covers the target's click point ... Click and dblclick fail, instead of reporting success, when the element is hidden, disabled, or outside the viewport.").
- Waits, README "Wait" section: `wait <selector>|<ms>|--text|--url|--load domcontentloaded|load|networkidle|--fn`; "A load-state wait runs for its whole timeout budget ... and returns an error when it expires"; "`networkidle` is supported for pages known to become quiet, but SSE, WebSockets, polling, and long-polling can keep it from resolving." There is no built-in post-action settle; the agent must snapshot again.
- Stale-ref error text in `element.rs`: "Stale ref for role={} name={} cannot be recovered: several elements now match. Run snapshot again and use a fresh ref."

### Representative open issues (number, comments)

Snapshot size and tokens
- #2094 (0) "lifecycle object on every response adds ~10k tokens per session over MCP" - measured: 96 MCP calls added ~36k characters of `lifecycle` noise. https://github.com/vercel-labs/agent-browser/issues/2094
- #1351 (1) "High LLM turn count due to frequent `snapshot` calls when using `agent-browser` skills" - a commenter A/B-tested action-then-snapshot as separate calls vs a wrapper that acts, waits for readiness, and returns the snapshot. https://github.com/vercel-labs/agent-browser/issues/1351
- #2096 (1) "screenshot: add a downscale option (scale / maxWidth) to cut image tokens"; #2093 (1) "snapshot: selector/depth scope the tree but refs still cover the whole page"; #1724 "A cross-model task-success benchmark - does the compact snapshot format let cheaper models match flagship perf".

Stale refs and silent no-ops
- #1922 (2) "Snapshot refs survive a click-triggered navigation and the next `click @ref` is a silent no-op" - "Explicit navigation already invalidates refs; a navigation the daemon did not initiate does not." A comment adds SPA `pushState`/React subtree swaps leave a resolvable ref on a detached node. https://github.com/vercel-labs/agent-browser/issues/1922
- #1892 (0) "Durable refs are dropped when the daemon reconnects to the same browser" - document key carries the CDP session id, and `Target.attachToTarget` mints a new one. https://github.com/vercel-labs/agent-browser/issues/1892
- #1762 "Multiple --cdp daemons attaching simultaneously to a freshly-launched Chrome: ref-based clicks silently no-op".

Action correctness (reports Done, did nothing)
- #2146 (1) "`click` reports Done but misses when the pinned tab is in the background (visibilityState hidden)" - commenter: "Chrome took about 5 s to acknowledge each mouse event and some clicks missed. Holding `Emulation.setFocusEmulationEnabled` on that target for the length of the command fixed it (click 5.19 s -> 0.16 s)". https://github.com/vercel-labs/agent-browser/issues/2146
- #2083 (0) "click reports Done but the press misses when the target moves under an in-flight smooth scroll (scroll-behavior: smooth)". https://github.com/vercel-labs/agent-browser/issues/2083
- #2055 "`fill` and `type` on a non-text element write into the previously focused field and report success"; #2081 "fill doesn't clear contenteditable or React inputs, and type prepends"; #2000 "`fill` reports Done but leaves date/time inputs empty"; #1920 "`fill` wipes the value of a readonly or disabled input and reports success"; #1926 "`check` and `uncheck` report success on elements they cannot toggle"; #1011 (2) "React SPA button clicks don't trigger onClick handlers"; #1882 "click: an element that straddles the viewport edge is clicked at a point outside the viewport"; #2140 "`drag` presses on the wrong element when the target is far down the page"; #1971 "`click`/`tap` dispatch native pointer events below the target element after mobile scrolling".
- Closed #1044 (4) "Clicking an invisible element ... seems to have no effect, yet the command doesn't throw an error" - fixed by scrolling into view (#1432); failing on hidden/disabled came later (#2056).

Timing, hangs, flakiness
- #1713 (4, bug) "No per-command deadline: a wedged session target hangs snapshot/read/open indefinitely"; #1660 (2) "One stuck Runtime.evaluate permanently bricks a session daemon (no recovery path)"; #1991 "A command to a session that detaches waits out the 30 s timeout and holds up every other call"; #1741 "One blocked page command stops the daemon accepting any control connection"; #2280 "snapshot: returns a stale tree after a command arrives with a different AGENT_BROWSER_DEFAULT_TIMEOUT"; #1767 "navigate load-timeout error message pushes agents into retry loops".

Iframes and shadow DOM
- #1696 (2) "Cross-origin iframe: console messages are dropped, and `frame \"<selector>\"` cannot resolve the frame"; #1784 "Nested iframe support needs a request-scoped frame path"; #2153 "snapshot: Iframe nodes show no name or title"; #2246 "snapshot: the cursor-interactive scan skips shadow roots, so clickables inside web components get no ref"; #333 "Getting error while interacting with shadow-dom objects in Salesforce"; #318 "Proper iframe context isolation for snapshot, eval, and screenshot".

Dialogs and auth challenges
- #1769 "surface HTTP auth / client-certificate challenges instead of hanging until timeout"; #1386 "auth login: support --pre-click selector for login pages that default to QR code"; #1839 "Google login cannot be carried across sessions on macOS: real-profile keychain mismatch".

Auth / CDP connect / profile (largest bucket)
- #1319 (9) "Chrome Extension-based Connection for Seamless Login State Reuse"; #1247 (9) "Background Mode to prevent stealing focus when connected to already-running Chrome"; #1068 (5) "CDP BrowserContext support for cookie-isolated parallel sessions"; closed #1193 (8) "--cdp attach to existing Chrome instance hangs indefinitely on macOS"; closed #1036 (5) "CDP connect hangs on browsers with discarded/frozen tabs (Memory Saver)"; closed #1157 (4) "CDP target lost after form submission / SPA navigation - tab becomes about:blank"; #1211 "`--profile` sessions lose the active page after the first command and fall back to `about:blank`"; #1867 "Silent tab drift on CDP-attached Edge".

Daemon / session
- closed #1371 (11) "Orphaned headless Chrome Helpers spin at high CPU"; #1939 "Daemon restarts mid-session when AGENT_BROWSER_* env differs between commands, page drops to about:blank"; #2122 "A different --idle-timeout silently relaunches the session and loses its pages"; #2074 "Two commands that start the same session at once both fail"; #1397 "Interrupted open can leave detached daemon / Chrome-for-testing state and stale sockets".

Speed
- #1859 (2) "First screenshot of a session blocks ~9.5s until ~10s after browser launch"; closed #1775 (5) "press <key> starts a permanent ~8,000/sec stream of phantom keydown events"; #2119 "Main package ships all seven platform binaries: 53.56 MB download".

Alternative engines (relevant to section 5c): #725 (closed, 4) "macOS arm64: --engine lightpanda hangs silently"; #2137 "Lightpanda engine: start serve mode with `--load-resources stylesheet` so CSS-hidden elements leave `snapshot`"; #2070 "CDP: DOM.getBoxModel deserialization fails on float coordinates from non-Chromium backends (Obscura, Lightpanda)".

## 3. browser-use/browser-use

Repo: https://github.com/browser-use/browser-use. Python, raw CDP (`cdp-use`), event-bus "watchdogs".

### DOM service design (from source)

`browser_use/dom/service.py`, `DomService._get_all_trees` (https://github.com/browser-use/browser-use/blob/main/browser_use/dom/service.py), per target, per step:
1. `Runtime.evaluate('document.readyState')` whose result is discarded (issue #5363 documents this dead round-trip).
2. JS click-listener detection: `Runtime.evaluate` + `Runtime.getProperties` + `DOM.describeNode` per element to collect `backendNodeId`s of elements with JS click handlers (`js_click_listener_backend_ids`).
3. `DOMSnapshot.captureSnapshot({computedStyles: REQUIRED_COMPUTED_STYLES, includePaintOrder: true, includeDOMRects: true})`.
4. `DOM.getDocument` (full depth, pierce) for the DOM tree.
5. `Accessibility.getFullAXTree` for every frame id found in the frame tree (`_get_ax_tree_for_all_frames`, `return_exceptions=True` so a detaching ad iframe doesn't kill the step).
6. `Page.getLayoutMetrics` for the CSS visual viewport; a JS pass to read scroll offsets of same-origin iframes.
Options: `cross_origin_iframes=False`, `paint_order_filtering=True`, `max_iframes=100`, `max_iframe_depth=5`, `viewport_threshold=1000` px beyond the viewport counts as visible. Visibility is computed from snapshot bounds walked through each containing iframe's client rect and scroll (`is_element_visible_according_to_all_parents`).

Serialization, `browser_use/dom/serializer/serializer.py`: builds a simplified tree, runs `PaintOrderRemover` (drops nodes painted over by later paint-order entries), bounding-box filtering, keeps shadow roots ("Many SPA frameworks ... render content in shadow DOM"), marks scrollable containers `|SCROLL|`. Interactivity (`serializer/clickable_elements.py`, `ClickableElementDetector.is_interactive`): JS click listener flag, AX properties, `onclick`/`onmousedown`/`tabindex` attributes, ARIA role sets, AX role sets, icon heuristics, and a final `cursor_style == 'pointer'` fallback from the DOMSnapshot computed styles.

LLM format, `browser_use/agent/system_prompts/system_prompt.md`: "`[index]<tagname attribute=value />` for interactive elements", `*[` marks elements that appeared since the last step, "Only use indexes that are explicitly provided", screenshot with bounding boxes is "GROUND TRUTH"; boxes are drawn in Python with PIL (`browser_use/browser/python_highlights.py`), i.e. set-of-marks over the same index space.

Clicking, `browser_use/browser/watchdogs/default_action_watchdog.py` (`_click_element_node_impl`): `DOM.scrollIntoViewIfNeeded`, geometry via several fallbacks, `_check_element_occlusion` using `Runtime.callFunctionOn` + `document.elementFromPoint`; if occluded it falls back to JS `this.click()` (untrusted event), otherwise `Input.dispatchMouseEvent` move/press/release; checkbox/radio state is verified and falls back to JS click; errors append "the index [N] may be stale. Get fresh browser state before retrying."

### Representative open issues (number, comments)

DOM extraction cost and step latency
- #5747 (3) "Performance degradation during long-running agent tasks due to repeated DOM serialization, browser state fetching, and growing message history" - "Full DOM traversal and serialization on every agent step". https://github.com/browser-use/browser-use/issues/5747
- #5363 (3) "dead document.readyState CDP round-trip on every DOM build in DomService._get_all_trees()". https://github.com/browser-use/browser-use/issues/5363
- #5195 (3) "`<select>` with more than 4 options drops the '... N more options...' indicator"; #5629 "HTMLSerializer drops visible code elements"; #5041 (8, bug) "Potential loss of empty accessibility names due to implicit truthiness check".
- #4742 (15, bug) "Screenshot blob in tool result poisons conversation context -> API 400 on all subsequent turns". https://github.com/browser-use/browser-use/issues/4742

Element selection, hallucinated or stale indices, false success
- #5438 (5) "click, dropdown_options, and select_dropdown report 'element not found' as success instead of error" - `ActionResult(extracted_content=msg)` without `error=`. https://github.com/browser-use/browser-use/issues/5438
- #5964 (4) "click reports success on a disabled button that has a click listener"; #6068 (6, bug) "agent enables a disabled button with evaluate, places the order, and often reports a plain success"; #6031 (12) "Known-answer false-success regression cases (403 block, disabled click, 6 more)"; #5137 (13) "Proposal: add structured action evidence for no-op and changed browser actions"; #5529 (3) "failed automatic new-tab switch is reported as successful after click"; #4801 (5, bug) "fails to identify/click icon-only 'Create Test' button when tooltip is present".
- #5469 (5) "CLI 3.0 harness: Input.dispatchMouseEvent/key events silently dropped in a long-lived session while Runtime.evaluate stays healthy". https://github.com/browser-use/browser-use/issues/5469
- #4571 (6, bug) "CDP coordinate offset on Windows high-DPI displays (200% scaling)"; #5988 "CDP RareBooleanData stackingContexts indexing bug and missing device_pixel_ratio coordinate scaling".

Timing / CDP stability
- #4579 (10, bug) "CDP connection instability causing indefinite hangs with remote browsers"; #4688 (8, bug) "Intermittent CDP WebSocket connection drops"; #5048 (6) "Root cause analysis: CDP instability on Windows"; #5067 (9) "no automatic page-crash recovery - agent hangs after browser tab crashes"; #5803 (3) "js() runner silently returns empty results for entire session (Runtime.evaluate detach?)"; #5864 "Page.reload() silently no-ops from a stale CDP session".

Iframes / shadow DOM / popups
- #5817 (3, bug) "user-agent shadow roots are reported as SHADOW(open)"; #4208 (4, bug) "window.open() causes the previous page to freeze"; #5796 "select_dropdown does not handle readonly inputs backed by clickable native listboxes".

Cost and governance
- #5841 (12) "persistent verified memory of websites - selectors, flows, and conventions that survive sessions"; #5499 (3) "Reuse history objects before querying the LLM, with LLM fallback"; #4634 (13) "Scoped delegation for browser actions - governance layer".

## 4. browserbase/stagehand

Repo: https://github.com/browserbase/stagehand. TypeScript; v3/v4 ship their own CDP driver ("understudy") instead of Playwright.

### act / observe / extract internals (from source)

- Tree capture, `packages/extension/understudy/a11y/snapshot/capture.ts` (header comment): "Build DOM indexes for every unique CDP session. DOM.getDocument is called once per session ... Slice each frame's DOM data from its session index and fetch its AX tree. This yields relative XPath/tag/url maps for the document rooted at that frame ... Walk the frame tree to compute absolute iframe prefixes ... Merge all per-frame results into global combined maps". `pierceShadow` defaults to true, `includeIframes` on.
- `.../a11yTree.ts`: `Accessibility.getFullAXTree` per frame; nodes joined to the DOM by `backendDOMNodeId`, assigned an `encodedId`, decorated with `scrollable` from a DOM scrollability map, then `pruneStructuralSafe` removes `generic`/`none` wrappers and `removeRedundantStaticTextChildren` collapses text. The model sees a pruned a11y tree whose ids map to absolute XPaths (README: "Hybrid accessibility-tree trimming").
- Acting, `packages/extension/handlers/handlerUtils/actHandlerUtils.ts`: the LLM returns `{method, xpath, args}`; `performUnderstudyMethod` dispatches via `METHOD_HANDLER_MAP` (click, fill, type, press, selectOption, scrollIntoView via `DOM.scrollIntoViewIfNeeded`), resolving the XPath across iframe hops with `resolveLocatorWithHops` (`understudy/deepLocator.ts`).
- XPath engine switch, issue #2693: when any shadow root exists, native `document.evaluate` is bypassed for the composed-tree parser `dom/locatorScripts/xpathParser.ts`, whose header says "Unsupported predicates are silently ignored". https://github.com/browserbase/stagehand/issues/2693
- Caching and self-heal, `packages/extension/services/cacheService.ts`: "the API server owns all cache-key computation (DOM shaping/hashing, URL normalization)"; statuses `HIT`/`MISS`, miss reason `replay_failed`; "act replays the cached actions". Docs (https://docs.stagehand.dev/v4/best-practices/caching): "Browserbase builds the cache key from the instruction, page content, and the options you pass", "Stagehand replays a cached act() result deterministically with self-healing turned off", "If the recorded selector no longer resolves, Stagehand falls back to full inference", and "With a local browser there is no Browserbase session to key against, so the cache option has no effect". README: "act() self-heals when the site redesigns its form"; "act, observe, and extract refresh how an action happens when the site changes underneath it." Self-heal is therefore re-inference on failure, not a structural repair.

### Representative open issues (number, comments)

- #389 (13, extract) "Return plan for extraction" - users want the derived parser, not repeated LLM calls. https://github.com/browserbase/stagehand/issues/389
- #2486 (4, bug, v4) "locator.click() returns without committing a selectable row" - deterministic click on `<a role=button>` resolves but the app doesn't react. https://github.com/browserbase/stagehand/issues/2486
- #2982 (2) "waitForSelector fails with 'Inspected target navigated or closed' when the click-triggered navigation commits after the wait is issued" - wait is a `Runtime.evaluate` pinned to the pre-navigation context. https://github.com/browserbase/stagehand/issues/2982
- #2693 (1) "XPath predicates resolve differently once any shadow root exists on the page".
- #3240 "Closing pages with nested frames leaves stale frame ownership references"; #3235 "fill() and type() lose digits in auto-advancing verification code inputs"; #3234 "extract() can return element IDs instead of URLs"; #771 (5) "Text extraction on links sometimes grabs an incorrect number".
- #1572 (2) "Should we consider using the Accessibility Tree approach from vercel-labs/agent-browser?" - maintainers calling their own XPath approach "tedious". https://github.com/browserbase/stagehand/issues/1572
- #1880 (5) "Idea: semantic verification layer for Stagehand actions"; #1635 "Agent screenshot timing issues"; #2383 "Agent screenshots are hardcoded PNG"; #2148 "browse CLI: headed mode steals window focus on every command"; #1250 (9) "Storage state persistence broken in v3"; #2744 (4) "API gaps blocking a full Playwright exit".

## 5. microsoft/playwright-mcp

Repo: https://github.com/microsoft/playwright-mcp (issues only; `src/README.md` says the code lives in `microsoft/playwright` at `packages/playwright-core/src/tools/`).

### How the snapshot works

- `packages/playwright-core/src/tools/backend/tab.ts` `captureSnapshot`: `page.ariaSnapshotJSON({ mode: 'ai', depth, boxes })` (or on a root locator), raced against modal states (dialogs, file choosers tracked in `_modalStates`).
- `packages/injected/src/ariaSnapshot.ts` `generateAriaTree`: refs are `'e' + (++lastRef)` cached on the element as `_ariaRef`, so an element keeps its ref across snapshots; `options.refs === 'interactable'` only assigns refs when `ariaNode.box.visible && ariaNode.receivesPointerEvents`; `[cursor=pointer]` is emitted for pointer-cursor elements (`node.cursor = 'pointer'`); `[active]` for the focused element.
- `backend/response.ts`: snapshot inclusion is `'none' | 'full' | 'explicit'` (config `snapshot.mode`), and a full snapshot can be written to a file instead of the response.
- Post-action settling, `backend/utils.ts` `waitForCompletion`: default `timeouts.settle` 500 ms; records requests during the action; if any was a navigation request, `waitForLoadState('load', { timeout: 10000 })`; then waits for `document|stylesheet|script|xhr|fetch` responses to finish.
- README tool text: "browser_snapshot: Capture accessibility snapshot of the current page, this is better than screenshot"; "browser_take_screenshot: You can't perform actions based on the screenshot". The README now steers coding agents to the CLI: "CLI invocations are more token-efficient: they avoid loading large tool schemas and verbose accessibility trees into the model context". https://github.com/microsoft/playwright-mcp/blob/main/README.md
- Playwright also ships `packages/injected/src/webMCP.ts` and `backend/webmcp.ts` (WebMCP tool discovery is folded into snapshot capture: "Collect the page's WebMCP tools whenever a snapshot is taken anyway" in `response.ts`).

### Issues on token bloat and timing (closed unless noted)

- #1329 (7) "On very large pages, the snapshot can fill the entire context". https://github.com/microsoft/playwright-mcp/issues/1329
- #1274 (7) "Large responses consuming context windows" - "frequently ends up compacting". https://github.com/microsoft/playwright-mcp/issues/1274
- #1654 (2) "Add delta/incremental mode to browser_snapshot" - maintainer: "We actually had a diff/incremental snapshot mode in Playwright at one point, but we removed it (microsoft/playwright#39777). In practice it proved inefficient and added a lot of complexity for little benefit." https://github.com/microsoft/playwright-mcp/issues/1654
- #1233 (3) "configurable max_tokens or max_size limit for accessibility snapshots"; #1216 "add option to omit page snapshot and console messages"; #1147 "trimming the DOM tree to reduce the number of tokens"; #1131 (6) "Playwright mcp 20k token wait-for?"; #1086 "When a web page is huge LLMs are throwing 'too long input'"; #1112 "Support for ARIA tree snapshots to reduce token usage"; #1290 "--minify-tools, --tool-allow-list".
- #1065 (10) "Add automatic wait option after navigation actions" - "the navigation tool call initially returns nothing, forcing the LLM to intelligently re-read the page". https://github.com/microsoft/playwright-mcp/issues/1065
- #1167 (8) "page._wrapApiCall: Execution context was destroyed"; #1798 (6) "First tool call after a new session or browser_close stalls over 60 s waiting on roots/list"; #1211 (30) "Screenshot tool returns corrupted image data causing permanent API error 400"; #1410 (8) "browser_snapshot returns lone Unicode surrogates"; #1193 (8) "more detailed accessibility snapshot" (images invisible to the tree); #1089 (11) "mcp couldn't get the true open tabs"; #1402 (16) "browser extension v0.0.67 yields ERR_BLOCKED_BY_CLIENT"; #1480 (6) "Extension attach to existing Edge tab leaves main world unusable until first Playwright navigation".

## 6. Prior art for a different interface

### 6a. Chromium: `Page.getAnnotatedPageContent` and the in-tree actor framework

**Annotated page content is reachable over CDP today, in Chrome and headless Chrome.**
- `third_party/blink/public/devtools_protocol/domains/Page.pdl`: "Get the annotated page content for the main frame. This is an experimental command that is subject to change." `experimental command getAnnotatedPageContent`, parameter `optional boolean includeActionableInformation` ("Defaults to true"), returns `binary content` - "The annotated page content as a base64 encoded protobuf. The format is defined by the `AnnotatedPageContent` message in components/optimization_guide/proto/features/common_quality_data.proto". The same file adds `experimental command setInputVisualization` (click visualization). https://github.com/chromium/chromium/blob/main/third_party/blink/public/devtools_protocol/domains/Page.pdl
- Implementation: `chrome/browser/devtools/protocol/page_handler.cc` `PageHandler::GetAnnotatedPageContent` calls `optimization_guide::GetAIPageContent` with `ActionableAIPageContentOptions` when actionable info is requested, else `DefaultAIPageContentOptions`. It is listed in `chrome/browser/devtools/inspector_protocol_config.json` under the Page domain's `include` and `async` lists; `headless/lib/browser/protocol/page_handler.cc` and `headless/protocol_config.json` carry it too. https://github.com/chromium/chromium/blob/main/chrome/browser/devtools/protocol/page_handler.cc
- Proto (`components/optimization_guide/proto/features/common_quality_data.proto`): `AnnotatedPageContent { ContentNode root_node; FrameData main_frame_data; viewport geometry; tab_id; ... }`, `ContentNode { ContentAttributes content_attributes; repeated ContentNode children_nodes }`. `ContentAttributes` carries `common_ancestor_dom_node_id`, `label`, `label_for_dom_node_id`, `is_ad_related`, `Geometry { outer_bounding_box, visible_bounding_box, is_fixed_or_sticky_position }`, `InteractionInfo { scroller_info, is_editable, is_focusable, is_draggable, is_clickable, document_scoped_z_order, is_disabled, is_tabbable, has_aria_activedescendant, clickability reasons }`, plus `TextInfo`, `ImageInfo`, `AnchorData`, `FormData`/`FormControlData { field_name, field_value, placeholder, is_checked, is_required, is_readonly, options }`, `TableData`, `FrameData`, focused/selection node ids. `enum ClickabilityReason { CLICKABILITY_REASON_CLICKABLE_CONTROL, CLICKABILITY_REASON_CLICK_HANDLER, ... }` - clickability is computed from real event-handler registration inside Blink, not from `cursor:pointer` guesses. https://github.com/chromium/chromium/blob/main/components/optimization_guide/proto/features/common_quality_data.proto

**The actor framework (Gemini in Chrome) is not exposed over CDP.**
- Browser side `chrome/browser/actor/` (README: `ActorKeyedService -> ActorTask -> ExecutionEngine -> ToolController -> Tool/ToolRequest`, driven by `glic::GlicActorTaskManager`; disable with `--disable-features=GlicActor,GlicActorUi`). https://github.com/chromium/chromium/tree/main/chrome/browser/actor
- Tools in `chrome/browser/actor/tools/`: click, type, select, scroll, scroll_to, navigate, history (back/forward), drag_and_release, move_mouse, file_upload (with `file_picker_interceptor`), find_and_highlight, load_and_extract_content, media_control, open_url, open_known_page, perform_search, site_based_search, bookmark_management, gemini_panel, script_tool (WebMCP), page_tool, wait, plus `autofill/` and `password_manager/` subtools and `observation_delay_controller`.
- Request protos `components/optimization_guide/proto/features/actions_data.proto`: `ActionTarget { int32 content_node_id | Coordinate coordinate }`; `ClickAction` (LEFT, RIGHT, `LEFT_ON_OCCLUDED_TARGET` "Only supported for target-by-ID clicks", SINGLE/DOUBLE); `TypeAction` (DELETE_EXISTING/PREPEND/APPEND); `ScrollAction`, `ScrollToAction`, `MoveMouseAction`, `DragAndReleaseAction`, `SelectAction`, `NavigateAction`, `WaitAction`, `HistoryBack/ForwardAction`, `Create/Close/ActivateTabAction`, `Create/Close/ActivateWindowAction`, `YieldToUserAction`, `AttemptLoginAction`, `AttemptFormFillingAction`, `AttemptOtpFillingAction`, `ChangePasswordAction`, `ScriptToolAction`, `MediaControlAction`, `LoadAndExtractContentAction`, `TranslatePageAction`, `ClickToUploadAction`; results carry `TabObservation` with `ANNOTATED_PAGE_CONTENT_TIMEOUT`, `SCREENSHOT_TIMEOUT`, `PAGE_CRASHED` statuses. https://github.com/chromium/chromium/blob/main/components/optimization_guide/proto/features/actions_data.proto
- Renderer side `chrome/renderer/actor/`: `tool_base.cc` `ValidateAndResolveTarget` resolves `content_node_id` with `WebNode::FromDomNodeId` (`kInvalidDomNodeId`), computes an interaction point by iterative live hit-testing (`InteractionPointRefiner`, `HitTestResultAt`, feature `GlicActorIterativeInteractionPointDiscovery`), scrolls with `node.ScrollIntoViewIfNeeded()` and journals "NewBoundsVisible", applies time-of-use checks against the observed geometry (`kObservedTargetElementDestroyed`, `kObservedTargetElementChanged`, `kFrameLocationChangedSinceObservation`, `kTargetNodeInteractionPointObscured`, `kElementOffscreen`, `kElementDisabled`, `pointer-events:none`), and rejects coordinate clicks outside the viewport (`kCoordinatesOutOfBounds`). `click_dispatcher.cc` builds `WebMouseEvent` move/down/up and calls `widget->HandleInputEvent(...)` directly in the renderer, with `kClickSuppressed` when the page swallows it. https://github.com/chromium/chromium/blob/main/chrome/renderer/actor/tool_base.cc
- Result vocabulary: `components/actor/public/mojom/actor_types.mojom` `enum ActionResultCode` has roughly 80 codes (`kOk`, `kElementOffscreen`, `kTargetNodeInteractionPointObscured`, `kObservedTargetElementChanged`, `kClickSuppressed`, `kScrollOffsetDidNotChange`, `kSelectNoSuchOption`, `kTypeTargetNotFocusable`, `kTypeKeyDownSuppressed`, `kUserNavigatedAway`, ...). https://github.com/chromium/chromium/blob/main/components/actor/public/mojom/actor_types.mojom
- Page stability: `components/page_content_annotations/content/renderer/page_stability_monitor.h` is a `RenderFrameObserver` combining `NetworkAndMainThreadStabilityMonitor` and `PaintStabilityMonitor`; mojom `PageStabilityMonitor.NotifyWhenStable(observation_delay)`. Browser side `chrome/browser/actor/tools/observation_delay_controller.h`: "Observes a page during tool-use and determines when the page has settled after an action and is ready for an observation ... uses PageSettledMonitor to wait for general page stability, loading, and visual updates, while injecting Actor-specific waits, e.g. federated login and autofill predictions". https://github.com/chromium/chromium/blob/main/components/page_content_annotations/content/renderer/page_stability_monitor.h
- CDP reachability: the chrome-layer protocol config exposes only `getAnnotatedPageContent` and `setInputVisualization` from this stack; no actor tool is listed in `inspector_protocol_config.json`, and the actor README shows invocation only through the glic WebUI mojo path. The observation half is reachable; the action half, the TOCTOU validation, and the stability monitor are not.

### 6b. WebMCP / `modelContext`

- Spec repo https://github.com/webmachinelearning/webmcp (W3C Web Machine Learning CG; authors from Microsoft and Google, "First published August 13, 2025"). Current README API is `document.modelContext.registerTool({ name, description, inputSchema, async execute() })` (earlier drafts used `navigator.modelContext`), `getTools()`, `executeTool()`, `toolchange` event, Permissions Policy `tools` (`allow="tools"` for iframes). The declarative `<form>` variant "is being explored separately" and "is not part of the specification at this time".
- Chrome docs https://developer.chrome.com/docs/ai/webmcp: origin trial "from Chrome 149", flag `chrome://flags/#enable-webmcp-testing`; limitations stated: "Headless browsing: designed mainly for local, human-in-the-loop workflows", "Discoverability: agents must visit a site directly to learn whether it offers tools".
- Consumers already exist: agent-browser `webmcp list` and automatic summaries ("limited to 16 tools and 4 KiB of JSON", README); Playwright `packages/injected/src/webMCP.ts`; Chromium actor `ScriptToolAction` / `script_tool_host.cc`. Open bug: agent-browser #2071 "open hangs indefinitely against CDP backends without WebMCP support".

### 6c. Lightpanda

https://github.com/lightpanda-io/browser: Zig, V8, html5ever, libcurl; "No graphical rendering engine"; claims "16x lighter and 9x faster than Chromium" (100 pages: 123 MB vs 2 GB, 5 s vs 46 s on an m5.large); CDP and WebDriver BiDi servers; stylesheets load only with `--load-resources stylesheet`. Consequences seen in agent-browser: #2137 (CSS-hidden elements appear in snapshots without stylesheets), #2070 (`DOM.getBoxModel` returns floats), closed #725 (hangs). No layout means no bounding boxes, occlusion, or visibility, so it cannot support click-point verification; it is a fetch/read engine.

### 6d. Accessibility-tree and set-of-marks agents in papers

- WebVoyager (arXiv 2401.13919, ACL 2024): screenshots with GPT-4V-ACT numeric labels drawn by rule-based JS on interactive element types plus auxiliary text (element type, text, aria-label); actions `Click [N]`, `Type [N]; text`, `Scroll`, `Wait`, `GoBack`, `Google`, `ANSWER`. Human-judged success 59.1% vs text-only 40.1% vs GPT-4 (All Tools) 30.8%; text-only wins or ties on text-dense sites (Allrecipes 55.6 vs 53.3, Cambridge 62.8 vs 65.1). Failure split: navigation stuck 44.4%, visual grounding 24.8%, hallucination 21.8%; "The agent selects the wrong element for action execution due to proximity". https://arxiv.org/abs/2401.13919
- Mind2Web / MindAct (arXiv 2306.06070, NeurIPS 2023): pages average 1,135 DOM elements, heuristic cleaning gets to 580; a DeBERTa-v3-base cross-encoder ranks elements (top-50 recall 88.9% cross-task), then the LLM picks among groups of 5 candidates + None; best step success 52.0% (Flan-T5-XL, cross-task) and task success stays under 8%; GPT-4 3-shot 36.2% step SR. "the raw HTML of real-world websites are often too large to be fed to LLMs". https://arxiv.org/abs/2306.06070
- Set-of-Mark (arXiv 2310.11441): overlay "alphanumerics, masks, boxes" on segmentation regions so GPT-4V can refer to regions by mark; zero-shot beats fine-tuned referring-expression models on RefCOCOg. https://arxiv.org/abs/2310.11441
Takeaway: every production tool above converged on the same hybrid - a pruned structured tree for ids plus optional marked screenshot - and every one of them re-derives it from scratch per step, in-process or over several CDP round trips.

### 6e. CDP commands relevant to verification (from `third_party/blink/public/devtools_protocol/domains/*.pdl`)

- `DOM.getContentQuads` (experimental): "Returns quads that describe node position on the page. This method might return multiple quads for inline nodes." Quads are viewport-relative; Playwright's `_clickablePoint` uses it.
- `DOM.scrollIntoViewIfNeeded`: "Scrolls the specified rect of the given node into view if not already visible", optional `rect` relative to the border box.
- `DOM.getNodeForLocation(x, y, includeUserAgentShadowDOM, ignorePointerEventsNone)` returns `backendNodeId` and `frameId` - a browser-side hit test that crosses frames, unlike page-JS `elementFromPoint`.
- `DOMSnapshot.captureSnapshot(computedStyles, includePaintOrder, includeDOMRects)`: "Shadow DOM in the returned DOM tree is flattened"; this is browser-use's main input.
- `Accessibility.getFullAXTree(depth, frameId)` (experimental): per-frame; agent-browser, stagehand, browser-use all call it per frame.
- `Input.dispatchMouseEvent`: coordinates "relative to the main frame's viewport in CSS pixels" - the source of high-DPI and visual-viewport bugs (browser-use #4571, agent-browser #1971, #1613). Events go through the browser's input router, so a hidden/background tab can delay or drop them (agent-browser #2146 measured 5 s per event; browser-use #5469 events silently dropped).
- `Input.insertText` (experimental): "emulates inserting text that doesn't come from a key press, for example an emoji keyboard or an IME" - fast but fires no keydown/keyup, which breaks auto-advancing OTP inputs and key-driven React handlers (stagehand #3235, agent-browser #2081); `Input.dispatchKeyEvent` is per-character and slow; `Input.imeSetComposition` exists for IME flows.
- `Emulation.setFocusEmulationEnabled` (experimental): "Enables or disables simulating a focused and active page" - the fix reported in agent-browser #2146 (5.19 s -> 0.16 s per click).
- `Runtime.evaluate` / `callFunctionOn` clicks (`el.click()`) dispatch untrusted events (`isTrusted=false`), which React/MUI handlers and native `<select>`/file inputs may ignore; browser-use uses this as its occlusion fallback, which is how it "clicks" disabled buttons (#5964, #6068).

### 6f. Agent-oriented Chromium forks and patches

- browser-use: "we forked Chromium. We maintain a custom Chromium fork with dozens of patches at the C++ and OS level. It is what runs in our anti-detect browser" - fingerprint/stealth, closed source. https://browser-use.com/posts/bot-detection
- Orion (https://github.com/oneKn8/orion-browser): Chromium fork with `chromium_patches/` plus an extension-hosted agent; privacy patches from ungoogled-chromium.
- BrowserMulti (https://pypi.org/project/browsermulti/): Chromium with native C++ patches for UA/client hints/`navigator.webdriver`/V8 inspector behaviour.
- Chromium itself: the actor framework in 6a is the only in-tree, action-level, agent-oriented patch set; it already does what the forks do not (trusted renderer-dispatched input, TOCTOU validation, stability monitor).
- agent-browser #1823 "Contribution proposal: operator skill for parallel real-Chrome work + focused engine patches" shows demand for engine-level fixes from the CLI side.

## 7. Playwright actionability (microsoft/playwright, `packages/playwright-core/src/server/dom.ts` and `packages/injected/src/injectedScript.ts`)

Note: the injected script moved from `packages/playwright-core/src/server/injected/injectedScript.ts` to `packages/injected/src/injectedScript.ts`; `dom.ts` is still at `packages/playwright-core/src/server/dom.ts`.

Order of checks for a pointer action (`dom.ts` `_retryPointerAction` -> `_performPointerAction`):
1. Retry loop with alternating scroll strategies: `forceScrollOptions = scrollOptions[retry % scrollOptions.length]` so repeated failures try different `scrollIntoView` block alignments.
2. Scroll into view: `_scrollRectIntoViewIfNeeded` -> `page.delegate.scrollRectIntoViewIfNeeded` (CDP `DOM.scrollIntoViewIfNeeded` in Chromium). Returns `'error:notvisible' | 'error:notconnected' | 'done'`.
3. Element states: `injected.checkElementStates(node, ['visible','enabled','stable'])` for click/dblclick/tap (`waitForEnabled: true`), `['visible','stable']` for hover; `force: true` skips this. Logged as "waiting for element to be visible, enabled and stable".
4. Clickable point: `_clickablePoint` calls `page.delegate.getContentQuads` (CDP `DOM.getContentQuads`), intersects quads with the viewport, picks a point; `'error:notinviewport'` if none.
5. Frame hit target: `_checkFrameIsHitTarget(point)` walks parent frames so the point actually lands in this frame.
6. Hit-target interception: `injected.setupHitTargetInterceptor(node, action, hitPoint, blockAllEvents)` - runs `expectHitTarget` once up front, then installs a capturing listener for pointer/mouse/touch events that re-runs `expectHitTarget` at event time and blocks the event if the target differs; the error is the "hitTargetDescription" (for example `<div class="overlay"> intercepts pointer events`).
7. Dispatch `Input.dispatchMouseEvent` (move, down, up) through the page's input delegate, then `waitAfter` for navigations when the action triggered one.

Injected checks (`injectedScript.ts`):
- `retarget(node, behavior)`: follows `<label>` to its control (`follow-label`), and for hit testing uses `button-link` to climb `closest('button, [role=button], a, [role=link]')`.
- `elementState(node, state, frameVisible)`: `visible` = `frameVisible && isElementVisible(element)`; `enabled`/`disabled` = `getAriaDisabled(element)` (native `disabled`, `aria-disabled`, fieldset); `editable` = `!disabled && !readonly` (`getReadonly`, throws for non-editable roles); `checked`/`unchecked`/`indeterminate` via `getChecked*`. Disconnected node -> `'error:notconnected'`.
- `_checkElementIsStable(node)`: `requestAnimationFrame` loop comparing `getBoundingClientRect` across `_stableRafCount` consecutive frames (`stableRafCount` comes from `page.delegate.rafCountForStablePosition()`); frames closer than 15 ms are ignored when more than one rAF is required.
- `expectHitTarget(hitPoint, targetElement)`: walks the shadow-root chain from the target up to the document, calls `root.elementsFromPoint` and `root.elementFromPoint` in each root (with workarounds for Chromium `display:contents` bug 1342092 and a WebKit shadow-host ordering bug), then climbs from the hit element through `assignedSlot ?? parentElementOrShadowHost` to see whether the target is an ancestor; otherwise returns `{ hitTargetDescription }` naming the covering element.
- `fill(node, value)` validates the control (`'needsinput'` -> keyboard `insertText` path, or direct value set for non-text inputs), `selectOptions` checks each option is `enabled`.

What this gives and costs: Playwright's checks are correct for the main frame and open shadow roots but need 4-6 CDP round trips per action (scroll, evaluate states, quads, evaluate interceptor, input events, evaluate cleanup), are page-JS based (`elementFromPoint` cannot see cross-origin iframe contents or closed shadow roots, and a page can override `Element.prototype.getBoundingClientRect`), and the "stable" check is a 1-2 frame sample, which is why agent-browser #2083's smooth-scroll miss and stagehand #2486's "click resolves but app doesn't commit" still exist in wrappers that reimplement a subset.

## 8. Implications for a 100x browser interface

What to keep
- One structured observation per step, ids keyed on the real DOM node id (`backendDOMNodeId` / Blink `DOMNodeId`), as agent-browser, stagehand and playwright-mcp all do. Durable ids across snapshots (agent-browser durable refs, Playwright `_ariaRef`) are essential; the proven failure is not re-validating them at use time (ab #1922, #1892).
- Interactive-only default view, text-dense fallback, depth/selector scoping, snapshot-to-file for huge pages (pw-mcp `response.ts`, ab `-i/-c/-d/-s`). Playwright's maintainers rejected diff/delta snapshots as net-negative (pw-mcp #1654); browser-use's `*[` "new since last step" marker is the cheap version worth keeping.
- Set-of-marks screenshots that share the id space with the tree (browser-use PIL overlay, ab `screenshot --annotate`); WebVoyager shows vision wins on sparse, icon-heavy pages and loses on text-dense ones, so both views must share ids.
- Fail-closed action semantics with a named reason, Playwright's `hitTargetDescription` and Chromium's `ActionResultCode` vocabulary: never "Done" when nothing happened (ab #2055/#2146/#2083, bu #5438/#5964/#6068, sh #2486 are all the same bug).
- Post-action settle built into the action (pw-mcp `waitForCompletion`: request tracking + load + 500 ms; Chromium `PageStabilityMonitor`: network + main-thread + paint stability). The extra snapshot turn (ab #1351, pw-mcp #1065) is pure latency and tokens.

What to fix at the Chromium level (reachable now, over CDP)
- Replace the 4-6 round-trip observation pipeline (`DOM.getDocument` + `DOMSnapshot.captureSnapshot` + per-frame `Accessibility.getFullAXTree` + JS listener scans + `Page.getLayoutMetrics`) with one `Page.getAnnotatedPageContent` call: one protobuf with geometry, `visible_bounding_box`, `document_scoped_z_order`, `is_clickable` with `ClickabilityReason` from real handler registration, form control values, scrollers, iframe `FrameData` across all frames (including out-of-process ones, since it is assembled in the browser), focused node and selection. This removes the `cursor:pointer` heuristics (ab `find_cursor_interactive_elements`, bu `clickable_elements.py`, Playwright `[cursor=pointer]`) and the shadow-root blind spots (ab #2246, bu #5817).
- Use `DOM.getNodeForLocation` (browser-side hit test, returns `frameId`) instead of page-JS `elementFromPoint` for occlusion checks; use `DOM.getContentQuads` for click points; keep `Emulation.setFocusEmulationEnabled` on for the life of a session (ab #2146 fix); prefer `Input.insertText` for bulk text but send real `dispatchKeyEvent` for the last character or for inputs whose `FormControlData` indicates maxlength-1/OTP patterns (sh #3235).
- Per-command deadlines and session-level watchdogs around every CDP call (ab #1713, #1660, bu #4579, #5067); stale-context-safe waits (sh #2982: a wait pinned to a `Runtime.evaluate` context dies at navigation commit; use `Page.lifecycleEvent` / `Runtime.executionContextsCleared`).

What is impossible without a Chromium patch (or an extension/private API)
- Trusted, renderer-dispatched input with time-of-use validation: the actor's `click_dispatcher.cc` hands `WebMouseEvent`s to `widget->HandleInputEvent` inside the renderer after `ValidateAndResolveTarget` re-hit-tests the node and compares geometry with the observation (`kObservedTargetElementChanged`, `kTargetNodeInteractionPointObscured`, `kClickSuppressed`). Over CDP there is no way to make "click node N" atomic with "node N is still where I saw it"; `Input.dispatchMouseEvent` is coordinate-based and routed through the browser-process input pipeline, so background-tab throttling, smooth-scroll races and visual-viewport offsets remain (ab #2083, #1971, bu #5469).
- Chromium's page-settled signal: `PageStabilityMonitor` (`NetworkAndMainThreadStabilityMonitor` + `PaintStabilityMonitor`) lives in the renderer and is bound through a chrome-private mojom, not CDP. CDP approximations are `Page.lifecycleEvent` (`networkIdle`/`networkAlmostIdle`), `Network.*` request tracking, and `Page.screencastFrame` diffing; none sees main-thread idleness or paint stability directly.
- Actor-level verbs with semantic results (`SelectAction` -> `kSelectNoSuchOption`, `ScrollAction` -> `kScrollOffsetDidNotChange`, `TypeAction` modes, `AttemptLogin`, `AttemptFormFilling`, `ClickToUpload` with `file_picker_interceptor`) and `LEFT_ON_OCCLUDED_TARGET` direct activation are only callable from glic. Exposing `chrome/browser/actor` tool requests over a CDP domain (or a `--remote-debugging` flag that routes `Actions` protos) is the single patch that would turn the whole stack into one observe-act-verify round trip.
- Site-provided tools (WebMCP) are an upper bound, not a floor: they exist only where sites opt in, are gated to human-in-the-loop origin trials (Chrome docs), and agent-browser already caps their advertisement at 16 tools / 4 KiB. An interface should read them from the snapshot (as Playwright's `response.ts` does) and fall back to node-id actions.
- Lightpanda-style engines cannot host any of the above because they have no layout; their place is read-only fetching, not acting.
