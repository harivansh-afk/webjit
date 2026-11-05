"""Local CDP smoke: cold detail learning, PDF bytes/text, and owned-tab cleanup."""
import asyncio
import io
import json
import os
import signal
import subprocess
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import httpx
from pypdf import PdfWriter
from pypdf.generic import DictionaryObject, NameObject, DecodedStreamObject
from jit.detail_capture import capture
from jit.links import fetch_program, lift_document
from jit.live import LiveAnswer
ROOT=Path(__file__).resolve().parent.parent
OUT=ROOT/'bench/results/fire-rate'
SCRATCH=Path('/tmp/webjit-fire-rate/smoke')
CDP='http://127.0.0.1:19234'


def pdf_bytes():
    writer=PdfWriter(); page=writer.add_blank_page(width=300,height=200)
    font=DictionaryObject({NameObject('/Type'):NameObject('/Font'),NameObject('/Subtype'):NameObject('/Type1'),NameObject('/BaseFont'):NameObject('/Helvetica')})
    page[NameObject('/Resources')]=DictionaryObject({NameObject('/Font'):DictionaryObject({NameObject('/F1'):writer._add_object(font)})})
    stream=DecodedStreamObject(); stream.set_data(b'BT /F1 12 Tf 10 150 Td (Form 8843 tax year 2022) Tj ET')
    page[NameObject('/Contents')]=writer._add_object(stream)
    output=io.BytesIO();writer.write(output);return output.getvalue()


class Handler(BaseHTTPRequestHandler):
    def log_message(self,*args):pass
    def do_GET(self):
        if self.path=='/document.pdf': mime,body='application/pdf',pdf_bytes()
        elif self.path=='/api/detail':mime,body='application/json',b'{"ingredients":["flour","water"]}'
        elif self.path=='/recipe/1':mime,body='text/html',b'<main><h1>Bread</h1><p>Ingredients: flour, water.</p></main><script>fetch("/api/detail")</script>'
        else:mime,body='text/html',b'<main><a href="/recipe/1">Bread</a></main>'
        self.send_response(200);self.send_header('Content-Type',mime);self.send_header('Content-Length',str(len(body)));self.end_headers();self.wfile.write(body)


async def check(origin):
    SCRATCH.mkdir(parents=True,exist_ok=True)
    source=SCRATCH/'requests.jsonl'
    source.write_text(json.dumps(dict(origin=origin,page_url=origin+'/search',request=dict(url=origin+'/search',method='GET',resource_type='Document'),response=dict(status=200,mime='text/html',body='<main><a href="/recipe/1">Bread</a></main>')))+'\n')
    async with httpx.AsyncClient() as client:
        before={p['id'] for p in (await client.get(CDP+'/json/list')).json()}
        async def choose(records,goal,audit): return origin,origin+'/recipe/1'
        await capture(source,'Go to '+origin+'/search and find bread ingredients',CDP,chooser=choose)
        after={p['id'] for p in (await client.get(CDP+'/json/list')).json()}
    rows=[json.loads(s) for s in source.read_text().splitlines()]
    assert before==after, 'detail capture leaked or closed another target'
    assert any(r['request']['url']==origin+'/recipe/1' and r['response'].get('body') for r in rows)
    assert any(r['request']['url']==origin+'/api/detail' and 'flour' in (r['response'].get('body') or '') for r in rows)
    runner=LiveAnswer('Open Form 8843 for 2022',origin,CDP,SCRATCH/'atlas',ROOT/'target/release/webjit',session='fire-smoke',audit=SCRATCH/'audit')
    runner.start=time.monotonic();runner.deadline=runner.start+30
    await runner.command(['open',origin+'/search'],10)
    try:
        raw=await runner.execute(fetch_program(origin+'/document.pdf'),5)
        document=lift_document(raw)
        assert 'Form 8843 tax year 2022' in str(document['content'])
    finally:await runner.command(['close'],3)
    return dict(detail=json.loads(source.with_name('detail-capture.json').read_text()),preserved_existing_targets=True,pdf_text=document['content'],model_calls=0)


def main():
    server=ThreadingHTTPServer(('127.0.0.1',0),Handler)
    thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
    browser=None
    try:
        try:httpx.get(CDP+'/json/version',timeout=1)
        except httpx.HTTPError:pass
        else:raise RuntimeError('scratch port occupied')
        with (SCRATCH.parent/'smoke-browser.log').open('w') as log:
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
