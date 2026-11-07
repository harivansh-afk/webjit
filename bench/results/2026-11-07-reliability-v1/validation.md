# Reliability verification

All commands ran in the `reliability` worktree on 2026-11-07. No push, merge or PR.

| Command | Result |
|---|---|
| `cargo build --release` | exit 0; measured release SHA-256 `c9824bdd959807b1f005cc3ae22d73ee88f68dacdc8e80eddcdcf923d45f5e58` |
| `uv run --script bench/reliability.py run --repeats 5 --arms webjit,agent-browser --model sonnet --phase cold --parallel 2 --label reliability-v1` | 100 attempts; expected exit 1: webjit 45/50, agent-browser 48/50 |
| `uv run --script bench/reliability.py backfill --arms webjit,agent-browser --model sonnet --phase cold --parallel 1 --label reliability-backfill-v1` | 12 attempts; expected exit 1: webjit 5/6, agent-browser 6/6 |
| `uv run --script bench/reliability.py report bench/results/2026-11-07-reliability-v1.jsonl` | expected exit 1; complete cold report saved in `report.md` |
| `uv run --script bench/reliability.py report bench/results/2026-11-07-reliability-backfill-v1.jsonl` | expected exit 1; complete prepared report saved beside its manifest |
| `uv run --script bench/test_measure.py` | exit 0; 13 tests passed |
| `uv run --script bench/test_reliability.py` | exit 0; 10 tests passed |
| `CARGO_TARGET_DIR=.local/validation-target cargo test --workspace --release` | exit 0; 329 passed, 0 failed, 94 ignored/live tests skipped |
| `CARGO_TARGET_DIR=.local/validation-target cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `git diff --check` | exit 0 |

The 100/12 identities are unique and complete. Every planned repeat is present.
Frozen task definitions match `reliability-tasks.json`; preparation selects exactly
its six marked tasks. Both modes use identical binary and guidance hashes.
All available model records identify `claude-sonnet-5-5`. Installed versions
were unchanged at completion: Claude Code 2.1.319, agent-browser 0.41.2,
Chromium 149.0.7827.114.

All six emulated root preparations completed and retained SDK/atlas files.
No native backfill command was present. The overlap schedule is retained in the
prepared run's `schedule.json`; at most two owned browsers ran concurrently.
All 112 cleanup records are free of warnings. No benchmark Chromium processes
remained after execution. An audit of 316 saved tool calls found no port-19222,
headed, attachment, profile or session override flags. The five timeout stdout
files lack complete tool traces and usage; their task failures and wall remain.

`recount-deopts.py` corrected only derived deopt counters offline, with no agent
reruns. The exact original rows, extractor, source/transcript hashes and executed
harness remain available. Complete-sample report math was checked against the
executed harness; the later missing-baseline gate correction does not alter any
complete-sample metric. Report metadata identifies the analysis source and
result-file hashes.
