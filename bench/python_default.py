#!/usr/bin/env -S uv run --script
"""Resumable real-Chrome whole/whole-py comparison; one locked suite/arm at a time."""

import json
import os
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RESULTS = ROOT / "bench/results/python-default"
# The requested 18 read/demo tasks exclude these two shopping-cart writes.
EXCLUDED = {"2c8ef01a92c71ba9ef2e59bb17eea2b3", "199be0b54a436daee74247971fc684ee"}


def main():
    RESULTS.mkdir(parents=True, exist_ok=True)
    env = dict(
        os.environ,
        ANTHROPIC_MODEL="claude-sonnet-5-5",
        BDU_MODEL_FAST="claude-sonnet-5-5",
        BDU_NO_REGISTRY="1",
        BDU_CDP="http://127.0.0.1:19222",
        BDU_SESSION="python-default",
    )
    env.pop("BDU_LANG", None)
    for suite, source in [
        ("smoke", "bench/tasks.json"),
        ("omw", "bench/omw-tasks.json"),
    ]:
        tasks = json.loads((ROOT / source).read_text())
        if suite == "omw":
            tasks = [
                t
                for t in tasks
                if t["level"] in ("medium", "hard") and t["id"] not in EXCLUDED
            ]
        assert len(tasks) == (30 if suite == "smoke" else 18)
        for arm in ("whole", "whole-py"):
            result = RESULTS / f"{suite}-{arm}.jsonl"
            cmd = [
                "flock",
                "/tmp/bdu-chrome-19222.lock",
                "uv",
                "run",
                "--script",
                "bench/harness.py",
                "--arms",
                "bdu",
                "--repeats",
                "1",
                "--tasks-file",
                source,
                "--tasks",
                ",".join(t["id"] for t in tasks),
                "--results",
                str(result),
            ]
            if suite == "omw":
                cmd += ["--levels", "medium,hard"]
            subprocess.run(cmd, cwd=ROOT, env=dict(env, BDU_PROMPT=arm), check=True)
        if suite == "omw":
            for arm in ("whole", "whole-py"):
                subprocess.run(
                    [
                        "uv",
                        "run",
                        "--script",
                        "bench/judge.py",
                        str(RESULTS / f"{suite}-{arm}.jsonl"),
                    ],
                    cwd=ROOT,
                    env=env,
                    check=True,
                )


if __name__ == "__main__":
    main()
