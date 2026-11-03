# Evidence-gated whole DSL returns

Implementation: branch `evidence-return`, based on main `98999ea`. This experiment
changes only the whole DSL agent contract; Python and legacy direct DSL programs
remain supported. A direct/stored program containing `require` opts into the contract.

`require <label>` declares opaque requirements, numbered r1, r2, ... in first-seen
order. Exact repeated labels retain their IDs across deopts. The executor retains
requirements in the same session; it never infers semantic entailment from a label.
`expect` guards are numbered g1, g2, ... per program, only after they pass. A return
cites `proved r1=read_variable, r2=g1, ...`. Each requirement needs a non-empty
read executed in this program or a passing guard in this program. Old values remain
available for answer placeholders; old proofs must be re-observed. Unknown and
duplicate requirement citations fail closed. Missing requirements/proofs and mostly
free-prose answers deopt in the same tab/state, with current brief, accumulated
reads and requirement IDs. The twelve-model-call cap is unchanged.

Grounding is a syntactic bound: at least one non-empty `{variable}` placeholder,
at most six connective words per placeholder and twelve total. The executor
substitutes once, so braces in page data cannot trigger further substitutions.
This does not prove semantic relevance: an unrelated non-empty read can satisfy
an opaque requirement, and an option's presence is weaker than selected state.
The prompt explicitly requests guards for applied filters, detail pages and sorts.

Evidence programs execute sequentially in the existing tab. This keeps guards and
read provenance local and avoids helper-tab evidence being mistaken for current-tab
state. Existing parallel execution remains for programs without requirements.
Registry canonicalization/unparse preserves require/proved and replay validates them.

## Gate protocol

Agent: `claude-sonnet-5-5` (including formatting model). Prompt `whole`, DSL,
registry disabled; one repeat, user's Chrome at `http://127.0.0.1:19222`.
All harness invocations acquire `/tmp/bdu-chrome-19222.lock` using `flock`.
Each row retains `/proc/loadavg` at start/end, program/tool-result traces and binary
SHA-256. Judging uses unchanged `bench/judge.py` (Opus A/B). Failures, blocks,
timeouts and judge errors remain in the denominator. Lock waiting is outside row wall.

The 18-task set matches the previous Python-default comparison: medium/hard in
`bench/omw-tasks.json`, excluding cart-write tasks
`2c8ef01a92c71ba9ef2e59bb17eea2b3` and `199be0b54a436daee74247971fc684ee`.
Easy seed 31 was copied from `.worktrees/oneshot-easy/bench/omw-easy-heldout-31.json`
(byte-identical to the file already present on main).
Historical main controls are the user-specified runs, not fresh reruns. Their judge
B has no exported observations, a known confound; branch B has real execution traces.
The gate is the requested operational rule, not a statistical superiority claim.

Merge requires medium/hard A >=4/18, B >0/18, and easy A >=5/10. If initial gates
fail, diagnose every failed task from program/result traces, make one fix, and rerun
failed tasks only. Report the initial and retry-assisted results separately.

## Commands

Credentials are inherited from environment and never included in artifacts.
Commits were pushed before checks, per the supplied project instructions.

```sh
cargo test -p bdu-program --test parser --test executor
cargo test --workspace --lib --bins
cargo build --release -p bdu
uv run --no-project bench/evidence_return.py
# After the one diagnosed fix, if required:
uv run --no-project bench/evidence_return.py --round retry
```

The runner gives each suite its explicit task-ID selection and invokes:

```sh
flock /tmp/bdu-chrome-19222.lock uv run --script bench/harness.py --arms bdu --repeats 1 --tasks-file bench/omw-tasks.json --levels medium,hard --tasks <18-IDs> --bdu "$PWD/target/release/bdu" --results bench/results/evidence-return/mh-initial.jsonl
uv run --script bench/judge.py bench/results/evidence-return/mh-initial.jsonl
flock /tmp/bdu-chrome-19222.lock uv run --script bench/harness.py --arms bdu --repeats 1 --tasks-file bench/omw-easy-heldout-31.json --tasks <10-IDs> --bdu "$PWD/target/release/bdu" --results bench/results/evidence-return/easy31-initial.jsonl
uv run --script bench/judge.py bench/results/evidence-return/easy31-initial.jsonl
```
