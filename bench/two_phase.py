#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["anthropic>=0.79,<1", "playwright>=1.50,<2", "selectolax>=1.0.2"]
# ///
"""Two paired easy-83 repeats, harness execution and unchanged Opus A/B judges."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time
from urllib.request import Request, urlopen

# Set before harness import: its CDP endpoint and lock are module constants.
os.environ.update(BDU_CDP="http://127.0.0.1:19235", BDU_SESSION="two-phase",
    BDU_NO_REGISTRY="1", BDU_ATLAS="0", BDU_BRIEF_SDK="0", BDU_WARM_FIRST="0",
    BDU_VERIFY="0", BDU_STEP_VERIFY="0", BDU_LANG="dsl", BDU_PROMPT="whole",
    BDU_PROVIDER="anthropic", ANTHROPIC_MODEL="claude-sonnet-5-5")
from harness import ROOT, load_tasks, read_results, redact, run_one, close_competitor_pages, page_count


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--repeat", type=int, choices=[1, 2], required=True)
    parser.add_argument("--deadline", type=float, required=True, help="absolute Unix time; leave time for reporting")
    args = parser.parse_args()
    folder = ROOT / "bench/results/two-phase"
    folder.mkdir(parents=True, exist_ok=True)
    binary = ROOT / "target/release/bdu"
    manifest = {str(p.relative_to(ROOT)): hashlib.sha256(p.read_bytes()).hexdigest() for p in
        [binary, ROOT / "bench/harness.py", ROOT / "bench/judge.py", ROOT / "bench/omw-easy.json"]}
    completion_model = os.environ.get("BDU_COMPLETION_MODEL", "claude-haiku-4-5-20251001")
    # Fail before spending a full benchmark on an unavailable model.
    request = Request(os.environ["ANTHROPIC_BASE_URL"].rstrip("/") + "/v1/models",
        headers={"Authorization": "Bearer " + os.environ["ANTHROPIC_AUTH_TOKEN"], "anthropic-version": "2023-06-01"})
    with urlopen(request, timeout=20) as response:
        available = {m["id"] for m in json.load(response)["data"]}
    assert completion_model in available, f"Completion model unavailable: {completion_model}"
    os.environ["BDU_COMPLETION_MODEL"] = completion_model
    manifest["completion_model"] = completion_model
    manifest_path = folder / "manifest.json"
    if manifest_path.exists():
        assert json.loads(manifest_path.read_text()) == manifest, "measurement inputs changed"
    else:
        manifest_path.write_text(json.dumps(manifest, indent=2) + "\n")
    with urlopen(os.environ["BDU_CDP"] + "/json", timeout=5) as response:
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
        log = open(f"/tmp/bdu-two-phase/judge-{arm}-r{args.repeat}.log", "a")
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
            os.environ["BDU_TWO_PHASE"] = "1" if arm == "on" else "0"
            row = run_one(task, "bdu", args.repeat, "claude-sonnet-5-5", binary, 180, False)
            cleanup_failed = False
            try:
                close_competitor_pages(keep)
                row["pages_after_extra_cleanup"] = page_count()
            except Exception as exc:
                row["extra_cleanup_error"] = str(exc)
                row["pages_after_extra_cleanup"] = None
                cleanup_failed = True
            row["comparison_arm"] = arm
            with path.open("a") as stream:
                stream.write(redact(json.dumps(row, ensure_ascii=False)) + "\n")
                stream.flush()
                os.fsync(stream.fileno())
            print(f"r{args.repeat} {index+1}/83 {arm}: {row['wall_s']:.2f}s calls={row['model_calls']} completions={row.get('completion_calls')} error={bool(row.get('error'))}", flush=True)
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
