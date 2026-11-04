# Grounding and verifier default experiment

Protocol: fresh build-3 Chromium on port 19235, private profile
`/tmp/bdu-grounding/profile`; Sonnet 5.5, whole DSL, 12-call cap,
registry/SDK/warm paths disabled. Smoke: all 30 `bench/tasks.json` tasks.
Grounding gate: all 20 `bench/omw-easy-gate20.json` tasks, Opus 5.5
judges A and B with observations. Grade: all 83 `bench/omw-easy.json`
tasks, two repeats each off/on, same browser and judges. Fresh controls only.
Failures remain in denominators. Record eligible results separately if needed.

Decision fixed before measurement: enable grade by default only if its judge B
score is no lower than off in each repeat and verified=true precision against B
is at least 75%. Otherwise retain off. Report recall, median wall, calls and tokens.

Measurements and final commands pending.
