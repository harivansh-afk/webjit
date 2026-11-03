---
name: bdu
description: Drive a running Chrome with the bdu CLI. Use when a task needs a website visited, a form filled, a page read, or a goal completed in the browser. Prefer `bdu run "<goal>"` for whole tasks; use the one-shot commands when you need to look or act step by step.
---

# bdu

A browser for agents that pays the model once per task. Start its persistent headful browser
with `bdu browser start`; inspect it with `bdu browser status`, stop it with `bdu browser stop`.
Commands prefer the running owned browser (port 19223); `BDU_CDP` or `--cdp` overrides this.
Without a live owned browser they attach to port 19222. Every command is a one-shot process; refs
are Chrome's own node ids, so a ref from an earlier snapshot still works.

## Whole task in one call

```sh
bdu run "Go to https://the-internet.herokuapp.com/login, log in as tomsmith / SuperSecretPassword!, report the flash message"
bdu --json run "..."        # success, answer, model_calls, wall_s, env_ms, programs, deopts
```

`run` reads the page, asks the model for one complete program, executes it with guards, and
re-enters the model only if a guard fails. Repeated goals replay from the registry with no model.
Only grounded, evidence-proven returns under the current contract are recorded and replayed with fresh proof checks; inspect versions/proofs with `bdu registry list` and remove legacy entries with `bdu registry prune`.

## Step by step

```sh
bdu open <url>                       # creates the session tab, settles
bdu snapshot -i                      # typed state: eNN role "name" = value -> href [states]
bdu snapshot --full                  # no budget
bdu click e42                        # or: bdu click link "Logout"
bdu fill 'textbox "Username"' tom    # target is ONE argument: role "name", or eNN
bdu fill --submit 'textbox "Password"' secret
bdu select 'combobox ""' "Option 2"
bdu key Enter | Tab | Control+a
bdu scroll 800
bdu get text 'main ""'               # subtree as role "name" = value -> href lines
bdu get url | bdu get title
bdu settle                           # wait until the page is quiet
bdu close
```

Every action settles on quiescence before returning, so never add sleeps. Use `--session name`
to keep tabs apart; `--profile` prints where the milliseconds went.

## Program language (what `run` executes; also `bdu program < file`)

```
navigate <url>
click <target>                 fill <target> = "text" [submit]      select <target> = "value"
key Enter                      scroll 800
expect url <glob>              expect text "substring"              expect <target>
expect !text "..."             expect !<target>                     (waits up to 10 s)
read <var> = <target>          read all <var> = <target>            read <var> = /regex/
read lines <var> = <target>    (structured lines with hrefs)
return <answer with {var} placeholders>
```

Targets: `role "name"`, `role "name" @2` (second match; `@1` or nothing is the first), `"name"`, or `e42`. Names match exactly, then as a
case-insensitive substring. The brief's `structure:` line lists landmarks, tables, lists and
forms: read those by role instead of guessing.

## When things go wrong

- `no tab for session`: run `bdu open <url>` first.
- `no Chrome at ...`: run `bdu browser start`.
- A click did nothing: the tab must be in the foreground; do not pass `--background` for
  tabs you act on.
- A read misses: `bdu snapshot --full | rg <text>` shows the real role and name.

## Page data (Python programs)

When the brief shows `data: N json endpoints`, inspect `requests()` before
navigating further. `requests(filter=None)` returns this run's page requests;
filter is a URL substring. Dict fields: url, method, status, mime, size, action
(one-based action index or None), body (JSON parsed).

`fetch(url, method="GET", body=None, headers=None, allow_write=False)` returns
`{"status": ..., "body": ...}` using the page's credentials. URLs must be
same-origin; redirects are refused. GET/HEAD are allowed by default; other
methods require explicit `allow_write=True`. Dict/list bodies become JSON.
`js(expr)` evaluates a page expression and returns JSON-compatible values,
stringifying other types. Prefer read expressions: JS has page privileges.

`bdu --json run` includes `requests_path`. `bdu requests --session NAME` prints
the latest run's JSONL, with cookie/authorization headers redacted. Bodies are
kept for JSON/HTML below 1 MiB. See `docs/PYTHON.md` for the full contract.

DSL equivalents store JSON text: `requests rows = "/api/"`,
`fetch result = "/api/search"` (GET), `js value = "document.title"`.

The brief’s `data:` hint is opt-in with `BDU_BRIEF_DATA=1` (default off).
Recording and `requests()`/`fetch()`/`js()` remain available without the flag.
The default planner prompt is unchanged.
