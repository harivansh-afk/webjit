#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# ///
"""Refresh measured results in README; missing runs stay explicitly pending."""
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parent
IDS = ("dropdown", "checkboxes", "form-multi", "add-remove", "dynamic-loading",
       "httpbin-form", "hn-top", "books-next")


def main():
    rows = {}
    for engine in ("stock", "agent"):
        path = ROOT / f"results/{engine}.jsonl"
        if path.exists():
            for line in path.read_text().splitlines():
                row = json.loads(line)
                rows[engine, row["task"]] = row
    lines = ["One run per task, Sonnet 5.5, registry disabled. Pass requires bdu success "
             "and every expected answer fragment (same criterion as bench/harness.py). "
             "These are model-dependent samples, not statistical estimates.", "",
             "| Task | Stock pass | Stock wall s | Stock env ms | Agent pass | Agent wall s | Agent env ms |",
             "| --- | --- | ---: | ---: | --- | ---: | ---: |"]
    for task in IDS:
        cells = [task]
        for engine in ("stock", "agent"):
            row = rows.get((engine, task))
            if not row:
                cells += ["pending", "—", "—"]
            else:
                cells += ["PASS" if row["success"] else "FAIL", f"{row['wall_s']:.3f}", str(row.get("env_ms", "—"))]
        lines.append("| " + " | ".join(cells) + " |")
    fallback = {}
    for engine in ("stock", "agent"):
        fallback_path = ROOT / f"results/non-heroku-{engine}.jsonl"
        if fallback_path.exists():
            for line in fallback_path.read_text().splitlines():
                row = json.loads(line)
                fallback[engine, row["task"]] = row
    if fallback:
        lines += ["", "Fresh non-Heroku comparison (the original Heroku tasks remain deferred during an outage):", "",
                  "| Task | Stock pass | Stock wall s | Stock env ms | Agent pass | Agent wall s | Agent env ms |",
                  "| --- | --- | ---: | ---: | --- | ---: | ---: |"]
        for task in ("hn-top", "books-next", "wiki-search", "ddg-search", "github-prs"):
            cells = [task]
            for engine in ("stock", "agent"):
                row = fallback.get((engine, task))
                cells += (["PASS" if row["success"] else "FAIL", f"{row['wall_s']:.3f}", str(row.get("env_ms", "—"))]
                          if row else ["pending", "—", "—"])
            lines.append("| " + " | ".join(cells) + " |")
    lines += ["", "Settle latency uses 20 samples per condition on a disposable fixture, "
              "the actual `bdu_settle::Settler`, and the same action mark that "
              "`ChromeSurface::settle` applies. Timing excludes click dispatch and connection setup.", "",
              "| Engine | Already quiet median ms | After click median ms |",
              "| --- | ---: | ---: |"]
    for engine in ("stock", "agent"):
        path = ROOT / f"results/{engine}-latency.json"
        if path.exists() and path.stat().st_size:
            row = json.loads(path.read_text())
            lines.append(f"| {engine} | {row['quiet_median_ms']:.3f} | {row['after_click_median_ms']:.3f} |")
        else:
            lines.append(f"| {engine} | pending | pending |")
    status_path = ROOT / "results/pipeline.json"
    path = ROOT / "README.md"
    text = path.read_text()
    if status_path.exists():
        status = json.loads(status_path.read_text())
        build = f"Pipeline stage: `{status['stage']}`. "
        if status.get("build_exit") == 0:
            build += f"Nix build succeeded in {status['build_seconds']} seconds; binary: `{status['binary']}`. "
            build += "Patched runtime results are below." if status["stage"] in ("complete", "completeWithDeferredHerokuTasks") else "Runtime acceptance is incomplete."
        elif "build_exit" in status:
            build += f"Nix build failed with exit {status['build_exit']}; no completed binary."
        else:
            build += "C++ compilation and patched runtime acceptance remain pending."
        prefix, remainder = text.split("<!-- build:start -->", 1)
        _, suffix = remainder.split("<!-- build:end -->", 1)
        text = prefix + "<!-- build:start -->\n" + build + "\n<!-- build:end -->" + suffix
    begin, end = "<!-- results:start -->", "<!-- results:end -->"
    before, rest = text.split(begin, 1)
    _, after = rest.split(end, 1)
    path.write_text(before + begin + "\n" + "\n".join(lines) + "\n" + end + after)
    stats = subprocess.check_output(["git", "apply", "--numstat", str(ROOT / "patches/0001-agent-cdp-domain.patch")], text=True)
    print(stats, end="")


if __name__ == "__main__":
    main()
