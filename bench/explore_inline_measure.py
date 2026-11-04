"""Paired first-atlas visits, alternating task arms on the same owned browser."""
import hashlib
import json
import os
import signal
import socket
import subprocess
import time
import urllib.request
from pathlib import Path
ROOT=Path(__file__).resolve().parent.parent
OUT=ROOT/'bench/results/explore-inline'
SCRATCH=Path('/tmp/bdu-edp')
DEADLINE=float(os.environ['BDU_EXPERIMENT_DEADLINE'])
env=dict(os.environ, BDU_CDP='http://127.0.0.1:19234', BDU_ENGINE='agent',
    BDU_NO_REGISTRY='1', BDU_VERIFY='0', BDU_PROMPT='whole', BDU_LANG='dsl',
    BDU_JIT_PROJECT=str(ROOT/'jit'), BDU_WARM_FIRST='1', BDU_ATLAS='1', BDU_EXPLORE='1',
    ANTHROPIC_MODEL='claude-sonnet-5-5', WAYLAND_DISPLAY='wayland-1', XDG_RUNTIME_DIR='/run/user/1000')
env['OPENAI_API_KEY']=Path('/home/rathi/Documents/Git/computer-use/.openai-api-key').read_text().strip()
binary=ROOT/'target/release/bdu'
tasks=json.loads((ROOT/'bench/omw-easy.json').read_text())
manifest=dict(revision=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip(),
    binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(), model='claude-sonnet-5-5',
    judge='claude-opus-5-5', deadline=DEADLINE, order='alternating on/off per task; reverse in repeat 2', commands=[])
(OUT/'manifest.json').write_text(json.dumps(manifest,indent=2))
with socket.socket() as sock:
    sock.settimeout(.5)
    assert sock.connect_ex(('127.0.0.1',19234)) != 0, 'scratch port occupied'
browser=subprocess.Popen(['sh',str(OUT/'launch.sh')],env=env,stdout=(OUT/'browser.log').open('w'),stderr=subprocess.STDOUT,start_new_session=True)
judges=[]
try:
    for _ in range(100):
        try:
            urllib.request.urlopen(env['BDU_CDP']+'/json/version',timeout=1).close();break
        except Exception:time.sleep(.2)
    else:raise RuntimeError('browser unavailable')
    for repeat in (1,2):
        arm_env={}
        for arm in ('on','off'):
            name=f'{arm}-{repeat}'
            atlas=SCRATCH/name/'atlas';assert not atlas.exists();atlas.mkdir(parents=True)
            arm_env[arm]=dict(env, BDU_SESSION='edp-'+name, BDU_EXPLORE_INLINE=str(int(arm=='on')),
                BDU_ATLAS_DIR=str(atlas),BDU_ATLAS_WRITE_DIR=str(atlas),XDG_DATA_HOME=str(SCRATCH/name/'data'))
            output=OUT/(name+'.jsonl');assert not output.exists()
            judges.append(subprocess.Popen(['uv','run','bench/jit_judge_stream.py',str(output),'--expected','83'],
                env=arm_env[arm],stdout=(OUT/(name+'-judge.log')).open('w'),stderr=subprocess.STDOUT))
        for index,task in enumerate(tasks):
            for arm in (('on','off') if (index+repeat)%2 else ('off','on')):
                if time.time()>DEADLINE-120:raise TimeoutError('wall budget reserved for cleanup/report')
                name=f'{arm}-{repeat}'
                command=['uv','run','bench/harness.py','--arms','bdu','--repeats','1','--tasks-file','bench/omw-easy.json',
                    '--tasks',task['id'],'--bdu',str(binary),'--results',str(OUT/(name+'.jsonl'))]
                manifest['commands'].append(command)
                (OUT/'manifest.json').write_text(json.dumps(manifest,indent=2))
                with (OUT/(name+'-harness.log')).open('a') as log:
                    subprocess.run(command,env=arm_env[arm],stdout=log,stderr=subprocess.STDOUT,check=True,timeout=250)
                print(name,index+1,'/83',flush=True)
        print('PAIR COMPLETE',repeat,flush=True)
    for judge in judges:judge.wait(timeout=max(1,DEADLINE-time.time()-60))
finally:
    for judge in judges:
        if judge.poll() is None:judge.terminate()
    os.killpg(browser.pid,signal.SIGTERM)
    browser.wait(timeout=15)
