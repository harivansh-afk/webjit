# browser-dom-use

A browser for agents that pays the model once per task, not once per step.

`bdu` attaches to a running Chrome over the DevTools Protocol, reads the page as typed state
(role, name, value, href per element, with refs that are Chrome's own node ids), and runs the
model's whole program against that state: every action settles on quiescence, every guard is
checked against typed state, independent page reads run in parallel tabs, and the model is
re-entered only when a guard fails.

```
goal ─► brief (1.5k tokens) ─► one model call ─► program ─► executor ─► answer
                                                             ├ act + settle
                                                             ├ expect / read
                                                             └ deopt → one more call
```

## Use

```sh
bdu open https://example.com
bdu snapshot -i                    # typed state with refs
bdu click e42                      # ref from the snapshot
bdu fill e17 "tomsmith" --submit
bdu get text main
bdu run "log in as tomsmith and report the flash message"
bdu profile run "..."              # span tree of where the milliseconds went
```

Chrome must be running with `--remote-debugging-port=19222` (or set `BDU_CDP`).
