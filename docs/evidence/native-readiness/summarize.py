"""Summarize the native-vs-native gate; accepts raw or gzipped judged JSONL.

Empty/loading counts are per trace, limited to reads assigned by that program.
Empty-role read lookup failures are included; unrelated action lookups are not.
This deliberately does not count `(none)` in a cumulative Values read section
as a read failure when the program had not executed a read.
"""

import gzip
import json, re, statistics, sys
from pathlib import Path


def read_flags(trace):
    program = trace.get("program") or ""
    result = trace.get("tool_result") or ""
    names = re.findall(r"^read(?: all| lines)?\s+(\w+)\s*=", program, re.M)
    # Only reads assigned by this program, not cumulative values from earlier turns.
    section = re.search(
        r"Values read(?: so far)?:\n(.*?)(?:\n\n(?:BRIEF now:|Final page brief:)|\Z)",
        result,
        re.S,
    )
    values = {}
    if section:
        values = {
            m.group(1): m.group(2).strip()
            for m in re.finditer(
                r"^  (\w+) = (.*?)(?=^  \w+ = |\Z)", section.group(1), re.M | re.S
            )
        }
    empty = any(name in values and not values[name] for name in names)
    loading = any(
        name in values
        and re.search(
            r'^(?:loading[.\s…]*|(?:main|article|list|progressbar)(?:\s+\[busy\])?\s*"?loading[.\s…]*"?)$',
            values[name],
            re.I,
        )
        for name in names
    )
    # A read-stage lookup on an absent role is separate from an empty value.
    lookup = bool(
        re.search(
            r"DEOPT at step \d+ \(read\):.*?no element matches.*?on page: \(none\)",
            result,
            re.S,
        )
    )
    return {"empty": empty, "loading": loading, "empty_lookup": lookup}


def summarize(path):
    opener = gzip.open if str(path).endswith(".gz") else open
    with opener(path, "rt") as stream:
        rows = [json.loads(l) for l in stream]
    tasks = []
    for r in rows:
        flags = [read_flags(t) for t in r.get("trace", [])]
        tasks.append(
            {
                "task": r["task"],
                "ineligible": r.get("ineligible", False),
                "reentries": sum(
                    t.get("returned_to_model") is True for t in r.get("trace", [])
                ),
                "empty_loading_reads": sum(any(f.values()) for f in flags),
                "empty_values": sum(f["empty"] for f in flags),
                "loading_values": sum(f["loading"] for f in flags),
                "empty_read_lookups": sum(f["empty_lookup"] for f in flags),
                "wall_s": r["wall_s"],
                "env_s": r["env_ms"] / 1000,
                "judge_a": r["judge_a"]["verdict"],
                "judge_b": r["judge_b"]["verdict"],
                "judge_a_status": r["judge_a"]["status"],
                "judge_b_status": r["judge_b"]["status"],
                "binary_sha256": r.get(
                    "binary_sha256", r.get("bdu", {}).get("binary_sha256")
                ),
            }
        )
    eligible = [t for t in tasks if not t["ineligible"]]
    return {
        "tasks": tasks,
        "total": len(tasks),
        "eligible": len(eligible),
        "ineligible": len(tasks) - len(eligible),
        "reentries": sum(t["reentries"] for t in tasks),
        "empty_loading_reads": sum(t["empty_loading_reads"] for t in tasks),
        "judge_a": sum(t["judge_a"] for t in eligible),
        "judge_b": sum(t["judge_b"] for t in eligible),
        "judge_a_all": sum(t["judge_a"] for t in tasks),
        "judge_b_all": sum(t["judge_b"] for t in tasks),
        "incomplete": sum(
            t["judge_a_status"] == "incomplete" or t["judge_b_status"] == "incomplete"
            for t in tasks
        ),
        "judge_errors": sum(
            t["judge_a_status"] == "ungraded" or t["judge_b_status"] == "ungraded"
            for t in tasks
        ),
        "median_wall_s": statistics.median(t["wall_s"] for t in tasks),
        "median_env_s": statistics.median(t["env_s"] for t in tasks),
    }


if __name__ == "__main__":
    arms = {Path(p).stem: summarize(p) for p in sys.argv[1:]}
    print(json.dumps(arms, indent=2))
