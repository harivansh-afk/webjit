#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# ///
"""Run the requested eight tasks, with durable per-engine results and no registry."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

ROOT = Path(__file__).resolve().parent.parent
IDS = ("dropdown", "checkboxes", "form-multi", "add-remove", "dynamic-loading",
       "httpbin-form", "hn-top", "books-next")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", choices=("stock", "agent"), required=True)
    parser.add_argument("--endpoint")
    parser.add_argument("--output", type=Path)
    parser.add_argument("--tasks", default=",".join(IDS), help="comma-separated task IDs")
    args = parser.parse_args()
    endpoint = args.endpoint or f"http://127.0.0.1:{19231 if args.engine == 'agent' else 19232}"
    output = args.output or ROOT / f"chromium/results/{args.engine}.jsonl"
    output.parent.mkdir(parents=True, exist_ok=True)
    tasks = {t["id"]: t for t in json.loads((ROOT / "bench/tasks.json").read_text())}
    selected = args.tasks.split(",")
    if len(set(selected)) != len(selected) or any(task not in tasks for task in selected):
        parser.error("--tasks must contain unique IDs from bench/tasks.json")
    binary = ROOT / "target/release/webjit"
    env = dict(os.environ, WEBJIT_CDP=endpoint, WEBJIT_ENGINE=args.engine,
               WEBJIT_NO_REGISTRY="1", ANTHROPIC_MODEL="claude-sonnet-5-5",
               WEBJIT_MODEL_FAST="claude-sonnet-5-5")
    done = {json.loads(line)["task"] for line in output.read_text().splitlines()} if output.exists() else set()
    for task_id in selected:
        if task_id in done:
            continue
        task = tasks[task_id]
        env["WEBJIT_SESSION"] = f"chromium-{args.engine}-{task_id}"
        row = dict(task=task_id, engine=args.engine, endpoint=endpoint,
                   model=env["ANTHROPIC_MODEL"],
                   task_sha256=hashlib.sha256(json.dumps(task, sort_keys=True).encode()).hexdigest())
        start = time.perf_counter()
        try:
            proc = subprocess.run([str(binary), "--json", "run", task["goal"]],
                                  env=env, capture_output=True, text=True, timeout=900)
            raw = json.loads(proc.stdout)
            answer = raw.get("answer", "")
            missing = [s for s in task["expect"] if s.lower() not in answer.lower()]
            row.update(success=proc.returncode == 0 and bool(raw.get("success")) and not missing,
                       missing_expect=missing, webjit=raw, env_ms=raw.get("env_ms"),
                       exit_code=proc.returncode)
        except (subprocess.TimeoutExpired, json.JSONDecodeError) as error:
            detail = str(error)
            if isinstance(error, json.JSONDecodeError):
                detail = f"webjit exit {proc.returncode}: {proc.stderr}"
            for key in ("ANTHROPIC_API_KEY", "ANTHROPIC_AUTH_TOKEN"):
                if os.environ.get(key): detail = detail.replace(os.environ[key], "[redacted]")
            row.update(success=False, error=type(error).__name__, error_detail=detail)
        finally:
            row["wall_s"] = time.perf_counter() - start
            subprocess.run([str(binary), "--json", "close"], env=env,
                           capture_output=True, timeout=30, check=False)
        with output.open("a") as stream:
            stream.write(json.dumps(row) + "\n")
            stream.flush()
            os.fsync(stream.fileno())
        print(f"{args.engine} {task_id}: {'PASS' if row['success'] else 'FAIL'} "
              f"wall_s={row['wall_s']:.3f} env_ms={row.get('env_ms')}", flush=True)


if __name__ == "__main__":
    main()
