#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["anthropic>=0.79,<1"]
# ///
"""Retry each malformed judge output once, preserving all original judgments."""
import json
from pathlib import Path
from jit_judge_stream import grade
root=Path(__file__).resolve().parent.parent
source=root/'bench/results/jit-runtime-pass2.judged.jsonl'
out=root/'bench/results/jit-runtime-pass2.rejudged.jsonl'
seen={(r['task'],r['repeat']) for r in map(json.loads,out.open())} if out.exists() else set()
for row in map(json.loads,source.open()):
    if (row['task'],row['repeat']) in seen:continue
    failed=[k for k in ['judge_a','judge_b'] if row.get(k,{}).get('status')=='ungraded']
    if not failed:continue
    retry=grade(row)
    retry['retry_only']=failed
    with out.open('a') as f:f.write(json.dumps(retry,ensure_ascii=False)+'\n')
    print(row['task'],row['repeat'],{k:retry[k]['status'] for k in failed},flush=True)
