#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# ///
"""Wait for the detached build, then verify only the newly built headless browser."""
import json
import os
from pathlib import Path
import subprocess
import time
import urllib.error
import urllib.parse
import urllib.request

ROOT = Path(__file__).resolve().parent.parent
RESULTS = ROOT / "chromium/results"
ENDPOINT = "http://127.0.0.1:19231"


def main():
    os.chdir(ROOT)
    initial_commit = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    initial_readme = (ROOT / "chromium/README.md").read_bytes()
    status = dict(stage="waitingForBuild")
    browser = None
    log = None

    def record():
        RESULTS.mkdir(parents=True, exist_ok=True)
        (RESULTS / "pipeline.json").write_text(json.dumps(status, indent=2) + "\n")

    def run(command, **kwargs):
        subprocess.run(command, check=True, timeout=kwargs.pop("timeout", 1800), **kwargs)

    try:
        # No browser is started if the Nix build fails.
        while not all(Path(f"/tmp/chromium-agent-build.{suffix}").exists()
                      for suffix in ("exit", "seconds", "finished")):
            time.sleep(10)
        status.update(build_exit=int(Path("/tmp/chromium-agent-build.exit").read_text()),
                      build_seconds=int(Path("/tmp/chromium-agent-build.seconds").read_text()),
                      build_started=Path("/tmp/chromium-agent-build.started").read_text().strip(),
                      build_finished=Path("/tmp/chromium-agent-build.finished").read_text().strip())
        if status["build_exit"]:
            status["stage"] = "buildFailed"
            return
        binary = ROOT / "result/bin/chromium"
        status.update(binary=str(binary.resolve()), stage="acceptance")
        try:
            urllib.request.urlopen(ENDPOINT + "/json/version", timeout=1)
        except (urllib.error.URLError, TimeoutError):
            pass
        else:
            raise RuntimeError("port 19231 already has a browser; refusing to attach")
        log = open("/tmp/chromium-agent-browser.log", "ab", buffering=0)
        browser = subprocess.Popen([str(binary), "--headless", "--remote-debugging-port=19231",
                                    "--user-data-dir=/tmp/chromium-agent-profile",
                                    "--enable-agent-protocol", "about:blank"],
                                   stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT)
        deadline = time.monotonic() + 30
        while True:
            if browser.poll() is not None:
                raise RuntimeError("headless Chromium exited")
            try:
                urllib.request.urlopen(ENDPOINT + "/json/version", timeout=1).close()
                break
            except (urllib.error.URLError, TimeoutError):
                if time.monotonic() >= deadline:
                    raise RuntimeError("headless Chromium did not start") from None
                time.sleep(0.2)
        run(["uv", "run", "chromium/verify.py"])
        status["stage"] = "oneShot"
        record()
        env = dict(os.environ, BDU_ENGINE="agent", BDU_CDP=ENDPOINT,
                   BDU_NO_REGISTRY="1", BDU_SESSION="chromium-agent-oneshot")
        bdu = str(ROOT / "target/release/bdu")
        fixture = ('<button onclick="this.textContent=\'Clicked\'">Click</button>'
                   '<input aria-label="Text"><select aria-label="Choice">'
                   '<option value=a>A</option><option value=b>B</option></select>')
        commands = [["open", "data:text/html," + urllib.parse.quote(fixture)],
                    ["snapshot", "-i"], ["click", 'button "Click"'],
                    ["fill", 'textbox "Text"', "hello"],
                    ["select", 'combobox "Choice"', "b"], ["settle"]]
        outputs = []
        try:
            for command in commands:
                proc = subprocess.run([bdu, "--json", *command], env=env,
                                      capture_output=True, text=True, timeout=60, check=True)
                outputs.append(dict(command=command[0], result=json.loads(proc.stdout)))
        finally:
            subprocess.run([bdu, "--json", "close"], env=env, capture_output=True, timeout=30)
        (RESULTS / "agent-one-shot.json").write_text(json.dumps(outputs, indent=2) + "\n")
        status["stage"] = "latency"
        record()
        with (RESULTS / "agent-latency.json").open("w") as output:
            run([str(ROOT / "target/release/examples/latency")], env=env, stdout=output)
        status["stage"] = "comparison"
        record()
        run(["uv", "run", "chromium/compare.py", "--engine", "agent"], timeout=8 * 950)
        status["stage"] = "complete"
    except Exception as error:
        # No provider responses or environment values in process logs/status.
        status.update(failed_stage=status["stage"], stage="verificationFailed",
                      error_type=type(error).__name__)
    finally:
        if browser is not None:
            browser.terminate()
            try:
                browser.wait(timeout=10)
            except subprocess.TimeoutExpired:
                browser.kill()
                browser.wait(timeout=10)
        if log is not None:
            log.close()
        record()
        readme_unchanged = (ROOT / "chromium/README.md").read_bytes() == initial_readme
        if readme_unchanged:
            run(["uv", "run", "chromium/report.py"])
        current_commit = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
        branch = subprocess.check_output(["git", "branch", "--show-current"], text=True).strip()
        index_clean = subprocess.run(["git", "diff", "--cached", "--quiet"]).returncode == 0
        if branch == "chromium-agent" and current_commit == initial_commit and readme_unchanged and index_clean:
            # Stage only this job's generated evidence and report.
            run(["git", "add", "chromium/results", "chromium/README.md"])
            if subprocess.run(["git", "diff", "--cached", "--quiet"]).returncode:
                run(["git", "commit", "-m", "Record Chromium agent build and runtime verification status"])
                run(["git", "push", "origin", "chromium-agent"])
        else:
            print("Branch, README, or index changed during build; evidence left unstaged for review", flush=True)
        print(json.dumps(status), flush=True)


if __name__ == "__main__":
    main()
