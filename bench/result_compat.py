"""Read historical benchmark labels without modifying recorded files or payloads."""

import json


def normalize_result(value):
    if isinstance(value, list):
        return [normalize_result(row) for row in value]
    if not isinstance(value, dict):
        return value
    row = dict(value)
    # Only benchmark metadata is renamed; answers, paths and page data stay literal.
    for old, new in (("bdu", "webjit"), ("bdu_wall_s", "webjit_wall_s"),
                     ("bdu_commit", "webjit_commit")):
        if old in row:
            row.setdefault(new, row.pop(old))
    arm = row.get("arm")
    if isinstance(arm, str) and (arm == "bdu" or arm.startswith("bdu-")):
        row["arm"] = "webjit" + arm[3:]
    if row.get("kind") == "bdu_program":
        row["kind"] = "webjit_program"
    if "trace" in row:
        row["trace"] = normalize_result(row["trace"])
    if isinstance(row.get("webjit"), dict):
        row["webjit"] = normalize_result(row["webjit"])
    return row


def loads(data):
    return normalize_result(json.loads(data))
