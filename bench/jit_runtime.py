#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["anthropic>=0.79,<1", "playwright>=1.50,<2", "selectolax>=1.0.2"]
# ///
"""Paired product-runtime comparison on the private 19230 browser, resumable."""
import json
import os
from pathlib import Path

os.environ.update(WEBJIT_CDP='http://127.0.0.1:19230', WEBJIT_SESSION='jit-runtime',
                  WEBJIT_PROMPT='whole-py', WEBJIT_VERIFY='1', WEBJIT_NO_REGISTRY='1')
os.environ['OPENAI_API_KEY'] = Path('/home/rathi/Documents/Git/computer-use/.openai-api-key').read_text().strip()
from harness import run_one, read_results

root = Path(__file__).resolve().parent.parent
output = root/'bench/results/jit-runtime.jsonl'
tasks = json.loads((root/'bench/jit-runtime-tasks.json').read_text())
seen = {(r['task'],r['arm'],r['repeat']) for r in read_results(output)}
for repeat in range(1, int(os.environ.get('WEBJIT_JIT_REPEATS', '1')) + 1):
    for index, task in enumerate(tasks):
        arms = ['sdk','ui'] if (index+repeat)%2 else ['ui','sdk']
        for arm in arms:
            if (task['id'],'webjit-'+arm,repeat) in seen: continue
            os.environ['WEBJIT_SDK'] = '1' if arm=='sdk' else '0'
            for key in ['WEBJIT_BRIEF_SDK','WEBJIT_BRIEF_DATA']:
                os.environ.pop(key,None)
                if arm=='sdk': os.environ[key]='1'
            row = run_one(task,'webjit',repeat,'claude-sonnet-5-5',root/'target/release/webjit',timeout_s=180)
            row['arm']='webjit-'+arm
            row['flags']={k:os.environ.get(k) for k in ['WEBJIT_PROMPT','WEBJIT_VERIFY','WEBJIT_SDK','WEBJIT_BRIEF_SDK','WEBJIT_BRIEF_DATA']}
            with output.open('a') as f:
                f.write(json.dumps(row,ensure_ascii=False)+'\n');f.flush();os.fsync(f.fileno())
            print(repeat,arm,task['id'],row.get('completed'),round(row['wall_s'],2),row.get('error',''),flush=True)
