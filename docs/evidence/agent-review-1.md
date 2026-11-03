# Agent review 1: bdu from the operator's seat

Reviewer: an agent given only `skills/bdu/SKILL.md`, the release binary, a dedicated Chromium on
port 19223 (viewport 485x856), and four web tasks. No design docs read. All times are `time`
wall seconds on the Spark. The model behind `run` reported itself as `claude-opus-5-5`.

## 1. Per-task log

### Task 1: herokuapp login, report the flash

Step mode (8 commands, 2.9 s of bdu wall, correct):

| command | s | result |
|---|---|---|
| `open https://the-internet.herokuapp.com/login` | 0.36 | title + url |
| `snapshot -i` | 0.08 | 12 lines; `e3 textbox "Username"`, `e4 textbox "Password"`, `e5 button " Login"` |
| `fill 'textbox "Username"' tomsmith` | 0.62 | `filled e3` |
| `fill --submit 'textbox "Password"' 'SuperSecretPassword!'` | 1.58 | `filled e4` |
| `get url` | 0.05 | `/secure` |
| `snapshot -i` | 0.07 | 9 lines, **no flash text** (only the `e168 link "×"` close button) |
| `snapshot --full` | 0.06 | `e139 text "You logged into a secure area!"` |
| `get text` (no target) | 0.05 | same, flat |

Run mode: `--json run "Go to ..., log in as tomsmith / SuperSecretPassword!, report the flash message"`
5.47 s wall, 1 model call (model 3.59 s, TTFT 2.39 s, env 1.90 s), 3039 in / 200 out tokens.
Answer: `Flash message: "You logged into a secure area!"`. Second identical run replayed from the
registry: 1.89 s, 0 model calls. The stored program had refs rewritten to `textbox "Username"`
and the credentials parametrised as `{p1}`/`{p2}`. This is the showcase case and it works.

### Task 2: HN top story title and comment count

Step mode (2 commands, 0.62 s, correct): `open` 0.49 s; `snapshot -i` 0.13 s gave 64 lines
(4.1 KB) with the table's first row/cell structure, `e83 link "The 'Astra ...' post is misleading"`
and `e97 link "123 comments"`. Budget truncated the rest of the 92-row table. Done.

Run mode: 5.48 s, 1 model call (model 5.23 s, TTFT 4.52 s, env 0.06 s). Answer:

```
Top story: The 'Astra can read and write weights to improve Qwen' post is misleading -> https://honnibal.dev/blog/astra-read-write-misleading with 123 comments -> https://news.ycombinator.com/item?id=50351111.
```

Correct, but the `-> href` suffix and the non-breaking space are the `read` line format leaking
into the user-facing answer. Second run: 2.56 s and **another model call**: the program was
`read title = e4406` / `read comments = e4420`, ref-only, so the registry refuses it. HN will cost
a model call every time, because the DSL has no way to say "first link in the first table row"
without knowing the link's name in advance.

### Task 3: justice.gov, find the Civil Division forms page, list three forms

Step mode (21 commands, 2 failed, ~5.8 s of bdu wall, correct, but ~20 agent turns):

