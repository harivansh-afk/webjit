#!/usr/bin/env -S uv run --script
"""Summarize the conservative-default whole-prompt acceptance sample offline."""
import json

from speed_isolated_report import RESULTS, ROOT, rows, report
from speed_summary import summaries


def main():
    baseline = {r["task"]: r for r in rows(RESULTS / "omw-sonnet-5-5.judged.jsonl")
                if r["arm"] == "webjit" and r.get("level") == "easy"}
    baseline.update({r["task"]: r for r in rows(RESULTS / "omw-hard-tasks.judged.jsonl")
                     if r["arm"] == "webjit"})
    result = {}
    for stage, filename in (("easy", "omw-easy-speed-safe-default.judged.jsonl"),
                            ("diagnosis", "omw-diagnosis-speed-safe-default.judged.jsonl")):
        data = rows(RESULTS / filename)
        summary = report(filename, baseline)
        summary["profile"] = summaries([p for r in data for p in r.get("webjit", {}).get("profile", [])])
        summary["coverage"] = []
        for row in data:
            raw = row.get("webjit", {})
            effects = raw.get("effects", [])
            summary["coverage"].append({
                "task": row["task"], "judge_a": row.get("judge_a", {}).get("verdict"),
                "input_effect_records": len(effects),
                "nonempty_input_effects": sum(any(e.get("effect", {}).values()) for e in effects),
                "blocked": row.get("blocked"), "blocked_text": row.get("blocked_text"),
                "deopts": raw.get("deopts", []),
            })
        result[stage] = summary
    path = ROOT / "docs/evidence/speed-realsites/safe-default-summary.json"
    path.write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({k: {"repeats": v["repeats"], "coverage": v["coverage"]}
                      for k, v in result.items()}, indent=2))


if __name__ == "__main__":
    main()
