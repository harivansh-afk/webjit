"""Four warm-first repeats with one frozen source atlas and original harness/judges."""
import hashlib
import json
import os
import shutil
import signal
import subprocess
import time
import urllib.request
from pathlib import Path
ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT/'bench/results/fire-rate'
SCRATCH = Path('/tmp/webjit-fire-rate')
SOURCE = Path('/tmp/webjit-atlas-every-run/atlas')


def main():
    frozen = SCRATCH/'atlas'
    if not frozen.exists(): shutil.copytree(SOURCE, frozen, ignore=shutil.ignore_patterns('recordings','decisions','*.lock'))
    learned = SCRATCH/'learned-atlas'
    if not learned.exists(): shutil.copytree(frozen, learned)
    env = dict(os.environ)
    env.update(WEBJIT_CDP='http://127.0.0.1:19234', WEBJIT_SESSION='fire-rate', WEBJIT_ENGINE='agent',
        WEBJIT_NO_REGISTRY='1', WEBJIT_VERIFY='0', WEBJIT_PROMPT='whole', WEBJIT_LANG='dsl',
        WEBJIT_JIT_PROJECT=str(ROOT/'jit'), WEBJIT_WARM_FIRST='1', WEBJIT_ATLAS='1',
        WEBJIT_ATLAS_DIR=str(frozen), WEBJIT_ATLAS_WRITE_DIR=str(SCRATCH/'learned-atlas'),
        ANTHROPIC_MODEL='claude-sonnet-5-5', WAYLAND_DISPLAY='wayland-1', XDG_RUNTIME_DIR='/run/user/1000',
        XDG_DATA_HOME=str(SCRATCH/'data'))
    env['OPENAI_API_KEY'] = Path('/home/rathi/Documents/Git/computer-use/.openai-api-key').read_text().strip()
    binary = ROOT/'target/release/webjit'
    revision = subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip()
    digest = hashlib.sha256(binary.read_bytes()).hexdigest()
    atlas_hashes = {str(p.relative_to(frozen)):hashlib.sha256(p.read_bytes()).hexdigest() for p in frozen.glob('*/*') if p.is_file()}
    for phase, tasks, count in [(f'repeat-{i}',ROOT/'bench/omw-easy.json',83) for i in (1,2)] + [(f'heldout-{i}',ROOT/'bench/results/atlas-every-run/heldout-tasks.json',12) for i in (1,2)]:
        output = OUT/(phase+'.jsonl')
        if output.exists(): raise RuntimeError('Refusing to overwrite '+str(output))
        assert digest == hashlib.sha256(binary.read_bytes()).hexdigest()
        assert revision == subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip()
        command = ['uv','run','bench/harness.py','--arms','webjit','--repeats','1','--tasks-file',str(tasks),'--webjit',str(binary),'--results',str(output)]
        manifest = dict(revision=revision,binary_sha256=digest,command=command,atlas=str(frozen),atlas_source=str(SOURCE),atlas_manifest=atlas_hashes,
            jit_manifest={str(p.relative_to(ROOT)):hashlib.sha256(p.read_bytes()).hexdigest() for p in (ROOT/'jit').glob('*.py')},
            model='claude-sonnet-5-5',judge_model='claude-opus-5-5', candidate_budget_seconds=20)
        (OUT/(phase+'-manifest.json')).write_text(json.dumps(manifest,indent=2))
        # Never connect to an existing browser on our assigned scratch port.
        try:
            with urllib.request.urlopen(env['WEBJIT_CDP']+'/json/version',timeout=1): pass
        except Exception: pass
        else: raise RuntimeError('Port 19234 already occupied')
        if (SCRATCH/'profile').exists(): shutil.rmtree(SCRATCH/'profile')
        with (OUT/(phase+'-browser.log')).open('w') as blog, (OUT/(phase+'-judge.log')).open('w') as jlog:
            browser = subprocess.Popen(['sh',str(OUT/'launch.sh')],env=env,stdout=blog,stderr=subprocess.STDOUT,start_new_session=True)
            judge = None
            try:
                for _ in range(100):
                    try:
                        with urllib.request.urlopen(env['WEBJIT_CDP']+'/json/version',timeout=1): break
                    except Exception: time.sleep(.2)
                else: raise RuntimeError('browser did not start')
                judge = subprocess.Popen(['uv','run','bench/jit_judge_stream.py',str(output),'--expected',str(count)],cwd=ROOT,env=env,stdout=jlog,stderr=subprocess.STDOUT)
                subprocess.run(command,cwd=ROOT,env=env,check=True)
                if judge.wait(timeout=1800): raise RuntimeError('judge failed')
            finally:
                if judge and judge.poll() is None: judge.terminate(); judge.wait()
                try: os.killpg(browser.pid,signal.SIGTERM)
                except ProcessLookupError: pass
                try: browser.wait(timeout=10)
                except subprocess.TimeoutExpired: os.killpg(browser.pid,signal.SIGKILL); browser.wait()
        print('FINISHED '+phase,flush=True)

if __name__ == '__main__': main()
