---
name: bdu
description: Drive Chrome to visit pages, fill forms, and read page data. Write guarded DSL programs for whole tasks or inspect snapshots and act step by step.
---

# bdu

Start with `bdu browser start`, then `bdu open <url>` and `bdu snapshot -i`.
Use a stable `--session NAME` on every command when shells are fresh.
Refs such as e42 are Chrome node IDs and remain valid while the node survives.
Take a fresh snapshot after navigation.

Prefer `bdu program` with DSL from stdin: you write the program; no provider key is needed.
Every action settles. Targets are e42, `role "name"`, `"name"`, or `role "name" @2`.

```text
navigate https://example.com
expect text "Example Domain"
read heading = heading
return The heading is {heading}
```

Other statements: `click TARGET`, `fill TARGET = "text" [submit]`,
`select TARGET = "value"`, `key Enter`, `scroll 800`, `expect url GLOB`,
`expect [!]TARGET`, `read all VAR = TARGET`, `read lines VAR = TARGET`,
`read VAR = /regex/`, `screenshot`, `fetch VAR = "URL"`, `js VAR = "EXPRESSION"`.

For replayable evidence, begin with `require LABEL` and end with
`return ANSWER proved r1=VAR`; passing guards can be cited as g1, g2, etc.
`bdu run "<goal>"` is optional autonomous mode and needs a provider key.

On DEOPT, inspect the supplied brief and continue from the current state.
On missing Chrome, run `bdu browser start` or configure `BDU_CHROMIUM`.
Use `bdu close` when finished; `bdu browser stop` stops the owned browser.
