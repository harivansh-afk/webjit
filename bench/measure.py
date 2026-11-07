#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Real Claude Code browser benchmark: smoke checks or strict Online-Mind2Web judging."""

import argparse
import ast
import concurrent.futures
import contextlib
import datetime as dt
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import signal
import select
import socket
import statistics
import subprocess
import threading
import time
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
WEBJIT = ROOT / "target/release/webjit"
ARMS = ["webjit", "agent-browser", "webjit-real", "agent-browser-real"]
REAL_ARMS = {"webjit-real", "agent-browser-real"}
PHASES = ["cold", "warm"]
PROMPT = "Complete this browser task using the available browser tool. Observe the live page and report the requested result concisely.\n\n"


def command(args, **kwargs):
    return subprocess.run([str(x) for x in args], capture_output=True, text=True,
                          check=True, **kwargs).stdout.strip()


def read_rows(path):
    return [json.loads(line) for line in path.read_text().splitlines()] if path.exists() else []


def key(row):
    return row["task"], row["repeat"], row["arm"], row["phase"]


def function_metrics(messages):
    """Measure only issued tool inputs and look tool results, never model prose.

    site calls/save counts are syntactic call sites in submitted programs; run
    counts are tool invocations (including failures), not inferred successful use.
    """
    calls = [c for m in messages if m.get("type") == "assistant"
             for c in m.get("message", {}).get("content", []) if c.get("type") == "tool_use"]
    tools = {c["id"]: c for c in calls if c.get("id")}
    offered = called = saved = 0
    for c in calls:
        if c["name"] == "mcp__webjit__run":
            called += 1
        if c["name"] != "mcp__webjit__do":
            continue
        try:
            code = ast.parse(c.get("input", {}).get("program", ""))
        except (SyntaxError, TypeError):
            continue
        for node in ast.walk(code):
            if not isinstance(node, ast.Call):
                continue
            if isinstance(node.func, ast.Attribute) and isinstance(node.func.value, ast.Name) and node.func.value.id == "site":
                called += 1
            if isinstance(node.func, ast.Name) and node.func.id == "done" and any(k.arg == "save" for k in node.keywords):
                saved += 1
    for m in messages:
        if m.get("type") != "user":
            continue
        for c in m.get("message", {}).get("content", []):
            if c.get("type") != "tool_result" or tools.get(c.get("tool_use_id"), {}).get("name") != "mcp__webjit__look":
                continue
            content = c.get("content", "")
            texts = [content] if isinstance(content, str) else [x.get("text", "") for x in content if isinstance(x, dict)]
            for text in texts:
                for hint in re.findall(r"(?m)^functions: (.*)$", text):
                    offered += len(re.findall(r"\b[a-z][a-z0-9_]*\([^\n]*?\)\s*->", hint))
    return dict(functions_offered=offered, functions_called=called, save_used=saved)


def summarize(stdout, returncode):
    messages = json.loads(stdout)
    if not isinstance(messages, list):
        raise ValueError("Claude did not emit a verbose JSON transcript; check --verbose")
    init = next(m for m in messages if m.get("subtype") == "init")
    result = next(m for m in reversed(messages) if m.get("type") == "result")
    calls = [c for m in messages if m.get("type") == "assistant"
             for c in m.get("message", {}).get("content", []) if c.get("type") == "tool_use"]
    usage = result.get("usage", {})
    error = None
    if returncode or result.get("is_error") or result.get("subtype") != "success":
        error = f"Claude exit {returncode}: {result.get('subtype')}; {result.get('errors', [])}"
    return dict(**function_metrics(messages), model=init["model"], models=list(result.get("modelUsage", {})),
                duration_ms=result.get("duration_ms"), num_turns=result.get("num_turns"),
                tool_call_count=len(calls), tools_available=init.get("tools", []),
                tools_used=[c["name"] for c in calls], mcp_servers=init.get("mcp_servers", []),
                input_tokens=usage.get("input_tokens"), output_tokens=usage.get("output_tokens"),
                cache_read_input_tokens=usage.get("cache_read_input_tokens"),
                cache_creation_input_tokens=usage.get("cache_creation_input_tokens"),
                total_cost_usd=result.get("total_cost_usd"),
                permission_denials=result.get("permission_denials", []),
                final_answer=result.get("result", ""), error=error)


