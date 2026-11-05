"""Record every page target while the current-main webjit planner performs a task."""
import asyncio
import base64
import json
import os
import shutil
import time
import uuid
from pathlib import Path
from urllib.parse import urlsplit
import httpx
import websockets
from .collect import LIMIT, headers

ACTION_SCRIPT = r"""(() => {
if(window.__jitInstalled)return;window.__jitInstalled=true;
for(const kind of ['click','input','change','submit','keydown'])
 document.addEventListener(kind,e=>{
  if(kind==='keydown'&&!['Enter','Tab','Escape'].includes(e.key))return;
  const el=e.target;
  const target=[el.tagName,el.getAttribute?.('role'),el.getAttribute?.('aria-label'),el.name,el.type==='password'?'':el.innerText?.slice(0,100)].filter(Boolean).join(' ');
  window.__jit_action(JSON.stringify({kind,target,key:e.key,page_url:location.href}));
 },true);
})()"""


class Recorder:
    def __init__(self, ws, origin):
        self.ws=ws;self.origin=origin;self.start=time.monotonic();self.id=0
        self.pending={};self.queue=asyncio.Queue();self.records=[];self.active={}
        self.targets={};self.actions=[];self.current={};self.jobs=set();self.errors=[]
        self.session=uuid.uuid4().hex

    def now(self):return round((time.monotonic()-self.start)*1000,2)

    def spawn(self, coro):
        task=asyncio.create_task(coro);self.jobs.add(task)
        def done(t):
            self.jobs.discard(t)
            if not t.cancelled() and t.exception():self.errors.append(str(t.exception()))
        task.add_done_callback(done)

    async def call(self, method, sid=None, **params):
        self.id+=1;mid=self.id
        f=asyncio.get_running_loop().create_future();self.pending[mid]=f
        msg=dict(id=mid,method=method,params=params)
        if sid:msg['sessionId']=sid
        await self.ws.send(json.dumps(msg))
        try:
            r=await asyncio.wait_for(f,20)
            if 'error' in r:raise RuntimeError(method+': '+str(r['error']))
            return r.get('result',{})
        finally:self.pending.pop(mid,None)

    async def read(self):
        async for raw in self.ws:
            msg=json.loads(raw)
            if 'id' in msg:
                f=self.pending.get(msg['id'])
                if f and not f.done():f.set_result(msg)
            else:await self.queue.put(msg)

    async def attach(self,sid,info):
        self.targets[sid]=info
        await self.call('Network.enable',sid,maxTotalBufferSize=100*LIMIT,maxResourceBufferSize=8*LIMIT,maxPostDataSize=LIMIT,enableDurableMessages=True)
        await self.call('Runtime.enable',sid)
        await self.call('Runtime.addBinding',sid,name='__jit_action')
        await self.call('Page.enable',sid)
        await self.call('Page.addScriptToEvaluateOnNewDocument',sid,source=ACTION_SCRIPT)
        # A newly attached paused frame may not have an execution context yet.
        # The new-document script installs the binding when that context exists.
        try:await self.call('Runtime.evaluate',sid,expression=ACTION_SCRIPT)
        except RuntimeError:pass
        if info['type']=='page':
            await self.call('Emulation.setDeviceMetricsOverride',sid,width=1280,height=900,deviceScaleFactor=1,mobile=False)
            await self.call('Emulation.setFocusEmulationEnabled',sid,enabled=True)
        await self.call('Target.setAutoAttach',sid,autoAttach=True,waitForDebuggerOnStart=True,flatten=True)
        await self.call('Runtime.runIfWaitingForDebugger',sid)

    async def body(self,sid,rid,r):
        resp=r['response']
        if not any(x in resp['mime'] for x in ('json','html')):return
        if resp['size']>=LIMIT and 'html' not in resp['mime']:return
        try:
            raw=await self.call('Network.getResponseBody',sid,requestId=rid)
            data=base64.b64decode(raw['body']) if raw.get('base64Encoded') else raw['body'].encode()
            resp['size']=len(data)
            if len(data)<LIMIT:resp.update(body=data.decode(errors='replace'),body_truncated=False)
            elif 'html' in resp['mime']:
                from .ssr import lift_html
                lifted=lift_html(data.decode(errors='replace'),r['request']['url'])
                if len(json.dumps(lifted).encode())<LIMIT:
                    resp.update(body_lifted=lifted,body_lifted_format='webjit-main-v1')
        except Exception as ex:resp['body_error']=str(ex)

    async def post_data(self,sid,rid,r):
        try:r['request']['post_data']=(await self.call('Network.getRequestPostData',sid,requestId=rid))['postData']
        except Exception as ex:r['request']['post_data_error']=str(ex)

    async def consume(self):
        while True:
            msg=await self.queue.get();name=msg['method'];p=msg.get('params',{});sid=msg.get('sessionId')
            rid=p.get('requestId');key=(sid,rid)
            if name=='Target.attachedToTarget':
                if p['targetInfo']['type'] in ('page','iframe'):
                    self.spawn(self.attach(p['sessionId'],p['targetInfo']))
                else:self.spawn(self.call('Runtime.runIfWaitingForDebugger',p['sessionId']))
            elif name=='Runtime.bindingCalled' and p.get('name')=='__jit_action':
                try:
                    a=json.loads(p['payload']);a.update(index=len(self.actions)+1,mark_ms=self.now(),target_id=self.targets.get(sid,{}).get('targetId'))
                    self.actions.append(a);self.current[sid]=a
                except ValueError:pass
            elif name=='Network.requestWillBeSent':
                if key in self.active and 'redirectResponse' in p:
                    rr=p['redirectResponse'];old=self.active[key]
                    old['response'].update(status=rr['status'],mime=rr.get('mimeType',''),headers=headers(rr.get('headers',{})))
                    old['timing']['finished_ms']=self.now()
                req=p['request']
                if p.get('type')=='Document':
                    a=dict(index=len(self.actions)+1,kind='navigate',target=req['url'],mark_ms=self.now(),target_id=self.targets.get(sid,{}).get('targetId'))
                    self.actions.append(a);self.current[sid]=a
                r=dict(session=self.session,origin=self.origin,page_url=p.get('documentURL',''),seq=len(self.records)+1,
                       target_id=self.targets.get(sid,{}).get('targetId'),action=self.current.get(sid),
                       request=dict(url=req['url'],method=req['method'],headers=headers(req.get('headers',{})),post_data=req.get('postData'),resource_type=p.get('type'),initiator=p.get('initiator',{}).get('type','other')),
                       response=dict(status=0,mime='',headers={},body=None,body_truncated=True,size=0),
                       timing=dict(started_ms=self.now(),finished_ms=None))
                self.records.append(r);self.active[key]=r
                if req.get('hasPostData') and 'postData' not in req:self.spawn(self.post_data(sid,rid,r))
            elif key in self.active:
                r=self.active[key]
                if name=='Network.responseReceived':
                    resp=p['response'];r['response'].update(status=resp['status'],mime=resp.get('mimeType',''),headers=headers(resp.get('headers',{})))
                elif name in ('Network.loadingFinished','Network.loadingFailed'):
                    r['timing']['finished_ms']=self.now();r['response']['size']=p.get('encodedDataLength',0)
                    if name.endswith('Finished'):self.spawn(self.body(sid,rid,r))
                    else:r['response']['error']=p.get('errorText')


