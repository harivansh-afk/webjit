# Python default: real-Chrome decision

Baseline: `62ad4e5`. Agent: `claude-sonnet-5-5`; judge: `bench/judge.py`
(`claude-opus-5-5`, both verdicts retained). Endpoint: user's Chrome at
`http://127.0.0.1:19222`. Registry disabled. One repeat per task and arm,
Initial tasks alternate arm order; subsequent pending trials run in suite/arm
batches (DSL then Python), because other workers queue full suites. Existing
trials are retained and skipped on resume. Every harness invocation holds
`flock /tmp/bdu-chrome-19222.lock`, including tab cleanup.

Run: `uv run --no-project bench/python_default.py` after `cargo build --release`.
Raw records: `bench/results/python-default/{smoke,omw}-{whole,whole-py}.jsonl`.
The 18 medium/hard tasks exclude Costco `2c8ef01a92c71ba9ef2e59bb17eea2b3`
and Macy's gift card `199be0b54a436daee74247971fc684ee`, the two cart writes.
All remaining tasks, including blocked sites and failures, stay in denominators.
Smoke uses the checked-in substring judge; OMW reports both fail-closed judges.
Calls and tokens are totals (input includes cache reads/creation); wall is the
median harness wall including failures, excluding lock waits and cleanup.

Decision pending execution. Flip only if Python passes are no lower on each
suite and calls are no higher. Any API/prompt fixes and failed-task reruns will
be recorded separately from the initial comparison.

## Initial smoke comparison

| Arm | Pass | Reported calls | Reported tokens | Median wall s |
|---|---:|---:|---:|---:|
| whole | 26/30 | 42 | 199,798 | 5.12 |
| whole-py | 27/30 | 35 | 169,098 | 4.76 |

DSL failures: `checkboxes` (returned control dump instead of required format),
`pypi` (description instead of release date), `wiki-table` (table lookup and
regex failed, answer omitted 1991), `docs-dependencies` (wrong count/format).
Python failures: `pypi` (read Dec 6, 2024 but returned debug output rather than
YYYY-MM-DD), `books-category` (CDP discovery timed out before execution),
`wiki-table` (WebSocket connection timeout). The last two have no usage JSON;
their zero calls/tokens are unreported usage, not evidence of zero consumption.
No prompt/API defect is established by the PyPI output-format failure.

Binary SHA-256: `bf93137bf29112a82c35f6230a7b0a7d42c2779ed8d54e622b33e8a741827fbb`.
Compiled from baseline Rust sources (runner/docs commit `9ea4e98`).
Verification after push: `cargo fmt --all -- --check`, `git diff --check`,
`cargo test --workspace` (215 passed, 6 ignored),
`cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --release`.

OMW decision convention (set before the Python arm): report judge A, judge B,
and their intersection. Require Python to be no lower under **each** judge,
with no more calls. This avoids choosing the favorable judge after seeing the
results. `367d843c640637745e8fafa741cca13b` (Houston condo) produced the first
DSL disagreement: A passed, B failed.
