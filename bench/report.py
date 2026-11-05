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

from harness import ARMS, ROOT, read_results, tag_ineligible, today

FIELDS = ("wall_s", "model_calls", "input_tokens", "output_tokens")


def stats(rows):
    return [median(row[key] for row in rows) for key in FIELDS]


def cell(values, passed, count):
    wall, calls, tokens_in, tokens_out = values
    return f"{wall:.2f}s / {passed}/{count} / {calls:g} / {tokens_in:.0f} / {tokens_out:.0f}"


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


def repeat_agreement(rows):
    groups = defaultdict(list)
    for row in rows:
        groups[row["task"]].append(row)
    repeated = [g for g in groups.values() if len(g) > 1]
    unanimous = sum(len({r["judge_b"]["verdict"] for r in g}) == 1 for g in repeated)
    pairs = [
        (a["judge_b"]["verdict"] == b["judge_b"]["verdict"])
        for g in repeated
        for i, a in enumerate(g)
        for b in g[i + 1 :]
    ]
    return unanimous, len(repeated), sum(pairs), len(pairs)


def reported_usage(row):
    """A killed CLI's zero placeholders are not measured usage."""
    key = {"webjit": "webjit", "browser-use": "browser_use", "stagehand": "stagehand"}.get(
        row["arm"]
    )
    raw = row.get(key) if key else None
    if isinstance(raw, dict):
        return all(k in raw for k in ("model_calls", "input_tokens", "output_tokens"))
    return not (key and row.get("error"))


def judged_report(rows):
    rows = [tag_ineligible(r) for r in rows]
    # Eligibility is task-wide within an arm: if any repeat hits a challenge,
    # exclude all repeats of that task from pass and repeat-agreement denominators.
    excluded = {(r["arm"], r["task"]) for r in rows if r["ineligible"]}
    print(
        "| Level | Arm | Judge a pass | Judge b pass | Ineligible tasks | Skipped | Median wall | Median env | Median calls | Median tokens | Usage rows | Repeat agreement (unanimous; pairwise) |"
    )
    print("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |")
    for level in dict.fromkeys(r["level"] for r in rows):
        for arm in dict.fromkeys(r["arm"] for r in rows):
            group = [r for r in rows if r["level"] == level and r["arm"] == arm]
            active = [
                r
                for r in group
                if not r.get("skipped") and (arm, r["task"]) not in excluded
            ]
            measured = [r for r in group if not r.get("skipped")]
            if not measured:
                continue
            a, b = (
                sum(r[j]["verdict"] is True for r in active)
                for j in ("judge_a", "judge_b")
            )
            usage = [r for r in measured if reported_usage(r)]
            env = [r["env_ms"] / 1000 for r in usage if r.get("env_ms") is not None]
            calls = (
                f"{median(r['model_calls'] for r in usage):g}"
                if usage
                else "unreported"
            )
            tokens = (
                f"{median(r['input_tokens'] + r['output_tokens'] for r in usage):g}"
                if usage
                else "unreported"
            )
            env_cell = f"{median(env):.2f}s" if env else "unreported"
            u, n, p, q = repeat_agreement(active)
            agreement = f"{u}/{n}; {p}/{q}" if n else "n/a (one repeat)"
            count = len({r["task"] for r in group if (arm, r["task"]) in excluded})
            print(
                f"| {level} | {arm} | {a}/{len(active)} | {b}/{len(active)} | {count} | {sum(bool(r.get('skipped')) for r in group)} | {median(r['wall_s'] for r in measured):.2f}s | {env_cell} | {calls} | {tokens} | {len(usage)}/{len(measured)} | {agreement} |"
            )
    print(
        "\nPass denominators exclude task/arm pairs with a challenge in any repeat. Errors and incomplete runs remain failures. Wall medians include all attempted runs, including ineligible. Usage/env medians include reported measurements from successes and failures; missing usage is not zero. Agreement uses judge b on eligible repeated tasks; pairwise counts every repeat pair."
    )
    eligible = [
        r
        for r in rows
        if not r.get("skipped") and (r["arm"], r["task"]) not in excluded
    ]
    print("\n| Arm | Verified | Judge A pass | Judge B pass |")
    print("| --- | --- | --- | --- |")
    for arm in dict.fromkeys(r["arm"] for r in eligible):
        for label in (True, False, None):
            subset = [r for r in eligible if r["arm"] == arm and r.get("verified") is label]
            if not subset:
                continue
            rates = []
            for judge in ("judge_a", "judge_b"):
                passed = sum(r[judge]["verdict"] is True for r in subset)
                rates.append(f"{passed}/{len(subset)} ({passed / len(subset):.1%})")
            name = "unassessed" if label is None else str(label).lower()
            print(f"| {arm} | {name} | " + " | ".join(rates) + " |")
    both = [
        r
        for r in eligible
        if all(r[j].get("status") == "graded" for j in ("judge_a", "judge_b"))
    ]
    agree = sum(r["judge_a"]["verdict"] == r["judge_b"]["verdict"] for r in both)
    print(f"\nJudge a/b agreement (both graded, eligible): {agree}/{len(both)}.")
    print(
        f"Executor tokens: {sum(r['input_tokens'] for r in rows):,} input + {sum(r['output_tokens'] for r in rows):,} output."
    )
    print(
        f"Judge tokens: {sum(r.get('judge_usage', {}).get('input_tokens', 0) for r in rows):,} input + {sum(r.get('judge_usage', {}).get('output_tokens', 0) for r in rows):,} output."
    )
    print("\nIneligible task/arm pairs:")
    for arm, task in sorted(excluded):
        reasons = list(
            dict.fromkeys(
                reason
                for r in rows
                if r["arm"] == arm and r["task"] == task
                for reason in r["ineligible_reasons"]
            )
        )
        print(
            f"- {arm} `{task}`: "
            + "; ".join(reasons).replace("\n", " ").replace("|", "/")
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
