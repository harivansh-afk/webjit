"""Retry only malformed judge scores once; never rerun tasks or replace valid grades."""
import json
from pathlib import Path
from jit_judge_stream import grade
root=Path(__file__).resolve().parent/'results'
source=root/'jit-answer.judged.jsonl';out=root/'jit-answer.rejudged.jsonl'
seen={r['task'] for r in map(json.loads,out.open())} if out.exists() else set()
for row in map(json.loads,source.open()):
    failed=[k for k in ('judge_a','judge_b') if row[k]['status']=='ungraded']
    if not failed or row['task'] in seen:continue
    retry=grade(row);retry['retry_only']=failed
    with out.open('a') as f:f.write(json.dumps(retry,ensure_ascii=False)+'\n')
    print(row['task'],{k:retry[k]['status'] for k in failed},flush=True)