| command | s | result |
|---|---|---|
| `open https://www.justice.gov/` | 1.16 | ok |
| `snapshot -i` | 0.04 | 77 lines; no "Civil Division", nav is `e8 image "open menu icon"` + `e1428 text "Menu"`, no button; tail says `... 65 more lines (use focus or full)` |
| `snapshot --full` | 0.06 | 308 lines / 19.5 KB; still no Civil Division link, no button role for the hamburger |
| `click '"Menu"'` | 0.11 | `Error: action failed: actor kElementOffscreen: [Element #text "Menu"]` |
| `screenshot` | 0.08 | 485x856 JPEG; the Menu button is plainly visible top-right |
| `click e8` (the icon image) | 0.72 | `clicked e8`; menu opened, `navigation` landmark appeared |
| `get text 'navigation ""'` | 0.08 | About, Our Work, News, Resources, Grants, Employment, Our Offices, ... each line doubled as `text "..."` |
| `click 'button "About"'` | 0.82 | submenu; site hides the sibling items |
| `click 'link "Our Offices"'` | 0.09 | `no element matches link "Our Offices"; link on page: "History of the Department of Justice", ...` (five arbitrary links) |
| `open .../agencies/chart/grid` (href I had read earlier) | 0.84 | ok |
| `snapshot --full` | 0.23 | 575 lines; `e2571 link "Civil Division"` |
| `click 'link "Civil Division"'` | 0.50 | `/civil` |
| `snapshot --full` | 0.06 | 243 lines, nothing matching "form" |
| `click e3675` (hamburger again) | 0.13 | division sub-nav appeared |
| `get text 'navigation ""'` | 0.07 | `link "Public Documents" -> /civil/documents-and-forms-0` |
| `click 'link "Public Documents"'` | 0.43 | title "Civil Division \| Documents and Forms" |
| `snapshot -i` | 0.06 | `link "Standard Form 95 ..."`, `link "FMS 194"`, `link "FMS 196"`, `link "FMS 197"`, `link "Appendix A: Attestation Form"` |

Run mode: **49.0 s, 11 model calls of a 12-call cap, 10 deopts**, 279k input tokens (218k cache
read, 61k cache create), 2072 out, model 36.6 s, env 10.9 s. Final answer was correct
(`FMS 194 : Judgment Fund Transmittal; FMS 196 : Judgment Fund Award Data Sheet; FMS 197 : Judgment Fund Voucher for Payment`)
and was reached via site search on call 8. The deopt reasons:

```
call 1  LookupError: no element matches link "Civil Division"
call 2  RuntimeError: action failed: actor kElementOffscreen: [Element AREA id="tip_CivilDiv"]
call 3  program ended without return
call 4  LookupError: no element matches link "Forms"
call 5  program ended without return
call 6  RuntimeError: action failed: actor kElementOffscreen: [Element #text "Menu"]
call 7  program ended without return
call 8  program ended without return
call 9  program ended without return
call 10 LookupError: pattern 'FMS 194: Judgment Fund Transmittal' not found in page text
```

Five of ten deopts are the model writing a one-line `read lines x = main` to *look*, which the
runtime treats as a failed program and charges a full round trip (~2.8 s model + brief re-send)
for. Two are the same hamburger bug I hit by hand. Nothing was stored in the registry, so the 49 s
bought nothing reusable.

### Task 4: httpbin pizza form

Step mode (14 commands, ~4.6 s, correct): `open` 0.40; `snapshot -i` 0.08 gave every control with
its label (`textbox "Customer name:"`, `radio "Medium"`, `checkbox "Bacon"`, `InputTime
"Preferred delivery time:"`, `button "Submit order"`). Fills 0.60-0.91 s each, radio/checkbox
clicks 0.10-0.12 s, `fill e16 '11:30AM'` on the time input 0.46 s and it took. A verifying
`snapshot -i` showed `= "Hari Test"`, `[checked]` on Medium/Bacon/Onion, `InputTime ... = "11:30"`.
Submit 0.33 s, `get text` 0.08 s returned the echoed JSON: `custname "Hari Test"`, `size "medium"`,
`topping ["bacon","onion"]`, `delivery "11:30"`, `comments "Ring twice"`. The whole `<pre>` body
came back as one whitespace-collapsed, double-escaped `text "{ \"args\": {}, ..."` line.

Run mode: 10.66 s, 1 model call (model 3.8 s, env **7.3 s**: five fills plus the submit
navigation). Answer was the `"form": {...}` block pulled by regex, correct. Stored in the registry
with role targets and `contract=1`.

### MCP surface

`bdu mcp` answered `initialize` and `tools/list` in 0.28 s. 14 tools:

