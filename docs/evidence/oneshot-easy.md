# Easy one-shot investigation

Baseline: main `62ad4e5`, `bench/results/omw-easy-main-today.jsonl`, Sonnet 5.5,
user Chrome on 19222. 10 tasks, 49 calls, 6/10 judge pass, median wall 23.7 s.
`uv run bench/profile.py /home/rathi/Documents/Git/browser-dom-use/bench/results/omw-easy-main-today.jsonl`
reports executor `success` as 0/10 because the harness reserves that field for deterministic
expectations (these OMW tasks have none). Use the judged file for accuracy.

## Ranked deopts

40 events across 49 calls. Literal profile taxonomy: format 19, other 12, action 4,
expect-text 3, no-match 2; expect-url, expect-target, stale-ref, parse, navigate: 0.
The two largest *mechanisms* are incomplete programs and actionability failures;
`other` hides six action failures because `DOM.getNodeForLocation` contains no action verb.

1. **Incomplete program / format: 19 (47.5%).** Civil Division forms: calls 1–5
   navigate, guard/read, and stop; calls 8–9 read and stop again. UPS: six programs
   end after navigation/menu reads. Apple specs: call 1 only navigates and guards,
   call 2 reads the table and returns. Best Buy: search + URL guard stops, then reads
   the results in a second call. The whole-task prompt explicitly permitted ending
   without return; it also prohibited container answers even for browse/list tasks.
2. **Actionability: 10 (25%).** Six `DOM.getNodeForLocation` failures (BBB once,
   UPS five times), plus four intercepted actions (DOJ form twice, Thumbtack div,
   UPS heading). Document-vs-viewport coordinates are the primary actionable source:
   after scrolling, a viewport point is hit-tested as a document point. This can
   report no node or a completely unrelated form/heading. Real overlays remain errors.
3. **Missing tool call: 4 (10%).** BBB, BoardGameGeek, Thumbtack: assistant emits no
   run_program, causing an otherwise unnecessary retry. No fabricated tool result.
4. **Text guard failures: 4 (10%).** BoardGameGeek: Hotness absent three times;
   verification text present once. The profile puts the negative guard in `other`.
5. **No match: 2 (5%).** Drugs searchbox role absent; UPS textbox Search absent.
6. **Answer validation: 2 (5%).** Newly detected BBB block; Thumbtack raw page dump.

All per-task programs and deopt reasons were inspected. The baseline JSONL has an empty
`trace` for bdu and no `tool_results` field; saved per-task result.json files contain
only action_history/final answer, also no tool_results. Re-entry payloads therefore
cannot be reconstructed as observed evidence. The reasons above are executor diagnostics,
not guessed tool output. `bench/oneshot-easy-tasks.json` preserves the exact 10 definitions.

## Changes

- Whole DSL guidance requires actions, guards, reads, return in the same program;
  specifically forbids stopping after navigate/expect just to get a brief. A complete
  specs example demonstrates live reads after navigation. Computation may still need
  a second call in DSL; this change does not change the Python default or interpreter.
- Browse/list answers may include relevant container reads introduced by an answer
  sentence. Prefer observed URLs and evidence-backed guards. Re-entry repeats the
  complete-program requirement. Brief budget remains 1500.
- Convert viewport CSS coordinates to document CSS coordinates only for DOM hit tests;
  preserve viewport coordinates for trusted input. Unit coverage includes both axes,
  fractional offsets, CSS-vs-device units, and missing metrics. Chrome acceptance adds
  a target at (2200, 4000) to exercise automatic scrolling on both axes.

## Validation

Pending: unit tests, headless actionability acceptance, locked 10-task run and judge,
locked 30-task smoke regression. Merge requires fewer calls and judge pass >= 6/10.
