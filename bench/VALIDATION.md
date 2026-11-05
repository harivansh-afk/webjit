# Development sample: 2026-11-02

Branch `harness`, base `da25abf`, pinned Rust toolchain; release build completed
once with `cargo build --release`. Model `claude-opus-5-5` for all calls,
including webjit formatting. agent-browser 0.38.1, its own headless Chromium.

Exactly two distinct tasks, repeat 1 per arm. No full matrix was executed.
The dry run lists 30 tasks × 3 arms × 1 repeat = 90 planned triples.

```sh
cargo build --release
uv run --script bench/harness.py --arms webjit,ab-step,ab-batch --repeats 1 --tasks all --dry-run
uv run --no-project python -m unittest discover -s bench -p 'test_*.py' -v
uv run ruff check bench
uv run --script bench/harness.py --arms webjit,ab-step,ab-batch --repeats 1 --tasks dropdown,books-price
uv run --script bench/report.py
uv run --script bench/harness.py --arms webjit,ab-step,ab-batch --repeats 1 --tasks dropdown,books-price
# The last invocation verifies resume: zero pending, no model/browser work.
git diff --check
git push -u origin harness
```

Ruff was absent initially and installed using `uv tool install ruff`; no runtime
dependency besides anthropic was added. The eight offline unittest checks use
no browsers or model calls. They cover task count, command filtering, JSONL
recovery, command budgets, batch retry/call limits, cached input accounting,
rejection of parallel step commands, and failure-inclusive report medians.

The first four agent-browser requests failed with HTTP 400 because this model
rejects forced `tool_choice: any`/`tool`. A diagnostic invocation captured the
provider error, also before a generated response:

```sh
uv run --script bench/harness.py --arms ab-step --repeats 1 --tasks dropdown --results /tmp/webjit-harness-request-diagnostic.jsonl
```

The five rejected requests (no reported usage) are preserved in
[2026-11-02-request-rejections.jsonl](results/2026-11-02-request-rejections.jsonl).
After fixing the request, the main results retained the original two passing
webjit trials and ran only the four agent-browser trials. No additional task or
repeat was added. The six browser trials are in
[2026-11-02.jsonl](results/2026-11-02.jsonl).

The dropdown ab-step trial failed after the third model response emitted three
shell tool calls at once; the harness rejected that response without executing
those commands, enforcing one command per turn. That failure is retained, and
was not rerun. Every close subprocess exited successfully. Both batch runs
used exactly two model calls. This small sample does not establish suite-wide
performance, and the substring judge does not independently verify actions or
volatile values. The remaining 28 tasks have not been exercised end to end.

Model: claude-opus-5-5. Each cell: median wall / success / median calls / median input tokens / median output tokens. Failures included.

| Task | webjit | ab-step | ab-batch |
| --- | --- | --- | --- |
| dropdown | 2.43s / 1/1 / 1 / 2077 / 100 | 5.28s / 0/1 / 3 / 3982 / 357 | 6.98s / 1/1 / 2 / 2908 / 560 |
| books-price | 7.01s / 1/1 / 1 / 4130 / 132 | 16.35s / 1/1 / 4 / 5326 / 342 | 9.72s / 1/1 / 2 / 2731 / 380 |
| TOTAL | 9.44s / 2/2 / 2 / 6207 / 232 | 21.64s / 1/2 / 7 / 9308 / 699 | 16.70s / 2/2 / 4 / 5639 / 940 |

TOTAL sums per-task medians; success counts passing runs / recorded runs. Missing cells are not zeroes. Wall includes model time; session cleanup is excluded.
