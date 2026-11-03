#!/usr/bin/env -S uv run --script
"""Run paired tuned/held-out gates on locked user Chrome; leave durable raw rows."""
import hashlib
import json
import os
from pathlib import Path
import shlex
import subprocess
import sys

root = Path(__file__).resolve().parent.parent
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
if len(sys.argv) > 1:
    runs = [r for r in runs if r[0] in sys.argv[1:]]
for name, tasks, binary in runs:
    results = f"bench/results/read-settle-{name}.jsonl"
    digest = hashlib.sha256((root / binary).read_bytes()).hexdigest()
    (evidence / f"{name}-binary.json").write_text(json.dumps(dict(
        binary=binary, sha256=digest, commit=subprocess.check_output(
            ["git","rev-parse","HEAD" if "branch" in name else "ae8b17b"],text=True).strip()),indent=2)+"\n")
    commands = [
        ["flock","/tmp/bdu-chrome-19222.lock","uv","run","bench/harness.py",
         "--tasks-file",tasks,"--levels","easy","--arms","bdu","--repeats","1",
         "--bdu",binary,"--results",results],
        ["uv","run","bench/judge.py",results],
    ]
    for command in commands:
        print(f"{name}: {shlex.join(command)}",flush=True)
        with (evidence / f"{name}-commands.txt").open("a") as log:
            log.write(shlex.join(command)+"\n")
        subprocess.run(command,cwd=root,env=env,check=True)
