"""Model-free exploration mechanism check against an owned local fixture."""
import asyncio
import json
import os
import signal
import subprocess
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import httpx
from jit.explore import crawl
ROOT=Path(__file__).resolve().parent.parent
OUT=ROOT/'bench/results/explore'
SCRATCH=Path('/tmp/webjit-explore/smoke')
CDP='http://127.0.0.1:19234'

class Handler(BaseHTTPRequestHandler):
    parallel_active=0
    parallel_peak=0
    parallel_lock=threading.Lock()
    def log_message(self,*args): pass
    def do_GET(self):
        if self.path.startswith('/parallel'):
            with self.parallel_lock:
                type(self).parallel_active+=1
                type(self).parallel_peak=max(type(self).parallel_peak,type(self).parallel_active)
            time.sleep(.4)
            with self.parallel_lock:type(self).parallel_active-=1
            mime,body='application/json',json.dumps({'path':self.path}).encode()
        elif self.path.startswith('/api'):
            mime, body='application/json',b'{"name":"Bread","price":5}'
        else:
            mime='text/html'
            body=b'''<nav><a href="/food">Food</a><a href="/books">Books</a><a href="/login">Sign in</a></nav>
            <form action="/search"><input type="search" name="q"></form>
            <main><a href="/item/1">Bread</a><a href="/item/2">Cake</a><a href="/item/3">Milk</a>
            <select name="sort" onchange="fetch('/api?sort='+this.value)"><option value="best">Best</option><option value="price">Price</option></select>
            <select name="condition" onchange="fetch('/api?condition='+this.value)"><option value="all">All</option><option value="new">New</option></select>
            <a href="/list?page=2">Next</a><a href="/cart">Buy</a></main><script>fetch('/api');fetch('/write',{method:'POST'})</script>'''
        self.send_response(200);self.send_header('Content-Type',mime);self.end_headers();self.wfile.write(body)

async def client_list():
    async with httpx.AsyncClient() as client: return (await client.get(CDP+'/json/list')).json()

async def check(origin):
    path=SCRATCH/'requests.jsonl'
    async with httpx.AsyncClient() as client:
        before={p['id'] for p in (await client.get(CDP+'/json/list')).json()}
        result=await crawl(origin,CDP,path,[],seconds=45)
        after={p['id'] for p in (await client.get(CDP+'/json/list')).json()}
    records=[json.loads(s) for s in path.read_text().splitlines()]
    print(json.dumps(dict(result,before=list(before),after=list(after))),flush=True)
    assert before<=after, 'closed an existing tab'
    assert result['owned_target'] not in after, 'owned tab cleanup failed'
    assert not any(p['url'].startswith(origin) for p in (await client_list())), 'exploration target remains'
    assert not result['errors'],result
    assert any('/search?q=' in r['request']['url'] for r in records), 'search was not submitted'
    assert any('/item/' in r['request']['url'] and r['response'].get('body') for r in records), 'no detail body'
    assert result['blocked_requests'], 'unsafe POST not blocked'
    assert all('/login' not in r['request']['url'] and '/cart' not in r['request']['url'] for r in records)
    assert result['pages_loaded']<=25 and result['seconds']<50
    from jit.live import LiveAnswer
    runner=LiveAnswer('fixture',origin,CDP,SCRATCH/'atlas',ROOT/'target/release/webjit',session='explore-parallel-smoke',audit=SCRATCH/'parallel-audit')
    runner.start=time.monotonic();runner.deadline=runner.start+30
    await runner.command(['open',origin],10)
    try:
        started=time.monotonic()
        sources=['import json\ndone(json.dumps(fetch('+repr(origin+'/parallel?tag='+str(i))+')))\n' for i in (1,2)]
        reads=await asyncio.gather(*(runner.execute(src,5) for src in sources))
        elapsed=time.monotonic()-started
        assert Handler.parallel_peak==2, 'browser reads did not overlap'
        assert 'tag=1' in str(reads[0]) and 'tag=2' in str(reads[1]), 'concurrent results mixed'
    finally: await runner.command(['close'],3)
    return dict(result,model_calls=0,record_count=len(records),preserved_existing_targets=True,parallel_reads={'peak':Handler.parallel_peak,'seconds':elapsed,'distinct_results':True})

def main():
    SCRATCH.mkdir(parents=True,exist_ok=True)
    server=ThreadingHTTPServer(('127.0.0.1',0),Handler)
    threading.Thread(target=server.serve_forever,daemon=True).start()
    browser=None
    try:
        try:httpx.get(CDP+'/json/version',timeout=1)
        except httpx.HTTPError:pass
        else:raise RuntimeError('scratch port occupied')
        with (SCRATCH/'browser.log').open('w') as log:
            browser=subprocess.Popen(['sh',str(OUT/'launch.sh')],stdout=log,stderr=subprocess.STDOUT,start_new_session=True)
            for _ in range(100):
                try:httpx.get(CDP+'/json/version',timeout=1);break
                except httpx.HTTPError:time.sleep(.1)
            else:raise RuntimeError('browser not ready')
            result=asyncio.run(check(f'http://127.0.0.1:{server.server_port}'))
            (OUT/'smoke.json').write_text(json.dumps(result,indent=2))
            print(json.dumps(result))
    finally:
        server.shutdown();server.server_close()
        if browser:
            try:os.killpg(browser.pid,signal.SIGTERM)
            except ProcessLookupError:pass
            try:browser.wait(timeout=10)
            except subprocess.TimeoutExpired:os.killpg(browser.pid,signal.SIGKILL);browser.wait()
if __name__=='__main__':main()
