#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# ///
"""Refresh the current isolated-browser comparison and real-page latency tables."""
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parent
IDS = ("dropdown", "checkboxes", "form-multi", "add-remove", "dynamic-loading",
       "httpbin-form", "hn-top", "books-next")


def main():
    rows = {}
    manual = (ROOT / "results/manual-agent.jsonl").exists()
    for engine in ("stock", "agent"):
        path = ROOT / (f"results/manual-{engine}.jsonl" if manual else f"results/{engine}.jsonl")
        if path.exists():
            for line in path.read_text().splitlines():
                row = json.loads(line)
                rows[engine, row["task"]] = row
    lines = ["| Task | Agent pass | Agent wall s | Agent env ms | Stock pass | Stock wall s | Stock env ms |",
             "| --- | --- | ---: | ---: | --- | ---: | ---: |"]
    for task in IDS:
        cells = [task]
        for engine in ("agent", "stock"):
            row = rows.get((engine, task))
            cells += (["PASS" if row["success"] else "FAIL", f"{row['wall_s']:.3f}", str(row.get("env_ms", "—"))]
                      if row else ["pending", "—", "—"])
        lines.append("| " + " | ".join(cells) + " |")
    lines += ["", "Medians in milliseconds, 5 samples per condition:", "",
              "| Site | Condition | Agent command only | Agent with session attach/detach | Stock injected settle |",
              "| --- | --- | ---: | ---: | ---: |"]
    for site, title in (("hn", "hn-top"), ("justice", "justice.gov")):
        data = {}
        for engine in ("agent", "stock"):
            path = ROOT / f"results/manual-{site}-{engine}-latency.json"
            if path.exists() and path.stat().st_size:
                data[engine] = json.loads(path.read_text())
        for key, condition in (("quiet", "already quiet"), ("after_click", "after click")):
            agent, stock = data.get("agent"), data.get("stock")
            cells = [title, condition,
                     f"{agent[key + '_wire_median_ms']:.3f}" if agent else "pending",
                     f"{agent[key + '_median_ms']:.3f}" if agent else "pending",
                     f"{stock[key + '_median_ms']:.3f}" if stock else "pending"]
            lines.append("| " + " | ".join(cells) + " |")
    path = ROOT / "README.md"
    text = path.read_text()
    begin, end = "<!-- results:start -->", "<!-- results:end -->"
    before, rest = text.split(begin, 1)
    _, after = rest.split(end, 1)
    path.write_text(before + begin + "\n" + "\n".join(lines) + "\n" + end + after)
    print(subprocess.check_output(["git", "apply", "--numstat", str(ROOT / "patches/0001-agent-cdp-domain.patch")], text=True), end="")


if __name__ == "__main__":
    main()
