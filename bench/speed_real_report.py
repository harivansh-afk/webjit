#!/usr/bin/env -S uv run --script
"""Report serialized real-profile measurements without changing judge inputs or verdicts."""
import json
from pathlib import Path

from speed_isolated_report import RESULTS, ROOT, DIAGNOSIS, rows, report


def main():
    baseline = {r["task"]: r for r in rows(RESULTS / "omw-sonnet-5-5.judged.jsonl")
                if r["arm"] == "webjit" and r.get("level") == "easy"}
    assert len(baseline) == 10 and sum(r["judge_a"]["verdict"] for r in baseline.values()) == 8
    baseline.update({r["task"]: r for r in rows(RESULTS / "omw-hard-tasks.judged.jsonl")
                     if r["arm"] == "webjit" and r["task"].startswith(DIAGNOSIS)})
    reports = {
        "easy": report("omw-easy-speed-real-serialized.judged.jsonl", baseline),
        "diagnosis": report("omw-diagnosis-speed-real-serialized.judged.jsonl", baseline),
    }
    diagnosis_rows = {(r["task"], r["repeat"]): r for r in rows(RESULTS / "omw-diagnosis-speed-real-serialized.judged.jsonl")}
    for item in reports["diagnosis"]["coordinate"]:
        row = diagnosis_rows[(item["task"], item["repeat"])]
        effects = row.get("webjit", {}).get("effects", [])
        item["nonempty_input_effects"] = sum(any(e.get("effect", {}).values()) for e in effects)
        item["mechanical_gate_pass"] = not item["coordinate_deopts"] and item["nonempty_input_effects"] > 0
    evidence = ROOT / "docs/evidence/speed-realsites"
    (evidence / "real-serialized-summary.json").write_text(json.dumps(reports, indent=2) + "\n")
    text = ["# Failed serialized real-profile tasks and baseline deopts", "",
            "Unchanged judge-a verdicts. Zero deopts on an execution-error row means no program ran.", ""]
    for stage, summary in reports.items():
        text += [f"## {stage}", ""]
        for row in summary["failures"]:
            text += [f"### {row['task']} repeat {row['repeat']}", "", row["goal"], "",
                     "Judge-a: " + row["judge_a"]["failure_reason"], ""]
            if row["error"]:
                text += ["Execution error:", "", "```text", row["error"].rstrip(), "```", ""]
            text += ["Deopts:", ""]
            text += [f"- Call {d.get('call')}, step {d.get('step', 'n/a')}: {d['reason']}"
                     for d in row["deopts"]] or ["- None."]
            before = row.get("baseline_judge_a")
            text += ["", f"Baseline judge-a: {before.get('verdict') if before else 'not available'}; deopts:", ""]
            text += [f"- Call {d.get('call')}, step {d.get('step', 'n/a')}: {d['reason']}"
                     for d in row["baseline_deopts"]] or ["- None."]
            text += ["", "Programs:", "", "```text", "\n---\n".join(row["programs"]), "```", ""]
    (evidence / "real-serialized-deopts.md").write_text("\n".join(text).rstrip() + "\n")
    print(json.dumps({k: v["repeats"] for k, v in reports.items()}, indent=2))


if __name__ == "__main__":
    main()
