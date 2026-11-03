#!/usr/bin/env -S uv run --script
"""Run paired tuned/held-out gates on locked user Chrome; leave durable raw rows."""
import hashlib
import json
import os
from pathlib import Path
import shlex
import subprocess
import sys
import time

root = Path(__file__).resolve().parent.parent
selected = sys.argv[1:]
inside_pair = "--inside-pair" in selected
if "--pair" in selected:
    selected.remove("--pair")
    command = ["flock", "/tmp/bdu-chrome-19222.lock", "uv", "run", str(Path(__file__).resolve()), "--inside-pair", *selected]
    receipt = "retry-command.txt" if "heldout-branch-retry" in selected else "paired-command.txt"
    (root / f"docs/evidence/read-settle/{receipt}").write_text(shlex.join(command)+"\n")
    os.execvp(command[0], command)
if inside_pair:
    selected.remove("--inside-pair")
if "--wait-ready" in selected:
    selected.remove("--wait-ready")
    assert selected == ["heldout-branch-retry"]
    deadline = time.monotonic() + 600
    ready = root / ".read-settle-retry-ready.json"
    while True:
        if ready.exists():
            receipt = json.loads(ready.read_text())
            digest = hashlib.sha256((root / "target/release/bdu").read_bytes()).hexdigest()
            if receipt["sha256"] == digest:
                break
        if time.monotonic() >= deadline:
            raise TimeoutError("corrective binary was not ready within ten minutes of lock acquisition")
        time.sleep(1)
env = dict(os.environ, ANTHROPIC_MODEL="claude-sonnet-5-5", BDU_MODEL="claude-sonnet-5-5",
           BDU_CDP="http://127.0.0.1:19222", BDU_SESSION="read-settle-gate", BDU_NO_REGISTRY="1")
for key in ("BDU_SETTLE_FAST", "BDU_SETTLE_STRICT", "BDU_READ_SETTLE", "BDU_PROMPT", "BDU_LANG", "BDU_ENGINE"):
    env.pop(key, None)
evidence = root / "docs/evidence/read-settle"
evidence.mkdir(parents=True, exist_ok=True)
runs = [
    ("tuned-main", "bench/omw-tasks.json", "target-baseline/release/bdu"),
    ("tuned-branch", "bench/omw-tasks.json", "target/release/bdu"),
    ("heldout-main", "bench/omw-easy-heldout-23.json", "target-baseline/release/bdu"),
    ("heldout-branch", "bench/omw-easy-heldout-23.json", "target/release/bdu"),
]
if "heldout-branch-retry" in selected:
    runs.append(("heldout-branch-retry", "bench/omw-easy-heldout-23.json", "target/release/bdu"))
if selected:
    runs = [r for r in runs if r[0] in selected]
for name, tasks, binary in runs:
    results = f"bench/results/read-settle-{name}.jsonl"
    digest = hashlib.sha256((root / binary).read_bytes()).hexdigest()
    (evidence / f"{name}-binary.json").write_text(json.dumps(dict(
        binary=binary, sha256=digest, commit=subprocess.check_output(
            ["git","rev-parse","HEAD" if "branch" in name else "ae8b17b"],text=True).strip()),indent=2)+"\n")
    commands = [
        ([] if inside_pair else ["flock","/tmp/bdu-chrome-19222.lock"]) + ["uv","run","bench/harness.py",
         "--tasks-file",tasks,"--levels","easy","--arms","bdu","--repeats","1",
         "--bdu",binary,"--results",results],
        ["uv","run","bench/judge.py",results],
    ]
    for command in commands:
        print(f"{name}: {shlex.join(command)}",flush=True)
        with (evidence / f"{name}-commands.txt").open("a") as log:
            log.write(shlex.join(command)+"\n")
        subprocess.run(command,cwd=root,env=env,check=True)
