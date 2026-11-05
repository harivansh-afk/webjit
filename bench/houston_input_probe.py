#!/usr/bin/env -S uv run --script
"""Supplemental deterministic Houston input coverage, separate from benchmark scores."""
import fcntl
import json
import os
import re
import subprocess
import sys
from pathlib import Path

import serialized_speed as guard

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "docs/evidence/speed-realsites/safe-default-houston-input.json"


def probe():
    records = []
    def webjit(*args):
        proc = subprocess.run([str(ROOT / "target/release/webjit"), "--session", "speed",
                               "--profile", "--json", *args], capture_output=True, text=True, timeout=60)
        try:
            value = json.loads(proc.stdout)
        except ValueError:
            value = None
        records.append({"args": args, "returncode": proc.returncode, "result": value,
                        "stderr": proc.stderr})
        if proc.returncode:
            raise RuntimeError(f"webjit {args[0]} failed")
        return value
    try:
        webjit("open", "https://www.apartments.com/condos/houston-tx/under-2400/")
        before = webjit("snapshot", "--full")["text"]
        # Use the fresh snapshot's actual target, never a guessed node id.
        buttons = re.findall(r'(e\d+) button "([^"\n]*)"', before)
        price = next(((ref, name) for ref, name in buttons if re.search(r'\b(?:price|rent)\b', name, re.I)), None)
        if price:
            effect = webjit("click", price[0])
        else:
            fields = re.findall(r'(e\d+) (?:textbox|combobox|searchbox) "([^"\n]*)"', before)
            field = next(((ref, name) for ref, name in fields if re.search(r'search|location|city', name, re.I)), None)
            if not field:
                raise RuntimeError("No observed price or location control; inspect saved snapshot for blocked text")
            effect = webjit("fill", field[0], "Houston, TX")
        webjit("snapshot", "--full")
        if not any(effect.get("effect", {}).values()):
            raise RuntimeError("Input returned no observable effect")
    finally:
        webjit("close")
        OUT.write_text(json.dumps({"supplemental": True, "records": records}, indent=2) + "\n")


def main():
    if "--child" in sys.argv:
        probe()
        return
    guard.ancestors_cache = guard.ancestors()
    guard.audit = ROOT / "docs/evidence/speed-realsites/safe-default-audit.jsonl"
    env = dict(os.environ, WEBJIT_CDP="http://127.0.0.1:19222", WEBJIT_SESSION="speed")
    for key in ("WEBJIT_SETTLE_FAST", "WEBJIT_SETTLE_STRICT", "WEBJIT_SETTLE_MAX_MS", "WEBJIT_NAVIGATE_MAX_MS", "WEBJIT_PROMPT", "WEBJIT_LANG"):
        env.pop(key, None)
    with open("/tmp/webjit-cdp-19222-speed.lock", "w") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        while True:
            pauses = guard.run_monitored(["uv", "run", "bench/houston_input_probe.py", "--child"], env)
            if not pauses:
                break
            with OUT.with_name(OUT.stem + "-contaminated.jsonl").open("a") as archive:
                archive.write(json.dumps(json.loads(OUT.read_text())) + "\n")


if __name__ == "__main__":
    main()
