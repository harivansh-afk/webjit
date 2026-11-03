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

## Results and decision

**Both initial gates pass. Merge authorized; no fix or retry was performed.**
Code at `218eac2`, release SHA-256
`00ca6268c6a4b47c9cad94ab1289385a0fc9738a04164542e0391253e72392ed`.

| Medium + hard | Judge A | Judge B | Recorded calls | Median wall | Median start load |
|---|---:|---:|---:|---:|---:|
| main | 1/18 | 0/18 | 81 | 28.5 s | unavailable |
| branch | 4/18 | 3/18 | 136 | 62.9 s | 22.605 |

| Easy seed 31 | Judge A | Judge B | Recorded calls | Median wall | Median start load |
|---|---:|---:|---:|---:|---:|
| main | 5/10 | 0/10 | 22 | 15.5 s | 37.050 |
| branch | 6/10 | 7/10 | 47 | 33.9 s | 25.865 |

Calls are **recorded totals**, not exact totals on medium/hard: DBLP exited without
usage JSON in both main and branch. Branch has 136 recorded calls, bounded 136–148
under the 12-call cap (main: 81–93). Easy totals are exact. All 18/10 tasks remain
in score and wall denominators. No judge API/schema errors occurred. All 28 branch
rows retain start/end load, binary identity and prompt identity. All browser-tab
cleanup checks passed. No VM, snapshot, or persistent daemon was created.

The historical medium/hard control lacks load readings; easy branch load was lower
than control. Median wall more than doubled on both suites. This contract trades calls/latency for accuracy on this repeat;
it does not meet the project's separate speed/call goals. Both gates are a single
repeat on changing live sites with an historical control. Judge B's control had no
exported observations; do not interpret the B difference as an isolated causal effect.

The easy harness was queued separately under the same flock to overlap medium/hard
judging. The resumable runner's later redundant easy invocation was cancelled while
waiting for the lock; no row was repeated or replaced. Easy was judged with the
same `uv run --script bench/judge.py bench/results/evidence-return/easy31-initial.jsonl`.

## Per-task evidence

A/B are independent verdicts, not an executor success flag. Calls/wall/load are branch
measurements; load is the first field of `/proc/loadavg` at row start. Full raw and
judged rows are in `bench/results/evidence-return/`; the judged rows include programs,
tool results, detailed reasons, load at both ends and unchanged judge stages.

### Medium/hard

