#!/usr/bin/env -S uv run --script
"""Summarize isolated repeats and preserve every failed task's deopts beside its baseline."""
from result_compat import loads as load_result_json
import json
import re
import statistics
from pathlib import Path

from speed_summary import summaries

ROOT = Path(__file__).resolve().parent.parent
RESULTS = ROOT / "bench/results"
DIAGNOSIS = ("636b07af", "fcf4952d", "367d843c")


def rows(path):
    return [load_result_json(line) for line in path.read_text().splitlines()] if path.exists() else []


def median(values):
    return round(statistics.median(values), 3) if values else None


def coordinate_deopts(row):
    return [d for d in row.get("webjit", {}).get("deopts", [])
            if re.search(r"getNodeForLocation|intercepted", d.get("reason", ""), re.I)]


def report(filename, baseline):
    data = rows(RESULTS / filename)
    output = {"file": filename, "rows": len(data), "repeats": {}, "failures": [], "coordinate": []}
    for repeat in sorted({r["repeat"] for r in data}):
        group = [r for r in data if r["repeat"] == repeat]
        estimate, actual, inclusive = [], [], []
        for row in group:
            raw = row.get("webjit", {})
            n = sum(bool(re.match(r"^(navigate|click|fill|select|key|scroll)\b", line.strip()))
                    for program in raw.get("programs", []) for line in program.splitlines())
            if n:
                estimate.append(raw["env_ms"] / n)
            count = summaries(raw.get("profile", [])).get("actions", {}).get("count", 0) - 1
            if count > 0:
                actual.append(raw["env_ms"] / count)
            if raw:
                phases = raw.get("phases", {})
                inclusive.append((raw["env_ms"] + phases.get("first_navigate", 0)
                                  + phases.get("first_settle", 0)) / (max(0, count) + 1))
        output["repeats"][str(repeat)] = {
            "tasks": len(group), "judge_a_passes": sum(r.get("judge_a", {}).get("verdict", False) for r in group),
            "judge_a_evaluated": sum("judge_a" in r for r in group),
            "errors": sum(bool(r.get("error")) for r in group),
            "median_wall_s": median([r["wall_s"] for r in group]),
            "median_env_ms_per_authored_action": median(estimate), "authored_ratio_rows": len(estimate),
            "median_env_ms_per_observed_attempt": median(actual), "observed_ratio_rows": len(actual),
            "median_browser_ms_per_attempt_including_initial_navigation": median(inclusive),
        }
    for row in data:
        raw = row.get("webjit", {})
        before = baseline.get(row["task"], {})
        entry = {
            "task": row["task"], "repeat": row["repeat"], "goal": row["task_definition"]["goal"],
            "judge_a": row.get("judge_a"), "error": row.get("error"),
            "deopts": raw.get("deopts", []), "programs": raw.get("programs", []),
            "answer": row.get("answer", ""), "baseline_judge_a": before.get("judge_a"),
            "baseline_deopts": before.get("webjit", {}).get("deopts", []),
        }
        if "judge_a" in row and not row["judge_a"]["verdict"]:
            output["failures"].append(entry)
        if row["task"].startswith(DIAGNOSIS):
            output["coordinate"].append({
                "task": row["task"], "repeat": row["repeat"],
                "baseline_coordinate_deopts": coordinate_deopts(before),
                "coordinate_deopts": coordinate_deopts(row),
                "effect_records": len(raw.get("effects", [])),
                "error": row.get("error"), "blocked": row.get("blocked"),
                "blocked_text": row.get("blocked_text"),
            })
    return output


def main():
    baseline = {r["task"]: r for r in rows(RESULTS / "omw-sonnet-5-5.judged.jsonl") if r["arm"] == "webjit"}
    baseline.update({r["task"]: r for r in rows(RESULTS / "omw-hard-tasks.judged.jsonl") if r["arm"] == "webjit" and r["task"].startswith(DIAGNOSIS)})
    easy = [r for r in baseline.values() if r.get("level") == "easy"]
    assert len(easy) == 10 and sum(r["judge_a"]["verdict"] for r in easy) == 8
    reports = {
        "pre_load": report("omw-easy-speed-isolated.judged.jsonl", baseline),
        "post_load": report("omw-easy-speed-isolated-postload.judged.jsonl", baseline),
        "diagnosis": report("omw-diagnosis-speed-isolated.judged.jsonl", baseline),
    }
    evidence = ROOT / "docs/evidence/speed-realsites"
    (evidence / "isolated-summary.json").write_text(json.dumps(reports, indent=2) + "\n")
    lines = ["# Failed isolated tasks and baseline deopts", "",
             "Unchanged judge-a protocol. Empty deopts on an error row mean failure before a program ran.", ""]
    for stage, summary in reports.items():
        lines += [f"## {stage}", ""]
        for row in summary["failures"]:
            lines += [f"### {row['task']} repeat {row['repeat']}", "", row["goal"], "",
                      "Judge-a: " + row["judge_a"]["failure_reason"], ""]
            if row["error"]:
                lines += ["Execution error:", "", "```text", row["error"].rstrip(), "```", ""]
            lines += ["Deopts:", ""]
            lines += [f"- Call {d.get('call')}, step {d.get('step', 'n/a')}: {d['reason']}" for d in row["deopts"]] or ["- None."]
            before = row.get("baseline_judge_a")
            lines += ["", f"Baseline judge-a: {before.get('verdict') if before else 'not available'}; deopts:", ""]
            lines += [f"- Call {d.get('call')}, step {d.get('step', 'n/a')}: {d['reason']}" for d in row["baseline_deopts"]] or ["- None."]
            lines.append("")
    (evidence / "isolated-deopts.md").write_text("\n".join(lines).rstrip() + "\n")
    print(json.dumps({stage: data["repeats"] for stage, data in reports.items()}, indent=2))


if __name__ == "__main__":
    main()
