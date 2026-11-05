#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["anthropic>=0.79,<1", "playwright>=1.50,<2", "selectolax>=1.0.2"]
# ///
"""Paired loop-guard easy-83 repeats using the harness and unchanged Opus A/B judges."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time
from urllib.request import Request, urlopen

# Set before harness import: its CDP endpoint and lock are module constants.
os.environ.update(WEBJIT_CDP="http://127.0.0.1:19234", WEBJIT_SESSION="cap-loops",
    WEBJIT_NO_REGISTRY="1", WEBJIT_ATLAS="0", WEBJIT_BRIEF_SDK="0", WEBJIT_WARM_FIRST="0",
    WEBJIT_VERIFY="0", WEBJIT_STEP_VERIFY="0", WEBJIT_LANG="dsl", WEBJIT_PROMPT="whole",
    WEBJIT_PROVIDER="anthropic", WEBJIT_VISION_FALLBACK="0", ANTHROPIC_MODEL="claude-sonnet-5-5")
from harness import ROOT, load_tasks, read_results, redact, run_one, close_competitor_pages, page_count


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--repeat", type=int, choices=[1, 2], required=True)
    parser.add_argument("--deadline", type=float, required=True, help="absolute Unix time; leave time for reporting")
    parser.add_argument("--output", type=Path, default=ROOT / "bench/results/cap-loops")
    args = parser.parse_args()
    folder = args.output.resolve()
    folder.mkdir(parents=True, exist_ok=True)
    binary = ROOT / "target/release/webjit"
    manifest = {str(p.relative_to(ROOT)): hashlib.sha256(p.read_bytes()).hexdigest() for p in
        [binary, ROOT / "bench/harness.py", ROOT / "bench/judge.py", ROOT / "bench/omw-easy.json"]}
    manifest["runtime_commit"] = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    manifest["agent_model"] = "claude-sonnet-5-5"
    manifest["judge_model"] = "claude-opus-5-5"
    manifest_path = folder / "manifest.json"
    if manifest_path.exists():
        prior = json.loads(manifest_path.read_text())
        assert {k:v for k,v in prior.items() if k != "runtime_commit"} == {k:v for k,v in manifest.items() if k != "runtime_commit"}, "measurement inputs changed"
    else:
        manifest_path.write_text(json.dumps(manifest, indent=2) + "\n")
    with urlopen(os.environ["WEBJIT_CDP"] + "/json", timeout=5) as response:
        keep = {t["id"] for t in json.load(response) if t.get("type") == "page" and t.get("url") == "about:blank"}
    assert keep, "private initial blank tab missing"
    jobs = {}
    logs = []
    def judge(arm):
        if arm in jobs and jobs[arm].poll() is None:
            return
        path = folder / f"{arm}-r{args.repeat}.jsonl"
        if not path.exists():
            return
        log = open(f"/tmp/webjit-cap/{folder.name}-judge-{arm}-r{args.repeat}.log", "a")
        logs.append(log)
        jobs[arm] = subprocess.Popen(["uv", "run", "--script", "bench/judge.py", str(path)], stdout=log, stderr=subprocess.STDOUT)
    tasks = load_tasks(ROOT / "bench/omw-easy.json")
    assert len(tasks) == 83
    for index, task in enumerate(tasks):
        arms = ["off", "on"]
        if (index + args.repeat) % 2 == 0:
            arms.reverse()
        for arm in arms:
            path = folder / f"{arm}-r{args.repeat}.jsonl"
            if any(r["task"] == task["id"] for r in read_results(path)):
                continue
            if time.time() + 190 > args.deadline:
                print("Deadline: stop starting tasks", flush=True)
                return
            os.environ["WEBJIT_LOOP_GUARD"] = "1" if arm == "on" else "0"
            row = run_one(task, "webjit", args.repeat, "claude-sonnet-5-5", binary, 180, False)
            cleanup_failed = False
            try:
                for attempt in range(3):
                    try:
                        close_competitor_pages(keep)
                        row["pages_after_extra_cleanup"] = page_count()
                        break
                    except Exception:
                        if attempt == 2:
                            raise
                        time.sleep(2)
            except Exception as exc:
                row["extra_cleanup_error"] = str(exc)
                row["pages_after_extra_cleanup"] = None
                cleanup_failed = True
            row["comparison_arm"] = arm
            with path.open("a") as stream:
                stream.write(redact(json.dumps(row, ensure_ascii=False)) + "\n")
                stream.flush()
                os.fsync(stream.fileno())
            print(f"r{args.repeat} {index+1}/83 {arm}: {row['wall_s']:.2f}s calls={row['model_calls']} cap-loops={row.get('webjit', {}).get('loop_guard_triggers')} error={bool(row.get('error'))}", flush=True)
            if cleanup_failed:
                raise RuntimeError("Result persisted; restore private-browser cleanup before resuming")
            judge(arm)
    # A running judge captured an earlier input snapshot. Finish it, then drain.
    for job in jobs.values():
        job.wait()
    for arm in ["off", "on"]:
        judge(arm)
    for job in jobs.values():
        job.wait()
    for log in logs:
        log.close()

if __name__ == "__main__":
    main()