| Task | Main A/B | Branch A/B | Calls | Wall | Load | Trace assessment |
|---|---:|---:|---:|---:|---:|---|
| `d730f4ff450da1bd60a836163736ef6a` | 0/0 | 0/0 | 12 | 139.3 s | 22.64 | Reached REI, repeated missing links/guards, exhausted 12 calls; empty answer. |
| `5d542a7ec1fa142ba73cc87d970caf39` | 0/0 | 0/0 | unknown | 133.9 s | 24.52 | AX tree timed out twice after navigating to search; no final JSON, usage or recoverable program trace. |
| `0e42c3a73f2aece1f854e0ba55b7c8b0` | 0/0 | 1/0 | 7 | 38.6 s | 21.85 | Opened station reviews; lowest-rating guard failed; substituted 1/2-star presence, which B correctly rejects as sort proof. |
| `2c20d87a046fadcb6ff07ee877bfbf37` | 0/0 | 1/0 | 7 | 60.0 s | 21.81 | Navigated to 2022 PDF with passing URL guard; PDF document read empty; long older reads truncated final page brief in exported trace. |
| `b922508886ded315c9835457a6eb43ea` | 0/0 | 0/0 | 4 | 26.8 s | 21.16 | Filtered heading confirms requested job filters; count says 2 but all-Professor heading read returned 4 titles including unrelated entries. |
| `b320c68bffc1f3c7f2a8dc9d5478fb27` | 0/0 | 1/1 | 3 | 29.4 s | 21.38 | Navigated to actual walkthrough, read Walkthrough heading and game link; both judges pass. |
| `207e933d1bba815bcb58664b5d82c085` | 0/0 | 0/1 | 1 | 13.8 s | 22.72 | Constructed filtered Ohio City URL; returned heading only. A rejects missing filter proof; B credits observed URL/result heading. |
| `636b07af4dd97c1793733db1fd1b90b8` | 0/0 | 0/0 | 12 | 56.2 s | 22.69 | Failed bag-material/filter targets and guards; twelve calls, no answer. |
| `fb7b4f784cfde003e2548fdf4e8d6b4f` | 0/0 | 0/0 | 6 | 19.7 s | 22.98 | Submission Guidelines click had no effect; Enter plus homepage title was accepted by executor as opaque proof; both judges reject. |
| `c801d1c951f59297f526bab84fa86c6e` | 0/0 | 0/0 | 12 | 110.3 s | 22.28 | Reached Labyrinthine reviews, failed negative/filter controls; twelve calls without answer. |
| `1ab384fb3a791edfb410213cc6b82151` | 0/0 | 0/0 | 12 | 108.8 s | 22.18 | Dynamic simulation/iframe work remained incomplete; missing tool calls and exploratory reads consumed cap. |
| `367d843c640637745e8fafa741cca13b` | 1/0 | 0/0 | 9 | 77.7 s | 21.31 | Specific condo observed, but wrong table labeled pricing; rent not reported; both judges reject. |
| `824eb7bb0ef1ce40bfd49c12182d9428` | 0/0 | 0/0 | 5 | 41.0 s | 22.49 | Observed Access Denied; no matching swimsuit; block explanation remains a failure. |
| `fcf4952d2a1d80ea505c555c3c3b54e7` | 0/0 | 0/0 | 12 | 87.3 s | 22.57 | Car/engine filter confirmation failed; twelve calls, no answer. |
| `c39d6c245f8243993e707d54d2f4acec` | 0/0 | 1/1 | 4 | 74.2 s | 22.64 | Advanced Ahri carousel, observed named final skin and champion page; both judges pass. |
| `f707d765bca668830745d20807d7bee6` | 0/0 | 0/0 | 6 | 59.3 s | 24.46 | Only Young filter selected; Female/English Spot not applied, Apply not clicked; returned filter panel. |
| `1223b07536a87e0170ff87cbbebd1d3c` | 0/0 | 0/0 | 12 | 65.8 s | 23.38 | Quiz iframe configuration/completion not demonstrated; twelve calls, empty answer. |
| `442a450e696a96085257db6297891a4d` | 0/0 | 0/0 | 12 | 89.4 s | 24.75 | Calculator navigation/read work incomplete; twelve calls, empty answer. |

### Easy seed 31

