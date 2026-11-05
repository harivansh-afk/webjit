"""Replay the 36 historical failed SDK calls, without models, observing CDP failures."""
import argparse
import asyncio
import json
import os
import time
from pathlib import Path
from urllib.parse import urlsplit
import httpx
import websockets
from jit.collect import CDP, headers
from jit.live import program

ROOT=Path(__file__).resolve().parent.parent
async def main():
    p=argparse.ArgumentParser();p.add_argument('--binary',required=True);p.add_argument('--output',required=True);p.add_argument('--recorded-page',action='store_true');a=p.parse_args()
    env=dict(os.environ,WEBJIT_CDP='http://127.0.0.1:19233',WEBJIT_SESSION='fetch-diagnose',WEBJIT_SDK='1',WEBJIT_NO_REGISTRY='1',WEBJIT_VERIFY='0')
    async def command(*args):
        proc=await asyncio.create_subprocess_exec(a.binary,'--json',*args,env=env,stdout=-1,stderr=-1)
        try:out,err=await asyncio.wait_for(proc.communicate(),25)
        except TimeoutError:proc.kill();await proc.communicate();return {'error':'timeout'}
        try:return json.loads(out)
        except ValueError:return {'error':err.decode()[-2000:]}
    async with httpx.AsyncClient() as http:
        async def targets():return (await http.get(env['WEBJIT_CDP']+'/json/list')).json()
        rows=[json.loads(l) for l in (ROOT/'bench/results/warm-first/answer.jsonl').read_text().splitlines()]
        output=Path(a.output);output.parent.mkdir(parents=True,exist_ok=True)
        for row in rows:
            failed=[c for c in row['calls'] if c.get('failure_class')=='fetch_or_origin']
            if not failed:continue
            old={t['id'] for t in await targets()}
            site=row['task_definition']['website']
            if a.recorded_page:
                es=json.loads((Path.home()/'.local/share/webjit/atlas'/urlsplit(site).hostname/'endpoints.json').read_text())
                docs=[q['url'] for e in es for q in e.get('examples',[]) if q.get('resource_type')=='Document' and q.get('method')=='GET' and urlsplit(q['url']).netloc==urlsplit(site).netloc]
                if docs:site=docs[0]
            nav=await command('open',site)
            ts=[t for t in await targets() if t['id'] not in old and t['type']=='page']
            if not ts:raise RuntimeError('No new owned tab: '+str(nav))
            atlas=Path.home()/'.local/share/webjit/atlas'/urlsplit(row['task_definition']['website']).hostname
            endpoints=json.loads((atlas/'endpoints.json').read_text())
            async with websockets.connect(ts[0]['webSocketDebuggerUrl'],max_size=16*1024*1024) as ws:
                cdp=CDP(ws);reader=asyncio.create_task(cdp.read())
                for domain in ('Network','Runtime','Log'):await cdp.call(domain+'.enable')
                for i,call in enumerate(failed):
                    while not cdp.events.empty():cdp.events.get_nowait()
                    page=await cdp.js('location.href')
                    path=Path('/tmp/webjit-fetch-fix/probe.py');path.write_text(program(call))
                    result=await command('program','--lang','py',str(path))
                    events=[]
                    while not cdp.events.empty():
                        event=cdp.events.get_nowait();method=event.get('method');v=event.get('params',{})
                        if method in ('Network.requestWillBeSent','Network.responseReceived','Network.loadingFailed','Log.entryAdded','Runtime.consoleAPICalled','Runtime.exceptionThrown'):
                            if method=='Network.requestWillBeSent':
                                q=v['request'];v={k:v[k] for k in ('requestId','documentURL','type','initiator') if k in v};v['request']={k:q[k] for k in ('url','method','postData') if k in q};v['request']['headers']=headers(q.get('headers',{}))
                            elif method=='Network.responseReceived':
                                r=v['response'];v={'requestId':v['requestId'],'response':{k:r[k] for k in ('url','status')},'headers':headers(r.get('headers',{}))}
                            events.append({'method':method,'params':v})
                    ep=next(e for e in endpoints if e['id']==call['id'])
                    record={'task':row['task'],'function':call['function'],'args':call['args'],'endpoint':call['id'],'page_url':page,'page_origin_recorded':ep.get('page_origin'),'examples':[{**q,'headers':headers(q.get('headers',{}))} for q in ep['examples']], 'result':result,'events':events}
                    with output.open('a') as f:f.write(json.dumps(record)+'\n')
                    failures=[v['params'] for v in events if v['method']=='Network.loadingFailed']
                    print(row['task'],call['function'],page,[(v.get('errorText'),v.get('corsErrorStatus'),v.get('blockedReason')) for v in failures],flush=True)
                reader.cancel()
            await command('close')
if __name__=='__main__':asyncio.run(main())
