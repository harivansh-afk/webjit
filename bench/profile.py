#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Timeline profile of real Claude Code browser runs: model time vs tool time per turn.

Runs measure.py's exact arm setup, but streams Claude events and binary spans.
Usage: bench/profile.py ID[,ID...] --suite omw-easy --arm webjit-real --label profile-before
"""
import argparse, hashlib, importlib.util, json, os, re, subprocess, threading, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("measure", HERE / "measure.py")
measure = importlib.util.module_from_spec(spec); spec.loader.exec_module(measure)
_Popen = subprocess.Popen
TIMELINES = {}
INVOCATIONS = {}
PROFILE_FILE = None


def Streamed(argv, *a, **kw):
    if "--output-format" not in argv:
        return _Popen(argv, *a, **kw)
    if PROFILE_FILE is not None:
        kw["env"] = dict(kw["env"], WEBJIT_PROFILE_JSON=str(PROFILE_FILE))
    return _Streamed(argv, **kw)


class _Streamed:
    """Popen stand-in: stream-json in, verbose-json array out, arrival times kept."""
    def __init__(self, argv, stdout, **kw):
        i = argv.index("--output-format"); argv = [*argv]; argv[i + 1] = "stream-json"
        INVOCATIONS[str(stdout.name)] = argv
        self.out, self.events, self.t0 = stdout, [], time.perf_counter()
        self.p = _Popen(argv, stdout=subprocess.PIPE, text=True, **kw)
        self.pid = self.p.pid
        self.reader = threading.Thread(target=self._read); self.reader.start()

    def __getattr__(self, name):
        return getattr(self.p, name)

    def _read(self):
        for line in self.p.stdout:
            try:
                self.events.append((time.perf_counter() - self.t0, json.loads(line)))
            except json.JSONDecodeError:
                pass

    def wait(self, timeout=None):
        rc = self.p.wait(timeout); self.reader.join()
        self.returncode = rc
        self.out.write(json.dumps([e for _, e in self.events])); self.out.flush()
        TIMELINES[self.out.name] = self.events
        return rc


def timeline(events):
    """Return rows (start, end, kind, label) splitting model generation from tool execution."""
    rows, pending, last = [], {}, 0.0
    for t, e in events:
        if e.get("type") == "assistant":
            content = e["message"]["content"]
            uses = [c for c in content if c["type"] == "tool_use"]
            texts = [c for c in content if c["type"] == "text"]
            for c in uses:
                pending[c["id"]] = (t, c["name"].replace("mcp__webjit__", ""), json.dumps(c["input"])[:90])
            if uses or texts:
                label = ", ".join(c["name"].replace("mcp__webjit__", "") for c in uses) or "final answer"
                rows.append((last, t, "model", label)); last = t
        elif e.get("type") == "user":
            for c in e["message"]["content"] if isinstance(e["message"]["content"], list) else []:
                if c.get("type") == "tool_result" and c["tool_use_id"] in pending:
                    start, name, arg = pending.pop(c["tool_use_id"])
                    body = c["content"] if isinstance(c["content"], str) else " ".join(x.get("text", "") for x in c["content"])
                    rows.append((start, t, "tool", f"{name} {arg} -> {len(body)} chars")); last = max(last, t)
    return rows


def span_summary(records):
    """Exclusive durations: never count nested waits/lifts twice as program time."""
    calls = [r for r in records if r["name"].startswith("tool.")]
    records = [r for r in records if any(r["pid"] == call["pid"]
               and r["depth"] >= call["depth"] and r["start_ms"] >= call["start_ms"]
               and r["start_ms"] < call["start_ms"] + call["duration_ms"] for call in calls)]
    categories = {}
    for r in records:
        start, end = r["start_ms"], r["start_ms"] + r["duration_ms"]
        children = sorted((c["start_ms"], min(end, c["start_ms"] + c["duration_ms"]))
                          for c in records if c["pid"] == r["pid"] and c["depth"] == r["depth"] + 1
                          and start <= c["start_ms"] < end)
        covered, last = 0.0, start
        for a, b in children:
            covered += max(0, b - max(a, last)); last = max(last, b)
        name = r["name"]
        category = ("screenshot" if name == "tool.screenshot" else
                    "navigate" if name == "navigate" else
                    "settle+readiness" if name == "settle" or name.startswith("readiness") else
                    "lift" if name.startswith("lift") else
                    "evidence+grounding" if name == "grounding" else
                    "trailer composition" if name in {"trailer", "brief", "compact", "brief.data", "brief.sources"} else
                    "program execution" if name in {"program", "read", "click", "fill", "select", "key", "scroll"} else "other")
        categories[category] = categories.get(category, 0) + max(0, r["duration_ms"] - covered) / 1000
    return categories


def call_spans(records):
    return [dict(tool=call["name"].removeprefix("tool."), pid=call["pid"],
                 start_ms=call["start_ms"], duration_ms=call["duration_ms"],
                 spans=span_summary([r for r in records if r["pid"] == call["pid"]
                    and r["depth"] >= call["depth"] and call["start_ms"] <= r["start_ms"]
                    < call["start_ms"] + call["duration_ms"]]))
            for call in records if call["name"].startswith("tool.")]


def main():
    global PROFILE_FILE
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("task", help="task ID or comma-separated IDs")
    ap.add_argument("--arms", "--arm", default="webjit,agent-browser")
    ap.add_argument("--suite", choices=["smoke", "omw-easy"], default="smoke")
    ap.add_argument("--label", help="unique artifact label (defaults to profile-TASK)")
    ap.add_argument("--phase", default="cold", choices=["cold", "warm"])
    args = ap.parse_args()
    args.label = args.label or "profile-" + (args.task if "," not in args.task else hashlib.sha256(args.task.encode()).hexdigest()[:12])
    if not re.fullmatch(r"[A-Za-z0-9_-]+", args.label):
        ap.error("label must use letters, numbers, _ or -")
    if not set(args.arms.split(",")) <= set(measure.ARMS):
        ap.error("unsupported arm; choose from " + ", ".join(measure.ARMS))
    tasks = {t["id"]: t for t in json.loads((measure.ROOT / "bench" / ("omw-easy.json" if args.suite == "omw-easy" else "tasks.json")).read_text())}
    state, artifacts = measure.ROOT / ".local/bench" / args.label, measure.ROOT / "bench/results" / args.label
    if artifacts.with_suffix(".jsonl").exists():
        ap.error("results already exist; use a new --label to retain every attempt")
    if not set(args.task.split(",")) <= set(tasks):
        ap.error("unknown task ID for " + args.suite)
    artifacts.mkdir(parents=True, exist_ok=True)
    state.mkdir(parents=True, exist_ok=True)
    binary = state / "webjit"
    if binary.exists() and binary.read_bytes() != measure.WEBJIT.read_bytes():
        ap.error("frozen binary differs from current release; use a new --label")
    if not binary.exists():
        measure.shutil.copy2(measure.WEBJIT, binary)
    manifest = dict(chromium=str(Path(measure.shutil.which("chromium")).absolute()),
                    webjit_binary=str(binary), suite=args.suite,
                    webjit_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),
                    git_commit=measure.command(["git", "rev-parse", "HEAD"], cwd=measure.ROOT),
                    parallel=1, repeats=1, arms=args.arms.split(","),
                    tasks=[tasks[t] for t in args.task.split(",")])
    if set(args.arms.split(",")) & measure.REAL_ARMS:
        manifest["display_method"] = "wayland" if os.environ.get("WAYLAND_DISPLAY") else ("x11" if os.environ.get("DISPLAY") else "xvfb")
        manifest["xvfb"] = measure.shutil.which("Xvfb")
        if manifest["display_method"] == "xvfb" and not manifest["xvfb"]:
            ap.error("No display or Xvfb; add Xvfb to PATH")
    (artifacts / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    for arm in args.arms.split(","):
        is_webjit = arm.startswith("webjit")
        g = measure.command([binary, "skills", "get"] if is_webjit else ["agent-browser", "skills", "get", "core"])
        g += ("\nBenchmark: use only the supplied MCP browser tools; complete the whole task with look/do.\n" if is_webjit else
              "\nBenchmark: AGENT_BROWSER_SESSION and the isolated profile are inherited by every Bash call. Keep them; do not derive or override the session. Use only agent-browser commands, no external AI/chat, install, or browser attachment.\n")
        if arm in measure.REAL_ARMS:
            g = g.replace("or browser attachment", "or changing browser attachment")
            g += "\nThe harness already attached this session to its headed stock Chrome. Keep that connection; do not launch, reconnect, detach, or close the browser.\n"
        (artifacts / f"{arm}-guidance.md").write_text(g)
    measure.subprocess.Popen = Streamed
    for task_id in args.task.split(","):
        task = tasks[task_id]
        for arm in args.arms.split(","):
            for phase in (["cold", "warm"] if args.phase == "warm" else ["cold"]):
                stem = f"{task_id}-1-{arm}-{phase}"
                PROFILE_FILE = artifacts / f"{stem}.spans.jsonl"
                PROFILE_FILE.write_text("")
                row = measure.run_one(task, 1, arm, phase, state, artifacts, manifest)
                events = TIMELINES.get(str(artifacts / f"{stem}.json"), [])
                rows = timeline(events)
                row["invocation"] = INVOCATIONS.get(str(artifacts / f"{stem}.json"), row["invocation"])
                if arm == "webjit-hook" and rows and rows[0][2] == "model":
                    a, b, _, label = rows[0]; rows[0] = (a, b, "setup+model", label)
                records = measure.read_rows(PROFILE_FILE)
                row.update(model_seconds=sum(b-a for a,b,k,_ in rows if k in {"model", "setup+model"}),
                           tool_seconds=sum(b-a for a,b,k,_ in rows if k == "tool"),
                           model_api_seconds=next((e["duration_api_ms"] / 1000 for _, e in reversed(events)
                                                   if e.get("type") == "result" and "duration_api_ms" in e), None),
                           spans=span_summary(records), calls=call_spans(records), timeline=rows)
                # Event indexes refer to the verbose transcript; do not duplicate its bodies.
                (artifacts / f"{stem}.events.json").write_text(json.dumps([
                    dict(at_s=t, index=i, type=e.get("type"), uuid=e.get("uuid"))
                    for i, (t, e) in enumerate(events)]) + "\n")
                with artifacts.with_suffix(".jsonl").open("a") as out:
                    out.write(json.dumps(row) + "\n")
                print(f"{task_id} {arm} {phase}: wall={row['wall_seconds']} model={row['model_seconds']:.2f} tool={row['tool_seconds']:.2f} turns={row.get('num_turns')} error={row.get('error')} spans={row['spans']}", flush=True)
                for a,b,k,label in rows:
                    print(f"  {a:6.2f} {b:6.2f} {b-a:5.2f}s {k:5} {label}", flush=True)


if __name__ == "__main__":
    main()
