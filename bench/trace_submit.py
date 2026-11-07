#!/usr/bin/env python3
"""Trace CDP requests/context changes and readiness during Wikipedia GET submit.

uv run --with websockets bench/trace_submit.py LABEL [--fixture]
SETTLE_BINARY selects a baseline. Artifacts go to .local/submit-settle.
Each invocation owns a headless stock browser and unique XDG directories.
"""

import asyncio, json, os, pathlib, subprocess, sys, time, urllib.request
import websockets

ROOT = pathlib.Path.cwd()
OUT = ROOT / ".local/submit-settle"
OUT.mkdir(parents=True, exist_ok=True)
PRIVATE = OUT / f"trace-{os.getpid()}-{time.time_ns()}"
ENV = dict(os.environ)
for k in ("WEBJIT_CDP", "WEBJIT_BROWSER", "WEBJIT_AGENT_CHROME"):
    ENV.pop(k, None)
for k, v in [
    ("XDG_DATA_HOME", "data"),
    ("XDG_STATE_HOME", "state"),
    ("XDG_RUNTIME_DIR", "run"),
]:
    p = PRIVATE / v
    p.mkdir(parents=True, exist_ok=True)
    ENV[k] = str(p)
ENV["WEBJIT_CHROMIUM"] = subprocess.check_output(
    ["which", "chromium"], text=True
).strip()
ENV["WEBJIT_JIT"] = "0"
BIN = os.environ.get("SETTLE_BINARY", str(ROOT / "target/release/webjit"))


def cli(*args):
    p = subprocess.run(
        [BIN, "--json", "--session", "settle-measure", *args],
        env=ENV,
        capture_output=True,
        text=True,
        timeout=60,
    )
    if p.returncode:
        raise RuntimeError(p.stdout + p.stderr)
    return json.loads(p.stdout)


async def trace(label):
    cli("browser", "start", "--headless")
    cli("open", "about:blank")
    state = json.loads((PRIVATE / "state/webjit/browser.json").read_text())
    port = state["port"]
    assert port != 19222
    targets = json.load(urllib.request.urlopen(f"http://127.0.0.1:{port}/json/list"))
    target = next(
        t for t in targets if t["type"] == "page" and t["url"] == "about:blank"
    )
    async with websockets.connect(target["webSocketDebuggerUrl"], max_size=2**24) as ws:
        serial = 0
        pending = {}
        events = []
        started = time.monotonic()

        async def recv():
            async for raw in ws:
                msg = json.loads(raw)
                if "id" in msg:
                    f = pending.pop(msg["id"], None)
                    if f:
                        f.set_result(msg)
                elif msg.get("method", "").startswith(
                    ("Network.", "Page.", "Runtime.executionContext")
                ):
                    events.append({"at": round(time.monotonic() - started, 4), **msg})

        reader = asyncio.create_task(recv())

        async def call(method, params=None):
            nonlocal serial
            serial += 1
            f = asyncio.get_running_loop().create_future()
            pending[serial] = f
            await ws.send(
                json.dumps({"id": serial, "method": method, "params": params or {}})
            )
            return await f

        await call("Network.enable")
        await call("Page.enable")
        await call("Runtime.enable")
        expr = "JSON.stringify((()=>{const q=window.__webjitQuiet;return q?{url:location.href,state:document.readyState,now:performance.now(),pending:q.pending,requests:[...q.inflight],reason:q.reason(),ready:q.ready(),version:q.version,certified:q.certified,age:performance.now()-q.lastChange,paragraphs:document.querySelectorAll('#mw-content-text p').length}:null})())"
        src = OUT / f"{label}-program.py"
        if "--fixture" in sys.argv:
            import http.server, threading

            stopped = threading.Event()

            class Handler(http.server.SimpleHTTPRequestHandler):
                def __init__(self, *args, **kwargs):
                    super().__init__(
                        *args,
                        directory=str(ROOT / "cli/tests/fixtures/conformance"),
                        **kwargs,
                    )

                def log_message(self, *args):
                    pass

                def do_GET(self):
                    if self.path.startswith(
                        ("/long_poll/never", "/submit_navigation/suggestions.js")
                    ):
                        stopped.wait(60)
                    else:
                        super().do_GET()

            servers = [
                http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
                for _ in range(2)
            ]
            for server in servers:
                assert server.server_port != 19222
                threading.Thread(target=server.serve_forever, daemon=True).start()
            url = f"http://127.0.0.1:{servers[0].server_port}/submit_navigation/index.html?destination=http://127.0.0.1:{servers[1].server_port}/submit_navigation/article.html"
            src.write_text(
                f"navigate({url!r})\nfill('searchbox Search', 'Aardvark', submit=True)\ndone(read('main'))\n"
            )
        else:
            src.write_text(
                "navigate('https://www.wikipedia.org/')\nfill('searchbox \"Search Wikipedia\"', 'Aardvark', submit=True)\np=find('#mw-content-text section[data-mw-section-id=\"0\"] > p:not(.mw-empty-elt)', by='css')\ndone(read(p[0]))\n"
            )
        process = await asyncio.create_subprocess_exec(
            BIN,
            "--json",
            "--profile",
            "--session",
            "settle-measure",
            "do",
            str(src),
            "--task",
            "first paragraph of the Aardvark article from the portal search",
            env=ENV,
            stdout=asyncio.subprocess.PIPE,
            stderr=asyncio.subprocess.PIPE,
        )
        work = asyncio.create_task(process.communicate())
        samples = []
        while not work.done():
            v = await call(
                "Runtime.evaluate", {"expression": expr, "returnByValue": True}
            )
            samples.append(
                {
                    "at": round(time.monotonic() - started, 4),
                    "state": v.get("result", {}).get("result", {}).get("value"),
                    "error": v.get("error"),
                }
            )
            await asyncio.sleep(0.1)
        stdout, stderr = await work
        (OUT / f"{label}-trace.json").write_text(
            json.dumps({"events": events, "samples": samples}, indent=2)
        )
        (OUT / f"{label}-result.json").write_bytes(stdout)
        (OUT / f"{label}-profile.txt").write_bytes(stderr)
        reader.cancel()
        data = json.loads(stdout)
        print(
            json.dumps(
                {k: data.get(k) for k in ("success", "wall_s", "error", "host_calls")},
                indent=2,
            )
        )
        for s in samples[::10]:
            print(s)


try:
    asyncio.run(trace(sys.argv[1]))
finally:
    cli("browser", "stop")
