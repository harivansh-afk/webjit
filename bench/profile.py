#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Timeline profile of real Claude Code browser runs: model time vs tool time per turn.

Runs measure.py's exact arm setup, but streams Claude's events and timestamps each
on arrival. Usage: bench/profile.py TASK [--arm webjit-hook] [--phase cold|warm]
"""
import argparse, importlib.util, json, subprocess, sys, threading, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("measure", HERE / "measure.py")
measure = importlib.util.module_from_spec(spec); spec.loader.exec_module(measure)
_Popen = subprocess.Popen
TIMELINES = {}


def Streamed(argv, *a, **kw):
    if "--output-format" not in argv:
        return _Popen(argv, *a, **kw)
    return _Streamed(argv, **kw)


class _Streamed:
    """Popen stand-in: stream-json in, verbose-json array out, arrival times kept."""
    def __init__(self, argv, stdout, **kw):
        i = argv.index("--output-format"); argv = [*argv]; argv[i + 1] = "stream-json"
        self.out, self.events, self.t0 = stdout, [], time.perf_counter()
        self.p = _Popen(argv, stdout=subprocess.PIPE, text=True, **kw)
        self.pid = self.p.pid
        self.reader = threading.Thread(target=self._read); self.reader.start()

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


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("task"); ap.add_argument("--arms", "--arm", default="webjit,agent-browser")
    ap.add_argument("--phase", default="cold", choices=["cold", "warm"])
    args = ap.parse_args()
    tasks = {t["id"]: t for t in json.loads((measure.ROOT / "bench/tasks.json").read_text())}
    task = tasks[args.task]
    name = f"profile-{args.task}"
    state, artifacts = measure.ROOT / ".local/bench" / name, measure.ROOT / ".local/profile" / name
    artifacts.mkdir(parents=True, exist_ok=True)
    manifest = dict(chromium=str(Path(measure.shutil.which("chromium")).absolute()))
    if "webjit-hook" in args.arms.split(","):
        binary = artifacts / "webjit"
        measure.shutil.copy2(measure.WEBJIT, binary)
        manifest["webjit_binary"] = str(binary)
    for arm in args.arms.split(","):
        g = measure.command([measure.WEBJIT, "skills", "get"] if arm in {"webjit", "webjit-hook"} else ["agent-browser", "skills", "get", "core"])
        g += ("\nBenchmark: use only the supplied MCP browser tools.\n" if arm in {"webjit", "webjit-hook"} else
              "\nBenchmark: AGENT_BROWSER_SESSION and the isolated profile are inherited by every Bash call. Keep them; do not derive or override the session. Use only agent-browser commands, no external AI/chat, install, or browser attachment.\n")
        (artifacts / f"{arm}-guidance.md").write_text(g)
    measure.subprocess.Popen = Streamed
    for arm in args.arms.split(","):
        phases = ["cold", "warm"] if args.phase == "warm" else ["cold"]
        for phase in phases:
            row = measure.run_one(task, 1, arm, phase, state, artifacts, manifest)
            if phase != args.phase:
                continue
            rows = timeline(TIMELINES[str(artifacts / f"{task['id']}-1-{arm}-{phase}.json")])
            # Arrival timestamps cannot separate the hook/MCP/Claude startup
            # from first-turn inference. Name that interval honestly for hooks.
            if arm == "webjit-hook" and rows and rows[0][2] == "model":
                s, e, _, label = rows[0]
                rows[0] = (s, e, "setup+model", label)
            model = sum(e - s for s, e, k, _ in rows if k in {"model", "setup+model"})
            tool = sum(e - s for s, e, k, _ in rows if k == "tool")
            model_label = "setup+model" if arm == "webjit-hook" else "model"
            print(f"\n== {arm} {phase}: wall {row.get('wall_seconds')} s, {model_label} {model:.2f} s, tools {tool:.2f} s, "
                  f"turns {row.get('num_turns')}, pass {row.get('pass')}")
            for s, e, k, label in rows:
                print(f"  {s:6.2f} {e:6.2f} {e - s:5.2f}s {k:5} {label}")


if __name__ == "__main__":
    main()
