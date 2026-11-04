"""Owned CDP collector; no shared browser connections or model-driven actions."""
import asyncio
import base64
import json
import time
import uuid
from pathlib import Path
from urllib.parse import urlsplit

import httpx
import websockets

LIMIT = 1024 * 1024
TERMS = ['baggage allowance', 'gluten-free chocolate chip cookies', 'UM-Dearborn',
         'Bitcoin', 'Las Vegas', 'Calgary', 'fever', 'Alpine Ridge', 'electricians',
         'New York City', 'optometrists', 'Samsung']


def headers(values):
    return {k: '<redacted>' if any(s in k.lower() for s in
            ('cookie', 'authorization', 'token', 'api-key', 'secret')) else v
            for k, v in values.items()}


class CDP:
    def __init__(self, ws):
        self.ws, self.seq, self.pending = ws, 0, {}
        self.events = asyncio.Queue()

    async def read(self):
        async for raw in self.ws:
            msg = json.loads(raw)
            if 'id' in msg:
                future = self.pending.pop(msg['id'], None)
                if future and not future.done():
                    future.set_result(msg)
            else:
                await self.events.put(msg)

    async def call(self, method, /, **params):
        self.seq += 1
        future = asyncio.get_running_loop().create_future()
        self.pending[self.seq] = future
        await self.ws.send(json.dumps(dict(id=self.seq, method=method, params=params)))
        result = await asyncio.wait_for(future, 20)
        if 'error' in result:
            raise RuntimeError(str(result['error']))
        return result.get('result', {})

    async def js(self, expression):
        r = await self.call('Runtime.evaluate', expression=expression, returnByValue=True)
        if 'exceptionDetails' in r:
            raise RuntimeError(str(r['exceptionDetails']))
        return r.get('result', {}).get('value')