def stop_process(proc):
    """Terminate only a process group we launched, and reap its leader."""
    if proc.poll() is None:
        os.killpg(proc.pid, signal.SIGTERM)
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            os.killpg(proc.pid, signal.SIGKILL)
            proc.wait(timeout=5)
    # A wrapper/leader may exit before its descendants.
    try:
        os.killpg(proc.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass


@contextlib.contextmanager
def headed_browser(state, arm, run, env, manifest, row):
    """Harness-owned stock Chrome; tools attach, never launch automation Chrome."""
    display = browser = None
    read_fd = None
    profile = state / "profiles" / arm
    profile.mkdir(parents=True, exist_ok=True)
    browser_env = env.copy()
    method = manifest["display_method"]
    with (run / "browser.log").open("w") as log:
        try:
            if method == "xvfb":
                read_fd, write_fd = os.pipe()
                try:
                    display = subprocess.Popen(
                        [manifest["xvfb"], "-displayfd", str(write_fd), "-screen", "0",
                         "1440x1000x24", "-nolisten", "tcp", "-noreset"], pass_fds=(write_fd,),
                        stdout=log, stderr=log, start_new_session=True)
                    os.close(write_fd)
                    write_fd = None
                    if not select.select([read_fd], [], [], 15)[0]:
                        raise TimeoutError("Xvfb did not allocate a display; inspect browser.log")
                    number = os.read(read_fd, 32).decode().strip()
                    if not number.isdigit():
                        raise ValueError("Xvfb exited before allocating a display; inspect browser.log")
                    browser_env["DISPLAY"] = ":" + number
                finally:
                    # Xvfb may write the number and newline separately. Keep
                    # the reader open for its lifetime, avoiding a startup EPIPE.
                    if write_fd is not None:
                        os.close(write_fd)
            else:
                for name in ("DISPLAY", "WAYLAND_DISPLAY", "XAUTHORITY", "XDG_RUNTIME_DIR"):
                    if os.environ.get(name):
                        browser_env[name] = os.environ[name]
            with socket.socket() as probe:
                probe.bind(("127.0.0.1", 0))
                port = probe.getsockname()[1]
            if port == 19222:
                raise ValueError("Refusing reserved daily-browser port 19222")
            endpoint = f"http://127.0.0.1:{port}"
            argv = [manifest["chromium"], f"--user-data-dir={profile}",
                    f"--remote-debugging-port={port}", "--remote-debugging-address=127.0.0.1",
                    "--window-size=1440,1000", "--no-first-run", "--no-default-browser-check", "about:blank"]
            argv.insert(-1, "--ozone-platform=wayland" if method == "wayland" else "--ozone-platform=x11")
            row.update(browser_invocation=argv, browser_endpoint=endpoint,
                       browser_profile=str(profile.relative_to(ROOT)), display_method=method)
            browser = subprocess.Popen(argv, env=browser_env, stdin=subprocess.DEVNULL,
                                       stdout=log, stderr=log, start_new_session=True)
            http = urllib.request.build_opener(urllib.request.ProxyHandler({}))
            for _ in range(150):
                if browser.poll() is not None:
                    raise ValueError("Headed Chromium exited; inspect browser.log")
                try:
                    with http.open(endpoint + "/json/version", timeout=0.5) as response:
                        json.load(response)
                    break
                except OSError:
                    time.sleep(0.1)
            else:
                raise TimeoutError("Headed Chromium CDP unavailable; inspect browser.log")
            yield endpoint
        finally:
            for proc in (browser, display):
                if proc is not None:
                    try:
                        stop_process(proc)
                    except (OSError, subprocess.SubprocessError) as exc:
                        row.setdefault("cleanup_warnings", []).append(str(exc))
            if read_fd is not None:
                os.close(read_fd)


def run_one(task, repeat, arm, phase, state, artifacts, manifest):
    binary = Path(manifest.get("webjit_binary", WEBJIT))
    is_webjit = arm in {"webjit", "webjit-real"}
    pair = state / task["id"] / str(repeat) / arm
    data = pair / "data"
    if phase == "cold":
        shutil.rmtree(pair, ignore_errors=True)
    elif not data.is_dir():
        raise ValueError(f"Missing cold state for {task['id']}/{repeat}/{arm}; run --phase cold first")
    # Retain learned data, never cookies/cache/profile, for the second visit.
    shutil.rmtree(data / "webjit/profile", ignore_errors=True)
    run = pair / phase
    shutil.rmtree(run, ignore_errors=True)
    for path in (data, run / "state", run / "runtime", run / "home", run / "config"):
        path.mkdir(parents=True, exist_ok=True)
    (run / "runtime").chmod(0o700)
    sockets = ROOT / ".local/ab"
    sockets.mkdir(parents=True, exist_ok=True, mode=0o700)
    env = {k: v for k, v in os.environ.items()
           if not k.startswith(("CLAUDE", "WEBJIT_", "AGENT_BROWSER_", "XDG_"))
           and k not in {"DISPLAY", "WAYLAND_DISPLAY", "BROWSER", "CHROME_BIN"}}
    env.update(HOME=str(run / "home"), XDG_CONFIG_HOME=str(run / "config"),
               XDG_DATA_HOME=str(data), XDG_STATE_HOME=str(run / "state"),
               XDG_RUNTIME_DIR=str(run / "runtime"),
               WEBJIT_CHROMIUM=manifest["chromium"],
               AGENT_BROWSER_EXECUTABLE_PATH=manifest["chromium"],
               AGENT_BROWSER_SESSION="m-" + hashlib.sha256(str(run).encode()).hexdigest()[:12],
               AGENT_BROWSER_SOCKET_DIR=str(sockets),
               AGENT_BROWSER_PROFILE=str(run / "profile"), AGENT_BROWSER_HEADED="false",
               AGENT_BROWSER_FLOWS_DIR=str(data / "agent-browser/flows"))
    config = run / "mcp.json"
    servers = {}
    if is_webjit:
        # The host Claude is the only model. Disable provider-backed run/JIT labelling.
        servers["webjit"] = dict(command=str(binary), args=["mcp"],
            env={k: "" for k in env if k.endswith(("API_KEY", "AUTH_TOKEN"))})
    config.write_text(json.dumps({"mcpServers": servers}))
    ab_config = run / "agent-browser.json"
    ab_config.write_text("{}")
    env["AGENT_BROWSER_CONFIG"] = str(ab_config)
    suite = manifest.get("suite", "smoke")
    prompt = task["goal"] if suite in ("omw-easy", "real") else PROMPT + task["goal"]
    argv = ["claude", "-p", prompt, "--output-format", "json", "--verbose",
            "--bare", "--setting-sources", "", "--disable-slash-commands", "--no-chrome",
            "--no-session-persistence", "--strict-mcp-config", "--mcp-config", str(config),
            "--permission-mode", "dontAsk", "--tools", "" if is_webjit else "Bash",
            "--allowedTools", "mcp__webjit__look,mcp__webjit__do,mcp__webjit__functions,mcp__webjit__run,mcp__webjit__screenshot" if is_webjit else "Bash(agent-browser:*)",
            "--disallowedTools", "WebFetch,WebSearch",
            "--append-system-prompt-file", str(artifacts / f"{arm}-guidance.md")]
    if manifest.get("model"):
        argv += ["--model", manifest["model"]]
    stem = f"{task['id']}-{repeat}-{arm}-{phase}"
    raw, stderr = artifacts / f"{stem}.json", artifacts / f"{stem}.stderr"
    row = dict(task=task["id"], repeat=repeat, arm=arm, phase=phase,
               task_prompt=prompt, expect=task.get("expect", []), invocation=argv,
               stdout=str(raw.relative_to(ROOT)), stderr=str(stderr.relative_to(ROOT)),
               completed=True, error=None)
    # Preserve even a failed browser launch as judgeable execution evidence.
    raw.touch()
    stderr.touch()
    started = time.perf_counter()
    proc = None
    browser_context = contextlib.nullcontext()
    try:
        if arm in REAL_ARMS:
            browser_context = headed_browser(state, arm, run, env, manifest, row)
            endpoint = browser_context.__enter__()
            if is_webjit:
                command([binary, "browser", "attach", endpoint], env=env, cwd=run, timeout=30)
            else:
                env.pop("AGENT_BROWSER_PROFILE", None)
                env["AGENT_BROWSER_HEADED"] = "true"
                command(["agent-browser", "connect", endpoint], env=env, cwd=run, timeout=30)
        with raw.open("w") as out, stderr.open("w") as err:
            proc = subprocess.Popen(argv, cwd=run, env=env, stdin=subprocess.DEVNULL,
                                    stdout=out, stderr=err, start_new_session=True)
            try:
                proc.wait(timeout=600)
            except subprocess.TimeoutExpired:
                os.killpg(proc.pid, signal.SIGTERM)
                try:
                    proc.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    os.killpg(proc.pid, signal.SIGKILL)
                    proc.wait()
                raise TimeoutError("Claude exceeded 600 seconds; inspect the raw output")
        row["wall_seconds"] = round(time.perf_counter() - started, 3)
        row.update(summarize(raw.read_text(), proc.returncode))
        available = row["tools_available"]
        if is_webjit:
            if set(available) != {"mcp__webjit__look", "mcp__webjit__do", "mcp__webjit__functions", "mcp__webjit__run", "mcp__webjit__screenshot"}:
                raise ValueError(f"Unexpected webjit tool set: {available}")
        elif available != ["Bash"]:
            raise ValueError(f"Unexpected agent-browser tool set: {available}")
        if set(row["models"]) != {row["model"]}:
            raise ValueError(f"Unexpected model routing: {row['models']}")
    except (OSError, ValueError, KeyError, StopIteration, TimeoutError, subprocess.SubprocessError) as exc:
        row["error"] = f"{type(exc).__name__}: {exc}"
    finally:
        row.setdefault("wall_seconds", round(time.perf_counter() - started, 3))
        cleanup = [str(binary), "browser", "stop"] if is_webjit else ["agent-browser", "close"]
        try:
            command(cleanup, env=env, cwd=run, timeout=20)
        except (OSError, subprocess.SubprocessError) as exc:
            row.setdefault("cleanup_warnings", []).append(f"{exc}; {getattr(exc, 'stderr', '')}")
        browser_context.__exit__(None, None, None)
    if suite == "omw-easy":
        row.update(suite=suite, **{"pass": False})  # Pending independent judgment.
        return row
    answer = row.get("final_answer", "").casefold()
    row["missing_expect"] = [s for s in task["expect"] if s.casefold() not in answer]
    row["pass"] = bool(not row["error"] and not row["missing_expect"])
    return row


def report(path):
    rows = read_rows(path)
    manifest_path = path.with_suffix("") / "manifest.json"
    plan = json.loads(manifest_path.read_text()) if manifest_path.exists() else {}
    if len({key(r) for r in rows}) != len(rows):
        raise ValueError("Duplicate run identities in results")
    omw = plan.get("suite") == "omw-easy" or any(r.get("suite") == "omw-easy" for r in rows)
    if omw:
        from judge import judged_row
        rows = [judged_row(r) for r in rows]
    print("| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency | Offered | Called | Save |")
    print("|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|")
    for arm in ARMS:
        for phase in PHASES:
            group = [r for r in rows if r["arm"] == arm and r["phase"] == phase]
            if not group:
                continue
            def median(field):
                values = [r[field] for r in group if r.get(field) is not None]
                return f"{statistics.median(values):.3f}" if values else "—"
            for row in group:
                fields = ["input_tokens", "output_tokens", "cache_read_input_tokens", "cache_creation_input_tokens"]
                row["tokens"] = sum(row[f] for f in fields) if all(row.get(f) is not None for f in fields) else None
            repeats = set(range(1, plan["repeats"] + 1)) if plan else {r["repeat"] for r in group}
            tasks = {t["id"] for t in plan["tasks"]} if plan else {r["task"] for r in group}
            consistent = sum(all(any(r["task"] == t and r["repeat"] == n and r["pass"] for r in group)
                                 for n in repeats) for t in tasks)
            consistency = f"{consistent}/{len(tasks)} ({consistent / len(tasks):.0%})" if len(repeats) >= 2 else "—"
            passed = sum(r["pass"] for r in group)
            print(f"| {arm} | {phase} | {passed}/{len(group)} ({passed / len(group):.0%}) | "
                  f"{median('wall_seconds')} | {median('num_turns')} | {median('tokens')} | "
                  f"{median('total_cost_usd')} | {consistency} | "
                  f"{sum(r.get('functions_offered', 0) for r in group)} | {sum(r.get('functions_called', 0) for r in group)} | {sum(r.get('save_used', 0) for r in group)} |")
    print(f"\nErrors: {sum(bool(r.get('error')) for r in rows)}. Medians include failures; unavailable metrics are omitted.")
    if omw:
        print("All recorded attempts count; no CAPTCHA, blocked or impossible-task exclusions. Agent metrics exclude judging.")
        print("| Arm | Phase | CAPTCHA / blocked | Impossible | Missing / errored judge |")
        print("|---|---|---:|---:|---:|")
        for arm in ARMS:
            for phase in PHASES:
                group = [r for r in rows if r["arm"] == arm and r["phase"] == phase]
                if not group:
                    continue
                verdicts = [r["judge"]["verdict"] for r in group if r["judge"]]
                print(f"| {arm} | {phase} | {sum(v['reached_captcha'] for v in verdicts)}/{len(group)} | "
                      f"{sum(v['impossible_task'] for v in verdicts)}/{len(group)} | {len(group) - len(verdicts)}/{len(group)} |")


def arm_guidance(arm, binary=WEBJIT):
    is_webjit = arm in {"webjit", "webjit-real"}
    guidance = command([binary, "skills", "get"] if is_webjit else ["agent-browser", "skills", "get", "core"])
    guidance += ("\nBenchmark: use only the supplied MCP browser tools; complete the whole task using those tools.\n" if is_webjit else
                 "\nBenchmark: AGENT_BROWSER_SESSION and the isolated profile are inherited by every Bash call. Keep them; do not derive or override the session. Use only agent-browser commands, no external AI/chat, install, or browser attachment.\n")
    if arm in REAL_ARMS:
        guidance = guidance.replace("or browser attachment", "or changing browser attachment")
        guidance += "\nThe harness already attached this session to its headed stock Chrome. Keep that connection; do not launch, reconnect, detach, or close the browser.\n"
    return guidance


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    run = sub.add_parser("run")
    run.add_argument("--suite", choices=["smoke", "omw-easy", "real"], default="smoke")
    run.add_argument("--arms", default="webjit,agent-browser")
    run.add_argument("--tasks", default="all", help="comma-separated task IDs, or all")
    run.add_argument("--repeats", type=int, default=1)
    run.add_argument("--phase", choices=["both", *PHASES], default="both")
    run.add_argument("--label", default=None)
    run.add_argument("--dry-run", action="store_true")
    run.add_argument("--parallel", type=int, default=1)
    run.add_argument("--model", default=None, help="Claude Code --model for both arms (e.g. sonnet); default is the CLI's default")
    sub.add_parser("report").add_argument("results", type=Path)
    judge = sub.add_parser("judge", help="judge saved omw-easy runs without executing agents")
    judge.add_argument("results", type=Path)
    judge.add_argument("--force", action="store_true", help="replace even valid saved judgments")
    args = parser.parse_args()
    if args.command == "judge":
        from judge import judge_runs
        judge_runs(args.results, force=args.force)
        report(args.results)
        return
    if args.command == "report":
        report(args.results)
        return
    args.label = args.suite if args.label is None else args.label
    if args.repeats < 1 or args.parallel < 1 or not re.fullmatch(r"[A-Za-z0-9_-]+", args.label):
        parser.error("repeats/parallel must be positive; label must use letters, numbers, _ or -")
    tasks = json.loads((ROOT / "bench" / {"smoke": "tasks.json", "omw-easy": "omw-easy.json", "real": "real-tasks.json"}[args.suite]).read_text())
    ids = args.tasks.split(",") if args.tasks != "all" else [t["id"] for t in tasks]
    arms = args.arms.split(",")
    if len(set(ids)) != len(ids) or set(ids) - {t["id"] for t in tasks} or len(set(arms)) != len(arms) or set(arms) - set(ARMS):
        parser.error("Unknown or duplicate task/arm")
    tasks = [next(t for t in tasks if t["id"] == i) for i in ids]
    phases = PHASES if args.phase == "both" else [args.phase]
    name = f"{dt.datetime.now(dt.UTC):%Y-%m-%d}-{args.label}"
    output = ROOT / "bench/results" / f"{name}.jsonl"
    state, artifacts = ROOT / ".local/bench" / name, output.with_suffix("")
    seen = {key(r) for r in read_rows(output)}
    for task in tasks:
        for repeat in range(1, args.repeats + 1):
            for phase in phases:
                for arm in arms:
                    identity = task["id"], repeat, arm, phase
                    print(f"{'SKIP' if identity in seen else 'RUN '} {task['id']} repeat={repeat} {arm} {phase}", flush=True)
    print(f"Results: {output.relative_to(ROOT)}; parallel tasks: {args.parallel}", flush=True)
    if args.dry_run:
        return
    output.parent.mkdir(parents=True, exist_ok=True)
    # Do not permit two harness processes to race over the same state/results.
    with output.with_suffix(".lock").open("w") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        artifacts.mkdir(exist_ok=True)
        manifest_path = artifacts / "manifest.json"
        manifest = dict(tasks=tasks, arms=arms, repeats=args.repeats, prompt=PROMPT, model=args.model,
                        git_commit=command(["git", "rev-parse", "HEAD"], cwd=ROOT),
                        webjit_sha256=hashlib.sha256(WEBJIT.read_bytes()).hexdigest(),
                        harness_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
                        claude=command(["claude", "--version"]),
                        agent_browser=command(["agent-browser", "--version"]) if any(a.startswith("agent-browser") for a in arms) else None,
                        chromium=str(Path(shutil.which("chromium")).absolute()),
                        chromium_version=command([shutil.which("chromium"), "--version"]),
                        parallel=args.parallel, guidance_sha256={})
        if set(arms) & REAL_ARMS:
            method = "wayland" if os.environ.get("WAYLAND_DISPLAY") else ("x11" if os.environ.get("DISPLAY") else "xvfb")
            manifest["display_method"] = method
            if method == "xvfb":
                manifest["xvfb"] = shutil.which("Xvfb")
                if not manifest["xvfb"]:
                    raise ValueError("No DISPLAY/WAYLAND_DISPLAY or Xvfb; install Xvfb and add it to PATH")
        if args.suite != "smoke" or set(arms) & REAL_ARMS:
            # Cargo release tests can replace target/release/webjit during a run.
            # Freeze the exact release bytes once per label, outside resettable pairs.
            state.mkdir(parents=True, exist_ok=True)
            binary = state / "webjit"
            if not binary.exists():
                shutil.copy2(WEBJIT, binary)
            if hashlib.sha256(binary.read_bytes()).hexdigest() != manifest["webjit_sha256"]:
                raise ValueError("Frozen release differs from the current build; use a new --label")
            manifest["webjit_binary"] = str(binary)
            if args.suite != "smoke":
                manifest.update(suite=args.suite, prompt="task goal verbatim")
        for arm in arms:
            guidance = arm_guidance(arm, manifest.get("webjit_binary", WEBJIT))
            manifest["guidance_sha256"][arm] = hashlib.sha256(guidance.encode()).hexdigest()
            if not manifest_path.exists():
                (artifacts / f"{arm}-guidance.md").write_text(guidance)
        if manifest_path.exists():
            previous = json.loads(manifest_path.read_text())
            if {k: v for k, v in previous.items() if k != "git_commit"} != {k: v for k, v in manifest.items() if k != "git_commit"}:
                raise ValueError("Plan, versions, guidance or binary changed; use a new --label")
        else:
            manifest_path.write_text(json.dumps(manifest, indent=2) + "\n")
        write_lock = threading.Lock()

        arm_locks = {arm: threading.Lock() for arm in REAL_ARMS}

        def worker(task):
            for repeat in range(1, args.repeats + 1):
                for phase in phases:
                    for arm in arms:
                        if (task["id"], repeat, arm, phase) in seen:
                            continue
                        # Cookies/consent persist for the arm across tasks. Never
                        # open its persistent profile in two Chromium processes.
                        with arm_locks[arm] if arm in REAL_ARMS else contextlib.nullcontext():
                            row = run_one(task, repeat, arm, phase, state, artifacts, manifest)
                        with write_lock, output.open("a") as file:
                            file.write(json.dumps(row, ensure_ascii=False) + "\n")
                            file.flush()
                            os.fsync(file.fileno())
                            status = "PENDING" if args.suite == "omw-easy" else ("PASS" if row["pass"] else "FAIL")
                            print(f"{status} {task['id']} {arm} {phase}: {row['wall_seconds']}s {row['error'] or ''}", flush=True)

        with concurrent.futures.ThreadPoolExecutor(max_workers=args.parallel) as pool:
            list(pool.map(worker, tasks))
    if args.suite == "omw-easy":
        from judge import judge_runs
        judge_runs(output)
    report(output)


if __name__ == "__main__":
    main()
