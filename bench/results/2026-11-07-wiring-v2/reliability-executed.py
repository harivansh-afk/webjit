#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Small repeated reliability gate using measure.py's real Claude Code runner."""

import argparse
import concurrent.futures
import datetime as dt
import fcntl
import hashlib
import json
import math
import os
from pathlib import Path
import re
import shutil
import statistics
import subprocess
import threading
import time

import measure

ROOT = measure.ROOT
TOKEN_FIELDS = ("input_tokens", "output_tokens", "cache_read_input_tokens",
                "cache_creation_input_tokens")
ARMS = tuple(a for a in measure.ARMS if a in {"webjit", "agent-browser"})


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def tokens(row):
    return sum(row[f] for f in TOKEN_FIELDS) if all(row.get(f) is not None for f in TOKEN_FIELDS) else None


def deopts(path):
    """Count MCP DEOPT observations or JSON counters, never model prose/code."""
    def count(value):
        if isinstance(value, str):
            if re.match(r"^DEOPT(?: at |:|$)", value.lstrip()):
                return 1
            try:
                return count(json.loads(value))
            except (ValueError, TypeError):
                return 0
        if isinstance(value, list):
            return sum(count(x) for x in value)
        if isinstance(value, dict):
            n = value.get("deopts")
            if type(n) is int and n >= 0:
                return n
            return sum(count(v) for v in value.values())
        return 0
    try:
        messages = json.loads(path.read_text())
    except (OSError, ValueError):
        return None
    if not isinstance(messages, list):
        return None
    return sum(count(c.get("content")) for m in messages if isinstance(m, dict) and m.get("type") == "user"
               for c in m.get("message", {}).get("content", [])
               if isinstance(c, dict) and c.get("type") == "tool_result")


def percentile90(values):
    """Nearest-rank p90; with five repeats this is the slowest observation."""
    return sorted(values)[math.ceil(0.9 * len(values)) - 1] if values else None


def metric(rows, field, fn=statistics.median):
    values = [r[field] for r in rows if r.get(field) is not None]
    return fn(values) if values else None


def ratio(a, b):
    return a / b if a is not None and b is not None and b > 0 else None


def fmt(value, decimals=1):
    return f"{value:,.{decimals}f}" if value is not None else "—"


def passed(row):
    return row.get("pass") is True and not row.get("error") and not row.get("backfill_error")


def analyze(rows, plan):
    expected = {(t["id"], n, a, "cold-after-backfill" if plan["mode"] == "backfill" and a == "webjit" else plan.get("phase", "cold"))
                for t in plan["tasks"] for n in range(1, plan["repeats"] + 1) for a in plan["arms"]}
    identities = [measure.key(r) for r in rows]
    if len(set(identities)) != len(rows):
        raise ValueError("Duplicate run identities; restore the original results")
    if set(identities) - expected:
        raise ValueError("Results outside the saved plan; use the matching manifest")
    groups = {}
    for t in plan["tasks"]:
        for arm in plan["arms"]:
            group = [dict(r, tokens=tokens(r)) for r in rows if r["task"] == t["id"] and r["arm"] == arm]
            groups[t["id"], arm] = dict(passes=sum(passed(r) for r in group), attempts=len(group),
                offered=sum(r.get("functions_offered",0) for r in group), called=sum(r.get("functions_called",0) for r in group), saved=sum(r.get("save_used",0) for r in group),
                wall=metric(group, "wall_seconds"), p90=metric(group, "wall_seconds", percentile90),
                tokens=metric(group, "tokens"))
    totals = {}
    for arm in plan["arms"]:
        group = [dict(r, tokens=tokens(r)) for r in rows if r["arm"] == arm]
        totals[arm] = dict(passes=sum(passed(r) for r in group), attempts=len(group),
            wall=metric(group, "wall_seconds"), tokens=metric(group, "tokens"),
            offered=sum(r.get("functions_offered",0) for r in group), called=sum(r.get("functions_called",0) for r in group), saved=sum(r.get("save_used",0) for r in group),
            all_pass=sum(groups[t["id"], arm]["passes"] == plan["repeats"] for t in plan["tasks"]))
    planned = len(plan["tasks"]) * plan["repeats"]
    gate = (planned > 0 and totals.get("webjit", {}).get("passes", 0) == planned
            and (plan["mode"] == "backfill" or plan["repeats"] >= 2)
            and set(identities) == expected)
    return dict(groups=groups, totals=totals, planned=planned, missing=len(expected - set(identities)), gate=gate)


