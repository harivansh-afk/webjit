#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["websockets>=14,<16"]
# ///
"""Drop the first Page.navigate CDP command to reproduce premature blank-tab publication.
Local Chromium only. --binary can point at the preserved v2 binary for comparison.
"""
import argparse, asyncio, http.server, json, os, shutil, subprocess, threading, time, urllib.request
from pathlib import Path
from websockets.asyncio.client import connect
from websockets.asyncio.server import serve

ROOT = Path(__file__).resolve().parents[1]
class HTTP(http.server.BaseHTTPRequestHandler):
    version = None
    def do_GET(self):
        if self.path == '/json/version':
            body = json.dumps(self.version).encode()
        else: body = b'<html><main><h1>Ready after takeover</h1></main></html>'
        self.send_response(200); self.send_header('Content-Type','application/json' if self.path=='/json/version' else 'text/html'); self.end_headers(); self.wfile.write(body)
    def log_message(self,*a): pass

async def main():
    ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--binary',type=Path,default=ROOT/'target/release/webjit');ap.add_argument('--label',default='hook-v3-fault');ap.add_argument('--baseline',action='store_true');ap.add_argument('--deadline',action='store_true')
    args=ap.parse_args();base=ROOT/'.local'/args.label;assert not base.exists(),base;base.mkdir(parents=True)
    env={k:v for k,v in os.environ.items() if not k.startswith(('XDG_','WEBJIT_')) and k not in ('DISPLAY','WAYLAND_DISPLAY')}
    for k,d in [('XDG_DATA_HOME','data'),('XDG_STATE_HOME','state'),('XDG_RUNTIME_DIR','run')]:
        p=base/d;p.mkdir();env[k]=str(p)
    env['WEBJIT_CHROMIUM']=shutil.which('chromium')
    def run(*argv,input=None,timeout=45):return subprocess.run([str(args.binary),*argv],env=env,input=input,text=True,capture_output=True,timeout=timeout)
    browser=json.loads((await asyncio.to_thread(run,'--json','browser','start')).stdout)
    state=json.loads((base/'state/webjit/browser.json').read_text())
    assert state['port']!=19222
    with urllib.request.urlopen(f'http://127.0.0.1:{state["port"]}/json/version') as f:version=json.load(f)
    original=version['webSocketDebuggerUrl']; dropped=[]
    async def proxy(client):
        async with connect(original,max_size=None) as upstream:
            async def requests():
                async for raw in client:
                    m=json.loads(raw)
                    if m.get('method')=='Page.navigate' and not dropped:
                        dropped.append({'method':m['method'],'url':m['params']['url'],'time':time.time()});continue
                    await upstream.send(raw)
            async def responses():
                async for raw in upstream:await client.send(raw)
            a=asyncio.create_task(requests());b=asyncio.create_task(responses())
            await asyncio.wait([a,b],return_when=asyncio.FIRST_COMPLETED)
            a.cancel();b.cancel();await asyncio.gather(a,b,return_exceptions=True)
    server=http.server.ThreadingHTTPServer(('127.0.0.1',0),HTTP)
    threading.Thread(target=server.serve_forever,daemon=True).start()
    try:
        async with serve(proxy,'127.0.0.1',0,max_size=None) as ws:
            HTTP.version={**version,'webSocketDebuggerUrl':f'ws://127.0.0.1:{ws.sockets[0].getsockname()[1]}/devtools/browser/proxy'}
            endpoint=f'http://127.0.0.1:{server.server_port}';url=endpoint+'/page';task=f'Read the heading at {url}.'
            t=time.perf_counter()
            if args.deadline:
                p=await asyncio.to_thread(run,'--cdp',endpoint,'prefetch',url)
                wall=time.perf_counter()-t
                assert p.returncode==0 and 7.7<wall<8.5,(wall,p.stderr)
                result={'deadline_wall':wall}
            else:
                h=await asyncio.to_thread(run,'--cdp',endpoint,'hook','prompt',input=json.dumps({'prompt':task}))
                assert h.returncode==0 and h.stdout.startswith('webjit is opening'),h
                t=time.perf_counter()
                p=await asyncio.to_thread(run,'--cdp',endpoint,'do','--task',task,input="done(read('heading @1'))")
                wall=time.perf_counter()-t
                result={'hook':h.stdout,'do_wall':wall,'stdout':p.stdout,'stderr':p.stderr,'exit':p.returncode}
                if args.baseline:assert 'about:blank' in p.stdout and 'DEOPT' in p.stdout,result
                else:assert wall<3 and p.returncode==0 and 'Ready after takeover' in p.stdout,result
            result['injected_fault']=dropped
            if not args.baseline:
                await asyncio.sleep(.2)
                result['diagnostic']=json.loads((base/'state/webjit/prefetch/latest.json').read_text())
                logs=list((base/'state/webjit/prefetch').glob('*.log'))
                result['logs']=[p.read_text() for p in logs]
                assert logs and all(p.stat().st_size<=65536 for p in logs)
            print(json.dumps(result,indent=2));(base/'result.json').write_text(json.dumps(result,indent=2))
    finally:
        server.shutdown()
        stopped=await asyncio.to_thread(run,'browser','stop')
        assert stopped.returncode==0,stopped.stderr

if __name__=='__main__':asyncio.run(main())