| Task | Main A/B | Branch A/B | Calls | Wall | Load | Trace assessment |
|---|---:|---:|---:|---:|---:|---|
| `005be9dd91c95669d6ddde9ae667125c` | 0/0 | 1/1 | 2 | 16.4 s | 25.75 | Observed requested page/data; both judges pass. |
| `7b182a5087347d494b48a29dbc0f1d3e` | 1/0 | 1/1 | 5 | 34.5 s | 25.55 | Observed requested page/data; both judges pass. |
| `26a0e5c21c145dd8448aa92f35bec5ea` | 0/0 | 1/1 | 5 | 50.1 s | 24.09 | Observed requested page/data; both judges pass. |
| `c09721cc937d4dcfb391a0bc2c574b28` | 0/0 | 0/0 | 6 | 34.7 s | 24.61 | No actual next available campsite date was observed. The agent reported the January 10, 2027 release date as the next availability, which conflates when reservations open with when a site can be booked. The result of clicking 'Next Available' was never read, and the availability table was only partly observed. |
| `662ae0f2d3ac851dbcdd245f908277e3` | 0/0 | 0/0 | 12 | 80.8 s | 23.64 | Call cap reached without answer; traces end in location-option lookup/exploration. |
| `34992feb69eb8e788faa06868b365c49` | 0/0 | 1/1 | 7 | 38.3 s | 30.42 | Observed requested page/data; both judges pass. |
| `b6d10e9bd19b4009a02dea0e98f4e1ae` | 1/0 | 0/0 | 1 | 19.7 s | 31.14 | The final answer reports only the Eastern Conference table. The standings page contained a second table, likely the Western Conference, which was never read or included. The answer therefore does not give the full current MLS standings. |
| `180ed2ec377ef3a4af9035a21522091a` | 1/0 | 0/1 | 7 | 33.3 s | 28.55 | The history does not show that the agent navigated from umich.edu to a UM-Dearborn giving page. No page content backs the 'Give Now' link or its URL in the final answer. The agent's 'proved' annotations are self-claims, not evidence. |
| `29526b17a32485742b5ab63507e99417` | 1/0 | 1/1 | 1 | 14.3 s | 26.98 | Observed requested page/data; both judges pass. |
| `f00e7accfb4a5e09680bdb326e6274ad` | 1/0 | 1/1 | 1 | 16.7 s | 25.98 | Observed requested page/data; both judges pass. |

## Programs that worked and did not

The following are actual final programs; earlier navigation/actions remain in raw traces.
These are session continuations, not standalone first programs.

Ahri: both judges pass. Earlier programs advanced the carousel; this continuation reads
the observed final skin and retains the requirement IDs. The literal “22 of 22” also
shows that the short-connective-word bound is syntactic, not semantic verification.

```text
require navigate to Ahri champion page
require final skin in Ahri skin list
expect text "AFTER HOURS SPIRIT BLOSSOM SPRINGS AHRI"
read last = "AFTER HOURS SPIRIT BLOSSOM SPRINGS AHRI"
read page = heading "AHRI"
return The final Ahri skin (22 of 22) is {last}, on the {page} page. proved r1=page, r2=last
```

Discogs: executor accepted this return, but both judges fail. The guard only proves
the homepage menu contains Submission Guidelines; reading the homepage title does
not establish that its destination was opened. Opaque labels cannot prevent this.

```text
require open submission overview page
key Enter
expect text "Submission Guidelines"
read title = heading
return Opened: {title} proved r1=title
```

IRS: an earlier return deopted with `Unproven requirements: r2: Form 8843 tax year
2022 opened`, keeping the same page/reads. A later program navigated to the 2022 PDF
and cited a passing URL guard. A passed, B failed because the PDF had no readable
content and the final brief was omitted by trace truncation. This is retained as
an evidence visibility limitation, not “fixed” by weakening or rerolling the judge.

Grounding also rejected free-prose formatting in IGN, IRS, DMV and giving-page
continuations; subsequent programs used observed placeholders. It does not validate
that short literal text is only connective, nor that cited reads semantically entail
a requirement. The judgments, including failures, are the accuracy gate.

## Verification and remaining limitations

Parser/executor integration: 48 + 96 passing. Workspace library/binary unit checks:
74 passing. Offline harness/judge checks: 30 passing. Unit coverage includes missing,
empty and stale proofs, passing guard IDs, duplicate/unknown citations, ungrounded
placeholders/prose, stable requirement IDs across re-entry, current brief/read retention,
streamed/full execution and canonical require/proved replay. No model-backed mechanism
tests or unrelated GUI runs were used. `git diff --check` passes.

Missing task requirement declarations remain a model omission: the executor cannot
derive requirements from the goal. Citation relevance is deliberately opaque. A URL
or option-presence guard can pass while semantic completion remains unproven; the
judge rejects such cases. Large accumulated reads can push final observations beyond
the existing 4,000-character trace cap. Site blocks, unsupported iframe controls and
DBLP CDP timeouts remain unresolved. No extra fix was made because both gates passed.