def report(path):
    plan = json.loads((path.with_suffix("") / "manifest.json").read_text())
    rows = measure.read_rows(path)
    # Transcripts are authoritative, including older MCP text-only deopts.
    for row in rows:
        if row["arm"] == "webjit":
            row["deopts"] = deopts(ROOT / row["stdout"]) if row.get("stdout") else None
            if row.get("stdout"):
                row.update(measure.function_metrics(json.loads((ROOT / row["stdout"]).read_text())))
    result = analyze(rows, plan)
    backfill = plan["mode"] == "backfill"
    webjit_only = plan["arms"] == ["webjit"]
    print(f"Source: {path.relative_to(ROOT) if path.is_relative_to(ROOT) else path}")
    print(f"Model: {plan['model']}; repeats: {plan['repeats']}; parallel: {plan['parallel']}; mode: {plan['mode']}; phase: {plan.get('phase', 'cold')}.")
    if webjit_only:
        print("| Task | Pass | Wall median / p90 s | Tokens median | Offered | Called | Save |")
        print("|---|---:|---:|---:|---:|---:|---:|")
    elif backfill:
        print(f"Preparation: {plan['backfill_method']}. Preparation time is excluded; no task was run before measurement.")
        print("| Task | webjit pass | Tokens | Wall s | agent-browser pass | Tokens | Wall s | Token ratio | Wall ratio | Offered | Called | Save |")
    else:
        print("| Task | webjit pass | Wall median / p90 s | Tokens median | agent-browser pass | Wall median / p90 s | Tokens median | Offered | Called | Save |")
    if not webjit_only:
        print("|---|---:|---:|---:|---:|---:|---:|" + ("---:|---:|" if backfill else "") + "---:|---:|---:|")
    for task in plan["tasks"]:
        def group(arm):
            return result["groups"].get((task["id"], arm), dict(passes=0, wall=None, p90=None, tokens=None, offered=0, called=0, saved=0))
        w, a = group("webjit"), group("agent-browser")
        if webjit_only:
            print(f"| {task['id']} | {w['passes']}/{plan['repeats']} | {fmt(w['wall'])} / {fmt(w['p90'])} | {fmt(w['tokens'], 0)} | {w['offered']} | {w['called']} | {w['saved']} |")
        elif backfill:
            print(f"| {task['id']} | {w['passes']}/1 | {fmt(w['tokens'], 0)} | {fmt(w['wall'])} | {a['passes']}/1 | {fmt(a['tokens'], 0)} | {fmt(a['wall'])} | {fmt(ratio(w['tokens'], a['tokens']), 2)} | {fmt(ratio(w['wall'], a['wall']), 2)} | {w['offered']} | {w['called']} | {w['saved']} |")
        else:
            print(f"| {task['id']} | {w['passes']}/{plan['repeats']} | {fmt(w['wall'])} / {fmt(w['p90'])} | {fmt(w['tokens'], 0)} | {a['passes']}/{plan['repeats']} | {fmt(a['wall'])} / {fmt(a['p90'])} | {fmt(a['tokens'], 0)} | {w['offered']} | {w['called']} | {w['saved']} |")
    w, a = result["totals"].get("webjit", {}), result["totals"].get("agent-browser", {})
    print(f"\nwebjit all-pass tasks {w.get('all_pass', 0)}/{len(plan['tasks'])}; overall pass {w.get('passes', 0)}/{result['planned']}.")
    if "agent-browser" in plan["arms"]:
        print(f"agent-browser {a.get('passes', 0)}/{result['planned']}; wall ratio {fmt(ratio(w.get('wall'), a.get('wall')), 2)}; token ratio {fmt(ratio(w.get('tokens'), a.get('tokens')), 2)} (webjit / agent-browser).")
    print(f"Gate: {'PASS' if result['gate'] else 'FAIL'}; missing runs: {result['missing']}; execution errors: {sum(bool(r.get('error')) for r in rows)}; "
          f"backfill errors: {sum(bool(r.get('backfill_error')) for r in rows)}; "
          f"deopts: {sum(r.get('deopts') or 0 for r in rows)} (unavailable: {sum(r['arm'] == 'webjit' and r.get('deopts') is None for r in rows)}).")
    print("Medians include failures; unavailable metrics omitted. p90 is nearest rank. Summary ratios divide pooled medians; missing repeats fail the gate.")
    return result["gate"] and result["missing"] == 0


