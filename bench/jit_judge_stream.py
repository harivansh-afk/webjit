#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["anthropic>=0.79,<1"]
# ///
"""Apply bench/judge.py unchanged to arriving rows with four independent workers."""
import argparse
import concurrent.futures
import fcntl
import json
import os
import time
from pathlib import Path
import anthropic
from harness import read_results
from judge import judge_row


def grade(row):
    auth = ({'api_key': os.environ['ANTHROPIC_API_KEY'], 'auth_token': None}
            if os.environ.get('ANTHROPIC_API_KEY') else
            {'api_key': None, 'auth_token': os.environ.get('ANTHROPIC_AUTH_TOKEN')})
    with anthropic.Anthropic(**auth, max_retries=0, timeout=180) as client:
        return judge_row(row, client)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('results', type=Path)
    p.add_argument('--expected', type=int, required=True)
    args = p.parse_args()
    output = args.results.with_suffix('.judged.jsonl')
    key = lambda r: (r['task'], r['arm'], r['repeat'])
    with output.with_suffix('.lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        seen = {key(r) for r in read_results(output, repair=True)}
        with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
            pending = {}
            while len(seen) < args.expected:
                for row in read_results(args.results):
                    if key(row) not in seen and key(row) not in pending.values():
                        pending[pool.submit(grade, row)] = key(row)
                done, _ = concurrent.futures.wait(pending, timeout=1, return_when=concurrent.futures.FIRST_COMPLETED)
                for future in done:
                    row = future.result()
                    with output.open('a') as stream:
                        stream.write(json.dumps(row, ensure_ascii=False) + '\n')
                        stream.flush()
                        os.fsync(stream.fileno())
                    seen.add(pending.pop(future))
                    print(f'{len(seen)}/{args.expected} {row["task"]}: A={row["judge_a"]["verdict"]} B={row["judge_b"]["verdict"]}', flush=True)
                if not pending:
                    time.sleep(1)

if __name__ == '__main__':
    main()
