# /// script
# requires-python = ">=3.12"
# dependencies = ["websockets>=15,<16"]
# ///
"""Model-free regression probes for native recovery and program host calls."""
import argparse
import fcntl
import json
import os
from pathlib import Path
import subprocess
import time
from urllib.parse import quote
from verify import Cdp

p=argparse.ArgumentParser()
p.add_argument('--binary', required=True)
p.add_argument('--output', type=Path, default=Path('chromium/results/executor-robust.json'))
a=p.parse_args()
lock=open('/tmp/webjit-chrome-19234.lock','a')
fcntl.flock(lock, fcntl.LOCK_EX)
c=Cdp('http://127.0.0.1:19234')
rows=[]

def fixture(html):
    target,session=c.tab('data:text/html,'+quote('<!doctype html><title>Recovery fixture</title>'+html))
    deadline=time.monotonic()+10
    while c.eval(session,'document.readyState')!='complete':
        assert time.monotonic()<deadline
        time.sleep(.02)
    front,_=c.tab('about:blank')
    c.call('Target.activateTarget',{'targetId':front})
    return session

def act(session,method='Agent.invoke',selector='#target',robust=True,node=None):
    response=c.call(method,{'nodeId':node or c.node(session,selector),'action':{'click':{},'robust':robust}},session)
    c.call('Agent.waitStable',{'timeoutMs':2000},session)
    response.pop('content',None)
    rows.append({'method':method,'response':response,'hidden':c.eval(session,'document.hidden')})
    return response

cover='<div id=cover style="position:fixed;inset:0;background:white;z-index:10">Overlay</div>'
try:
    for method in ['Agent.invoke','Agent.act']:
        s=fixture('<button id=target onclick="window.clicked=event.isTrusted">Covered</button>'+cover)
        r=act(s,method,robust=False)
        assert r['result']=='kTargetNodeInteractionPointObscured',r
        r=act(s,method)
        assert r['result']=='kOk' and r['effect']['obscured_bypassed'] and r['effect']['handler_fired'],r
        assert c.eval(s,'window.clicked') is True
        assert rows[-1]['hidden']
        s=fixture('<div id=parent onclick="window.clicked=event.isTrusted"><button id=target>Bubbled</button></div>'+cover)
        assert act(s,method)['effect']['handler_fired']
        assert c.eval(s,'window.clicked') is True
        s=fixture('<input id=target oninput="window.typedTrusted=event.isTrusted">'+cover)
        r=c.call(method, {'nodeId':c.node(s,'#target'), 'action':{'type':{'text':'covered typing','mode':'replace'},'robust':True}}, s)
        c.call('Agent.waitStable',{'timeoutMs':2000},s)
        r.pop('content',None)
        rows.append({'method':method,'typing_response':r})
        assert r['result']=='kOk' and r['effect']['obscured_bypassed'],r
        assert c.eval(s,"document.querySelector('#target').value")=='covered typing'
        assert c.eval(s,'window.typedTrusted') is True
        s=fixture('<input id=target onfocus="document.querySelector(\'#other\').focus()"><input id=other>'+cover)
        r=c.call(method, {'nodeId':c.node(s,'#target'), 'action':{'type':{'text':'must not leak','mode':'replace'},'robust':True}}, s)
        r.pop('content',None)
        rows.append({'method':method,'redirected_focus_response':r})
        assert r['result']!='kOk',r
        assert c.eval(s,"document.querySelector('#other').value")==''
        s=fixture('<a id=target href="#destination">Link</a>'+cover)
        assert act(s,method)['result']=='kOk'
        assert c.eval(s,'location.hash')=='#destination'
        s=fixture('<input id=target type=checkbox>'+cover)
        assert act(s,method)['result']=='kOk'
        assert c.eval(s,"document.querySelector('#target').checked") is True
        s=fixture('<button id=target onclick="window.clicked=event.isTrusted">Text node</button>')
        element=c.node(s,'#target')
        node=c.call('DOM.describeNode',{'backendNodeId':element,'depth':1},s)['node']['children'][0]['backendNodeId']
        assert act(s,method,node=node)['result']=='kOk'
        assert c.eval(s,'window.clicked') is True
        s=fixture('<div id=target>Inert</div>'+cover)
        r=act(s,method)
        assert r['result']!='kOk' and 'no_effect: true' in r['message'],r
        s=fixture('<button id=target disabled onclick="window.clicked=true">Disabled</button>'+cover)
        assert act(s,method)['result']=='kElementDisabled'
        assert c.eval(s,'window.clicked===undefined')
        s=fixture('<button id=target style="margin-top:4000px" onclick="window.clicked=event.isTrusted">Below fold</button>')
        assert act(s,method)['result']=='kOk'
        assert c.eval(s,'window.clicked') is True
        s=fixture('<button id=target onclick="window.clicked=event.isTrusted">Behind consent</button><div role=dialog style="position:fixed;inset:0;background:white;z-index:10">Cookies<button onclick="window.choice=\'accept\';this.parentNode.remove()">Accept</button><button onclick="window.choice=\'reject\';this.parentNode.remove()">Reject all</button></div>')
        r=act(s,method)
        assert r['result']=='kOk',r
        assert c.eval(s,'window.choice')=='reject'
        assert c.eval(s,'window.clicked') is True
        s=fixture('<button id=target onclick="window.clicked=event.isTrusted">Behind consent</button><div role=dialog style="position:fixed;inset:0;background:white;z-index:10">Cookies<button onclick="window.attempts=(window.attempts||0)+1">Reject all</button></div>')
        assert act(s,method)['effect']['obscured_bypassed']
        assert c.eval(s,'window.attempts')==1
        s=fixture('<button id=target onclick="window.clicked=event.isTrusted">Behind banner</button><div style="position:fixed;inset:0;background:white;z-index:10">Privacy<button onclick="window.choice=\'accept\';this.parentNode.remove()">Accept all</button></div>')
        assert act(s,method)['result']=='kOk'
        assert c.eval(s,'window.choice')=='accept'
        assert c.eval(s,'window.clicked') is True
        s=fixture('<button id=target onclick="window.clicked=true">Stale</button>')
        node=c.node(s,'#target');c.eval(s,"document.querySelector('#target').remove()")
        assert act(s,method,node=node)['result']!='kOk'
    env=dict(os.environ,WEBJIT_CDP='http://127.0.0.1:19234',WEBJIT_SESSION='executor-acceptance',WEBJIT_NO_REGISTRY='1',WEBJIT_ATLAS='0')
    url='data:text/html,'+quote('<button id=go onclick="this.textContent=\'Finished\'">Start</button>')
    subprocess.run([a.binary,'open',url],env=env,check=True,capture_output=True,text=True)
    program="refs = find('#go', by='css')\nassert len(refs) == 1\nclick(refs[0])\nwait(text='Finished', timeout=2)\ndone('Finished')"
    result=subprocess.run([a.binary,'--json','program','--lang','py'],input=program,env=env,capture_output=True,text=True,timeout=30)
    assert result.returncode==0,(result.stdout,result.stderr)
    value=json.loads(result.stdout)
    assert value.get('answer')=='Finished',value
    rows.append({'program_result':value})
    subprocess.run([a.binary,'close'],env=env,check=True,capture_output=True)
finally:
    c.close()
    a.output.parent.mkdir(parents=True,exist_ok=True)
    a.output.write_text(json.dumps(rows,indent=2)+'\n')
print(f'{len(rows)} probes passed')
