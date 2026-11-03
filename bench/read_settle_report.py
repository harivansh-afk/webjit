#!/usr/bin/env -S uv run --script
"""Write paired gate tables and per-task diagnostic receipts after all four runs."""
import argparse
import json
from pathlib import Path
from statistics import median
from speed_gate_report import rows, summary

root = Path(__file__).resolve().parent.parent
out = root / "docs/evidence/read-settle"
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--split", choices=("tuned", "heldout"))
parser.add_argument("--retry", action="store_true", help="compare the corrective held-out rerun with the frozen main baseline")
args = parser.parse_args()
reports = {}
table = []
for split in ((args.split,) if args.split else ("tuned", "heldout")):
    arms = {}
    for arm in ("main", "branch"):
        suffix = "-retry" if args.retry and split == "heldout" and arm == "branch" else ""
        data = rows(root / f"bench/results/read-settle-{split}-{arm}{suffix}.judged.jsonl")
        assert len(data) == 10 and len({r["task"] for r in data}) == 10
        assert all(r["model"] == "claude-sonnet-5-5" and r["loadavg_start"] and r["loadavg_end"] for r in data)
        arms[arm] = data
    def identity(r):
        return r["task"],r["task_sha256"],r["arm"],r["repeat"],r["model"]
    assert sorted(map(identity,arms["main"])) == sorted(map(identity,arms["branch"]))
    stats = {k:summary(v) for k,v in arms.items()}
    for arm,data in arms.items():
        stats[arm]["execution_errors"] = sum(bool(r.get("error")) for r in data)
        stats[arm]["blocked_rows"] = sum(bool(r.get("blocked")) for r in data)
        stats[arm]["owned_target_close_verified"] = sum(r.get("owned_target_closed") is True for r in data)
    passed = (stats["branch"]["judge_a_pass"] >= (6 if split == "tuned" else stats["main"]["judge_a_pass"])
              and stats["branch"]["median_env_s"] < stats["main"]["median_env_s"])
    tasks = []
    main = {r["task"]:r for r in arms["main"]}
    for row in arms["branch"]:
        before = main[row["task"]]
        tasks.append(dict(
            task=row["task"], website=row["task_definition"].get("website"),
            main_pass=before["judge_a"]["verdict"], branch_pass=row["judge_a"]["verdict"],
            main_env_ms=before["env_ms"], branch_env_ms=row["env_ms"],
            main_phases=before.get("bdu",{}).get("phases"),
            branch_phases=row.get("bdu",{}).get("phases"),
            branch_tool_results=row.get("bdu",{}).get("tool_results",[]),
            branch_deopts=row.get("bdu",{}).get("deopts",[]),
            main_failure=before["judge_a"].get("failure_reason"),
            branch_failure=row["judge_a"].get("failure_reason"),
            main_loadavg=[before["loadavg_start"],before["loadavg_end"]],
            branch_loadavg=[row["loadavg_start"],row["loadavg_end"]],
            main_cleanup=dict(target=before.get("owned_target"),closed=before.get("owned_target_closed"),before=before.get("pages_before"),after=before.get("pages_after")),
            branch_cleanup=dict(target=row.get("owned_target"),closed=row.get("owned_target_closed"),before=row.get("pages_before"),after=row.get("pages_after"))))
    tag = "-retry" if args.retry and split == "heldout" else ""
    report = dict(split=split, corrective_retry=bool(tag), main=stats["main"], branch=stats["branch"],gate_passed=passed,tasks=tasks)
    (out / f"{split}{tag}-gate.json").write_text(json.dumps(report,indent=2)+"\n")
    reports[split]=report
    table += [f"### {split.capitalize()} (10 tasks; {'corrective retry' if tag else 'initial candidate'})", "",
              "| Arm | Judge-a pass | Median wall | Median env | Calls |",
              "|---|---:|---:|---:|---:|"]
    for arm in ("main","branch"):
        s=stats[arm]
        table += [f"| {arm} | {s['judge_a_pass']}/10 | {s['median_wall_s']:.3f} s | {s['median_env_s']:.3f} s | {s['calls']} |"]
    table += ["",f"Gate: **{'pass' if passed else 'fail'}**.", "",
              "| Task/site | Main | Branch | Main env | Branch env | Branch judge failure |",
              "|---|---:|---:|---:|---:|---|"]
    for t in tasks:
        reason=(t["branch_failure"] or "").replace("|","/").replace("\n"," ")
        table += [f"| {t['task']} / {t['website']} | {int(t['main_pass'])} | {int(t['branch_pass'])} | {t['main_env_ms']/1000:.3f} s | {t['branch_env_ms']/1000:.3f} s | {reason} |"]
    table += ["",f"[Paired phases, read outcomes, failures and load averages](read-settle/{split}{tag}-gate.json).",""]
merged_condition = len(reports) == 2 and all(r["gate_passed"] for r in reports.values())
if len(reports) == 2:
    table += [f"Combined merge condition (initial tuned plus selected held-out arm): **{'pass' if merged_condition else 'fail'}**.",""]
text="\n".join(table)
(out / ("tables-retry.md" if args.retry else "tables.md")).write_text(text)
print(text)
