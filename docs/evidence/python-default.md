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
