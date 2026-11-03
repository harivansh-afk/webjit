#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["websockets>=15,<16"]
# ///
"""Native fused-command regression; no model, client wait or client observation."""
import argparse
import base64
import json
from pathlib import Path
import time
import urllib.parse
from verify import Cdp


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--endpoint", default="http://127.0.0.1:19231")
    parser.add_argument("--output", type=Path, default=Path("chromium/results/build-4-act-acceptance.json"))
    args = parser.parse_args()
    c = Cdp(args.endpoint)
    rows = []
    try:
        fixture = '<button id=b onclick="this.textContent=\'Clicked\'">Click</button><input id=t><a id=n href="https://example.com/">Navigate</a>'
        target, session = c.tab("data:text/html," + urllib.parse.quote(fixture))
        for _ in range(100):
            if c.eval(session,"!!document.querySelector('#b')"): break
            time.sleep(.02)
        for selector, action in [('#b',dict(click={})),('#t',{'type':dict(text='hello',mode='replace')}),('#n',dict(click={}))]:
            node=c.node(session,selector)
            response=c.call('Agent.act',dict(nodeId=node,action=action),session)
            assert response['result']=='kOk',response
            content=base64.b64decode(response['content'])
            assert content, response
            observed=c.eval(session,"({url:location.href,ready:document.readyState,button:document.querySelector('#b')?.textContent,value:document.querySelector('#t')?.value})")
            row=dict(selector=selector,response={k:v for k,v in response.items() if k!='content'},content_bytes=len(content),observed=observed)
            rows.append(row)
            assert not response['navigationCapped'],row
            if selector=='#b':assert observed['button']=='Clicked',row
            if selector=='#t':assert observed['value']=='hello',row
            if selector=='#n':assert response['url']=='https://example.com/' and observed['ready']=='complete',row
    finally:
        c.close()
        args.output.write_text(json.dumps(dict(rows=rows),indent=2)+'\n')
    print('Agent.act repeated click/type/navigation replies include nonempty APC and final URL')


if __name__=='__main__': main()
