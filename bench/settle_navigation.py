#!/usr/bin/env python3
"""Five-run public-site settle acceptance; stock Chromium, private XDG, no model.

Run from the checkout root: uv run bench/settle_navigation.py LABEL [CASE ...]
SETTLE_BINARY can select a frozen baseline CLI. Raw JSON and programs go to
.local/settle-evidence; each invocation owns a unique browser/profile.
"""
import hashlib
import json
import math
import os
from pathlib import Path
import shutil
import statistics
import subprocess
import sys
import time

root = Path.cwd()
label = sys.argv[1]
output = root / ".local/settle-evidence"
output.mkdir(parents=True, exist_ok=True)
private = root / ".local" / f"settle-{os.getpid()}-{time.time_ns()}"
env = dict(os.environ)
env.pop("WEBJIT_CDP", None)
for key, directory in (
    ("XDG_DATA_HOME", "data"),
    ("XDG_STATE_HOME", "state"),
    ("XDG_RUNTIME_DIR", "run"),
):
    path = private / directory
    path.mkdir(parents=True, mode=0o700)
    env[key] = str(path)
env["WEBJIT_CHROMIUM"] = shutil.which("chromium") or "chromium"
env["WEBJIT_JIT"] = "0"
binary = os.environ.get("SETTLE_BINARY", str(root / "target/release/webjit"))


def cli(*args):
    process = subprocess.run(
        [binary, "--json", "--session", "settle-accept", *args],
        env=env, capture_output=True, text=True, timeout=90,
    )
    try:
        return json.loads(process.stdout)
    except ValueError as error:
        raise RuntimeError(process.stdout + process.stderr) from error


def program(name, source):
    path = output / f"{label}-{name}.py"
    path.write_text(source)
    result = cli("program", str(path))
    (output / f"{label}-{name}.json").write_text(json.dumps(result, indent=2))
    return result


def read_topics(name):
    result = program(name, """lines = read_lines('table')
assert all('partial' not in r['states'] for r in lines)
rows = [r for r in lines if r['role'] == 'heading']
assert len(rows) >= 5
done(str(len(rows)))
""")
    reads = [o for o in result.get("observations", []) if o["kind"] == "read_lines"]
    return {
        "wall_s": result["wall_s"], "success": result["success"],
        "topics": result["answer"], "error": result.get("error"),
        "complete": bool(reads) and all(o["ready"] and o["completeness"]["complete"] for o in reads),
    }


def timing(result):
    value = {key: result.get(key) for key in ("wall_s", "success", "url", "error")}
    value["ready"] = result.get("success", False) and all(
        observation["ready"] and observation["completeness"]["complete"]
        for observation in result.get("observations", [])
    )
    return value


def record(name, runs):
    walls = sorted(run["wall_s"] for run in runs)
    summary["cases"][name] = {
        "median": statistics.median(walls),
        "p90": walls[math.ceil(0.9 * len(walls)) - 1],  # nearest rank
        "runs": runs,
    }


discourse = "https://meta.discourse.org/latest?order=created"
urls = {
    "discourse": discourse,
    "github": "https://github.com/rust-lang/rust/tags",
    "wikipedia": "https://en.wikipedia.org/wiki/Aardvark",
    "hackernews": "https://news.ycombinator.com",
}
cases = set(sys.argv[2:]) or {*urls, "hot"}
assert cases <= {*urls, "hot"}, f"unknown cases: {cases}"
summary = {"binary": binary, "load_before": os.getloadavg(), "cases": {}}
summary["sha256"] = hashlib.sha256(Path(binary).read_bytes()).hexdigest()
try:
    started = cli("browser", "start", "--headless")
    assert started["running"], started
    state = json.loads((private / "state/webjit/browser.json").read_text())
    assert state["headless"] and state["port"] != 19222, state
    summary["browser"] = {key: state[key] for key in ("headless", "browser_kind", "port")}
    summary["browser"]["version"] = subprocess.check_output(
        [env["WEBJIT_CHROMIUM"], "--version"], text=True,
    ).strip()
    for name, url in urls.items():
        if name not in cases:
            continue
        runs = []
        for repeat in range(1, 6):
            result = program(f"{name}-{repeat}", f"navigate({url!r})\ndone('navigated')\n")
            item = timing(result)
            if name == "discourse":
                item["read"] = read_topics(f"{name}-read-{repeat}")
            runs.append(item)
            print(name, repeat, json.dumps(item), flush=True)
        record(name, runs)
    if "hot" in cases:
        runs = []
        for repeat in range(1, 6):
            program(f"hot-setup-{repeat}", f"navigate({discourse!r})\ndone('navigated')\n")
            result = program(f"hot-{repeat}", "click('link Hot')\ndone('clicked')\n")
            item = timing(result)
            item["read"] = read_topics(f"hot-read-{repeat}")
            runs.append(item)
            print("hot", repeat, json.dumps(item), flush=True)
        record("hot", runs)
finally:
    try:
        stopped = cli("browser", "stop")
        assert stopped["running"] is False, stopped
    finally:
        summary["load_after"] = os.getloadavg()
        (output / f"{label}-summary.json").write_text(json.dumps(summary, indent=2))
