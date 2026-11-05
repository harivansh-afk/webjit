#!/usr/bin/env -S uv run --script
"""Summarize stored timings; never contacts Chrome or a model."""
from result_compat import loads as load_result_json
import json
import re
import statistics
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ROOT / "docs/evidence/speed-realsites"
ACTIONS = {"navigate", "click", "fill", "select", "key", "scroll"}


def spans(path):
    result = []
    for line in path.read_text().splitlines():
        m = re.match(r"\s*([\d.]+)\s+([\d.]+)  ( *)(\S.*)$", line)
        if m:
            result.append(dict(start_ms=float(m[1]), duration_ms=float(m[2]),
                               depth=len(m[3]) // 2, name=m[4]))
    return result


def median(values):
    return round(statistics.median(values), 3) if values else None


def summaries(records):
    result = defaultdict(list)
    stack = []
    for i, rec in enumerate(records):
        while stack and stack[-1]["depth"] >= rec["depth"]:
            stack.pop()
        # scroll inside click/fill/select is an actionability subspan, not an action.
        if rec["name"] in ACTIONS and not any(p["name"] in ACTIONS for p in stack):
            result["actions"].append(rec["duration_ms"])
        stack.append(rec)
        if rec["name"] not in {"click", "fill", "select", "settle"}:
            continue
        parent = rec["name"]
        result[parent].append(rec["duration_ms"])
        if parent == "settle" and rec["duration_ms"] > 50:
            result["settle_active"].append(rec["duration_ms"])
        children = defaultdict(float)
        for child in records[i + 1:]:
            if child["depth"] <= rec["depth"]:
                break
            if child["depth"] == rec["depth"] + 1:
                children[child["name"]] += child["duration_ms"]
        for key, value in children.items():
            result[f"{parent}.{key}"].append(value)
        if parent == "settle" and rec["duration_ms"] > 50:
            for key in ("document", "network", "mutation", "frames"):
                result[f"settle_active.{key}"].append(children[key])
    return {key: {"count": len(v), "median_ms": median(v), "sum_ms": round(sum(v), 3)}
            for key, v in sorted(result.items())}


def main():
    result = {"sites": {}, "probes": {}, "easy": {}}
    for phase in ("before", "after"):
        for site in ("justice", "macys", "rei"):
            prefix = f"{phase}-{site}"
            path = EVIDENCE / f"{prefix}.json"
            if path.exists():
                row = load_result_json(path.read_text())
                sums = summaries(spans(path.with_suffix(".profile.txt")))
                n = sums.get("actions", {}).get("count", 0) - 1  # initial navigate is a phase, not executor env
                result["sites"][prefix] = {
                    **{k: row.get(k) for k in ("wall_s", "env_ms", "model_calls", "phases", "unattributed_ms")},
                    "executor_actions": n,
                    "env_ms_per_executor_action": row["env_ms"] / n if n else None,
                    "spans": sums,
                }
            records = []
            for path in sorted(EVIDENCE.glob(f"{prefix}-probe-*-click.profile.txt")):
                # Failed clicks are retained as evidence, excluded from success latency medians.
                json_path = path.with_name(path.name.replace(".profile.txt", ".json"))
                try:
                    load_result_json(json_path.read_text())
                except (ValueError, FileNotFoundError):
                    continue
                records.extend(spans(path))
            result["probes"][prefix] = summaries(records)
    for name, filename in (("before", "omw-sonnet-5-5.judged.jsonl"), ("after", "omw-easy-speed.judged.jsonl")):
        path = ROOT / "bench/results" / filename
        if not path.exists():
            continue
        rows = [load_result_json(l) for l in path.read_text().splitlines()]
        rows = [r for r in rows if r["arm"] == "webjit" and r["level"] == "easy"]
        ratios = []
        counts = []
        records = []
        for row in rows:
            # Same source-based denominator for old/new: authored action statements.
            # May include unexecuted suffixes after deopt; label this estimate explicitly.
            n = sum(bool(re.match(r"^(navigate|click|fill|select|key|scroll)\b", line.strip()))
                    for program in row["webjit"]["programs"] for line in program.splitlines())
            counts.append(n)
            if n:
                ratios.append(row["env_ms"] / n)
            records.extend(row["webjit"].get("profile", []))
        result["easy"][name] = {
            "rows": len(rows), "judge_a": sum(r["judge_a"]["verdict"] for r in rows),
            "median_wall_s": median([r["wall_s"] for r in rows]),
            "median_env_ms": median([r["env_ms"] for r in rows]),
            "median_env_ms_per_authored_action": median(ratios),
            "pooled_env_ms_per_authored_action": sum(r["env_ms"] for r in rows) / sum(counts),
            "profile": summaries(records),
        }
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
