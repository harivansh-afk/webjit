#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# ///
"""Failure and deopt taxonomy per model and arm from one or more results files."""

from result_compat import loads as load_result_json
import json
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

CATEGORIES = [
    ("format", r"program ended without return"),
    ("expect-text", r"expect text|text .* not found|absent"),
    ("expect-url", r"expect url|url .* did not match"),
    ("expect-target", r"expect .*(no match|not found|target)"),
    ("no-match", r"no match|no element|not found for|cannot resolve|unknown target"),
    ("stale-ref", r"stale"),
    ("parse", r"parse|unknown statement|syntax"),
    ("action", r"click|fill|select|no box|not rendered"),
    ("navigate", r"navigate"),
]


def category(reason):
    low = reason.lower()
    for name, pat in CATEGORIES:
        if re.search(pat, low):
            return name
    return "other"


def main(paths):
    for path in paths:
        rows = [load_result_json(l) for l in Path(path).open()]
        by = defaultdict(list)
        for r in rows:
            by[(r["model"], r["arm"])].append(r)
        for (model, arm), rs in sorted(by.items()):
            ok = sum(1 for r in rs if r.get("success"))
            calls = Counter(r["model_calls"] for r in rs)
            print(f"\n{model} {arm}: {ok}/{len(rs)} ok; calls histogram {dict(sorted(calls.items()))}")
            if arm != "webjit":
                errs = Counter(str(r.get("error"))[:70] for r in rs if not r.get("success"))
                for e, n in errs.most_common(8):
                    print(f"  {n:2}x {e}")
                continue
            cats = Counter()
            examples = defaultdict(list)
            for r in rs:
                for d in (r.get("webjit") or {}).get("deopts") or []:
                    c = category(d.get("reason", ""))
                    cats[c] += 1
                    if len(examples[c]) < 3:
                        examples[c].append(f"{r['task']}: {d.get('reason','')[:110]}")
            for c, n in cats.most_common():
                print(f"  deopt {c}: {n}")
                for e in examples[c]:
                    print(f"      {e}")
            for r in rs:
                if not r.get("success"):
                    print(f"  FAIL {r['task']}: {str(r.get('error') or (r.get('webjit') or {}).get('answer'))[:140]}")


if __name__ == "__main__":
    main(sys.argv[1:] or ["bench/results/full-r1.jsonl"])
