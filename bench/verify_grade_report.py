#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Compare the grade gate against the two recorded verifier-off repeats and gate."""
import json
from pathlib import Path
from statistics import median

from harness import ROOT, read_results, tag_ineligible


def trust_label(row, legacy_gate=False):
    if "verified" in row:
        return row["verified"]
    if not legacy_gate or not row.get("completed"):
        return None
    record = row.get("verifier", row.get("webjit", {}).get("verifier"))
    if not isinstance(record, dict):
        return None
    verdicts = record.get("verdicts", [])
    if not verdicts:
        return None
    return all(v["probability"] >= 0.5 for v in verdicts if v["requirement_id"] != "loading")


def rate(rows, judge):
    passed = sum(r[judge]["verdict"] is True for r in rows)
    return f"{passed}/{len(rows)} ({passed / len(rows):.1%})" if rows else "—"


def summarize(rows, legacy_gate=False):
    eligible = [r for r in rows if not r["ineligible"] and not r.get("skipped")]
    measured = [r for r in rows if not r.get("skipped")]
    verified = [r for r in eligible if trust_label(r, legacy_gate) is True]
    unverified = [r for r in eligible if trust_label(r, legacy_gate) is False]
    unassessed = [r for r in eligible if trust_label(r, legacy_gate) is None]
    def timing(group):
        return [median(r["wall_s"] for r in group),
                median(r["model_calls"] for r in group),
                sum(r["model_calls"] >= 12 for r in group)]
    return {
        "eligible": len(eligible), "ineligible": len(rows) - len(eligible),
        "a": rate(eligible, "judge_a"), "b": rate(eligible, "judge_b"),
        "true": rate(verified, "judge_b"), "false": rate(unverified, "judge_b"),
        "unassessed": rate(unassessed, "judge_b"),
        "eligible_timing": timing(eligible), "all_timing": timing(measured),
        "b_rate": sum(r["judge_b"]["verdict"] is True for r in eligible) / len(eligible),
        "precision": (sum(r["judge_b"]["verdict"] is True for r in verified) / len(verified)
                      if verified else 0),
        "errors": sum(bool(r.get("error")) for r in rows),
        "judge_errors": sum(r[j].get("status") == "ungraded" for r in rows for j in ("judge_a", "judge_b")),
    }


def main():
    sources = [
        ("off", "easy83-owned-main-native-r2.judged.jsonl"),
        ("gate", "easy83-owned-verify-r1.judged.jsonl"),
        ("grade", "verify-grade/grade.judged.jsonl"),
    ]
    summaries = {}
    for arm, filename in sources:
        rows = [tag_ineligible(r) for r in read_results(ROOT / "bench/results" / filename)]
        for repeat in sorted({r["repeat"] for r in rows}):
            group = [r for r in rows if r["repeat"] == repeat]
            if len(group) != 83:
                raise ValueError(f"{arm} repeat {repeat}: expected 83, got {len(group)}")
            summaries[f"{arm} r{repeat}"] = summarize(group, arm == "gate")
    print("| Mode | Eligible | Judge A | Judge B | B verified=true | B verified=false | B unassessed | Median wall | Median calls | Capped |")
    print("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |")
    for name, s in summaries.items():
        wall, calls, capped = s["eligible_timing"]
        print(f"| {name} | {s['eligible']} | {s['a']} | {s['b']} | {s['true']} | {s['false']} | {s['unassessed']} | {wall:.2f}s | {calls:g} | {capped} |")
    print("\nPass, trust splits, timing and capped counts above use each repeat's eligible tasks. All 83 tasks were attempted per repeat; errors remain failures. Off/gate files are historical, not concurrent controls. Legacy gate true is inferred only for completed returns with accepting final verdicts; uncompleted rejected candidates are unassessed.")
    print("\n| Mode | All-task median wall | Median calls | Capped | Run errors | Judge errors |")
    print("| --- | ---: | ---: | ---: | ---: | ---: |")
    for name, s in summaries.items():
        wall, calls, capped = s["all_timing"]
        print(f"| {name} | {wall:.2f}s | {calls:g} | {capped} | {s['errors']} | {s['judge_errors']} |")
    grade = summaries["grade r1"]
    wall_limit = min(s["eligible_timing"][0] for name, s in summaries.items() if name.startswith("off")) * 1.15
    gates = {"judge_b_at_least_56_percent": grade["b_rate"] >= .56,
             "wall_within_15_percent_of_both_off_repeats": grade["eligible_timing"][0] <= wall_limit,
             "verified_precision_at_least_70_percent": grade["precision"] >= .7}
    print(f"\nWall ceiling: {wall_limit:.3f}s. Gate: " + ("PASS" if all(gates.values()) else "FAIL") + ".")
    for name, passed in gates.items():
        print(f"- {name}: {'PASS' if passed else 'FAIL'}")
    output = ROOT / "bench/results/verify-grade/comparison.json"
    output.write_text(json.dumps({"summaries": summaries, "wall_limit": wall_limit, "gates": gates}, indent=2) + "\n")


if __name__ == "__main__":
    main()
