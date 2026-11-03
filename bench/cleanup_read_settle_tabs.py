#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["websocket-client>=1.8,<2"]
# ///
"""Close only recorded retry session targets and their CDP opener descendants.
Run under flock /tmp/bdu-chrome-19222.lock after the complete retry.
No unrelated target URLs or titles are retained.
"""
import json
from pathlib import Path
import time
from urllib.request import urlopen
import websocket

root = Path(__file__).resolve().parent.parent
rows = [json.loads(l) for l in (root / "bench/results/read-settle-heldout-branch-retry.jsonl").read_text().splitlines()]
assert len(rows) == 10
roots = {r["owned_target"] for r in rows if r.get("owned_target")}
with urlopen("http://127.0.0.1:19222/json/version",timeout=5) as response:
    endpoint = json.load(response)["webSocketDebuggerUrl"]
ws = websocket.create_connection(endpoint,suppress_origin=True,timeout=10)
seq = 0

def command(method,params):
    global seq
    seq += 1
    ws.send(json.dumps(dict(id=seq,method=method,params=params)))
    while True:
        reply = json.loads(ws.recv())
        if reply.get("id") == seq:
            assert "error" not in reply, reply.get("error")
            return reply.get("result",{})

owned = set(roots)
closed = set()
deadline = time.monotonic() + 5
try:
    while True:
        targets = command("Target.getTargets",{})["targetInfos"]
        while True:
            expanded = owned | {t["targetId"] for t in targets if t.get("type") == "page" and t.get("openerId") in owned}
            if expanded == owned:
                break
            owned = expanded
        remaining = {t["targetId"] for t in targets if t["targetId"] in owned}
        if not remaining or time.monotonic() >= deadline:
            break
        for target in remaining:
            command("Target.closeTarget",{"targetId":target})
            closed.add(target)
        time.sleep(.1)
finally:
    ws.close()
receipt = dict(known_roots=sorted(roots),root_count=len(roots),
               identified_popup_count=len(owned-roots),close_requested=sorted(closed),
               remaining_owned=sorted(remaining),
               limitation="Only roots recorded by the retry and opener descendants can be attributed. Earlier aggregate counts cannot establish ownership.")
(root / "docs/evidence/read-settle/cleanup.json").write_text(json.dumps(receipt,indent=2)+"\n")
print(json.dumps(dict(known_roots=len(roots),identified_popups=len(owned-roots),
                     close_requested=len(closed),remaining_owned=len(remaining))))
assert not remaining, "recorded benchmark targets remain open"
