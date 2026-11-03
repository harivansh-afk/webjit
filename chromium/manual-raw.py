#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["websockets>=15,<16"]
# ///
"""Record exact raw replies and page effects from the built Agent protocol."""
import json
from pathlib import Path
import time
import urllib.parse
from verify import Cdp


def main():
    cdp = Cdp("http://127.0.0.1:19231")
    rows = []

    def raw(session, method, params):
        cdp.serial += 1
        request = dict(id=cdp.serial, method=method, params=params, sessionId=session)
        cdp.ws.send(json.dumps(request))
        while True:
            response = json.loads(cdp.ws.recv(timeout=35))
            if response.get("id") == cdp.serial:
                break
        rows.append(dict(request=request, response=response))
        return response

    def attach(target):
        return cdp.call("Target.attachToTarget", dict(targetId=target, flatten=True))["sessionId"]

    try:
        target, session = cdp.tab("about:blank")
        cdp.call("Page.navigate",dict(url="https://example.com"),session)
        for _ in range(100):
            if cdp.eval(session, "location.href === 'https://example.com/' && document.readyState === 'complete'"):
                break
            time.sleep(0.1)
        rows.append(dict(page="example", url=cdp.eval(session, "location.href"), title=cdp.eval(session, "document.title")))
        raw(session, "Agent.waitStable", dict(timeoutMs=3000))
        raw(session, "Agent.waitStable", dict(timeoutMs=3000))
        raw(session, "Agent.invoke", dict(x=10,y=10,action=dict(mouseMove={})))
        fixture = '<button id=b onclick="window.clicked=(window.clicked||0)+1;window.trustedClick=event.isTrusted">Click</button><input id=t aria-label="Text"><select id=s aria-label="Choice"><option value=a>A</option><option value=b>B</option></select>'
        target, session = cdp.tab("data:text/html," + urllib.parse.quote(fixture))
        for _ in range(100):
            if cdp.eval(session, "!!document.querySelector('#b')"):
                break
            time.sleep(0.02)
        foreground, _ = cdp.tab("about:blank")
        cdp.call("Target.activateTarget", dict(targetId=foreground))
        rows.append(dict(hidden=cdp.eval(session,"document.hidden")))
        node = cdp.node(session, "#b")
        raw(session, "Agent.invoke", dict(nodeId=node, action=dict(click=dict(button="left",count=1))))
        rows.append(dict(clicked=cdp.eval(session,"window.clicked"), trustedClick=cdp.eval(session,"window.trustedClick")))
        text = cdp.node(session,"#t")
        raw(session, "Agent.invoke", dict(nodeId=text, action={"type":dict(text="hello",mode="replace")}))
        raw(session, "Agent.waitStable", dict(timeoutMs=3000))
        session = attach(target)
        raw(session, "Agent.invoke", dict(nodeId=text, action={"type":dict(text="hello",mode="replace")}))
        rows.append(dict(value=cdp.eval(session,"document.querySelector('#t').value")))
        session = attach(target)
        raw(session, "Agent.invoke", dict(nodeId=cdp.node(session,"#s"),action=dict(select=dict(value="b"))))
        rows.append(dict(selected=cdp.eval(session,"document.querySelector('#s').value")))
        session = attach(target)
        raw(session, "Agent.waitStable", dict(timeoutMs=3000))
        session = attach(target)
        raw(session, "Page.getAnnotatedPageContent", dict(includeActionableInformation=True))
    finally:
        cdp.close()
        Path("chromium/results/manual-raw.json").write_text(json.dumps(dict(version=cdp.version,rows=rows),indent=2)+"\n")
    for row in rows:
        if row.get("request",{}).get("method") == "Page.getAnnotatedPageContent":
            print('Page.getAnnotatedPageContent content bytes (base64):',len(row['response'].get('result',{}).get('content','')))
        else:
            print(json.dumps(row))


if __name__ == "__main__":
    main()
