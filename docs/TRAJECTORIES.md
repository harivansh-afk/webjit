# Trajectories

Every `webjit run` saves a local training record when it finishes, including call-cap
exhaustion and recoverable errors. Set `WEBJIT_TRAJECTORIES=0` to disable collection.
Set `WEBJIT_TRAJECTORY_DIR` to override the default root:

```
~/.local/share/webjit/trajectories/
  2026-11-05/
    <run-id>.json
    judge.json
```

Dates are UTC. Run IDs combine nanosecond time and process ID. Files are mode 0600;
trajectory directories are 0700. Writes publish complete JSON atomically. A failed
write prints a warning and does not change the answer. Process termination (for
example SIGKILL or a harness timeout) cannot guarantee an end-of-run record.

## Schema version 1

Each record is one JSON object, with these top-level fields:

- `schema_version`, `webjit_commit` (build-time Git HEAD), `run_id`, `date`, `goal`,
  `start_url`, `session`, `recording_id`, and `requests_path`. The recording ID is
  the parent directory of the atlas recorder's `requests.jsonl`.
- The run result: `answer`, `success`, `blocked`, `models`, `programs`, `languages`,
  `model_calls`, token totals and per-call usage, `wall_s`, `env_ms` (browser time),
  timing phases, effects, deopts, optional verifier verdicts, warm-path fields,
  SDK events, and screenshot count/bytes. `evidence_contract_verdict` distinguishes
  accepted, not-required, warm acceptance and absence of an accepted return. Errors include `error` and available
  evidence. Missing fields on errors mean unavailable, not zero.
- `events`, in capture order: planner inputs (exact messages, including initial
  brief and subsequent feedback), planner outputs (verbatim program, actual model,
  token usage, executor outcome, proof summary and evidence contract), executed
  DSL statements and Python host calls (target, result/read values, timing and
  failure reason), and registry replay evidence. Python computation stays in the
  original program; host calls record its interactions with the browser. Parallel
  events may interleave; steps are local to their program/segment.
- `truncated` and `truncated_values`: a boolean and JSON pointers identifying
  string values shortened to at most 64 KiB of UTF-8, without splitting a codepoint.
  This applies independently to each value, including programs, briefs and reads.
  Oversized structured result/value/body payloads become `{value, truncated: true,
  encoding: "json_prefix"}` objects holding a bounded JSON prefix.
  Verbatim means before required privacy redaction and this size limit.

`settle_ms` measures time inside existing settle waits; `elapsed_ms` measures the
whole operation. The existing settle after an action batch is separately recorded
as `batch_settle`, since multiple actions can share it. Surfaces without settle
instrumentation report null. These are
observations of existing operations, not extra settling or browser calls. The
writer runs after the measured task; file serialization and I/O still have a
small end-of-command cost. Planner decisions, prompts and call caps are unchanged.

The terminal `done`/`return` statement and its result/proofs are in `final_return`
and `events`;
`planner_output.outcome.status/reason` and `evidence_contract` retain the executor's
contract verdict and evidence independently of any optional model verifier.
A warm acceptance has its own `warm`/`warm_decisions` evidence instead of a planner
return. A cap has no accepted final return. All attempts remain in the record.

## Judging

Harness rows carry `trajectory_path` and `run_id`. After `bench/judge.py` grades a
row, it atomically merges the verdict into the neighboring `judge.json`, a map
keyed by run ID. Each entry includes `judge_a`, `judge_b` (including reasoning),
`judge_stages`, `judge_model`, `evidence_version` and truncation metadata. A lock
prevents parallel graders overwriting each other. Rows without trajectories remain
supported. Attachment failures are reported as `trajectory_judge_error` on the
judged row, without discarding the grade.

## Local analysis and export

```
webjit trajectories stats
webjit trajectories stats --since 2026-11-05
webjit trajectories export --jsonl /tmp/training.jsonl
webjit trajectories export --jsonl /tmp/judged-training.jsonl --judged-only
```

Stats report total and judged counts, separate A/B pass rates, mean calls and input/
output tokens per run, overall and by start-URL hostname. `--since` is inclusive.
Unjudged runs are excluded from pass-rate denominators. Judge errors remain failed
verdicts, consistent with the benchmark. Empty denominators are JSON null.

Export writes one JSON object per run per line: the full record plus a joined
`judge` object when available. Nested events stay nested; dates and sidecars are
flattened into this single JSONL stream. Unicode line separators are escaped.
`--judged-only` selects records with attached verdicts, including failed runs.
Export refuses to overwrite an existing file. Neither command starts a browser.

## Privacy

Trajectory files never leave the machine. No webjit trajectory command uploads or
shares records; export only writes a local file. Existing planner requests and
atlas processing are unchanged and are separate from trajectory storage.

Cookies, Cookie2, Set-Cookie, Set-Cookie2, Authorization and Proxy-Authorization
are redacted using the recorder's header rules, recursively. Header-like text in
programs, briefs, reads and judge reasoning is conservatively removed by line.
Known API-key, auth-token and password environment values are removed too.
Screenshot payloads are omitted; their metadata and encoded sizes are retained.
Records can still contain private page content, task text and personal information;
keep the directory private and review exports before using external training tools.
