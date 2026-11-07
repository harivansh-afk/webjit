#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Hermetic Linux regression: stop an owned process that ignores SIGTERM."""
import json
import os
from pathlib import Path
import signal
import socket
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


@unittest.skipUnless(sys.platform == "linux", "Linux process identity fixture")
class BrowserStop(unittest.TestCase):
    def test_sigkill_escalation_and_state_clearing(self):
        (ROOT / ".local").mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=ROOT / ".local") as temp:
            work = Path(temp)
            env = {k: v for k, v in os.environ.items() if not k.startswith("WEBJIT_")}
            env.update(XDG_DATA_HOME=str(work / "data"), XDG_STATE_HOME=str(work / "state"),
                       XDG_RUNTIME_DIR=str(work / "runtime"))
            state = work / "state/webjit"
            state.mkdir(parents=True)
            child = subprocess.Popen([sys.executable, "-u", "-c",
                "import signal,time; signal.signal(signal.SIGTERM, signal.SIG_IGN); print('ready'); time.sleep(60)"],
                stdout=subprocess.PIPE, text=True, start_new_session=True)
            try:
                self.assertEqual(child.stdout.readline().strip(), "ready")
                fields = Path(f"/proc/{child.pid}/stat").read_text().rsplit(") ", 1)[1].split()
                with socket.socket() as probe:
                    probe.bind(("127.0.0.1", 0))
                    port = probe.getsockname()[1]
                self.assertNotEqual(port, 19222)
                path = state / "browser.json"
                path.write_text(json.dumps(dict(pid=child.pid, port=port, profile=str(work / "data/webjit/profile"),
                                                start_ticks=fields[19], headless=True)))
                result = subprocess.run([ROOT / "target/release/webjit", "browser", "stop"],
                                        env=env, text=True, # Both load-scaled TERM/KILL phases have a 15 s ceiling.
                                        capture_output=True, timeout=35)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(child.wait(timeout=2), -signal.SIGKILL)
                self.assertFalse(path.exists())
                again = subprocess.run([ROOT / "target/release/webjit", "browser", "stop"],
                                       env=env, text=True, capture_output=True, timeout=5)
                self.assertEqual(again.returncode, 0, again.stderr)
            finally:
                if child.poll() is None:
                    os.killpg(child.pid, signal.SIGKILL)
                    child.wait()
                child.stdout.close()


if __name__ == "__main__":
    unittest.main()
