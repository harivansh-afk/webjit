#!/usr/bin/env python3
"""Five-run Wikipedia GET-submit settle acceptance; stock Chromium, private XDG, no model.

Run from the checkout root: uv run bench/settle_submit.py LABEL
SETTLE_BINARY can select a frozen baseline CLI. Raw JSON and programs go to
.local/submit-settle; each invocation owns a unique browser/profile.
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
output = root / ".local/submit-settle"
output.mkdir(parents=True, exist_ok=True)
private = root / ".local" / f"settle-{os.getpid()}-{time.time_ns()}"
env = dict(os.environ)
for key in ("WEBJIT_CDP", "WEBJIT_BROWSER", "WEBJIT_AGENT_CHROME"):
    env.pop(key, None)
for key, directory in (
    ("XDG_DATA_HOME", "data"),
    ("XDG_STATE_HOME", "state"),
    ("XDG_RUNTIME_DIR", "run"),
):
    path = private / directory
    path.mkdir(parents=True, mode=0o700)
    env[key] = str(path)
env["WEBJIT_CHROMIUM"] = shutil.which("chromium") or "chromium"
env["WEBJIT_JIT"] = "1"
binary = os.environ.get("SETTLE_BINARY", str(root / "target/release/webjit"))


def cli(*args):
    process = subprocess.run(
        [binary, "--json", "--session", "settle-accept", *args],
        env=env,
        capture_output=True,
        text=True,
        timeout=90,
    )
    try:
        return json.loads(process.stdout)
    except ValueError as error:
        raise RuntimeError(process.stdout + process.stderr) from error


def program(name, source):
    path = output / f"{label}-{name}.py"
    path.write_text(source)
    result = cli(
        "do",
        str(path),
        "--task",
        "first paragraph of the Aardvark article from the portal search",
    )
    (output / f"{label}-{name}.json").write_text(json.dumps(result, indent=2))
    return result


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


summary = {"binary": binary, "load_before": os.getloadavg(), "cases": {}}
summary["sha256"] = hashlib.sha256(Path(binary).read_bytes()).hexdigest()
try:
    started = cli("browser", "start", "--headless")
    assert started["running"], started
    state = json.loads((private / "state/webjit/browser.json").read_text())
    assert state["headless"] and state["port"] != 19222, state
    summary["browser"] = {
        key: state[key] for key in ("headless", "browser_kind", "port")
    }
    summary["browser"]["version"] = subprocess.check_output(
        [env["WEBJIT_CHROMIUM"], "--version"],
        text=True,
    ).strip()
    runs = []
    for repeat in range(1, 6):
        result = program(
            f"wikipedia-{repeat}",
            """navigate('https://www.wikipedia.org/')
fill('searchbox "Search Wikipedia"', 'Aardvark', submit=True)
p = find('#mw-content-text section[data-mw-section-id="0"] > p:not(.mw-empty-elt)', by='css')
done(read(p[0]))
""",
        )
        item = timing(result)
        item["host_calls"] = result.get("host_calls", [])
        item["article"] = "burrowing" in result.get("answer", "").lower()
        runs.append(item)
        print(repeat, json.dumps(item), flush=True)
        assert item["success"] and item["ready"] and item["article"], result
        assert result["url"] == "https://en.wikipedia.org/wiki/Aardvark", result
    record("wikipedia-submit", runs)
finally:
    try:
        stopped = cli("browser", "stop")
        assert stopped["running"] is False, stopped
    finally:
        summary["load_after"] = os.getloadavg()
        (output / f"{label}-summary.json").write_text(json.dumps(summary, indent=2))
