#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["websocket-client>=1.8,<2"]
# ///
"""Process-only headless probe benchmark: no models, no real sites."""
import json
import os
from pathlib import Path
import signal
import subprocess
import tempfile
import time
from urllib.request import Request, urlopen
import websocket

root = Path(__file__).resolve().parent.parent
source = (root / "cli/src/read_ready.js").read_text()
# Same busy predicates; filter candidates before requesting style/layout.
selective = source.replace(
    "visible(e) && e.getAttribute('aria-busy') === 'true'",
    "e.getAttribute('aria-busy') === 'true' && visible(e)").replace(
    "visible(e) &&\n      (['progressbar','spinner']",
    "(['progressbar','spinner']").replace(
    "(typeof e.className === 'string' ? e.className : '') + ' ' + e.id))))",
    "(typeof e.className === 'string' ? e.className : '') + ' ' + e.id)) && visible(e)))")
results = []
with tempfile.TemporaryDirectory(prefix="bdu-read-probe-") as tmp:
    with tempfile.TemporaryFile() as log:
        chrome = subprocess.Popen(["chromium","--headless=new","--no-sandbox",
            "--remote-debugging-port=0",f"--user-data-dir={tmp}","about:blank"],
            stdout=log,stderr=log,start_new_session=True)
        try:
            active = Path(tmp) / "DevToolsActivePort"
            for _ in range(100):
                if active.exists():
                    break
                time.sleep(.1)
            port = int(active.read_text().splitlines()[0])
            target = json.load(urlopen(Request(f"http://127.0.0.1:{port}/json/new?about:blank",method="PUT")))
            ws = websocket.create_connection(target["webSocketDebuggerUrl"],suppress_origin=True,timeout=30)
            seq = 0
            def evaluate(js):
                global seq
                seq += 1
                ws.send(json.dumps(dict(id=seq,method="Runtime.evaluate",params=dict(
                    expression=js,returnByValue=True,awaitPromise=True))))
                while True:
                    reply = json.loads(ws.recv())
                    if reply.get("id") == seq:
                        assert "exceptionDetails" not in reply["result"], reply["result"]
                        return reply["result"]["result"].get("value")
            for size in (1000,10000,30000):
                evaluate(f"document.body.innerHTML='<main>'+Array.from({{length:{size}}},(_,i)=>'<div>Item '+i+'</div>').join('')+'</main>'; document.body.offsetHeight")
                for name, code in (("original",source),("candidate-filter-first",selective)):
                    samples = []
                    for _ in range(5):
                        samples.append(evaluate("(()=>{const t=performance.now();("+code+").call(document.querySelector('main'));return performance.now()-t;})()"))
                    results.append(dict(nodes=size,variant=name,samples_ms=samples))
            ws.close()
        finally:
            os.killpg(chrome.pid,signal.SIGTERM)
            chrome.wait(timeout=10)
out = root / "docs/evidence/read-settle/probe-cost.json"
out.write_text(json.dumps(dict(loadavg=Path("/proc/loadavg").read_text().strip(),results=results),indent=2)+"\n")
print(json.dumps(results,indent=2))