async def collect_tasks(tasks_path,out,binary,only=None,timeout=300,max_calls=12):
    out=Path(out);out.mkdir(parents=True,exist_ok=True)
    tasks=[];seen=set()
    for t in json.loads(Path(tasks_path).read_text()):
        h=urlsplit(t['website']).hostname
        if h not in seen:tasks.append(t);seen.add(h)
        if len(tasks)==12:break
    env=dict(os.environ,WEBJIT_CDP='http://127.0.0.1:19226',WEBJIT_MODEL='claude-sonnet-5-5',WEBJIT_MODEL_FAST='claude-sonnet-5-5',ANTHROPIC_MODEL='claude-sonnet-5-5',WEBJIT_PROVIDER='anthropic',WEBJIT_NO_REGISTRY='1',WEBJIT_VIEWPORT='1280x900')
    async with httpx.AsyncClient(timeout=20) as http:
        for task in tasks:
            host=urlsplit(task['website']).hostname
            if only and host!=only:continue
            # Port 19226 is exclusively this job's scratch browser.
            for t in (await http.get(env['WEBJIT_CDP']+'/json/list')).json():
                if t['type']=='page' and t['url']!='about:blank':await http.get(env['WEBJIT_CDP']+'/json/close/'+t['id'])
            old=out/f'{host}.jsonl';backup=out/f'{host}.generic.jsonl'
            if old.exists() and not backup.exists():
                shutil.copy2(old,backup)
                ap=old.with_suffix('.actions.json')
                if ap.exists():shutil.copy2(ap,out/f'{host}.generic.actions.json')
            version=(await http.get(env['WEBJIT_CDP']+'/json/version')).json()
            async with websockets.connect(version['webSocketDebuggerUrl'],max_size=16*LIMIT) as ws:
                u=urlsplit(task['website']);rec=Recorder(ws,f'{u.scheme}://{u.netloc}')
                reader=asyncio.create_task(rec.read());consumer=asyncio.create_task(rec.consume())
                await rec.call('Target.setAutoAttach',autoAttach=True,waitForDebuggerOnStart=True,flatten=True,
                               filter=[{'type':'page','exclude':False},{'type':'iframe','exclude':False},{'exclude':True}])
                command=[str(Path(binary).resolve()),'--session','jit-task-'+host,'--json','run','--max-calls',str(max_calls),task['goal']]
                begin=time.monotonic();proc=await asyncio.create_subprocess_exec(*command,env=env,stdout=asyncio.subprocess.PIPE,stderr=asyncio.subprocess.PIPE)
                timed_out=False
                try:stdout,stderr=await asyncio.wait_for(proc.communicate(),timeout)
                except TimeoutError:
                    timed_out=True;proc.kill();stdout,stderr=await proc.communicate()
                # Drain outstanding response bodies; no extra browser actions.
                await asyncio.sleep(2)
                if rec.jobs:await asyncio.gather(*list(rec.jobs),return_exceptions=True)
                consumer.cancel();reader.cancel();await asyncio.gather(consumer,reader,return_exceptions=True)
            def redact(raw):
                text=raw.decode(errors='replace')
                for k in ('ANTHROPIC_API_KEY','ANTHROPIC_AUTH_TOKEN','ANTHROPIC_BASE_URL','OPENAI_API_KEY'):
                    v=env.get(k)
                    if v:text=text.replace(v,'<redacted>')
                return text
            stdout,stderr=redact(stdout),redact(stderr)
            try:result=json.loads(stdout)
            except ValueError:result={'error':'No JSON result','stdout':stdout}
            meta=dict(task=task,command=command,model='claude-sonnet-5-5',binary=str(Path(binary).resolve()),
                      elapsed_s=time.monotonic()-begin,exit_code=proc.returncode,timed_out=timed_out,result=result,
                      stderr=stderr,actions=rec.actions,target_count=len(rec.targets),recorder_errors=rec.errors)
            old.write_text(''.join(json.dumps(r)+'\n' for r in rec.records))
            (out/f'{host}.task.json').write_text(json.dumps(meta,indent=2))
            print(host,len(rec.records),'requests',len(rec.targets),'targets','success',result.get('success'),'timeout',timed_out,flush=True)
