#!/usr/bin/env bash
# Stage only: this script is never run as part of a build or acceptance test.
set -euo pipefail
script_dir=$(CDPATH= cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
exec uv run --python 3.12 python - "$script_dir" "$@" <<'PY'
import argparse
import fcntl
import json
import os
from pathlib import Path
import shlex
import socket
import sys

root = Path(sys.argv[1])
parser = argparse.ArgumentParser(description="Launch the verified patched daily Chrome after Chrome is closed normally.")
parser.add_argument("--stock", action="store_true", help="return to the captured stock Chromium wrapper")
parser.add_argument("--print", action="store_true", help="print the command without launching or opening the profile")
args = parser.parse_args(sys.argv[2:])
config = json.loads((root / "daily-browser.json").read_text())
if args.stock:
    binary = config["stock_binary"]
else:
    verified = root / "results/verified-binary.json"
    if verified.exists():
        binary = json.loads(verified.read_text())["binary"]
    elif args.print:
        binary = json.loads((root / "results/build-3.json").read_text())["expected_output"] + "/bin/chromium"
    else:
        parser.exit(1, "No native-acceptance-verified patched binary is recorded yet. The daily browser was not touched.\n")
command = [binary, *config["flags"]]
if not args.stock:
    command.append("--enable-agent-protocol")
if args.print:
    print(shlex.join(command))
    raise SystemExit(0)
if not os.access(binary, os.X_OK):
    parser.exit(1, f"Binary unavailable: {binary}\n")
# Serialize only preflight, never the lifetime of daily Chrome: benchmark clients
# must be able to acquire the CDP lock once Chrome is running.
with open("/tmp/bdu-chrome-19222.lock", "a") as lock:
    fcntl.flock(lock, fcntl.LOCK_EX)
    for family, address in ((socket.AF_INET, ("127.0.0.1", 19222)), (socket.AF_INET6, ("::1", 19222))):
        with socket.socket(family, socket.SOCK_STREAM) as probe:
            try:
                probe.bind(address)
            except OSError:
                parser.exit(1, "Port 19222 is already in use. Close Chrome normally first, then rerun. No process was stopped.\n")
    singleton = Path(config["user_data_dir"]) / "SingletonLock"
    if singleton.is_symlink():
        name = os.readlink(singleton)
        try:
            pid = int(name.rsplit("-", 1)[-1])
            os.kill(pid, 0)
        except (ValueError, ProcessLookupError):
            pass  # Chrome itself handles stale singleton files; never delete one.
        else:
            parser.exit(1, "The normal Chrome profile is still in use. Close Chrome normally first.\n")
# No profile copying, deletion, rewriting, or process termination occurs here.
os.execv(binary, command)
PY
