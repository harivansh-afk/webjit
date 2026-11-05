"""Three frozen-read repeats, accumulating writes, then two unseen-site visits."""
import argparse
import hashlib
import json
import os
import re
import shutil
import signal
import subprocess
import time
import tarfile
from pathlib import Path
from urllib.parse import urlsplit
ROOT=Path(__file__).resolve().parent.parent
OUT=ROOT/'bench/results/explore'
SCRATCH=Path('/tmp/webjit-explore')
ATLAS=SCRATCH/'atlas'


def compile_timings():
    result={}
    for path in (SCRATCH/'data/webjit/runs').glob('*/atlas.json'):
        log=path.with_name('atlas.log')
        batches=re.findall(r'batch \d+: (\d+) questions, [0-9.]+s, \$([0-9.]+)',log.read_text() if log.exists() else '')
        result[path.parent.name]=dict(completion_s=path.stat().st_mtime-path.with_name('requests.jsonl').stat().st_mtime,
                                      reports=json.loads(path.read_text()),label_logged_questions=sum(int(q) for q,_ in batches),
                                      label_logged_estimated_usd=sum(float(cost) for _,cost in batches))
    return result


def main():
    phases=['repeat-1','repeat-2','heldout-1','heldout-2','novel-1','novel-2','repeat-3']
    parser=argparse.ArgumentParser();parser.add_argument('--start',choices=phases,default='repeat-1');args=parser.parse_args()
    if args.start=='repeat-1':
        assert not ATLAS.exists(), 'Must start with an empty atlas directory'
        ATLAS.mkdir(parents=True)
    else:assert ATLAS.is_dir()
    end_time = float(os.environ.get('WEBJIT_EXPERIMENT_DEADLINE', time.time()+10800))
    env=dict(os.environ)
    env.update(WEBJIT_CDP='http://127.0.0.1:19234',WEBJIT_SESSION='explore',WEBJIT_ENGINE='agent',
               WEBJIT_NO_REGISTRY='1',WEBJIT_VERIFY='0',WEBJIT_PROMPT='whole',WEBJIT_LANG='dsl',
               WEBJIT_JIT_PROJECT=str(ROOT/'jit'),WEBJIT_WARM_FIRST='1',WEBJIT_ATLAS='1',WEBJIT_EXPLORE='1',
               WEBJIT_ATLAS_WRITE_DIR=str(ATLAS),ANTHROPIC_MODEL='claude-sonnet-5-5',
               WAYLAND_DISPLAY='wayland-1',XDG_RUNTIME_DIR='/run/user/1000',XDG_DATA_HOME=str(SCRATCH/'data'))
    env['OPENAI_API_KEY']=Path('/home/rathi/Documents/Git/computer-use/.openai-api-key').read_text().strip()
    binary=ROOT/'target/release/webjit'
    digest=hashlib.sha256(binary.read_bytes()).hexdigest()
    revision=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip()
    for name in phases:
        tasks = ROOT/'bench/omw-easy.json' if name.startswith('repeat') else ROOT/'bench/results/atlas-every-run/heldout-tasks.json' if name.startswith('heldout') else OUT/'novel-tasks.json'
        count = 83 if name.startswith('repeat') else 12 if name.startswith('heldout') else 8
        if phases.index(name)<phases.index(args.start):continue
        if time.time() >= end_time: break
        assert digest==hashlib.sha256(binary.read_bytes()).hexdigest()
        frozen=SCRATCH/(name+'-atlas')
        shutil.copytree(ATLAS,frozen,ignore=shutil.ignore_patterns('recordings','decisions','*.lock'))
        env['WEBJIT_ATLAS_DIR']=str(frozen)
        if name in ('heldout-1','novel-1'):
            hosts=[urlsplit(t['website']).hostname for t in json.loads(tasks.read_text())]
            seen={host:bool(json.loads((frozen/host/'endpoints.json').read_text())) if (frozen/host/'endpoints.json').exists() else False for host in hosts}
            (OUT/(name+'-novelty.json')).write_text(json.dumps(seen,indent=2))
            assert not any(seen.values()), 'Held-out site acquired prior observations'
        output=OUT/(name+'.jsonl');assert not output.exists()
        import socket
        with socket.socket() as sock:
            sock.settimeout(1)
            assert sock.connect_ex(('127.0.0.1',19234)) != 0, 'Scratch port occupied'
        command=['uv','run','bench/harness.py','--arms','webjit','--repeats','1','--tasks-file',str(tasks),'--webjit',str(binary),'--results',str(output)]
        manifest=dict(revision=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(),binary_sha256=digest,command=command,atlas=str(frozen),
                      jit_manifest={str(p.relative_to(ROOT)):hashlib.sha256(p.read_bytes()).hexdigest() for p in (ROOT/'jit').glob('*.py')},
                      atlas_manifest={str(p.relative_to(frozen)):hashlib.sha256(p.read_bytes()).hexdigest() for p in frozen.glob('*/*') if p.is_file()},
                      model='claude-sonnet-5-5',judge_model='claude-opus-5-5')
        (OUT/(name+'-manifest.json')).write_text(json.dumps(manifest,indent=2))
        # Same fresh profile policy on every repeat isolates atlas from browser cache.
        if (SCRATCH/'profile').exists(): shutil.rmtree(SCRATCH/'profile')
        with (OUT/(name+'-browser.log')).open('w') as blog, (OUT/(name+'-judge.log')).open('w') as jlog:
            browser=subprocess.Popen(['sh',str(OUT/'launch.sh')],env=env,stdout=blog,stderr=subprocess.STDOUT,start_new_session=True)
            judge=None
            try:
                import urllib.request
                for _ in range(100):
                    try:
                        with urllib.request.urlopen(env['WEBJIT_CDP']+'/json/version',timeout=1):break
                    except Exception:time.sleep(.2)
                else:raise RuntimeError('scratch browser did not start')
                judge=subprocess.Popen(['uv','run','bench/jit_judge_stream.py',str(output),'--expected',str(count)],cwd=ROOT,env=env,stdout=jlog,stderr=subprocess.STDOUT)
                task_process = subprocess.Popen(command,cwd=ROOT,env=env,start_new_session=True)
                try:
                    if task_process.wait(timeout=max(1,end_time-time.time())): raise RuntimeError('harness failed')
                except BaseException:
                    os.killpg(task_process.pid,signal.SIGTERM)
                    task_process.wait(timeout=10)
                    raise
                # Every persisted recording must finish compiling before the next snapshot.
                deadline=time.monotonic()+min(1800,max(1,end_time-time.time()))
                while True:
                    pending=[p for p in (SCRATCH/'data/webjit/runs').glob('*/requests.jsonl') if p.with_name('atlas.log').exists() and not p.with_name('atlas.json').exists()]
                    if not pending:break
                    if time.monotonic()>deadline:raise RuntimeError(f'{len(pending)} compilers unfinished')
                    time.sleep(2)
                # atlas.json precedes exploration; wait for the detached worker marker too.
                while any(p.with_name('atlas.log').exists() and not p.with_name('worker-done.json').exists() for p in (SCRATCH/'data/webjit/runs').glob('*/requests.jsonl')):
                    if time.monotonic()>deadline:raise RuntimeError('exploration workers unfinished')
                    time.sleep(2)
                if judge.wait(timeout=1800):raise RuntimeError('judge failed')
            finally:
                if judge and judge.poll() is None:judge.terminate();judge.wait()
                try:os.killpg(browser.pid,signal.SIGTERM)
                except ProcessLookupError:pass
                try:browser.wait(timeout=15)
                except subprocess.TimeoutExpired:
                    os.killpg(browser.pid,signal.SIGKILL);browser.wait()
        reports=[json.loads(p.read_text()) for p in (SCRATCH/'data/webjit/runs').glob('*/atlas.json')]
        (OUT/(name+'-compile.json')).write_text(json.dumps(reports,indent=2))
        timings=compile_timings()
        (OUT/(name+'-compile-timings.json')).write_text(json.dumps(timings,indent=2))
        (OUT/(name+'-exploration.json')).write_text(json.dumps({p.parent.name:json.loads(p.read_text()) for p in ATLAS.glob('*/explore.json')},indent=2))
        print('FINISHED '+name,flush=True)
    with tarfile.open(OUT/'atlas.tar.gz','w:gz') as archive:
        for path in sorted(ATLAS.rglob('*')):
            if path.is_file() and 'recordings' not in path.relative_to(ATLAS).parts and path.suffix!='.lock':
                archive.add(path,arcname=str(path.relative_to(ATLAS)))

if __name__=='__main__':main()
