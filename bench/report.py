#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Print per-task medians and sums of those medians (all trials, including failures).

Several results files may be given; their rows are merged, so arms benchmarked in
separate runs on the same model and task definitions share one table."""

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
        f"{wall:.2f}s / {passed}/{count} / {calls:g} / {tokens_in:.0f} / {tokens_out:.0f}"
    )


def load_rows(paths, fail):
    rows = [row for path in paths for row in read_results(path)]
    if not rows:
        fail(f"no completed run records in {', '.join(map(str, paths))}")
    seen = set()
    for row in rows:
        key = (row["task"], row["arm"], row["repeat"])
        if key in seen:
            fail(f"duplicate run: {key}")
        seen.add(key)
    if len({row["model"] for row in rows}) != 1:
        fail("cannot compare mixed models")
    if len({(row["task"], row["task_sha256"]) for row in rows}) != len(
        {row["task"] for row in rows}
    ):
        fail("cannot compare different task definitions")
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "results",
        nargs="*",
        type=Path,
        default=[ROOT / f"bench/results/{today()}.jsonl"],
    )
    args = parser.parse_args()
    rows = load_rows(args.results, parser.error)
    groups = defaultdict(list)
    for row in rows:
        groups[row["task"], row["arm"]].append(row)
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
