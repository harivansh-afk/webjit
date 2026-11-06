Incomplete setup sample. Four completed task rows are retained for audit; this
sample was stopped when a later private Xvfb launch failed with a displayfd pipe
error. The harness fix keeps the reader open until Xvfb cleanup and has a
hermetic regression test. Use `2026-11-06-real-smoke-v3.jsonl` for the six-task
headed sanity comparison. No rows from this incomplete sample enter that table.

The captured setup failure is in `xvfb-startup.json`.
