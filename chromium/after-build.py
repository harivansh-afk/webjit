#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# ///
"""Wait for the detached build, then verify only the newly built headless browser."""
import argparse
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
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--build-prefix", default="/tmp/chromium-agent-build")
    args = parser.parse_args()
    build_prefix = args.build_prefix
    os.chdir(ROOT)
    initial_commit = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    initial_readme = (ROOT / "chromium/README.md").read_bytes()
    status = dict(stage="waitingForBuild", build_log=build_prefix + ".log")
    browser = None
    log = None

    def record():
        RESULTS.mkdir(parents=True, exist_ok=True)
        (RESULTS / "pipeline.json").write_text(json.dumps(status, indent=2) + "\n")

    def run(command, **kwargs):
        subprocess.run(command, check=True, timeout=kwargs.pop("timeout", 1800), **kwargs)

    record()
    try:
        # No browser is started if the Nix build fails.
        while not all(Path(f"{build_prefix}.{suffix}").exists()
                      for suffix in ("exit", "seconds", "finished")):
            time.sleep(10)
        status.update(build_exit=int(Path(build_prefix + ".exit").read_text()),
                      build_seconds=int(Path(build_prefix + ".seconds").read_text()),
                      build_started=Path(build_prefix + ".started").read_text().strip(),
                      build_finished=Path(build_prefix + ".finished").read_text().strip())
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
        env = dict(os.environ, WEBJIT_ENGINE="agent", WEBJIT_CDP=ENDPOINT,
                   WEBJIT_NO_REGISTRY="1", WEBJIT_SESSION="chromium-agent-oneshot")
        webjit = str(ROOT / "target/release/webjit")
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
                proc = subprocess.run([webjit, "--json", *command], env=env,
                                      capture_output=True, text=True, timeout=60, check=True)
                outputs.append(dict(command=command[0], result=json.loads(proc.stdout)))
        finally:
            subprocess.run([webjit, "--json", "close"], env=env, capture_output=True, timeout=30)
        (RESULTS / "agent-one-shot.json").write_text(json.dumps(outputs, indent=2) + "\n")
        status["stage"] = "latency"
        record()
        with (RESULTS / "agent-latency.json").open("w") as output:
            run([str(ROOT / "target/release/examples/latency")], env=env, stdout=output)
        status["stage"] = "comparison"
        record()
        # Site outages must not consume model calls or masquerade as engine failures.
        try:
            with urllib.request.urlopen("https://the-internet.herokuapp.com/dropdown", timeout=10) as response:
                heroku_status = response.status
        except urllib.error.HTTPError as error:
            heroku_status = error.code
        except (urllib.error.URLError, TimeoutError):
            heroku_status = "unreachable"
        status["heroku_status"] = heroku_status
        if heroku_status == 200:
            run(["uv", "run", "chromium/compare.py", "--engine", "agent"], timeout=8 * 950)
            status["stage"] = "complete"
        else:
            tasks = "hn-top,books-next,wiki-search,ddg-search,github-prs"
            status["comparison_tasks"] = tasks.split(",")
            status["deferred_tasks"] = ["dropdown", "checkboxes", "form-multi", "add-remove", "dynamic-loading"]
            record()
            for engine in ("stock", "agent"):
                run(["uv", "run", "chromium/compare.py", "--engine", engine,
                     "--tasks", tasks, "--output", str(RESULTS / f"non-heroku-{engine}.jsonl")],
                    timeout=5 * 950)
            status["stage"] = "completeWithDeferredHerokuTasks"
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
