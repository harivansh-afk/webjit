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
def judged_report(rows):
    print(
        "| Level | Arm | Judge a pass | Judge b pass | Skipped | Median wall | Median calls | Median tokens (in + out) |"
    )
    print("| --- | --- | --- | --- | --- | --- | --- | --- |")
    for level in dict.fromkeys(r["level"] for r in rows):
        for arm in dict.fromkeys(r["arm"] for r in rows):
            group = [r for r in rows if r["level"] == level and r["arm"] == arm]
            active = [r for r in group if not r.get("skipped")]
            if not active:
                continue
            a, b = (
                sum(r[j]["verdict"] is True for r in active)
                for j in ("judge_a", "judge_b")
            )
            print(
                f"| {level} | {arm} | {a}/{len(active)} | {b}/{len(active)} | {len(group) - len(active)} | {median(r['wall_s'] for r in active):.2f}s | {median(r['model_calls'] for r in active):g} | {median(r['input_tokens'] + r['output_tokens'] for r in active):g} |"
            )
    active = [r for r in rows if not r.get("skipped")]
    both = [
        r
        for r in active
        if all(r[j]["status"] == "graded" for j in ("judge_a", "judge_b"))
    ]
    agree = sum(r["judge_a"]["verdict"] == r["judge_b"]["verdict"] for r in both)
    print(
        f"\nJudge agreement (both graded, excludes skipped/ineligible/errors): {agree}/{len(both)}"
        + (f" ({100 * agree / len(both):.1f}%)" if both else " (undefined)")
    )
    print(
        f"Both graded: {len(both)}/{len(active)} attempted runs. Fail-closed errors/ineligible remain failures in pass denominators."
    )
    print(
        f"Executor tokens: {sum(r['input_tokens'] for r in rows):,} input + {sum(r['output_tokens'] for r in rows):,} output."
    )
    print(
        f"Judge tokens: {sum(r['judge_usage']['input_tokens'] for r in rows):,} input + {sum(r['judge_usage']['output_tokens'] for r in rows):,} output."
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "results",
        nargs="*",
        type=Path,
        default=[ROOT / f"bench/results/{today()}.jsonl"],
    )
    parser.add_argument(
        "--judged",
        action="store_true",
        help="read sibling judged JSONL and print external benchmark table",
    )
    args = parser.parse_args()
    if args.judged:
        if len(args.results) != 1:
            parser.error("--judged takes exactly one results file")
        path = args.results[0]
        if not path.name.endswith(".judged.jsonl"):
            path = path.with_suffix(".judged.jsonl")
        rows = read_results(path)
        if not rows:
            parser.error(f"no completed run records in {path}")
        judged_report(rows)
        return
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
