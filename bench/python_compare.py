#!/usr/bin/env -S uv run --script
"""One paired, registry-free run per task; uses only webjit and inherited credentials."""
import argparse
import hashlib
import json
import os
import subprocess
import time
from datetime import UTC, datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
IDS = ["hn-top", "pypi", "mdn", "wiki-table", "docs-dependencies", "books-next", "gh-repo", "github-prs"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--webjit", type=Path, default=ROOT / "target/release/webjit")
    parser.add_argument("--results", type=Path, default=ROOT / "bench/results/python-programs.jsonl")
    args = parser.parse_args()
    binary = str(args.webjit.resolve())
    tasks = {t["id"]: t for t in json.loads((ROOT / "bench/tasks.json").read_text())}
    completed = set()
    if args.results.exists():
        completed = {(r["task"], r["language"]) for r in map(json.loads, args.results.read_text().splitlines())}
    commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    for task_id in IDS:
        task = tasks[task_id]
        for language in ("dsl", "py"):
            if (task_id, language) in completed:
                continue
            env = dict(os.environ, WEBJIT_NO_REGISTRY="1", WEBJIT_LANG=language,
                       ANTHROPIC_MODEL="claude-sonnet-5-5", WEBJIT_MODEL_FAST="claude-sonnet-5-5",
                       WEBJIT_CDP="http://127.0.0.1:19222", WEBJIT_SESSION="python-programs")
            record = {"task": task_id, "language": language, "commit": commit,
                      "model": env["ANTHROPIC_MODEL"], "started_at": datetime.now(UTC).isoformat(),
                      "task_sha256": hashlib.sha256(json.dumps(task, sort_keys=True).encode()).hexdigest()}
            start = time.perf_counter()
            try:
                proc = subprocess.run([binary, "--json", "run", task["goal"]], env=env,
                                      capture_output=True, text=True, timeout=900, check=False)
                raw = json.loads(proc.stdout)
                record.update(raw)
                record["exit_code"] = proc.returncode
                record["missing_expect"] = [s for s in task["expect"] if s.casefold() not in raw["answer"].casefold()]
                record["pass"] = raw["success"] and not record["missing_expect"] and proc.returncode == 0
            except (subprocess.TimeoutExpired, json.JSONDecodeError) as exc:
                record.update({"pass": False, "error": type(exc).__name__})
            finally:
                record["process_wall_s"] = time.perf_counter() - start
                close = subprocess.run([binary, "close"], env=env, capture_output=True, timeout=30, check=False)
                record["closed"] = close.returncode == 0
            with args.results.open("a") as out:
                out.write(json.dumps(record) + "\n")
            print(f"{task_id:20} {language:3} {'PASS' if record['pass'] else 'FAIL'} "
                  f"calls={record.get('model_calls', '?')} wall={record.get('wall_s', record['process_wall_s']):.2f}s", flush=True)


if __name__ == "__main__":
    main()
