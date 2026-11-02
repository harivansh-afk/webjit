#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Print per-task medians and sums of those medians (all trials, including failures)."""

import argparse
from collections import defaultdict
from pathlib import Path
from statistics import median

from harness import ARMS, ROOT, read_results, today

FIELDS = ("wall_s", "model_calls", "input_tokens", "output_tokens")


def stats(rows):
    return [median(row[key] for row in rows) for key in FIELDS]


def cell(values, passed, count):
    wall, calls, tokens_in, tokens_out = values
    return (
        f"{wall:.2f}s / {passed}/{count} / {calls:g} / {tokens_in:g} / {tokens_out:g}"
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "results", nargs="?", type=Path, default=ROOT / f"bench/results/{today()}.jsonl"
    )
    args = parser.parse_args()
    rows = read_results(args.results)
    if not rows:
        parser.error(f"no completed run records in {args.results}")
    groups = defaultdict(list)
    seen = set()
    for row in rows:
        key = (row["task"], row["arm"], row["repeat"])
        if key in seen:
            parser.error(f"duplicate run: {key}")
        seen.add(key)
        groups[row["task"], row["arm"]].append(row)
    if len({row["model"] for row in rows}) != 1:
        parser.error("cannot compare mixed models")
    print(
        f"Model: {rows[0]['model']}. Each cell: median wall / success / median calls / "
        "median input tokens / median output tokens. Failures included."
    )
    print("\n| Task | " + " | ".join(ARMS) + " |")
    print("| --- | " + " | ".join("---" for _ in ARMS) + " |")
    totals = {arm: [0.0] * len(FIELDS) for arm in ARMS}
    for task in dict.fromkeys(row["task"] for row in rows):
        cells = []
        for arm in ARMS:
            trials = groups[task, arm]
            if trials:
                values = stats(trials)
                totals[arm] = [a + b for a, b in zip(totals[arm], values, strict=True)]
                cells.append(
                    cell(values, sum(t["success"] for t in trials), len(trials))
                )
            else:
                cells.append("—")
        print(f"| {task} | " + " | ".join(cells) + " |")
    cells = []
    for arm in ARMS:
        trials = [row for row in rows if row["arm"] == arm]
        cells.append(
            cell(totals[arm], sum(t["success"] for t in trials), len(trials))
            if trials
            else "—"
        )
    print("| TOTAL | " + " | ".join(cells) + " |")
    print(
        "\nTOTAL sums per-task medians; success counts passing runs / recorded runs. "
        "Missing cells are not zeroes. Wall includes model time; session cleanup is excluded."
    )


if __name__ == "__main__":
    main()
