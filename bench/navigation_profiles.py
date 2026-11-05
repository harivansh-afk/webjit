#!/usr/bin/env -S uv run --script
"""Model-free paired navigation probes, serialized on the real Chrome profile."""
import fcntl
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

import serialized_speed as guard
from speed_summary import spans, summaries

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "docs/evidence/speed-realsites/navigation-handoff"
SITES = {
    "justice": ("https://www.justice.gov/", r"/agencies|/offices|/our-work", "Our Offices"),
    "bgg": ("https://boardgamegeek.com/", r"/browse/boardgame|/boardgame/", "All Boardgames"),
    "macys": ("https://www.macys.com/", r"/shop/sale|/shop/womens", "Sale"),
}


def child():
    OUT.mkdir(parents=True, exist_ok=True)
    metadata = []
    binaries = (("before", "/tmp/webjit-speed-pre-domcontent"), ("after", str(ROOT / "target/release/webjit")))
    if "--after-only" in sys.argv:
        binaries = binaries[1:]
    for phase, binary in binaries:
        for site, (url, href_pattern, preferred) in SITES.items():
            for trial in range(1, 4):
                prefix = f"{phase}-{site}-{trial}"
                def cmd(kind, *args):
                    start = time.monotonic()
                    proc = subprocess.run([binary, "--session", "speed", "--profile", "--json", *args],
                                          capture_output=True, text=True, timeout=90)
                    (OUT / f"{prefix}-{kind}.json").write_text(proc.stdout)
                    path = OUT / f"{prefix}-{kind}.profile.txt"
                    path.write_text(proc.stderr)
                    value = None
                    try:
                        value = json.loads(proc.stdout)
                    except ValueError:
                        pass
                    item = {"phase": phase, "site": site, "trial": trial, "kind": kind,
                            "args": args, "returncode": proc.returncode,
                            "wall_ms": round((time.monotonic() - start) * 1000, 3),
                            "result": value, "profile": summaries(spans(path))}
                    metadata.append(item)
                    (OUT / "summary.json").write_text(json.dumps(metadata, indent=2) + "\n")
                    print(prefix, kind, proc.returncode, flush=True)
                    return item
                try:
                    opened = cmd("open", "open", url)
                    if opened["returncode"]:
                        continue
                    snapshot_result = cmd("snapshot", "snapshot", "--full")
                    if snapshot_result["returncode"] or not snapshot_result["result"]:
                        continue
                    snapshot = snapshot_result["result"]["text"]
                    links = re.findall(r'(e\d+) link "([^"\n]*)" -> (\S+)', snapshot)
                    candidates = [x for x in links if re.search(href_pattern, x[2])]
                    target = next((x for x in candidates if x[1] == preferred), None)
                    target = target or (candidates[0] if candidates else None)
                    if target is None:
                        metadata.append({"phase": phase, "site": site, "trial": trial, "kind": "unavailable",
                                         "reason": "No observed site navigation link; retain snapshot for access-block evidence"})
                        continue
                    clicked = cmd("click", "click", target[0])
                    clicked["target"] = {"ref": target[0], "name": target[1], "href": target[2]}
                    cmd("destination", "snapshot", "--full")
                finally:
                    try:
                        closed = subprocess.run([binary, "--session", "speed", "close"], capture_output=True, text=True, timeout=30)
                        if closed.returncode:
                            metadata.append({"phase": phase, "site": site, "trial": trial, "kind": "cleanup_error", "reason": closed.stderr})
                    except subprocess.TimeoutExpired:
                        metadata.append({"phase": phase, "site": site, "trial": trial, "kind": "cleanup_error", "reason": "close timed out after 30 s"})
                    (OUT / "summary.json").write_text(json.dumps(metadata, indent=2) + "\n")
    (OUT / "summary.json").write_text(json.dumps(metadata, indent=2) + "\n")


def main():
    global OUT, SITES
    if "--bgg-browse" in sys.argv:
        OUT = OUT.with_name(OUT.name + "-bgg-browse")
        SITES = {"bgg": ("https://boardgamegeek.com/browse/boardgame", r"/boardgame/", "")}
    if "--after-only" in sys.argv:
        OUT = OUT.with_name(OUT.name + "-final")
    if "--spa" in sys.argv:
        OUT = OUT.with_name(OUT.name + "-spa")
    if "--child" in sys.argv:
        child()
        return
    guard.ancestors_cache = guard.ancestors()
    guard.audit = ROOT / "docs/evidence/speed-realsites/navigation-handoff-audit.jsonl"
    env = dict(os.environ, WEBJIT_CDP="http://127.0.0.1:19222", WEBJIT_SESSION="speed")
    for key in ("WEBJIT_SETTLE_FAST", "WEBJIT_SETTLE_STRICT", "WEBJIT_SETTLE_MAX_MS", "WEBJIT_NAVIGATE_MAX_MS", "WEBJIT_PROMPT", "WEBJIT_LANG"):
        env.pop(key, None)
    with open("/tmp/webjit-cdp-19222-speed.lock", "w") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        while True:
            command = ["uv", "run", "bench/navigation_profiles.py", "--child"]
            if "--bgg-browse" in sys.argv:
                command.append("--bgg-browse")
            if "--after-only" in sys.argv:
                command.append("--after-only")
            if "--spa" in sys.argv:
                command.append("--spa")
            pauses = guard.run_monitored(command, env)
            if not pauses:
                break
            archive = OUT.with_name(OUT.name + f"-contaminated-{time.time_ns()}")
            OUT.rename(archive)


if __name__ == "__main__":
    main()