```
click      Click a ref (e42) or role and name.
close      Close the session tab.
fill       Fill a target; submit presses Enter after typing.
get_text   Subtree as role name = value -> href lines.
get_url    Read the page URL.
key        Press Enter, Tab, or Control+a.
open       Creates the session tab, settles.
program    Execute a program with no model.
run        reads the page, asks the model for one complete program, executes it with guards, and re-enters the model only if a guard fails.
screenshot Capture the viewport as a JPEG image (at most 1280 pixels wide).
scroll     Scroll the page by pixels.
select     Select an option by value or label.
settle     Wait until the page is quiet.
snapshot   Typed state: eNN role name = value -> href [states].
```

No `get_title`, no `registry`. `key`'s description reads as if only three keys exist. `run`'s
description starts lowercase mid-sentence (pasted from the skill).

## 2. Where it was slow and where the time went

- **Model latency dominates `run`.** On the one-call tasks the environment took 0.06-1.9 s and the
  model 3.6-5.2 s, of which 2.4-4.5 s was time-to-first-token. A frontier model writing a
  10-line program is the floor; replay (1.9 s, 0 calls) is the only thing that beats it.
- **Navigation-heavy goals explode.** Task 3's 49 s is 11 round trips at ~2.8-4.4 s each plus
  env time. The "one complete program" contract means every exploratory look is a deopt, and the
  brief re-sent each call grew the cached context to 218k tokens read.
- **Fills are 0.6-0.9 s each on trivial pages, 1.9 s on justice.gov.** `--profile` on the
  justice.gov fill showed `connect 48 ms, lift 436 ms, settle at 1870 ms dur 0` with ~1.4 s
  unaccounted between lift and settle; the span tree hides the typing/wait that is the actual
  cost. The httpbin `run` spent 7.3 s of env time on five fills and a submit.
- **Everything else is fast.** Snapshot 40-230 ms, clicks 100-800 ms, `get text` 50-110 ms,
  process spawn negligible. The CLI is not the bottleneck; the agent turns around it are.
- One transient `no Chrome at http://127.0.0.1:19223 ... operation timed out` (3.1 s) on
  `program` right after a click; `curl /json/version` answered in 14 ms a second later. Not
  reproduced.

## 3. When I wanted to bypass it, ranked by frequency

1. **Query the DOM by selector or text (6 times).** `#flash` on herokuapp; "a link whose text
   contains Civil Division" on three justice.gov pages; `.usa-menu-btn`; `tr.athing` on HN. Every
   one of these was a one-line `querySelector` and instead was a `snapshot --full | rg` loop,
   sometimes across 19.5 KB of tree. The error messages made it worse: `link on page:` lists five
   arbitrary links out of ~200, not the nearest matches.
2. **Structured extraction (3 times).** HN's table came out of `get text 'table ""'` as 678
   flat lines, 26.9 KB, with row boundaries dropped and every leaf printed twice
   (`link "syllogism"` then `text "syllogism"`). The same `Runtime.evaluate` over CDP returned 30
   `{rank,title,url,points,comments}` objects in 188 ms and 5.9 KB. The httpbin JSON came back as
   a single escaped string; the Civil forms list needed me to eyeball headings.
3. **Click something the tree misdescribes (3 times).** The DOJ hamburger is a `<button>` on
   screen but the tree shows `image "open menu icon"` + `text "Menu"`, and clicking the text fails
   with `kElementOffscreen` while the screenshot shows it. The `run` model hit the identical wall
   twice (calls 2 and 6). I wanted `el.click()`.
4. **Control the viewport / force a reload (2 times).** The owned browser is 485 px wide, so
   justice.gov served its mobile layout and hid the primary nav behind the hamburger; most of
   Task 3's pain in both modes traces to that, and bdu has no way to see or set the viewport.
   `open <same-url>` returned in 54 ms without navigating (the dynamic-loading page kept its
   "Hello World!" and lost its Start button); I had to `close` then `open`.
5. **Wait for a condition from the CLI (1 time).** After `click 'button "Start"'` returned in
   0.21 s the page said `text "Loading..."`; settle does not see timer-driven UI. `expect text`
   inside a `program` did poll (5.55 s), but there is no `bdu wait`.
