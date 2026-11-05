"""Inspect late navigation/native-command failures directly, without a model."""
import asyncio
import json
from pathlib import Path
from urllib.parse import urlsplit
import httpx
import websockets
from jit.collect import CDP

ROOT=Path(__file__).resolve().parent.parent
async def main():
    evidence=[]
    async with httpx.AsyncClient(timeout=15) as http:
        for host,path in [('umich.edu','/'),('www.theweathernetwork.com','/en')]:
            tab=(await http.put('http://127.0.0.1:19233/json/new?about:blank')).json()
            try:
                async with websockets.connect(tab['webSocketDebuggerUrl'],max_size=16*1024*1024) as ws:
                    cdp=CDP(ws);reader=asyncio.create_task(cdp.read())
                    for domain in ['Page','Network','Runtime','Log']:await cdp.call(domain+'.enable')
                    entry={'site':'https://'+host+path}
                    entry['navigation']=await cdp.call('Page.navigate',url=entry['site'])
                    for _ in range(100):
                        if await cdp.js('document.readyState')=='complete':break
                        await asyncio.sleep(.1)
                    entry['page_url']=await cdp.js('location.href')
                    entry['native']=[]
                    if host=='umich.edu':
                        endpoints=json.loads((Path.home()/'.local/share/webjit/atlas'/host/'endpoints.json').read_text())
                        for ep in endpoints:
                            if ep.get('function') not in ['detail_giving','other_content']:continue
                            q=ep['examples'][0];headers={}
                            for k,v in q.get('headers',{}).items():
                                key=k.lower()
                                if key.startswith(('sec-','proxy-')) or any(t in key for t in ['cookie','authorization','token','secret']) or key in ['origin','host','referer','user-agent','connection','content-length','accept-encoding','upgrade-insecure-requests'] or '<redacted>' in v:continue
                                headers[key]=v
                            args={'url':q['url'],'method':ep['method'],'headers':headers,'allowedOrigins':ep['observed_origins'],'pageOrigin':'https://umich.edu','allowWrite':False,'sendOrigin':q.get('resource_type')!='Document'}
                            ref=next((v for k,v in q.get('headers',{}).items() if k.lower()=='referer'),None)
                            if ref and urlsplit(ref).netloc==host:args['referrer']=ref
                            result={'function':ep['function'],'url':q['url']}
                            try:
                                response=await cdp.call('Agent.fetch',**args)
                                result.update(status=response['status'],body_bytes=len(response['body'].encode()))
                            except Exception as exc:result['error']=str(exc)
                            entry['native'].append(result)
                    events=[]
                    while not cdp.events.empty():
                        e=cdp.events.get_nowait()
                        if e.get('method')=='Network.loadingFailed':events.append(e)
                    entry['loadingFailed']=events
                    evidence.append(entry);reader.cancel()
            finally:await http.get('http://127.0.0.1:19233/json/close/'+tab['id'])
    (ROOT/'bench/results/fetch-fix/transport-probe.json').write_text(json.dumps(evidence,indent=2)+'\n')
    for entry in evidence:print(entry['site'],entry['navigation'],entry['page_url'],entry['native'])
if __name__=='__main__':asyncio.run(main())
