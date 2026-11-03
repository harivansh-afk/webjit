#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["websockets>=15,<16"]
# ///
"""Process-only CDP acceptance: own tabs, hidden input, APC and settle samples."""
import argparse
import base64
import json
from pathlib import Path
import statistics
import time
import urllib.parse
import urllib.request

from websockets.sync.client import connect

FIXTURE = """<!doctype html><title>Agent acceptance</title>
<button id=click onclick="window.clicked=(window.clicked||0)+1;window.trustedClick=event.isTrusted">Click</button>
<input id=text><select id=select><option value=a>A</option><option value=b>B</option></select>
<button id=covered style="position:absolute;left:0;top:100px">Covered</button>
<div style="position:absolute;left:0;top:100px;width:400px;height:100px;z-index:10"></div>
<div style="height:3000px"></div>"""


class Cdp:
    def __init__(self, endpoint):
        with urllib.request.urlopen(endpoint + "/json/version", timeout=3) as response:
            self.version = json.load(response)
        self.ws = connect(self.version["webSocketDebuggerUrl"], open_timeout=5)
        self.serial = 0
        self.tabs = []

    def call(self, method, params=None, session=None):
        self.serial += 1
        request = dict(id=self.serial, method=method, params=params or {})
        if session:
            request["sessionId"] = session
        self.ws.send(json.dumps(request))
        while True:
            result = json.loads(self.ws.recv(timeout=35))
            if result.get("id") != self.serial:
                continue
            if "error" in result:
                raise RuntimeError(f"{method}: {result['error']['message']}")
            return result["result"]

    def tab(self, url):
        target = self.call("Target.createTarget", dict(url=url))["targetId"]
        self.tabs.append(target)
        session = self.call("Target.attachToTarget", dict(targetId=target, flatten=True))["sessionId"]
        return target, session

    def eval(self, session, expression):
        result = self.call("Runtime.evaluate", dict(expression=expression, returnByValue=True), session)
        assert "exceptionDetails" not in result, result
        return result["result"].get("value")

    def node(self, session, selector):
        root = self.call("DOM.getDocument", session=session)["root"]["nodeId"]
        node = self.call("DOM.querySelector", dict(nodeId=root, selector=selector), session)["nodeId"]
        return self.call("DOM.describeNode", dict(nodeId=node), session)["node"]["backendNodeId"]

    def close(self):
        try:
            for target in self.tabs:
                self.call("Target.closeTarget", dict(targetId=target))
        finally:
            self.ws.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--endpoint", default="http://127.0.0.1:19231")
    parser.add_argument("--stock", action="store_true", help="APC check only on stock Chromium")
    parser.add_argument("--samples", type=int, default=20)
    parser.add_argument("--output", type=Path, default=Path("chromium/results/acceptance.json"))
    args = parser.parse_args()
    cdp = Cdp(args.endpoint)
    result = dict(browser=cdp.version["Browser"], endpoint=args.endpoint)
    try:
        target, session = cdp.tab("data:text/html," + urllib.parse.quote(FIXTURE))
        deadline = time.monotonic() + 10
        while cdp.eval(session, "document.readyState") != "complete":
            assert time.monotonic() < deadline
            time.sleep(0.02)
        content = cdp.call("Page.getAnnotatedPageContent", dict(includeActionableInformation=True), session)
        result["annotated_page_content_bytes"] = len(base64.b64decode(content["content"]))
        assert result["annotated_page_content_bytes"] > 0
        if not args.stock:
            # Repeat on the same session: catches callbacks retained after completion.
            assert cdp.call("Agent.waitStable", dict(timeoutMs=10000), session)["reason"] == "monitorCompleted"
            assert cdp.call("Agent.waitStable", dict(timeoutMs=10000), session)["reason"] == "monitorCompleted"
            def invoke(node, action):
                return cdp.call("Agent.invoke", dict(nodeId=node, action=action), session)

            click = cdp.node(session, "#click")
            # A second active tab makes the fixture genuinely hidden.
            foreground, _ = cdp.tab("about:blank")
            cdp.call("Target.activateTarget", dict(targetId=foreground))
            assert cdp.eval(session, "document.hidden") is True, "fixture must be hidden"
            assert invoke(click, dict(click=dict(button="left", count=1)))["result"] == "kOk"
            assert cdp.eval(session, "window.clicked") == 1, "hidden click was dropped"
            result["hidden_click_delivered"] = True
            assert cdp.eval(session, "window.trustedClick") is True, "hidden click must be trusted"
            result["hidden_click_trusted"] = True
            assert invoke(cdp.node(session, "#text"), {"type": dict(text="hello", mode="replace")})["result"] == "kOk"
            assert cdp.eval(session, "document.querySelector('#text').value") == "hello"
            assert invoke(cdp.node(session, "#select"), dict(select=dict(value="b")))["result"] == "kOk"
            assert cdp.eval(session, "document.querySelector('#select').value") == "b"
            result["hidden_type_select_delivered"] = True
            assert invoke(cdp.node(session, "#covered"), dict(click={})) ["result"] == "kTargetNodeInteractionPointObscured"
            result["occlusion_rejected"] = True
            stale = cdp.node(session, "#text")
            cdp.eval(session, "document.querySelector('#text').remove()")
            assert invoke(stale, {"type": dict(text="x", mode="replace")})["result"] != "kOk"
            result["stale_node_rejected"] = True
            cdp.call("Target.activateTarget", dict(targetId=target))
            quiet, after_click = [], []
            for _ in range(args.samples):
                for samples, do_click in [(quiet, False), (after_click, True)]:
                    if do_click:
                        assert invoke(click, dict(click={})) ["result"] == "kOk"
                    start = time.perf_counter()
                    reason = cdp.call("Agent.waitStable", dict(timeoutMs=10000), session)["reason"]
                    samples.append((time.perf_counter() - start) * 1000)
                    assert reason == "monitorCompleted", reason
            result["agent_quiet_ms"] = quiet
            result["agent_after_click_ms"] = after_click
            result["agent_quiet_median_ms"] = statistics.median(quiet)
            result["agent_after_click_median_ms"] = statistics.median(after_click)
    finally:
        cdp.close()
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
