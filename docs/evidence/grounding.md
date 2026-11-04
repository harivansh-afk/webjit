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

## Contract interpretation

The existing `require`/`proved` mapping stays mandatory. A valid explicit proof
citation is the alternative to copying its value into the answer. Therefore every
accepted return takes the citation branch of “substring OR cited”; no heuristic
association between opaque requirement labels and uncited variables is introduced.
Case, whitespace and numeric presentation cannot reject a properly cited answer.
The executor does not prove semantic entailment, as before; the independent judge
checks it. Unknown/duplicate/missing/empty/stale citations and invalid placeholders
retain their existing diagnostics. Empty answers still deopt as `Ungrounded answer`.
Python remains unchanged. The raw-dump heuristic and 12-call cap remain unchanged.

The first `cargo test` found two assertions for the intentionally removed prose
restriction. Their invalid-proof cases were updated; the subsequent complete
`cargo test` passed. Runtime binaries remain frozen throughout measurement.
