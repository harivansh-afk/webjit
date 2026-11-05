"""Frozen warm-first protocol, isolated port 19233 and independent repeat evidence."""
import argparse
import asyncio
import hashlib
import json
import os
import subprocess
import time
from pathlib import Path
from urllib.parse import urlsplit
from jit.live import LiveAnswer
from jit_answer import harness_row
ROOT=Path(__file__).resolve().parent.parent
OUT=ROOT/'bench/results/fetch-fix'

async def answer(repeat,env):
    binary=ROOT/'target/release/webjit';atlas=Path.home()/'.local/share/webjit/atlas'
    tasks=json.loads((ROOT/'bench/results/warm-first/answer-tasks.json').read_text())
    assert len(tasks)==38 and len({t['id'] for t in tasks})==38
    manifest={'binary_sha256':hashlib.sha256(binary.read_bytes()).hexdigest(),
              'git_revision':subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip(),
              'atlas_manifest':{str(p.relative_to(atlas)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(atlas.glob('*/*')) if p.is_file()}}
    name=f'answer-{repeat}';(OUT/(name+'-manifest.json')).write_text(json.dumps(manifest,indent=2))
    output=OUT/(name+'.jsonl');assert not output.exists(),output
    sessions={}
    try:
        for task in tasks:
            assert hashlib.sha256(binary.read_bytes()).hexdigest()==manifest['binary_sha256']
            for path,digest in manifest['atlas_manifest'].items():assert hashlib.sha256((atlas/path).read_bytes()).hexdigest()==digest
            host=urlsplit(task['website']).hostname
            runner=LiveAnswer(task['goal'],task['website'],env['WEBJIT_CDP'],atlas,binary,True,OUT/(name+'-audit')/task['id'],session=sessions.get(host),keep_session=True)
            result=await runner.run()
            if not any(e.startswith('navigation:') for e in result['errors']):sessions[host]=runner.session
            else:
                runner.deadline=time.monotonic()+2
                try:await runner.command(['close'],2)
                except Exception:pass
            row=harness_row(task,result,manifest);row['repeat']=repeat
            with output.open('a') as f:f.write(json.dumps(row,ensure_ascii=False)+'\n');f.flush();os.fsync(f.fileno())
            print(task['id'],result['p'],round(result['wall_s'],2),result['errors'],flush=True)
    finally:
        for session in sessions.values():
            runner.session=session;runner.env['WEBJIT_SESSION']=session;runner.deadline=time.monotonic()+2
            try:await runner.command(['close'],2)
            except Exception:pass

def main():
    p=argparse.ArgumentParser();p.add_argument('--phase',choices=['answer-1','answer-2','on'],required=True);a=p.parse_args()
    OUT.mkdir(parents=True,exist_ok=True)
    env={k:v for k,v in os.environ.items() if not k.startswith('WEBJIT_')}
    env.update(WEBJIT_CDP='http://127.0.0.1:19233',WEBJIT_SESSION='fetch-fix',WEBJIT_ENGINE='agent',WEBJIT_NO_REGISTRY='1',WEBJIT_VERIFY='0',WEBJIT_PROMPT='whole',WEBJIT_LANG='dsl',WEBJIT_JIT_PROJECT=str(ROOT/'jit'),WEBJIT_WARM_FIRST='1' if a.phase=='on' else '0',ANTHROPIC_MODEL='claude-sonnet-5-5',WAYLAND_DISPLAY='wayland-1',XDG_RUNTIME_DIR='/run/user/1000')
    env['OPENAI_API_KEY']=Path('/home/rathi/Documents/Git/computer-use/.openai-api-key').read_text().strip()
    os.environ.update(env)
    result=OUT/(a.phase+'.jsonl');assert not result.exists(),result
    command=['uv','run','bench/harness.py','--arms','webjit','--repeats','1','--tasks-file','bench/omw-easy.json','--webjit',str(ROOT/'target/release/webjit'),'--results',str(result)]
    with (OUT/(a.phase+'-judge.log')).open('w') as log:
        judge=subprocess.Popen(['uv','run','bench/jit_judge_stream.py',str(result),'--expected','83' if a.phase=='on' else '38'],cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
        try:
            if a.phase=='on':subprocess.run(command,cwd=ROOT,env=env,check=True)
            else:asyncio.run(answer(int(a.phase[-1]),env))
            if judge.wait()!=0:raise RuntimeError('judge failed')
        finally:
            if judge.poll() is None:judge.terminate();judge.wait()
if __name__=='__main__':main()
