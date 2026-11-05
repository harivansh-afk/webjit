# /// script
# requires-python = ">=3.12"
# dependencies = ["anthropic>=0.79,<1", "playwright>=1.50,<2", "selectolax>=1.0.2"]
# ///
"""Stream rows through unchanged judge.judge_row, preserving every first verdict."""
import argparse
from concurrent.futures import ThreadPoolExecutor, wait, FIRST_COMPLETED
import json
import os
from pathlib import Path
import time
import anthropic
from judge import judge_row
from harness import read_results

p = argparse.ArgumentParser()
p.add_argument('results', type=Path)
p.add_argument('--expected', type=int, default=83)
a = p.parse_args()
output = a.results.with_suffix('.judged.jsonl')
seen = {r['task'] for r in read_results(output)}
auth = {'api_key': None, 'auth_token': os.environ.get('ANTHROPIC_AUTH_TOKEN')}
if os.environ.get('ANTHROPIC_API_KEY'):
    auth = {'api_key': os.environ['ANTHROPIC_API_KEY'], 'auth_token': None}

def grade(row):
    with anthropic.Anthropic(**auth, max_retries=0, timeout=180) as client:
        return judge_row(row, client)

with ThreadPoolExecutor(max_workers=4) as pool:
    pending = {}
    queued = set(seen)
    while len(seen) < a.expected:
        # A writer may currently be appending its last line. Never repair a live file.
        if a.results.exists():
            for line in a.results.read_text().splitlines():
                try: row = json.loads(line)
                except json.JSONDecodeError: continue
                if row['task'] not in queued:
                    pending[pool.submit(grade, row)] = row['task']
                    queued.add(row['task'])
        ready, _ = wait(pending, timeout=2, return_when=FIRST_COMPLETED) if pending else ([], [])
        for future in ready:
            task = pending.pop(future)
            judged = future.result()
            with output.open('a') as stream:
                stream.write(json.dumps(judged, ensure_ascii=False)+'\n')
                stream.flush(); os.fsync(stream.fileno())
            seen.add(task)
            print(f"{len(seen)}/{a.expected} {task} A={judged['judge_a']['verdict']} B={judged['judge_b']['verdict']}", flush=True)
        if not pending: time.sleep(2)