def prepare(task, state, artifacts, manifest):
    """Independent root-only preparation; run_one(warm) strips its browser profile."""
    pair = state / task["id"] / "1/webjit"
    shutil.rmtree(pair, ignore_errors=True)
    pre = pair / "preparation"
    data = pair / "data"
    env = {k: v for k, v in os.environ.items()
           if not k.startswith(("CLAUDE", "WEBJIT_", "AGENT_BROWSER_", "XDG_"))
           and not k.endswith(("API_KEY", "AUTH_TOKEN"))
           and k not in {"DISPLAY", "WAYLAND_DISPLAY", "BROWSER", "CHROME_BIN"}}
    for name, directory in {"HOME": pre / "home", "XDG_DATA_HOME": data,
            "XDG_CONFIG_HOME": pre / "config", "XDG_STATE_HOME": pre / "state",
            "XDG_RUNTIME_DIR": pre / "runtime"}.items():
        directory.mkdir(parents=True, exist_ok=True)
        env[name] = str(directory)
    (pre / "runtime").chmod(0o700)
    env["WEBJIT_CHROMIUM"] = manifest["chromium"]
    binary = manifest["webjit_binary"]
    argv = [binary, "backfill" if manifest["backfill_method"] == "webjit backfill" else "look", task["root"]]
    metadata = dict(invocation=argv, root=task["root"], method=manifest["backfill_method"], error=None)
    started = time.perf_counter()
    try:
        p = subprocess.run(argv, env=env, cwd=pre, capture_output=True, text=True, timeout=180)
        metadata.update(returncode=p.returncode, stdout=p.stdout, stderr=p.stderr)
        if p.returncode:
            metadata["error"] = f"Root preparation exited {p.returncode}; inspect preparation artifact"
    except (OSError, subprocess.SubprocessError) as exc:
        metadata["error"] = f"{exc}; inspect the preparation artifact"
        for stream in ("stdout", "stderr"):
            value = getattr(exc, stream, None) or ""
            metadata[stream] = value.decode(errors="replace") if isinstance(value, bytes) else value
    finally:
        metadata["wall_seconds"] = time.perf_counter() - started
        try:
            measure.command([binary, "browser", "stop"], env=env, cwd=pre, timeout=20)
        except (OSError, subprocess.SubprocessError) as exc:
            metadata["error"] = f"Preparation cleanup failed: {exc}"
    # Retain a file inventory to show what preparation actually produced.
    metadata["data_files"] = {str(p.relative_to(data)): p.stat().st_size
                              for p in data.rglob("*") if p.is_file() and "profile" not in p.parts}
    artifact = artifacts / f"{task['id']}-backfill.json"
    artifact.write_text(json.dumps(metadata, indent=2) + "\n")
    return metadata["error"], str(artifact.relative_to(ROOT))


