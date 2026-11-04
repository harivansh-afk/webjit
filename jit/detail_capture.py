"""Learn one missing detail document in an owned background target after a UI run."""
import asyncio
import json
import re
from pathlib import Path
from urllib.parse import urlsplit
import httpx
import websockets
from .links import ranked_links
from .ssr import lift_html
from .task_collect import Recorder


def detail_link(records, goal):
    if not re.search(r'\b(price|rating|address|hours|ingredients|specs|cost|rules|cancellation)\b', goal, re.I): return None
    match = re.search(r'https?://[^\s]+', goal)
    if not match: return None
    u = urlsplit(match[0]); origin = f'{u.scheme}://{u.netloc}'
    visited = {r['request']['url'] for r in records if r['request'].get('resource_type') == 'Document'}
    allowed = {origin}
    for r in records:
        v = urlsplit(r['request']['url'])
        if v.scheme in ('http','https'): allowed.add(f'{v.scheme}://{v.netloc}')
    options = []
    for r in records:
        if r['response'].get('status') != 200: continue
        response = r['response']; body = response.get('body')
        try:
            if response.get('body_lifted'): rows = response['body_lifted']
            elif 'html' in response.get('mime','') and isinstance(body, str): rows = lift_html(body, r['request']['url'])
            elif 'json' in response.get('mime','') and body: rows = json.loads(body) if isinstance(body,str) else body
            else: continue
        except (ValueError, TypeError): continue
        options += ranked_links(rows, goal, r['request']['url'], allowed, limit=5)
    for link in sorted(options, key=lambda l: -l['score']):
        if link['url'] not in visited and not urlsplit(link['url']).path.lower().endswith('.pdf'):
            return origin, link['url']
    return None


async def capture(recording, goal, cdp):
    path = Path(recording)
    records = [json.loads(line) for line in path.read_text().splitlines() if line]
    selected = detail_link(records, goal)
    report = {'selected': selected, 'records': 0}
    if selected:
        origin, url = selected
        target = None; reader = consumer = None; rec = None
        try:
            async with asyncio.timeout(15):
                async with httpx.AsyncClient(timeout=3) as client:
                    version = (await client.get(cdp+'/json/version')).json()
                async with websockets.connect(version['webSocketDebuggerUrl'], max_size=16*1024*1024) as ws:
                    rec = Recorder(ws, origin)
                    reader = asyncio.create_task(rec.read()); consumer = asyncio.create_task(rec.consume())
                    try:
                        target = (await rec.call('Target.createTarget', url='about:blank', background=True))['targetId']
                        sid = (await rec.call('Target.attachToTarget', targetId=target, flatten=True))['sessionId']
                        # attachedToTarget dispatch installs Network before navigation.
                        for _ in range(100):
                            if sid in rec.targets: break
                            await asyncio.sleep(.01)
                        await rec.call('Network.enable', sid)
                        await rec.call('Page.navigate', sid, url=url)
                        await asyncio.sleep(3)
                        if rec.jobs: await asyncio.gather(*list(rec.jobs), return_exceptions=True)
                    finally:
                        if target: await rec.call('Target.closeTarget', targetId=target)
                        consumer.cancel(); reader.cancel()
                        await asyncio.gather(consumer, reader, return_exceptions=True)
            with path.open('a') as stream:
                for row in rec.records:
                    row['action'] = dict(kind='learn-detail', target=url, index=0, mark_ms=0)
                    stream.write(json.dumps(row)+'\n')
            report.update(records=len(rec.records), errors=rec.errors)
        except Exception as exc:
            report['error'] = type(exc).__name__+': '+str(exc)
            # A timeout can interrupt the WebSocket finally; close only our target.
            if target:
                try:
                    async with httpx.AsyncClient(timeout=3) as client: await client.get(cdp+'/json/close/'+target)
                except Exception as cleanup: report['cleanup_error'] = str(cleanup)
            for task in (reader, consumer):
                if task: task.cancel()
            if rec:
                for task in rec.jobs: task.cancel()
    path.with_name('detail-capture.json').write_text(json.dumps(report, indent=2))