async def collect_site(cdp, task, term, out):
    start = time.monotonic()
    now = lambda: round((time.monotonic() - start) * 1000, 2)
    origin = '{0.scheme}://{0.netloc}'.format(urlsplit(task['website']))
    records, active, jobs, actions = [], {}, set(), []
    action = None
    session = uuid.uuid4().hex

    async def body(rid, record):
        response = record['response']
        if response['size'] < LIMIT and any(x in response['mime'] for x in ('json', 'html')):
            try:
                result = await cdp.call('Network.getResponseBody', requestId=rid)
                raw = result.get('body', '')
                data = base64.b64decode(raw) if result.get('base64Encoded') else raw.encode()
                response['size'] = len(data)
                if len(data) < LIMIT:
                    response.update(body=data.decode('utf-8', errors='replace'), body_truncated=False)
            except Exception as e:
                response['body_error'] = str(e)

    async def consume():
        while True:
            event = await cdp.events.get()
            p = event.get('params', {})
            rid = p.get('requestId')
            name = event.get('method')
            if name == 'Network.requestWillBeSent':
                req = p['request']
                if rid in active and 'redirectResponse' in p:
                    rr = p['redirectResponse']
                    active[rid]['response'].update(status=rr['status'], headers=headers(rr.get('headers', {})), mime=rr.get('mimeType', ''))
                    active[rid]['timing']['finished_ms'] = now()
                rec = dict(session=session, origin=origin, page_url=p.get('documentURL', ''),
                           seq=len(records)+1, action=action.copy() if action else None,
                           request=dict(url=req['url'], method=req['method'], headers=headers(req.get('headers', {})),
                                        post_data=req.get('postData'), resource_type=p.get('type'),
                                        initiator=p.get('initiator', {}).get('type', 'other')),
                           response=dict(status=0, mime='', headers={}, body=None, body_truncated=True, size=0),
                           timing=dict(started_ms=now(), finished_ms=None))
                records.append(rec)
                active[rid] = rec
            elif rid in active:
                rec = active[rid]
                if name == 'Network.responseReceived':
                    resp = p['response']
                    rec['response'].update(status=resp['status'], mime=resp.get('mimeType', ''), headers=headers(resp.get('headers', {})))
                elif name in ('Network.loadingFinished', 'Network.loadingFailed'):
                    rec['timing']['finished_ms'] = now()
                    rec['response']['size'] = p.get('encodedDataLength', 0)
                    if name.endswith('Finished'):
                        job = asyncio.create_task(body(rid, rec))
                        jobs.add(job)
                        job.add_done_callback(jobs.discard)
                    else:
                        rec['response']['error'] = p.get('errorText')

    consumer = asyncio.create_task(consume())
    async def mark(index, kind, target):
        nonlocal action
        action = dict(index=index, kind=kind, target=target, mark_ms=now())
        actions.append(dict(action=action.copy(), success=False))

    try:
        await cdp.call('Network.enable', maxTotalBufferSize=100*LIMIT, maxResourceBufferSize=2*LIMIT, maxPostDataSize=LIMIT)
        await cdp.call('Page.enable')
        await cdp.call('Emulation.setDeviceMetricsOverride',width=1280,height=900,deviceScaleFactor=1,mobile=False)
        await cdp.call('Emulation.setFocusEmulationEnabled', enabled=True)
        await cdp.call('Page.bringToFront')
        await mark(1, 'navigate', task['website'])
        await cdp.call('Page.navigate', url=task['website'])
        await asyncio.sleep(10)
        actions[-1].update(success=True, page_url=await cdp.js('location.href'))
        # Dismiss cookie overlays before locating the actual search input.
        await cdp.js("""(() => {const els=[...document.querySelectorAll('button,[role=button]')];
        const e=els.find(e=>/^(reject all|decline all|accept all cookies|accept all|accept|i agree|agree and continue)$/i.test(e.innerText.trim())&&e.getBoundingClientRect().width);if(e)e.click();})()""")
        await asyncio.sleep(1)
        await mark(2, 'search', term)
        # Only actual rendered controls; typing and submission use trusted CDP Input.
        find = """(() => {const visible=e=>{const r=e.getBoundingClientRect();return r.width>2&&r.height>2&&!e.disabled};
        let e=[...document.querySelectorAll('input,textarea,[role=searchbox],[role=combobox]')].find(e=>visible(e)&&
          (e.type==='search'||/search|query|keyword/i.test([e.name,e.id,e.placeholder,e.className,e.getAttribute('aria-label')].join(' '))));
        if(!e)return null;e.scrollIntoView({block:'center',behavior:'instant'});e.focus();const r=e.getBoundingClientRect();return {placeholder:e.placeholder,name:e.name,x:r.x+r.width/2,y:r.y+r.height/2};})()"""
        box = await cdp.js(find)
        if not box:
            # Reveal a search control if the site hides its input behind a search button.
            await cdp.js("""(() => {let e=[...document.querySelectorAll('button,[role=button]')].find(e=>
            /search/i.test(e.innerText+' '+e.getAttribute('aria-label'))&&e.getBoundingClientRect().width);if(e)e.click();})()""")
            await asyncio.sleep(2)
            box = await cdp.js(find)
        if box:
            for typ in ('mousePressed','mouseReleased'):
                await cdp.call('Input.dispatchMouseEvent',type=typ,x=box['x'],y=box['y'],button='left',clickCount=1)
            await cdp.call('Input.dispatchKeyEvent', type='keyDown', key='a', code='KeyA', modifiers=2, windowsVirtualKeyCode=65)
            await cdp.call('Input.dispatchKeyEvent', type='keyUp', key='a', code='KeyA', modifiers=0, windowsVirtualKeyCode=65)
            await cdp.call('Input.insertText', text=term)
            actions[-1]['typed_value'] = await cdp.js('document.activeElement.value')
            await asyncio.sleep(2)
            await cdp.call('Input.dispatchKeyEvent', type='keyDown', key='Enter', code='Enter', windowsVirtualKeyCode=13, text='\r', unmodifiedText='\r')
            await cdp.call('Input.dispatchKeyEvent', type='keyUp', key='Enter', code='Enter', windowsVirtualKeyCode=13)
            await asyncio.sleep(8)
            actions[-1].update(success=True, box=box, page_url=await cdp.js('location.href'))
        else:
            actions[-1]['error'] = 'No visible search input'
        actions[-1]['page_text'] = (await cdp.js('document.body.innerText') or '')[:10000]
        await mark(3, 'click', 'first search result')
        if box:
            result = await cdp.js("const term="+json.dumps(term)+";"+"""(() => {const scope=document.body;
            const links=[...scope.querySelectorAll('a[href]')].filter(e=>e.getBoundingClientRect().width&&e.innerText.trim().length>5&&
            !e.closest('header,nav,footer')&&/^https?:/.test(e.href)&&e.href!==location.href);
            const words=term.toLowerCase().split(/ +/);
            const e=links.find(e=>words.some(w=>w.length>3&&e.innerText.toLowerCase().includes(w)))||links.find(e=>/result|search-result/i.test(e.parentElement.className));
            if(!e)return null;e.target='_self';const r=e.getBoundingClientRect();e.scrollIntoView({block:'center',behavior:'instant'});
            const b=e.getBoundingClientRect();return {url:e.href,text:e.innerText.slice(0,200),x:b.x+b.width/2,y:b.y+b.height/2};})()""")
            if result:
                for typ in ('mousePressed', 'mouseReleased'):
                    await cdp.call('Input.dispatchMouseEvent', type=typ, x=result['x'], y=result['y'], button='left', clickCount=1)
                await asyncio.sleep(7)
                actions[-1].update(success=True, result=result, page_url=await cdp.js('location.href'))
            else:
                actions[-1]['error'] = 'No identifiable search result link'
        else:
            actions[-1]['error'] = 'Search unavailable; no result to click'
    except Exception as e:
        actions[-1]['error'] = str(e)
    finally:
        await asyncio.sleep(1)
        consumer.cancel()
        await asyncio.gather(consumer, return_exceptions=True)
        if jobs:
            await asyncio.gather(*jobs, return_exceptions=True)
        host = urlsplit(task['website']).hostname
        out.mkdir(parents=True, exist_ok=True)
        (out / f'{host}.jsonl').write_text(''.join(json.dumps(r)+'\n' for r in records))
        (out / f'{host}.actions.json').write_text(json.dumps(dict(task=task, term=term, actions=actions), indent=2))
        print(host, len(records), [(x['action']['kind'], x['success']) for x in actions], flush=True)


async def collect(tasks_path, out, only=None):
    tasks, seen = [], set()
    for task in json.loads(Path(tasks_path).read_text()):
        host = urlsplit(task['website']).hostname
        if host not in seen:
            tasks.append(task)
            seen.add(host)
        if len(tasks) == 12:
            break
    async with httpx.AsyncClient() as http:
        for task, term in zip(tasks, TERMS):
            if only and urlsplit(task['website']).hostname != only:
                continue
            tab = (await http.put('http://127.0.0.1:19226/json/new?about:blank')).json()
            try:
                async with websockets.connect(tab['webSocketDebuggerUrl'], max_size=16*LIMIT) as ws:
                    cdp = CDP(ws)
                    reader = asyncio.create_task(cdp.read())
                    try:
                        await collect_site(cdp, task, term, Path(out))
                    finally:
                        reader.cancel()
                        await asyncio.gather(reader, return_exceptions=True)
            finally:
                await http.get(f"http://127.0.0.1:19226/json/close/{tab['id']}")