6. **Batch a form (1 time).** Eight fills as eight processes was fine on wall time but eight agent
   turns; `program` handles it and the skill buries that.

I did not need to escape to finish any task; the CDP call above was for comparison only.

## 4. What the snapshot and brief got wrong or hid

- `snapshot -i` hides static text, so it hid the flash message, which is the one thing Task 1
  asks for. It showed the flash's "×" close link and nothing else; the agent has to guess that
  `--full` or an untargeted `get text` exists.
- The hamburger button has no role; a visible button becomes an image plus a text node, and the
  text node is reported offscreen.
- `... 65 more lines (use focus or full)`: there is no `focus` option in `snapshot --help`.
- Accessible names are polluted with hidden tooltip text: `link "Report Cyber Fraud Links to
  other government and non-government sites will typically appear with the "external link" icon
  ..."`. Fifteen links on one page carry that suffix.
- `get text` doubles every leaf and drops `row` nodes, so tables lose their shape.
- Snapshot order puts `main` before `document`/`banner` under budget; the first screen of a
  justice.gov snapshot has no header at all, so the nav is invisible unless you read to the end.
- Run answers leak the read format (`-> https://...`, ` `).
- `click 'link "comments" @2'` returned `no element matches only 1 matches for link "comments"`:
  exact match found the nav link and `@2` did not fall through to substring matches. `--json` on
  any failure prints plain text, not JSON.
- `--verbose` printed nothing for `program`. `program --lang py` exists (a sandboxed Python with
  "host functions") but the skill does not mention it and I could not discover the function names
  (`get_text`, `globals` both "unknown host function").

## 5. Three changes, in order

1. **Give me a grounded query, not just names.** `bdu get text --css '#flash'`, `bdu find 'css
   or text'` returning refs, and positional targets in the DSL (`table "" row @1 link @2`, or
   `link @3 in main`). This removes most of section 3 and lets `run` write cacheable programs for
   pages like HN where the target has no stable name. A guarded `bdu eval '<js>'` for the
   remainder would stop me opening a websocket.
2. **Make reads structural and deduplicated.** Keep `row`/`cell`/`listitem` boundaries, print each
   leaf once, and add `--json` output for `get text` and `read lines` that yields rows of
   `{text, href}`. Put alerts/status/flash and any text that changed since the last action into
   `snapshot -i`. Strip tooltip text from names. Today the tool's own output is the largest token
   sink in the loop.
3. **Make the action layer tell the truth and let `run` look cheaply.** Expose unnamed clickable
   containers as buttons, use the same visibility test the screenshot uses, make `open` always
   navigate (or add `reload`), add `bdu wait text|url|<target>`, and let a program `peek` without
   it counting as a deopt. Task 3's 11 calls were mostly looking, not acting; charging a full
   round trip for each is why `run` is 9x slower than a human-paced step session on the same site.

## 6. Verdict

For a form on a well-labelled page bdu is better than driving CDP or Playwright myself: the
snapshot gives me labels and refs in 80 ms, fills and clicks are reliable, and the login run was
one model call, 5.5 s, then 1.9 s and free on replay. The moment the page stops being a form the
advantage inverts. On justice.gov I spent twenty turns fighting a lossy accessibility tree and a
false "offscreen" verdict, and `run` spent 49 s and 11 frontier-model calls on the same site to
reach an answer it then could not cache; a `querySelectorAll` over the websocket would have
found the forms page in one call and the HN table in 188 ms with structure intact. With
Playwright I keep the CSS and text engines, `locator.all()`, `page.evaluate`, viewport control
and a waiting primitive, and I pay for it in a stateful process; bdu trades all of that for
stateless one-shots and a program cache, and today the cache only pays when the model happens to
write name-based targets. I would reach for bdu's `program` as a cheap batched form filler and
for `run` on goals I expect to repeat; for anything that involves finding something on a page I
would still open the websocket.
