#!/usr/bin/env -S uv run --script
"""Run deterministic speed regressions in disposable headless Chrome, apart from real tabs."""
import os
import signal
import subprocess
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main():
    log_path = ROOT / "docs/evidence/speed-realsites/headless-fixture.txt"
    log_path.parent.mkdir(parents=True, exist_ok=True)
    result = None
    with tempfile.TemporaryDirectory(prefix="webjit-speed-chromium-") as tmp:
        with tempfile.TemporaryFile() as chrome_log:
            browser = subprocess.Popen(
                ["chromium", "--headless=new", "--no-sandbox",
                 "--remote-debugging-address=127.0.0.1", "--remote-debugging-port=0",
                 f"--user-data-dir={tmp}", "about:blank"],
                stdout=chrome_log, stderr=chrome_log, start_new_session=True,
            )
            env = None
            try:
                active_port = Path(tmp) / "DevToolsActivePort"
                for _ in range(100):
                    if active_port.exists():
                        break
                    if browser.poll() is not None:
                        raise RuntimeError("headless Chromium exited during startup")
                    time.sleep(0.1)
                port = int(active_port.read_text().splitlines()[0])
                env = dict(os.environ, WEBJIT_CDP=f"http://127.0.0.1:{port}",
                           WEBJIT_SESSION="speed", XDG_RUNTIME_DIR=f"{tmp}/runtime")
                with log_path.open("w") as log:
                    result = subprocess.run(
                        ["cargo", "test", "-p", "webjit", "--test", "speed", "--", "--ignored", "--nocapture", "--test-threads=1"],
                        cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT, timeout=90,
                    )
                log_path.write_text(log_path.read_text().rstrip() + "\n")
            finally:
                if env is not None:
                    subprocess.run([str(ROOT / "target/debug/webjit"), "close"], cwd=ROOT,
                                   env=env, capture_output=True, timeout=10)
                if browser.poll() is None:
                    os.killpg(browser.pid, signal.SIGTERM)
                    browser.wait(timeout=10)
    print(f"Headless fixture exit {result.returncode}; {log_path}")
    return result.returncode


if __name__ == "__main__":
    raise SystemExit(main())
