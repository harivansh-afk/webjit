# Why bdu cannot finish Online-Mind2Web medium/hard tasks: three task walks

Date 2026-11-03. bdu at `8efff0a` (main), `cargo build --release`, model `claude-sonnet-5-5`,
registry off, session `diagnose` on the user's Chrome 149.0.7827.114 at `127.0.0.1:19222`.
Each task was run once with `bdu --json --verbose run`, then walked by hand with the one-shot
commands (`open`, `snapshot -i`, `snapshot --full`, `click`, `fill`, `get text`) plus three
tiny CDP scripts (`Page.captureScreenshot`, `Runtime.evaluate`, `DOM.resolveNode` +
`callFunctionOn`) for screenshots and for stepping past a bdu failure without changing bdu.
Raw artefacts: `/tmp/diag-{cars,macys,houston}.{json,err}`, briefs and full trees under
`/tmp/diag-*.brief` / `*.full`, screenshots `/tmp/diag-*.png`. The session was closed at the
end; no cars.com, macys.com or apartments.com tab remained in Chrome.

## Headline

All three tasks are finishable from the accessibility tree alone. No failing step needed
vision: every control that was needed is in `snapshot --full`, with a usable name. The runs
fail for three mechanical reasons, in this order of damage:

1. **Any click or fill on an element below the fold fails.** `cli/src/surface.rs` scrolls
   the target into view, takes the centre of its viewport content quad, and verifies it with
   `DOM.getNodeForLocation`. On this Chrome that call interprets the point in **document**
   coordinates, so once `scrollIntoViewIfNeeded` has scrolled the page the check either
   errors (`action failed: DOM.getNodeForLocation`) or hits whatever sits at that document
   offset (`click intercepted by image "COACH"`). Proven on all three sites (below). Every
   `getNodeForLocation` / `intercepted by image` deopt in `omw-hard-tasks.judged.jsonl`
   (Macy's 5 of 12 calls, Chronicle 3 of 8) is this bug.
2. **The 1.5k brief is the first 6,000 characters of the tree in document order, and it
   stops at the first line that does not fit.** Banner, promo strips, nav menus, combobox
   option popups and 300-character hrefs are what fits; filter panels, open modal dialogs
   and result lists are what gets cut (`... 419 more lines`). On apartments.com a single
   5,397-character `image "Google" -> data:image/svg+xml,...` line makes `compact()` give up
   at 1,785 of 6,000 characters, so the brief never shows the dialog or a single listing.
3. **Feedback after a miss points the wrong way.** A `LookupError` hint lists the first five
   DOM-order matches of the role when nothing overlaps the name (`button on page: "Buy
   menu", "Sell menu", "Research menu", "Finance menu", "Account"` while `button
   "Cylinders"` exists); the block detector flags a listing address (`Unit 403`) as a 403;
   and the answer validator accepts a filter-panel dump (`success: true`) or the string
   `Handbag Style` as the answer.

The model's own reasoning was mostly adequate: it built correct cars.com and apartments.com
URLs from knowledge, found the Macy's grid, found `December 1, 2026` in a date table, and
pressed `See 2,374 Results`. Where it chose wrong (`button "Engine"`, `fill textbox
"minimum square feet"`, returning a dump), the brief had not shown it the right control.

## The hit-test bug, with evidence

`surface.rs` lines 90-119: `DOM.scrollIntoViewIfNeeded` → `DOM.getContentQuads` (viewport
coordinates) → `DOM.getNodeForLocation {x, y}` at the quad centre → accept only if the hit is
the target or a descendant. Probes with a separate CDP connection on the `diagnose` tab:

| Site, state | Viewport point | `getNodeForLocation(viewport)` | `getNodeForLocation(viewport + scrollY)` |
| --- | --- | --- | --- |
| cars.com results, scrollY 0 | (100,30) / (800,300) | node 57102 / 44902 | same |
| cars.com, scrollY 2780, `button "Cylinders"` centre | (178,427) | `No node found at given location` | **backendNodeId 46606 = `button "Cylinders"`** |
| cars.com, scrollY 600 | (100,30) | `No node found` | 45211 (`combobox "Search within"`) |
| macys.com grid, scrollY 700, `#filter` button centre | (116,819) | 7460 = `IMG` (COACH brand tile that lies at document y≈819) | **8167 = `SPAN` inside `#filter`** |
| apartments.com list, scrollY 0 (page does not scroll; listings are an inner scroller) | (400,300) | node 36161 | n/a |

Consequences observed in this session: `bdu click 'button "Cylinders"'`, `bdu click
'checkbox "8 cylinders"'`, `bdu click 'button "Filter"'` (Macy's, twice: once
`getNodeForLocation`, once `intercepted by image "COACH"`), `bdu click e160859` (Color facet
inside the open Macy's dialog, which is `position: fixed` but the document behind it is at
scrollY 1485), `bdu fill 'textbox "Max"' 99.99`, `bdu click 'button "Go"'`. Every one of
these targets was visible on screen in the screenshot taken at that moment
(`/tmp/diag-cars-v8.png`, `/tmp/diag-macys-price.png`). Clicks at scrollY 0 (apartments.com
`All Filters`, `option "600"`, `textbox "Move-In Date"`, `button "December 1, 2026"`, `See
2,374 Results`; Macy's carousel link `Evening & Clutches`) all worked.

The easy tier passed 8/10 because easy tasks click above the fold. Medium/hard tasks are
filter tasks, and filter panels, facet bars and date pickers live below it.

## Task 1: cars.com cheapest used 8-cylinder BMW (hard, `fcf4952d`)

Run: 3 calls, 15.6 s, `success: true`, answer = raw dump of `region "Filters"` (no vehicle).
Deopts: `program ended without return` (exploration), then `LookupError: no element matches
button "Engine"; button on page: "Buy menu", "Sell menu", "Research menu", "Finance menu",
"Account"`. Judged run (`fcf4952d`, 8 calls, 100 s) ended the same way.

Programs the model wrote:

```
navigate https://www.cars.com/shopping/results/?stock_type=used&makes[]=bmw&year_min=2005&year_max=2015&list_price_min=25000&list_price_max=50000&mileage_max=50000&maximum_distance=all&zip=10001&sort=list_price&page_size=20
expect text "BMW"
---
click button "Engine"
expect text "Cylinders"
read f = region "Filters"
---
read f = region "Filters"
return {f}
```

| Step | Needed | Brief had | Class | Evidence |
| --- | --- | --- | --- | --- |
| 1 | Results page with used, BMW, 2005-2015, $25-50k, ≤50k mi, sorted by price | Home brief (5,999 chars): search form, `combobox "Make" = "BMW"`, 1,100-char ad href, 4 combobox popups; model built the URL from knowledge and it worked (75 results, 7 filter chips) | ok (model-reasoning, positive) | `/tmp/diag-cars-results.png`; `region "Applied filters and sort"` lists all seven chips |
| 2 | Find the cylinder facet | Results brief (5,967 chars) shows `region "Filters"` only through `Year`; `button "Cylinders"` is line 786 of 4,580 in `--full`, after `... 419 more lines`. 24 `option` lines of the Search-within / Min-year / Max-year popups and three 330-char URL lines (document, skip link, "Skip to Listings") used the budget | **brief-budget** | `/tmp/diag-cars-results.brief` line 114; `rg 'Cylinders' /tmp/diag-cars-results.full` → line 786 |
| 2b | Recover from the miss | Hint listed the five nav buttons (DOM order, no name overlap) and not `Cylinders`; the re-entry brief diff did not add it either | **naming (error hint)** | deopt 2 in `/tmp/diag-cars.json`; `crates/core/src/lib.rs` `hints()` sorts by name tier then DOM order |
| 3 | Click `button "Cylinders"` (inside `<listing-filters>` open shadow root, document scrolls to 2780) | Present, exact name, visible | **runtime-bug (hit test)** | `bdu click 'button "Cylinders"'` → `action failed: DOM.getNodeForLocation`; document-coordinate probe hits 46606; CDP `this.click()` expands it to `group "Cylinders"` with `checkbox "8 cylinders (28)"` |
| 4 | Tick `checkbox "8 cylinders (28)"` | Present after step 3, substring match on "8 cylinders" works | **runtime-bug (hit test)** | same error; CDP click → URL gains `cylinder_counts[]=8`, chip `8 cyl Remove filter`, 28 results, `/tmp/diag-cars-v8.png` |
| 5 | Read the cheapest listing | `region "Listings"` (full line 820) readable via `get text`: `$27,900`, `39,396 mi.`, `heading "Used 2012 BMW 650i 2dr Convertible"`, `GR Auto Gallery`; sort was already lowest price | ok once 3-4 pass | `bdu get text 'region "Listings"'` |
| 6 | Return an answer | Model returned `{f}` = the Filters region dump; `raw_page_dump()` let it through (the dump has long mixed role/text lines and a sentence from the "Carson" assistant) and `success: true` | **model-reasoning + validator gap** | `/tmp/diag-cars.json` `answer` starts `Skip to Listings 75 results Clear all filters ...` |

Manual answer: Used 2012 BMW 650i 2dr Convertible, $27,900, 39,396 mi, GR Auto Gallery,
`https://www.cars.com/vehicledetail/3a9e5ba0-f769-4d98-9e4e-04969e1ac48b/`. Four one-shot
steps if clicks worked: navigate, click Cylinders, click 8 cylinders, read Listings.

## Task 2: Macy's evening bags, blue, polyester, under $100 (medium, `636b07af`)

Run: 6 calls, 43 s, `success: true`, answer = `Handbag Style`. Judged run: 12 calls, no
answer, 3 `getNodeForLocation` + 2 `click intercepted by image "Quilted Velvet Adair II
Small Crossbody Bag"` + 1 `DOM.scrollIntoViewIfNeeded` deopts, all the same bug.

Programs: navigate `handbags?id=26846` (category landing) → navigate a guessed
`Handbag_style/Evening%20Bag` URL → navigate `handbags-wallets?id=203051` (the grid; the
href was in the brief) → `read f = complementary` (none) → `click "Handbag Style"` →
`DOM.getNodeForLocation` → `scroll 600; read f = "Handbag Style"; return {f}`.

| Step | Needed | Brief had | Class | Evidence |
| --- | --- | --- | --- | --- |
| 1 | Reach handbags | Home brief (5,879 chars): deals strip, search, 8 of 14 top-nav items, then `... 427 more lines`; the `Handbags` nav link is not in the brief. Model navigated by URL from memory, correctly | brief-budget (recovered by model) | `rg -i handbag /tmp/diag-macys-home.brief` → only the "more lines" line |
| 2 | Reach a product grid | Landing brief (5,889 chars) has `link "... All Handbags & Wallets" -> ...?id=203051`; model used it | ok | `/tmp/diag-macys-hb.brief` line 82 |
| 3 | Narrow to evening bags | Grid brief (5,891 chars) has carousel `link "Evening & Clutches"` (line 85) which is the right first move; the facet bar (`button "Filter"`, `Item Type`, `Brand`, `Price`, full lines 328-343) is past `... 341 more lines`. Model clicked `"Handbag Style"`, a name that exists only inside the not-yet-open Filter dialog | **brief-budget** + model-reasoning | `/tmp/diag-macys-grid.brief`, `/tmp/diag-macys-grid.full` 290-330 |
| 4 | Open the Filter dialog | `button "Filter"` present and exactly named (the name comes from CSS `::before`, DOM `textContent` is empty, so only the AX tree has it). Page scrolls to 1485 to reach it | **runtime-bug (hit test)** | `bdu click 'button "Filter"'` → `DOM.getNodeForLocation`; later at scrollY 700 → `click intercepted by image "COACH"`; CDP click opens `dialog "Filter"` |
| 5 | See the dialog's facets | `dialog "Filter"` (full line 346) with `button "Color"`, `"Price"`, `"Handbag Style Clutch, Evening Bag"`, `"Bag & Wallet Material"`, `"View 812 items"`; brief after opening: `structure: ... dialog ...` and nothing else about it (`... 365 more lines`) | **brief-budget (modal not prioritised)** | `rg 'e146065' /tmp/diag-macys-filter2.brief` → none; `bdu get text 'dialog "Filter"'` lists all of it |
| 6 | Expand Color, tick Blue | After CDP click on Color: `checkbox "Blue"` and 15 other colours, exact names | runtime-bug (hit test) for the click; tree fine | `bdu click e160859` → `DOM.getNodeForLocation`; CDP click → `checkbox "Blue" [checked]`, `View 88 items` |
| 7 | Expand Material, tick Polyester | `checkbox "Polyester (16)"`; substring match works | runtime-bug (hit test) | CDP click → `View 16 items` |
| 8 | Price under $100 | `region "Price"`: `checkbox "0.0|49.99 (3)"`, `"50.0|100.0 (11)"`, `"100.0|250.0 (2)"` (raw values; screen shows `$0 - $49.99` etc.), `textbox "Min"`, `textbox "Max"`, `button "Go"` | **naming** (checkboxes) and runtime-bug (`bdu fill 'textbox "Max"'` → `DOM.getNodeForLocation`) | `/tmp/diag-macys-p1.full`; CDP set value 99.99 + Go → `button "Price Custom: $1-$100"` |
| 9 | Apply | `button "View 14 items"` present | ok (CDP click) | final URL `.../Color_normal,Handbag_material,Handbag_style,Price/Blue,Polyester,Clutch%7CEvening%20Bag,1%257C99.99?id=27686`; chips Clutch, Evening Bag, Blue, Custom: $1-$100, Polyester in `/tmp/diag-macys-final.png`; 14 items |
| 10 | Return | Model returned `{f}` where `f` = text of the first `"Handbag Style"` match; validator accepted a two-word non-answer as success | model-reasoning + validator gap | `/tmp/diag-macys.json` |

Side finding: Macy's recycles DOM nodes when the dialog re-renders. After ticking Blue,
backend node `e160869` changed from `button "Price"` to `button "Handbag Style ..."` and
`e160859` from `Color` to `Price`; a `click e160869` meant for Price expanded Handbag Style.
Ref-only targets are unsafe across any action on this site; re-resolving by role and name at
click time is required.

## Task 3: apartments.com Houston condo ≤ $2,400, ≥ 600 sq ft, move-in 1st of next month (hard, `367d843c`)

apartments.com was not blocked in this session (no Access Denied; the Chronicle fallback was
not needed). Run: 12 calls, 51 s, `success: false`, empty answer, `blocked: true,
blocked_text: "403"`. Judged run: 3 calls, returned a dialog dump.

What the model actually did this time: navigate `condos/houston-tx/` → `click button "All
Filters"` (worked) → `read d = dialog` → `fill textbox "Max Price"` (LookupError, `textbox on
page: (none)`) → re-open, `expect textbox "Max Price"` passed, `fill` failed again with
`(none)` → `fill "Max Price" = "2400"` by name worked (title became `... under $2,400`),
`fill "minimum square feet"` failed → `click "Move-In Date"` failed → re-open, `click textbox
"Move-In Date"` worked → `read t = table` → `click "December 1, 2026"` worked → `click button
"See 2,374 Results"; read lines r = list` worked → call 12: model answered in prose with no
program (`missing run_program`), so the answer is empty.

| Step | Needed | Brief had | Class | Evidence |
| --- | --- | --- | --- | --- |
| 1 | Houston condo list | Model's URL worked (3,597 rentals) | ok | title in `/tmp/diag-h-list.brief` |
| 2 | See the page | Brief is 1,785 chars of a 6,000-char budget, `... 207 more lines`: `compact()` breaks at the first line that does not fit, which is the 5,397-char `image "Google" -> data:image/svg+xml,...` map logo. Not one listing, no price, no sq ft reached the model | **brief-budget (bug)** | `/tmp/diag-h-list.brief`; `/tmp/diag-h-dlg.full` line 79 has the 5,397-char line; `crates/lift/src/lib.rs` 367-370 `if used + l.len() + 40 > budget { break; }` |
| 3 | Open All Filters | `button " All Filters 1" [hasPopup=dialog]` in brief (line 27); at scrollY 0 the click works | ok | `clicked e36044` |
| 4 | See the dialog | `dialog "All Filters 1" [modal]` with `textbox "Min Price"`, `"Max Price"`, `textbox "Move-In Date" [hasPopup=dialog, readonly]`, `button "minimum square feet" [hasPopup=listbox]`, `button "See 3,597 Results"` (full lines 1511-1694). Brief after opening: still 1,805 chars, dialog absent except the word in `structure:` | **brief-budget (bug + modal not prioritised)** | `/tmp/diag-h-dlg.brief`, `/tmp/diag-h-dlg.full` |
| 5 | Max price 2400 | `textbox "Max Price"` present, exact name; `bdu fill` works by hand (`filled e49141`, value `$2,400`, count → 2,505). In the run, `expect textbox "Max Price"` passed and the next statement's tree had no textbox at all: opening the dialog fires an XHR (`request_started`) and re-renders its contents; the executor read the tree in the gap | **needs-new-primitive: wait for lazy load** (settle after dialog open before the next lookup) | run effects for calls 4-5; deopts 4-5 `textbox on page: (none)` |
| 6 | Minimum 600 sq ft | `button "minimum square feet" [hasPopup=listbox]`, then `listbox` with `option "600"`. Not a textbox; `read d = dialog` output shows the control as bare text `minimum square feet  maximum` with no role, so the model wrote `fill textbox` | **naming (read output drops the role of popup buttons)** | manual: `click 'button "minimum square feet"'` → `option "600"` → URL `?sfmin=600` |
| 7 | Move-in date | `textbox "Move-In Date"` click opens `table` with `button "December 1, 2026"` etc.; names are complete dates | ok (model found it on call 10) | `/tmp/diag-h-date.png`; value `12/1/2026`, URL `&mid=20261201` |
| 8 | Apply and read | `button "See 2,374 Results"` present; result list has `$1,450`, `2 Beds, 1 Bath, 909 sq ft`, address links | ok | `/tmp/diag-h-res.png`; `/tmp/diag-h-res.full` 108-135 |
| 9 | Answer | Call 12 had everything (list read in call 11) but the model wrote prose, not a program; 5 of 11 earlier calls were exploration-only (`ended without return`). The final brief also carried `BLOCKED: 403` because the detector matched the listing `2601 S Braeswood Blvd Unit 403, Houston, TX` | **model-reasoning (budget exhaustion)** + **site-block false positive** | `/tmp/diag-houston.json` `blocked_text: "403"`; `rg 'Unit 403' /tmp/diag-h-res.full`; `crates/core/src/lib.rs` `blocked_text()` accepts the bare word `403` on any line |

Manual result: `https://www.apartments.com/condos/houston-tx/under-2400/?sfmin=600&mid=20261201`,
2,374 rentals; first: 5001 Lamonte Ln Unit LaMonte 10, $1,450, 2 bd/1 ba, 909 sq ft. Seven
one-shot commands, all of which worked because this page never scrolls the document.

## Classification totals (failing steps only)

| Class | Steps |
| --- | --- |
| runtime-bug: hit test in document coordinates | Cars 3, 4; Macy's 4, 6, 7, 8(fill) — 6 steps, plus 8 deopts in the judged file |
| brief-budget | Cars 2; Macy's 1, 3, 5; Houston 2, 4 — 6 steps |
| naming | Cars 2b (hint), Macy's 8 (price checkbox names), Houston 6 (role hidden in read output) — 3 |
| needs-new-primitive: wait for lazy load after dialog open | Houston 5 — 1 |
| model-reasoning | Cars 6, Macy's 10, Houston 9 (all three are "return something, anything" after the budget) — 3 |
| site-block | Houston 9 false positive — 1 (no real block on any of the three sites) |
| needs-vision | 0. Every control used is in `snapshot --full` with a name; screenshots were only needed to confirm the tree, never to find a control |
| missing-from-tree | 0 (cars.com shadow DOM and Macy's CSS-content labels are both in the AX tree) |
| goal-ambiguity | 0 |

## Ranked changes

1. **Fix the actionability hit test** (`cli/src/surface.rs` 110-119). Pass document
   coordinates to `DOM.getNodeForLocation` (`x + scrollX`, `y + scrollY` from
   `Page.getLayoutMetrics`), or replace it with a `Runtime.callFunctionOn` on the target
   doing `elementFromPoint` on the target's own root node (pierces open shadow roots, uses
   viewport coordinates like `Input.dispatchMouseEvent` does). Add a regression test that
   clicks an element 3,000 px down a fixture page. Fixes Cars 3-4, Macy's 4, 6, 7, 8 and
   every `getNodeForLocation` / `intercepted by image` deopt in the judged file (Macy's 5,
   Chronicle 3). This alone turns Cars.com and Macy's into tasks the current model already
   knows how to do.
2. **Make the brief spend its budget on the page, not the chrome** (`crates/lift/src/lib.rs`
   `compact`). (a) Skip a line that does not fit instead of `break`; (b) cap hrefs at ~80
   characters and drop `data:` URLs entirely (Houston brief would grow from 1,785 to 6,000
   chars and reach the listings); (c) render an open `dialog` first, then `main`, then
   banner/nav; (d) collapse `MenuListPopup` options to `combobox "X" = "v" (12 options)`
   unless focused. Fixes Cars 2, Macy's 3, 5, Houston 2, 4, and shortens the exploration
   loops (`read d = dialog` was the model's own workaround for 2c).
3. **Rank `LookupError` hints by landmark, not DOM order** (`crates/core/src/lib.rs`
   `hints()`): when no name overlaps, list candidates inside `dialog`/`main` before
   banner/nav, and report the total (`61 buttons; in main: Price, Mileage, New/Used, Year,
   ..., Cylinders`). Fixes Cars 2b; would have saved the judged Macy's and Houston runs calls.
4. **Tighten the block detector** (`blocked_text`): accept `403` only in `title`, a
   heading, or next to `error`/`forbidden`; never on a line that is a link or listing text.
   Fixes Houston 9's false `BLOCKED: 403` header that reached the model on its last call.
5. **Reject non-answers** (`cli/src/run.rs` `raw_page_dump` and the success path): count
   role tokens (`checkbox "`, `textbox "`, `radio "`) across the whole answer rather than
   per line, and treat a return whose text is a single short element name (`Handbag Style`)
   as a deopt with "answer the GOAL". Fixes Cars 6, Macy's 10, and the judged Houston dump.
6. **Settle after opening a dialog** (`crates/settle`): when an action reports
   `request_started` and a new `dialog` appeared, wait for the request to finish and one
   more quiet window before the next statement resolves targets. Fixes Houston 5 (`textbox
   on page: (none)` immediately after a passing `expect textbox "Max Price"`).
7. **Show roles for popup buttons in `read` output** so `button "minimum square feet"
   [hasPopup=listbox]` is not rendered as bare text; and in the DSL, let `select` accept a
   `button [hasPopup=listbox]` by clicking it and choosing the option. Fixes Houston 6.
8. **Re-verify role and name for `eNN` targets at action time**: Macy's recycles nodes, so
   `click e160869` silently expanded a different facet. Cheap check: compare the cached node's
   role and name with a fresh lookup before acting.

Not recommended: screenshots or a vision step. None of the 20 failing steps above was
caused by a control missing from the tree; the two sites with unusual markup (cars.com web
components with open shadow roots, Macy's CSS-generated button labels) are both fully
represented in the CDP accessibility tree, which is exactly why the one-shot commands could
finish all three tasks once the click reached the element.

## Commands

```sh
cd /home/rathi/Documents/Git/browser-dom-use && cargo build --release
export BDU_SESSION=diagnose BDU_CDP=http://127.0.0.1:19222
ANTHROPIC_MODEL=claude-sonnet-5-5 BDU_NO_REGISTRY=1 target/release/bdu --json --verbose run "<goal>" \
  2> /tmp/diag-<task>.err > /tmp/diag-<task>.json       # cars, macys, houston
target/release/bdu open <url>; target/release/bdu snapshot -i; target/release/bdu snapshot --full
target/release/bdu click 'button "Cylinders"'           # -> action failed: DOM.getNodeForLocation
uv run /tmp/bdu-shot/cdpseq.py diagnose '[["DOM.getNodeForLocation",{"x":178,"y":427}],["DOM.getNodeForLocation",{"x":178,"y":3207}]]'
uv run /tmp/bdu-shot/shot.py diagnose /tmp/diag-<step>.png
target/release/bdu --session diagnose close
```
