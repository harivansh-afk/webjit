#!/usr/bin/env -S uv run --script
"""Measure on real Chrome only while other harness/webjit clients are idle.

Foreign activity pauses our process group. Any browser trial overlapping a pause
is retained separately and rerun, rather than counting the pause as latency.
Idle MCP servers are exempt: only harnesses and webjit run/program processes gate execution.
"""
import argparse
import fcntl
import json
import os
import re
import signal
import subprocess
import sys
import time
from datetime import UTC, datetime, timedelta
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def ancestors():
    result = {os.getpid()}
    pid = os.getppid()
    while pid > 1:
        result.add(pid)
        try:
            pid = int(Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()[1])
        except (OSError, ValueError):
            break
    return result


def webjit_subcommand(argv):
    skip_value = False
    for arg in argv[1:]:
        if skip_value:
            skip_value = False
        elif arg in {"--session", "--cdp"}:
            skip_value = True
        elif arg.startswith("-"):
            continue
        else:
            return arg
    return None


def clients(own_group=None):
    blocked = []
    for proc in Path("/proc").iterdir():
        if not proc.name.isdigit() or int(proc.name) in ancestors_cache:
            continue
        pid = int(proc.name)
        try:
            if own_group is not None and os.getpgid(pid) == own_group:
                continue
            argv = proc.joinpath("cmdline").read_bytes().decode(errors="replace").split("\0")
            name = proc.joinpath("comm").read_text().strip()
            harness = any(re.search(r"bench/harness[.]py", arg) for arg in argv)
            webjit = name == "webjit" or (argv and Path(argv[0]).name == "webjit")
            active_webjit = webjit and webjit_subcommand(argv) in {"run", "program"}
            if harness or active_webjit:
                blocked.append({"pid": pid, "kind": "harness" if harness else "webjit " + webjit_subcommand(argv)})
        except (OSError, ProcessLookupError, ValueError):
            continue
    return sorted(blocked, key=lambda item: item["pid"])


def event(kind, **data):
    row = {"at": datetime.now(UTC).isoformat(), "event": kind, **data}
    with audit.open("a") as stream:
        stream.write(json.dumps(row) + "\n")
    print(json.dumps(row), flush=True)
    return datetime.fromisoformat(row["at"])


def quiet(own_group=None):
    since = None
    reported = None
    while True:
        other = clients(own_group)
        if other:
            since = None
            if other != reported:
                event("waiting", clients=other)
                reported = other
        else:
            since = since or time.monotonic()
            if time.monotonic() - since >= 3:
                return
        time.sleep(0.5)


def run_monitored(command, env):
    quiet()
    event("start", phase=command[2:])
    child = subprocess.Popen(command, cwd=ROOT, env=env, start_new_session=True)
    pauses = []
    try:
        while child.poll() is None:
            other = clients(child.pid)
            if other:
                os.killpg(child.pid, signal.SIGSTOP)
                start = event("pause", phase_pid=child.pid, clients=other)
                quiet(child.pid)
                end = event("resume", phase_pid=child.pid)
                pauses.append((start, end))
                os.killpg(child.pid, signal.SIGCONT)
            time.sleep(0.2)
    except BaseException:
        os.killpg(child.pid, signal.SIGCONT)
        os.killpg(child.pid, signal.SIGINT)
        child.wait()
        raise
    if child.returncode:
        raise RuntimeError(f"phase exited {child.returncode}")
    event("finish", pauses=len(pauses))
    return pauses


def discard_contaminated(path, pauses):
    if not pauses:
        return False
    data = [json.loads(line) for line in path.read_text().splitlines()]
    keep, dirty = [], []
    for row in data:
        start = datetime.fromisoformat(row["started_at"])
        end = start + timedelta(seconds=row["wall_s"])
        overlapping = [(a, b) for a, b in pauses if start <= b and end >= a - timedelta(seconds=1)]
        if overlapping:
            row["contention_pauses"] = [[a.isoformat(), b.isoformat()] for a, b in overlapping]
            dirty.append(row)
        else:
            keep.append(row)
    if dirty:
        with path.with_name(path.stem + "-contaminated.jsonl").open("a") as stream:
            for row in dirty:
                stream.write(json.dumps(row) + "\n")
        temporary = path.with_suffix(".tmp")
        temporary.write_text("".join(json.dumps(row) + "\n" for row in keep))
        temporary.replace(path)
        event("discard_overlapping_trials", count=len(dirty), file=str(path))
    return bool(dirty)


def main():
    global audit, ancestors_cache
    parser = argparse.ArgumentParser()
    parser.add_argument("--safe-default", action="store_true", help="One easy repeat and cars/Houston with default prompt/settle")
    args = parser.parse_args()
    ancestors_cache = ancestors()
    audit = ROOT / ("docs/evidence/speed-realsites/safe-default-audit.jsonl" if args.safe_default
                    else "docs/evidence/speed-realsites/real-serialized-audit.jsonl")
    env = dict(os.environ, WEBJIT_CDP="http://127.0.0.1:19222", WEBJIT_SESSION="speed",
               ANTHROPIC_MODEL="claude-sonnet-5-5", WEBJIT_NO_REGISTRY="1")
    if args.safe_default:
        for key in ("WEBJIT_SETTLE_FAST", "WEBJIT_SETTLE_STRICT", "WEBJIT_SETTLE_MAX_MS",
                    "WEBJIT_NAVIGATE_MAX_MS", "WEBJIT_PROMPT", "WEBJIT_LANG"):
            env.pop(key, None)
    with open("/tmp/webjit-cdp-19222-speed.lock", "w") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        event("reservation", controller=os.getpid(), exempt_idle_mcp=True, guard="harness or webjit run/program")
        plans = [
            ("omw-easy-speed-real-serialized.jsonl", ["--levels", "easy", "--repeats", "2"]),
            ("omw-diagnosis-speed-real-serialized.jsonl", ["--tasks", "636b07af4dd97c1793733db1fd1b90b8,fcf4952d2a1d80ea505c555c3c3b54e7,367d843c640637745e8fafa741cca13b", "--repeats", "1"]),
        ]
        if args.safe_default:
            event("configuration", settle="conservative default", prompt="whole (default)", cdp=env["WEBJIT_CDP"])
            plans = [
                ("omw-easy-speed-safe-default.jsonl", ["--levels", "easy", "--repeats", "1"]),
                ("omw-diagnosis-speed-safe-default.jsonl", ["--tasks", "fcf4952d2a1d80ea505c555c3c3b54e7,367d843c640637745e8fafa741cca13b", "--repeats", "1"]),
            ]
        for filename, selection in plans:
            path = ROOT / "bench/results" / filename
            command = ["uv", "run", "bench/harness.py", "--tasks-file", "bench/omw-tasks.json",
                       "--arms", "webjit", "--skip-write", "--results", str(path), *selection]
            while True:
                pauses = run_monitored(command, env)
                if not discard_contaminated(path, pauses):
                    break
            run_monitored(["uv", "run", "bench/judge.py", str(path)], env)
        event("complete")


ancestors_cache = set()
audit = None
if __name__ == "__main__":
    main()
