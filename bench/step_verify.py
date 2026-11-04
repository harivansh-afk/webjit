"""Paired Easy-83 experiment; invokes the unmodified harness and judges."""
import json
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'bench/results/step-verify'

def main():
    os.chdir(ROOT)
    OUT.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, BDU_CDP='http://127.0.0.1:19236', BDU_SESSION='step-verify',
               BDU_NO_REGISTRY='1', BDU_SDK='0', BDU_VERIFY='0', BDU_LANG='dsl',
               BDU_PROMPT='whole', BDU_WARM='0', ANTHROPIC_MODEL='claude-sonnet-5-5')
    env['OPENAI_API_KEY'] = Path('/home/rathi/Documents/Git/computer-use/.openai-api-key').read_text().strip()
    for key in ['HARNESS_LOCK','BDU_ENGINE','BDU_BRIEF_SDK','BDU_BRIEF_DATA']:
        env.pop(key, None)
    tasks = json.loads((ROOT/'bench/omw-easy.json').read_text())
    judges = {}
    def judge(path):
        previous = judges.get(path)
        if previous is None or previous.poll() is not None:
            with path.with_suffix('.judge.log').open('a') as log:
                judges[path] = subprocess.Popen(['uv','run','--script','bench/judge.py',str(path)], env=env, stdout=log, stderr=subprocess.STDOUT)
    paths = []
    for repeat in (1,2):
        for mode in ('off','on'):
            paths.append(OUT/f'{mode}-r{repeat}.jsonl')
    for i,task in enumerate(tasks):
        for repeat in (1,2):
            order = ('off','on') if (i+repeat)%2 else ('on','off')
            for mode in order:
                path=OUT/f'{mode}-r{repeat}.jsonl'
                command=['uv','run','--script','bench/harness.py','--arms','bdu','--repeats','1',
                         '--tasks-file','bench/omw-easy.json','--tasks',task['id'],'--bdu',str(ROOT/'target/release/bdu'),'--results',str(path)]
                subprocess.run(command,env=dict(env,BDU_STEP_VERIFY=str(int(mode=='on'))),check=True)
        print(f'PAIRED {i+1}/{len(tasks)}',flush=True)
        if (i+1)%4==0:
            for path in paths: judge(path)
    for proc in judges.values(): proc.wait()
    for path in paths: judge(path)
    for proc in judges.values():
        if proc.wait(): raise RuntimeError('judge failed; inspect log')

if __name__=='__main__': main()
