"""Run the requested serial measurement on the exclusively owned port 19232.
uv run --no-project python bench/warm_first_measure.py
"""
import os
import argparse
import subprocess
from pathlib import Path

ROOT=Path(__file__).resolve().parent.parent
OUT=ROOT/'bench/results/warm-first'

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--phase',choices=['answer','off','on'])
    args=parser.parse_args()
    OUT.mkdir(parents=True,exist_ok=True)
    env={k:v for k,v in os.environ.items() if not k.startswith('WEBJIT_')}
    env.update(WEBJIT_CDP='http://127.0.0.1:19232', WEBJIT_SESSION='warm-first', WEBJIT_ENGINE='agent',
               WEBJIT_NO_REGISTRY='1', WEBJIT_VERIFY='0', WEBJIT_PROMPT='whole', WEBJIT_LANG='dsl',
               ANTHROPIC_MODEL='claude-sonnet-5-5', WAYLAND_DISPLAY='wayland-1', XDG_RUNTIME_DIR='/run/user/1000')
    env['OPENAI_API_KEY']=Path('/home/rathi/Documents/Git/computer-use/.openai-api-key').read_text().strip()
    for phase,n in [('answer',38),('off',83),('on',83)]:
        if args.phase and phase!=args.phase:continue
        env['WEBJIT_WARM_FIRST']='1' if phase=='on' else '0'
        result=OUT/(phase+'.jsonl')
        command=(['uv','run','--project','jit','python','bench/warm_first_answer.py'] if phase=='answer' else
                 ['uv','run','bench/harness.py','--arms','webjit','--repeats','1','--tasks-file','bench/omw-easy.json',
                  '--webjit',str(ROOT/'target/release/webjit'),'--results',str(result)])
        print('START',phase,flush=True)
        with (OUT/(phase+'.log')).open('a') as log, (OUT/(phase+'-judge.log')).open('a') as judge_log:
            judge=subprocess.Popen(['uv','run','bench/jit_judge_stream.py',str(result),'--expected',str(n)],cwd=ROOT,env=env,stdout=judge_log,stderr=subprocess.STDOUT)
            try:
                subprocess.run(command,cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
                if judge.wait()!=0:raise RuntimeError('judge failed: '+phase)
            finally:
                if judge.poll() is None:judge.terminate();judge.wait()
        print('DONE',phase,flush=True)

if __name__=='__main__':main()
