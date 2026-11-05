#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["websockets>=15,<16"]
# ///
"""Controlled headless regression for load completion and the two-second cap."""
import argparse
import http.server
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile
import threading
import time
from verify import Cdp

ROOT=Path(__file__).resolve().parent.parent


class Fixture(http.server.BaseHTTPRequestHandler):
    def log_message(self,*args):pass
    def do_GET(self):
        self.send_response(200);self.send_header('Content-Type','text/html');self.end_headers()
        try:
            if self.path=='/slow':
                self.wfile.write(b'<!doctype html><title>Slow navigation</title><p>Loading');self.wfile.flush()
                time.sleep(3.5)
                self.wfile.write(b'</p><p>Done</p>')
            else:
                self.wfile.write(b'<!doctype html><title>Navigation fixture</title><a href="/fast">Fast</a> <a href="/slow">Slow</a>')
        except (BrokenPipeError,ConnectionResetError):pass


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary',required=True)
    parser.add_argument('--webjit',default=str(ROOT/'target/release/webjit'))
    parser.add_argument('--output',type=Path,default=ROOT/'chromium/results/navigation-current-main.json')
    args=parser.parse_args()
    server=http.server.ThreadingHTTPServer(('127.0.0.1',0),Fixture)
    threading.Thread(target=server.serve_forever,daemon=True).start()
    with socket.socket() as probe:probe.bind(('127.0.0.1',19231))
    profile=tempfile.mkdtemp(prefix='chromium-navigation-regression-')
    browser=None;c=None;rows=[]
    env=dict(os.environ,WEBJIT_ENGINE='agent',WEBJIT_CDP='http://127.0.0.1:19231',WEBJIT_SESSION='navigation-regression',WEBJIT_NO_REGISTRY='1')
    def webjit(*command):
        result=subprocess.run([args.webjit,'--json',*command],env=env,capture_output=True,text=True,timeout=45,check=True)
        return json.loads(result.stdout)
    try:
        with open('/tmp/chromium-navigation-regression-browser.log','ab',buffering=0) as log:
            browser=subprocess.Popen([args.binary,'--headless','--ozone-platform=headless','--password-store=basic','--remote-debugging-port=19231',f'--user-data-dir={profile}','--enable-agent-protocol','about:blank'],stdout=log,stderr=subprocess.STDOUT)
        for _ in range(100):
            try:c=Cdp('http://127.0.0.1:19231');break
            except OSError:time.sleep(.1)
        assert c is not None,'CDP startup failed'
        url=f'http://127.0.0.1:{server.server_port}/'
        for name in ['Fast','Slow']:
            webjit('open',url)
            start=time.perf_counter();reply=webjit('click',f'link "{name}"');elapsed=(time.perf_counter()-start)*1000
            target=next(t for t in c.call('Target.getTargets')['targetInfos'] if t.get('type')=='page' and t['url'].startswith(url))
            session=c.call('Target.attachToTarget',dict(targetId=target['targetId'],flatten=True))['sessionId']
            observed=c.eval(session,'({url:location.href,ready:document.readyState})')
            c.call('Target.detachFromTarget',dict(sessionId=session))
            row=dict(case=name,reply=reply,elapsed_ms=elapsed,observed=observed);rows.append(row)
            if name=='Fast':assert reply['quiet'] and observed['ready']=='complete',row
            else:assert not reply['quiet'] and observed['ready']=='loading' and elapsed<3000,row
            webjit('close')
    finally:
        if c:c.ws.close()
        if browser:
            browser.terminate()
            try:browser.wait(timeout=10)
            except subprocess.TimeoutExpired:browser.kill();browser.wait(timeout=10)
        server.shutdown();server.server_close();shutil.rmtree(profile)
        args.output.write_text(json.dumps(dict(binary=args.binary,rows=rows),indent=2)+'\n')
    print(json.dumps(rows,indent=2))


if __name__=='__main__':main()
