#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["websockets>=15,<16"]
# ///
"""One-reply fused acceptance: hidden trusted input, repeated session and navigation."""
import argparse
import base64
import http.server
import json
from pathlib import Path
import statistics
import threading
import time
from verify import Cdp

FIXTURE = b'''<!doctype html><title>Fused Agent fixture</title>
<button id=b onclick="window.clicked=(window.clicked||0)+1;window.trusted=event.isTrusted;this.textContent='Clicked '+window.clicked">Click</button>
<input id=t><select id=s><option value=a>A</option><option value=b>B</option></select>
<a id=n href="/done">Navigate</a>'''

class Fixture(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args): pass
    def do_GET(self):
        self.send_response(200)
        self.send_header('Content-Type', 'text/html')
        self.end_headers()
        if self.path == '/done':
            self.wfile.write(b'<!doctype html><title>Fused destination</title><p>Navigation complete</p>')
        else:
            self.wfile.write(FIXTURE)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--endpoint', default='http://127.0.0.1:19231')
    parser.add_argument('--output', type=Path, default=Path('chromium/results/incremental-act-acceptance.json'))
    args = parser.parse_args()
    server = http.server.ThreadingHTTPServer(('127.0.0.1', 0), Fixture)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    url = f'http://127.0.0.1:{server.server_port}'
    c = Cdp(args.endpoint)
    rows = []
    result = dict(endpoint=args.endpoint, browser=c.version['Browser'], rows=rows, passed=False)
    try:
        target, session = c.tab(url)
        deadline = time.monotonic()+10
        while not c.eval(session, "document.readyState==='complete' && !!document.querySelector('#b')"):
            assert time.monotonic()<deadline
            time.sleep(.02)
        foreground, _ = c.tab('about:blank')
        c.call('Target.activateTarget', dict(targetId=foreground))
        assert c.eval(session, 'document.hidden') is True
        result['persistent_session'] = session
        actions = [('#b', dict(click={})) for _ in range(5)]
        actions += [('#t', {'type': dict(text=text, mode='replace')}) for text in ['hello', 'again']]
        actions += [('#s', dict(select=dict(value='b'))), ('#n', dict(click={}))]
        for index, (selector, action) in enumerate(actions):
            node = c.node(session, selector)
            start = time.perf_counter()
            # Exactly one CDP request performs action + wait + APC. All DOM reads
            # below verify the result afterwards; none are part of settling.
            response = c.call('Agent.act', dict(nodeId=node, action=action), session)
            elapsed = (time.perf_counter()-start)*1000
            content = base64.b64decode(response['content'])
            observed = c.eval(session, "({url:location.href,ready:document.readyState,hidden:document.hidden,clicked:window.clicked,trusted:window.trusted,value:document.querySelector('#t')?.value,selected:document.querySelector('#s')?.value})")
            row = dict(index=index, selector=selector, elapsed_ms=elapsed,
                       response={k:v for k,v in response.items() if k!='content'},
                       response_keys=sorted(response), content_bytes=len(content), observed=observed)
            rows.append(row)
            assert response['result']=='kOk' and content, row
            assert response['stabilityReason']=='monitorCompleted' and not response['navigationCapped'], row
            assert response['url']==observed['url'] and observed['ready']=='complete' and observed['hidden'], row
            if selector=='#b':
                row['apc_contains_post_action_text'] = b'Clicked' in content
                assert observed['clicked']==index+1 and observed['trusted'] is True, row
                assert row['apc_contains_post_action_text'], row
            if selector=='#t': assert observed['value']==action['type']['text'], row
            if selector=='#s': assert observed['selected']=='b', row
            if selector=='#n':
                row['apc_contains_destination_text'] = b'Navigation complete' in content
                assert response['url']==url+'/done' and row['apc_contains_destination_text'], row
        result['repeated_waits'] = [c.call('Agent.waitStable', dict(timeoutMs=10000), session) for _ in range(2)]
        assert all(r['reason']=='monitorCompleted' for r in result['repeated_waits'])
        result['hidden_click_median_ms'] = statistics.median(row['elapsed_ms'] for row in rows if row['selector']=='#b')
        result['passed'] = True
    except Exception as error:
        result['error'] = repr(error)
        raise
    finally:
        c.close()
        server.shutdown(); server.server_close()
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(json.dumps(result, indent=2)+'\n')
    print(json.dumps(result, indent=2))


if __name__ == '__main__': main()