def run(args):
    tasks = json.loads((ROOT / "bench/reliability-tasks.json").read_text())
    if args.command == "backfill":
        tasks = [t for t in tasks if t["backfill"]]
    if getattr(args, "tasks", "all") != "all":
        wanted = args.tasks.split(",")
        if len(set(wanted)) != len(wanted) or set(wanted) - {t["id"] for t in tasks}:
            raise ValueError("Unknown or duplicate task ids; choose ids from reliability-tasks.json")
        tasks = [t for t in tasks if t["id"] in wanted]
    arms = args.arms.split(",")
    name = f"{dt.datetime.now(dt.UTC):%Y-%m-%d}-{args.label or 'reliability-' + args.command}"
    output = ROOT / "bench/results" / f"{name}.jsonl"
    artifacts, state = output.with_suffix(""), ROOT / ".local/bench" / name
    data_state = state
    source_binary = measure.WEBJIT
    if args.phase == "warm":
        if not args.warm_from:
            raise ValueError("warm requires --warm-from LABEL for the preserved cold data")
        cold_name = f"{dt.datetime.now(dt.UTC):%Y-%m-%d}-{args.warm_from}"
        data_state = ROOT / ".local/bench" / cold_name
        cold_plan = json.loads((ROOT / "bench/results" / cold_name / "manifest.json").read_text())
        source_binary = Path(cold_plan["webjit_binary"])
        if cold_plan.get("webjit_sha256") != digest(source_binary) or cold_plan["tasks"] != tasks or cold_plan["arms"] != arms or cold_plan["repeats"] != args.repeats or cold_plan["model"] != args.model:
            raise ValueError("warm plan/binary differs from cold; use the same tasks, arms, repeats and model")
    if args.dry_run:
        seen = {measure.key(r) for r in measure.read_rows(output)}
        for t in tasks:
            for n in range(1, args.repeats + 1):
                for arm in arms:
                    phase = "cold-after-backfill" if args.command == "backfill" and arm == "webjit" else args.phase
                    print("SKIP" if (t['id'], n, arm, phase) in seen else "RUN", t['id'], n, arm, phase)
        print(output)
        return True
    output.parent.mkdir(parents=True, exist_ok=True)
    with output.with_suffix(".lock").open("w") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        artifacts.mkdir(exist_ok=True)
        state.mkdir(parents=True, exist_ok=True)
        manifest_path = artifacts / "manifest.json"
        previous = json.loads(manifest_path.read_text()) if manifest_path.exists() else None
        binary = state / "webjit"
        if not previous and measure.read_rows(output):
            raise ValueError("Results exist without their manifest; restore the original plan")
        if not binary.exists() or not previous:
            shutil.copy2(source_binary, binary)
        if digest(binary) != digest(source_binary):
            raise ValueError("Release binary changed; use a new --label")
        manifest = dict(mode=args.command, phase=args.phase, keep_data=args.keep_data, warm_from=args.warm_from, tasks=tasks, arms=arms, repeats=args.repeats,
            model=args.model, parallel=args.parallel, prompt=measure.PROMPT,
            git_commit=measure.command(["git", "rev-parse", "HEAD"], cwd=ROOT),
            webjit_binary=str(binary), webjit_sha256=digest(binary),
            harness_sha256=digest(Path(__file__)), runner_sha256=digest(Path(measure.__file__)),
            claude=measure.command(["claude", "--version"]),
            agent_browser=measure.command(["agent-browser", "--version"]) if "agent-browser" in arms else None,
            chromium=str(Path(shutil.which("chromium")).absolute()), guidance_sha256={})
        manifest["chromium_version"] = measure.command([manifest["chromium"], "--version"])
        if args.command == "backfill":
            help_text = measure.command([binary, "--help"])
            manifest["backfill_method"] = "webjit backfill" if re.search(r"(?m)^\s+backfill\s", help_text) else "emulated: webjit look <root> (backfill command unavailable)"
        for arm in arms:
            guidance = measure.arm_guidance(arm, binary)
            manifest["guidance_sha256"][arm] = hashlib.sha256(guidance.encode()).hexdigest()
            if not previous:
                (artifacts / f"{arm}-guidance.md").write_text(guidance)
            elif digest(artifacts / f"{arm}-guidance.md") != manifest["guidance_sha256"][arm]:
                raise ValueError("Saved guidance changed; restore it or use a new --label")
        if previous:
            if {k: v for k, v in previous.items() if k != "git_commit"} != {k: v for k, v in manifest.items() if k != "git_commit"}:
                raise ValueError("Plan, versions, runner or binary changed; use a new --label")
            manifest = previous
        else:
            manifest_path.write_text(json.dumps(manifest, indent=2) + "\n")
            (artifacts / "reliability-executed.py").write_bytes(Path(__file__).read_bytes())
        rows = measure.read_rows(output)
        analyze(rows, manifest)
        seen = {measure.key(r) for r in rows}
        write_lock = threading.Lock()

        def worker(task):
            for n in range(1, args.repeats + 1):
                for arm in arms:
                    prewarm = args.command == "backfill" and arm == "webjit"
                    phase = "cold-after-backfill" if prewarm else args.phase
                    if (task["id"], n, arm, phase) in seen:
                        print(f"SKIP {task['id']} {n} {arm}", flush=True)
                        continue
                    error, preparation = prepare(task, state, artifacts, manifest) if prewarm else (None, None)
                    row = measure.run_one(task, n, arm, "warm" if prewarm else args.phase, data_state, artifacts, manifest)
                    row.update(phase=phase, runner_phase="warm" if prewarm else args.phase, tokens=tokens(row),
                               deopts=deopts(ROOT / row["stdout"]) if arm == "webjit" else None)
                    if prewarm:
                        row.update(backfill_error=error, preparation=preparation)
                    with write_lock, output.open("a") as out:
                        out.write(json.dumps(row, ensure_ascii=False) + "\n")
                        out.flush()
                        os.fsync(out.fileno())
                        print(f"{'PASS' if passed(row) else 'FAIL'} {task['id']} {n} {arm}: {row['wall_seconds']:.1f}s {row.get('error') or error or ''}", flush=True)
                    # run_one has stopped the owned browser. Bound disk use; every next
                    # repeat resets state, and there is no later warm task to preserve.
                    if not args.keep_data:
                        shutil.rmtree(data_state / task["id"] / str(n) / arm, ignore_errors=True)
        with concurrent.futures.ThreadPoolExecutor(max_workers=args.parallel) as pool:
            list(pool.map(worker, tasks))
    return report(output)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    for name in ("run", "backfill"):
        p = sub.add_parser(name)
        p.add_argument("--repeats", type=int, default=5 if name == "run" else 1)
        p.add_argument("--arms", default=",".join(ARMS))
        p.add_argument("--model", default="sonnet")
        p.add_argument("--phase", choices=["cold", "warm"], default="cold")
        p.add_argument("--keep-data", action="store_true", help="retain learned data for a subsequent warm pass")
        p.add_argument("--warm-from", help="cold label whose retained data to use; fresh browser state, same guidance")
        p.add_argument("--parallel", type=int, choices=[1, 2], default=2)
        p.add_argument("--label")
        p.add_argument("--tasks", default="all", help="comma-separated task ids, or all")
        p.add_argument("--dry-run", action="store_true")
    sub.add_parser("report").add_argument("results", type=Path)
    args = parser.parse_args()
    if args.command == "report":
        return 0 if report(args.results.resolve()) else 1
    arms = args.arms.split(",")
    if len(set(arms)) != len(arms) or set(arms) - set(ARMS) or not arms:
        parser.error("arms must be distinct headless measure.py arms: " + ",".join(ARMS))
    if args.repeats < 1 or (args.command == "backfill" and args.repeats != 1):
        parser.error("run repeats must be positive; backfill measures exactly one first task")
    if args.warm_from and not re.fullmatch(r"[A-Za-z0-9_-]+", args.warm_from):
        parser.error("warm-from must be a label using letters, numbers, _ or -")
    if args.label and not re.fullmatch(r"[A-Za-z0-9_-]+", args.label):
        parser.error("label must contain only letters, numbers, _ or -")
    return 0 if run(args) else 1


if __name__ == "__main__":
    raise SystemExit(main())
