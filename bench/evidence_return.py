#!/usr/bin/env -S uv run --script
"""Run the requested evidence-return gates; credentials are inherited, never serialized."""
import argparse
import json
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parent.parent
EXCLUDED = {"2c8ef01a92c71ba9ef2e59bb17eea2b3", "199be0b54a436daee74247971fc684ee"}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--round', default='initial', choices=['initial', 'retry'])
    args = parser.parse_args()
    dest = ROOT / 'bench/results/evidence-return'
    dest.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, ANTHROPIC_MODEL='claude-sonnet-5-5', WEBJIT_MODEL_FAST='claude-sonnet-5-5',
               WEBJIT_LANG='dsl', WEBJIT_PROMPT='whole', WEBJIT_NO_REGISTRY='1',
               WEBJIT_CDP='http://127.0.0.1:19222', WEBJIT_SESSION='evidence-return')
    for suite, source in [('mh', 'bench/omw-tasks.json'), ('easy31', 'bench/omw-easy-heldout-31.json')]:
        tasks = json.loads((ROOT / source).read_text())
        if suite == 'mh':
            tasks = [t for t in tasks if t['level'] in ['medium', 'hard'] and t['id'] not in EXCLUDED]
        assert len(tasks) == (18 if suite == 'mh' else 10)
        if args.round == 'retry':
            judged = [json.loads(s) for s in (dest / f'{suite}-initial.judged.jsonl').read_text().splitlines()]
            failed = {r['task'] for r in judged if not r['judge_a']['verdict'] or not r['judge_b']['verdict']}
            tasks = [t for t in tasks if t['id'] in failed]
        if not tasks:
            continue
        result = dest / f'{suite}-{args.round}.jsonl'
        command = ['flock', '/tmp/webjit-chrome-19222.lock', 'uv', 'run', '--script', 'bench/harness.py',
                   '--arms', 'webjit', '--repeats', '1', '--tasks-file', source,
                   '--tasks', ','.join(t['id'] for t in tasks), '--results', str(result),
                   '--webjit', str(ROOT / 'target/release/webjit')]
        if suite == 'mh':
            command += ['--levels', 'medium,hard']
        subprocess.run(command, cwd=ROOT, env=env, check=True)
        # No Chrome access: the judge may overlap another worker's locked browser run.
        subprocess.run(['uv', 'run', '--script', 'bench/judge.py', str(result)], cwd=ROOT, env=env, check=True)


if __name__ == '__main__':
    main()
