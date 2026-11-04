"""Paired Easy-83 experiment; invokes the unmodified harness and judges."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'bench/results/step-verify-v2'

def main():
    global OUT
    parser = argparse.ArgumentParser()
    parser.add_argument('--output', type=Path, default=OUT)
    parser.add_argument('--limit', type=int, default=83)
    parser.add_argument('--mode', choices=['on', 'off', 'both'], default='both')
    parser.add_argument('--repeats', type=int, default=2)
    args = parser.parse_args()
    OUT = args.output.resolve()
    os.chdir(ROOT)
    OUT.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, BDU_CDP='http://127.0.0.1:19236', BDU_SESSION='step-verify',
               BDU_NO_REGISTRY='1', BDU_SDK='0', BDU_VERIFY='0', BDU_LANG='dsl',
               BDU_PROMPT='whole', BDU_WARM='0', ANTHROPIC_MODEL='claude-sonnet-5-5')
    env['OPENAI_API_KEY'] = Path('/home/rathi/Documents/Git/computer-use/.openai-api-key').read_text().strip()
    for key in ['HARNESS_LOCK','BDU_ENGINE','BDU_BRIEF_SDK','BDU_BRIEF_DATA']:
        env.pop(key, None)
    tasks = json.loads((ROOT/'bench/omw-easy.json').read_text())[:args.limit]
    modes = ('off','on') if args.mode == 'both' else (args.mode,)
    repeats = range(1,args.repeats+1)
    manifest = {
        'source_commit': subprocess.check_output(['git','rev-parse','HEAD'], text=True).strip(),
        'binary_sha256': hashlib.sha256((ROOT/'target/release/bdu').read_bytes()).hexdigest(),
        'harness_sha256': hashlib.sha256((ROOT/'bench/harness.py').read_bytes()).hexdigest(),
        'judge_sha256': hashlib.sha256((ROOT/'bench/judge.py').read_bytes()).hexdigest(),
        'tasks_sha256': hashlib.sha256((ROOT/'bench/omw-easy.json').read_bytes()).hexdigest(),
        'task_ids': [task['id'] for task in tasks], 'modes': modes, 'repeats': args.repeats,
        'cdp_port': 19236, 'profile': '/tmp/bdu-step-verify/profile',
        'agent': 'claude-sonnet-5-5', 'judges': 'claude-opus-5-5', 'planner_call_cap': 12,
    }
    manifest_path = OUT/'manifest.json'
    if manifest_path.exists():
        previous = json.loads(manifest_path.read_text())
        for key in ('binary_sha256','harness_sha256','judge_sha256','tasks_sha256','task_ids','repeats'):
            if previous[key] != manifest[key]:
                raise RuntimeError(f'{key} changed; use a new output directory')
        previous.setdefault('source_commits_by_mode', {mode: previous['source_commit'] for mode in previous['modes']})
        previous['modes'] = sorted(set(previous['modes']) | set(modes))
        previous['source_commits_by_mode'].update({mode: manifest['source_commit'] for mode in modes})
        manifest_path.write_text(json.dumps(previous, indent=2)+'\n')
    else:
        manifest['source_commits_by_mode'] = {mode: manifest['source_commit'] for mode in modes}
        manifest_path.write_text(json.dumps(manifest,indent=2)+'\n')
    judges = {}
    def judge(path):
        previous = judges.get(path)
        if previous is None or previous.poll() is not None:
            with path.with_suffix('.judge.log').open('a') as log:
                judges[path] = subprocess.Popen(['uv','run','--script','bench/judge.py',str(path)], env=env, stdout=log, stderr=subprocess.STDOUT)
    paths = []
    for repeat in repeats:
        for mode in modes:
            paths.append(OUT/f'{mode}-r{repeat}.jsonl')
    for i,task in enumerate(tasks):
        for repeat in repeats:
            order = modes if (i+repeat)%2 else tuple(reversed(modes))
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
