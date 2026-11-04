"""Read-only follow-up for asynchronous target destruction on the owned browser."""
import asyncio
import json
import time
from pathlib import Path
from urllib.parse import urlsplit
import httpx
import websockets
ROOT=Path(__file__).resolve().parent.parent

async def main():
    async with httpx.AsyncClient(timeout=3) as client:
        version=(await client.get('http://127.0.0.1:19234/json/version')).json()
    async with websockets.connect(version['webSocketDebuggerUrl'],open_timeout=3) as ws:
        await ws.send(json.dumps({'id':1,'method':'Target.getTargets'}))
        async with asyncio.timeout(3):
            while True:
                reply=json.loads(await ws.recv())
                if reply.get('id')==1:break
    infos=reply['result']['targetInfos'];owned=set();attached=set()
    for pattern in ('*/atlas/*/exploration/*/crawl.json','*/atlas/*/explore.json'):
        for path in Path('/tmp/bdu-edp').glob(pattern):
            report=json.loads(path.read_text())
            if report.get('owned_target'):owned.add(report['owned_target'])
            attached.update(i for i in report.get('attached_targets',[]) if i)
    remaining=[{'id':t['targetId'],'opener':t.get('openerId'),'type':t['type']} for t in infos
               if t['targetId'] in owned|attached or (t.get('openerId') and t['openerId'] in owned|attached)]
    result={'checked_at':time.time(),'completed_crawl_roots':len(owned),
            'recorded_crawl_targets_or_direct_children_remaining':remaining,
            'active_pages':[{'id':t['targetId'],'opener':t.get('openerId'),'host':urlsplit(t.get('url','')).hostname}
                            for t in infos if t['type']=='page']}
    path=ROOT/'bench/results/explore-inline/cleanup-target-audit.json'
    path.write_text(json.dumps(result,indent=2))
    print('Recorded crawl targets or direct children remaining:',remaining)

if __name__=='__main__':asyncio.run(main())
