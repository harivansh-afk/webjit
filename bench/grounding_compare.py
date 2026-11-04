#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["anthropic>=0.79,<1", "playwright>=1.50,<2", "selectolax>=1.0.2"]
# ///
"""Paired grounding and grade measurements using the unchanged harness and judges."""
import argparse
import json
import os
from pathlib import Path
from harness import ROOT, load_tasks, read_results, redact, run_one


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("suite", choices=["grounding", "grade"])
    parser.add_argument("--results-dir", type=Path, default=ROOT / "bench/results/grounding")
    parser.add_argument("--after-binary", type=Path, default=Path("/tmp/bdu-grounding/bdu-after"))
    args = parser.parse_args()
    assert os.environ["BDU_CDP"] == "http://127.0.0.1:19235"
    folder = args.results_dir
    folder.mkdir(parents=True, exist_ok=True)
    suites = [("smoke", "tasks.json"), ("gate", "omw-easy-gate20.json")] if args.suite == "grounding" else [("easy", "omw-easy.json")]
    for suite, task_file in suites:
        for repeat in range(1, 2 if args.suite == "grounding" else 3):
            for index, task in enumerate(load_tasks(ROOT / "bench" / task_file)):
                arms = ["before", "after"] if args.suite == "grounding" else ["off", "grade"]
                if (index + repeat) % 2 == 0:
                    arms.reverse()
                for arm in arms:
                    path = folder / f"{suite}-{arm}.jsonl"
                    if any(r["task"] == task["id"] and r["repeat"] == repeat for r in read_results(path)):
                        continue
                    os.environ["BDU_VERIFY"] = "grade" if arm == "grade" else "0"
                    binary = Path("/tmp/bdu-grounding/bdu-before") if arm == "before" else args.after_binary
                    row = run_one(task, "bdu", repeat, "claude-sonnet-5-5", binary, 180, False)
                    row["comparison_arm"] = arm
                    with path.open("a") as stream:
                        stream.write(redact(json.dumps(row, ensure_ascii=False)) + "\n")
                        stream.flush()
                        os.fsync(stream.fileno())
                    print(f"{suite} {arm} r{repeat} {task['id']}: {row['success']} {row['wall_s']:.2f}s error={bool(row.get('error'))}", flush=True)


if __name__ == "__main__":
    main()
