"""Token-free acceptance for Agent.fetch on the owned port 19233."""
import asyncio
import json
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import quote
import httpx
import websockets
from jit.collect import CDP

hits=[]
class Handler(BaseHTTPRequestHandler):
    def log_message(self,*args):pass
    def do_GET(self):self.handle_request()
    def do_HEAD(self):self.handle_request()
    def do_POST(self):self.handle_request()
    def handle_request(self):
        hits.append((self.server.server_port,self.path))
        if self.path=='/redirect':
            self.send_response(302);self.send_header('Location',other+'/json');self.end_headers();return
        raw=self.rfile.read(int(self.headers.get('Content-Length',0)))
        data=json.dumps({'cookie':self.headers.get('Cookie'),'app':self.headers.get('X-App'),'origin':self.headers.get('Origin'),'referrer':self.headers.get('Referer'),'method':self.command,'body':raw.decode()}).encode()
        if self.path=='/large':data=b'x'*(4*1024*1024+1)
        self.send_response(200);self.send_header('Content-Type','text/html' if self.path=='/page' else 'application/json');self.send_header('Set-Cookie','fetch_fixture=browser; SameSite=Lax');self.send_header('Content-Length',str(len(data)));self.end_headers()
        if self.command!='HEAD':
            try:self.wfile.write(data)
            except (BrokenPipeError,ConnectionResetError):pass

async def main():
    async with httpx.AsyncClient() as http:
        tab=(await http.put('http://127.0.0.1:19233/json/new?'+quote(root+'/page',safe=''))).json()
        try:
            async with websockets.connect(tab['webSocketDebuggerUrl']) as ws:
                cdp=CDP(ws);reader=asyncio.create_task(cdp.read())
                await cdp.call('Page.enable');await cdp.call('Runtime.enable')
                for _ in range(50):
                    if await cdp.js('document.readyState')=='complete':break
                    await asyncio.sleep(.1)
                assert (await cdp.call('Agent.getCapabilities'))['supportsFetch']
                async def fetch(url,**extra):
                    args=dict(url=url,method='GET',headers={'X-App':'recorded'},allowedOrigins=[root,other],pageOrigin=root,allowWrite=False)
                    args.update(extra);return await cdp.call('Agent.fetch',**args)
                async def refuses(url,**extra):
                    try:await fetch(url,**extra)
                    except RuntimeError:return
                    raise AssertionError('request should fail: '+url)
                js=await cdp.call('Runtime.evaluate',expression=f'fetch({json.dumps(other+"/json")}).then(()=>"unexpected",()=>"cors")',awaitPromise=True,returnByValue=True)
                assert js['result']['value']=='cors'
                response=await fetch(other+'/json');body=json.loads(response['body'])
                assert response['status']==200 and body['cookie']=='fetch_fixture=browser' and body['app']=='recorded',body
                assert body['origin']==root and body['referrer']==root+'/',body
                assert json.loads((await fetch(other+'/json',sendOrigin=False))['body'])['origin'] is None
                assert all('cookie' not in k.lower() for k in response['headers'])
                n=len(hits);await refuses(other+'/denied',allowedOrigins=[root]);assert len(hits)==n
                n=sum(p=='/json' and port==server2.server_port for port,p in hits)
                await refuses(root+'/redirect',allowedOrigins=[root])
                assert sum(p=='/json' and port==server2.server_port for port,p in hits)==n
                assert (await fetch(root+'/redirect'))['status']==200
                await refuses(root+'/json',pageOrigin='https://wrong.test')
                await refuses(root+'/json',headers={'Authorization':'recorded-secret'})
                await refuses(root+'/json',method='POST',body='{}')
                result=await fetch(root+'/json',method='POST',body='{"read":true}',allowWrite=True,headers={'content-type':'application/json'})
                assert json.loads(result['body'])['body']=='{"read":true}'
                assert (await fetch(root+'/json',method='HEAD'))['body']==''
                await refuses(root+'/large')
                reader.cancel()
                print(json.dumps({'passed':True,'checks':['CORS contrast','browser cookies','recorded headers','origin/referrer','secret response filtering','unobserved origin no transmission','denied redirect no transmission','allowed redirect','page origin','secret input rejection','write opt-in','JSON POST','HEAD','4 MiB body bound']}))
        finally:await http.get('http://127.0.0.1:19233/json/close/'+tab['id'])
server1=ThreadingHTTPServer(('127.0.0.1',0),Handler);server2=ThreadingHTTPServer(('127.0.0.1',0),Handler)
root=f'http://127.0.0.1:{server1.server_port}';other=f'http://127.0.0.1:{server2.server_port}'
for server in (server1,server2):threading.Thread(target=server.serve_forever,daemon=True).start()
try:asyncio.run(main())
finally:
    for server in (server1,server2):server.shutdown();server.server_close()
