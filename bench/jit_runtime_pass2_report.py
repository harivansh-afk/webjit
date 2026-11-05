#!/usr/bin/env -S uv run --script
"""Summarize paired product-runtime runs, retaining failures in denominators."""
from result_compat import loads as load_result_json
import json
import re
import statistics
from collections import Counter
from pathlib import Path

root=Path(__file__).resolve().parent.parent
raw=[load_result_json(s) for s in (root/'bench/results/jit-runtime.jsonl').open() if s.strip()]
raw=[r for r in raw if r['arm']=='webjit-ui']+[load_result_json(s) for s in (root/'bench/results/jit-runtime-pass2.jsonl').open() if s.strip()]
judged=[load_result_json(s) for s in (root/'bench/results/jit-runtime.judged.jsonl').open() if s.strip()]
judged=[r for r in judged if r['arm']=='webjit-ui']+[load_result_json(s) for s in (root/'bench/results/jit-runtime-pass2.judged.jsonl').open() if s.strip()]
retry_path=root/'bench/results/jit-runtime-pass2.rejudged.jsonl'
if retry_path.exists():
    retries={(r['task'],r['arm'],r['repeat']):r for r in map(load_result_json,retry_path.open())}
    for row in judged:
        retry=retries.get((row['task'],row['arm'],row['repeat']))
        if retry:
            for k in retry['retry_only']:
                assert row[k]['status']=='ungraded'
                row[k]=retry[k]
index={(r['task'],r['arm'],r['repeat']):r for r in judged}
subset=set(load_result_json((root/'bench/jit-runtime-answerable.json').read_text()))
print('| Scope | Arm | n | Judge A | Judge B | Median wall s | Calls | Tokens | SDK attempts (runs) | Routing selected (referenced) |')
print('|---|---|---:|---:|---:|---:|---:|---:|---:|---:|')
for scope in ['32 atlas tasks','8 compiler-answerable']:
    for arm in ['webjit-ui','webjit-sdk']:
        rows=[r for r in raw if r['arm']==arm and (scope.startswith('32') or r['task'] in subset)]
        if not rows: continue
        mark = '≥' if any('webjit' not in r for r in rows) else ''
        sdk_mark = mark if arm == 'webjit-sdk' else ''
        scores=[]
        for which in ['judge_a','judge_b']:
            scores.append(sum(index.get((r['task'],r['arm'],r['repeat']),{}).get(which,{}).get('verdict',False) for r in rows))
        sdk=[r.get('webjit',{}).get('sdk_invoked',0) for r in rows]
        routed=[r for r in rows if r.get('webjit',{}).get('routing')]
        hits=sum(any(re.search(r'\bsite\.'+re.escape(r['webjit']['routing']['function'])+r'\s*\(',p) for p in r.get('action_history',[])) for r in routed)
        print(f"| {scope} | {arm} | {len(rows)} | {scores[0]}/{len(rows)} | {scores[1]}/{len(rows)} | {statistics.median(r['wall_s'] for r in rows):.2f} | {mark}{sum(r.get('model_calls',0) for r in rows)} | {mark}{sum(r.get('input_tokens',0)+r.get('output_tokens',0) for r in rows):,} | {sdk_mark}{sum(sdk)} ({sdk_mark}{sum(n>0 for n in sdk)}) | {sdk_mark}{len(routed)} ({sdk_mark}{hits}) |")
print('\nFailures:')
for arm in ['webjit-ui','webjit-sdk']:
    rows=[r for r in raw if r['arm']==arm]
    errors=Counter((r.get('error') or '').split(':')[0] for r in rows if r.get('error'))
    print(arm, 'records',len(rows),'errors',dict(errors),'incomplete',sum(not r.get('completed') for r in rows),'missing final metrics',sum('webjit' not in r for r in rows))
    reasons=Counter()
    for r in rows:
        for d in r.get('webjit',{}).get('deopts',[]):
            reason=str(d)
            for label in ['SDK schema mismatch','Failed to fetch','Unproven requirements','Ungrounded','No requirements','verifier:']:
                if label in reason: reasons[label]+=1
    print('deopts',dict(reasons))
print('\nPer-task outcomes (Judge B passes / repeats):\n')
print('| Task | Compiler proof | UI B | SDK B | UI median s | SDK median s |')
print('|---|---|---:|---:|---:|---:|')
for task in load_result_json((root/'bench/jit-runtime-tasks.json').read_text()):
    groups=[[r for r in raw if r['task']==task['id'] and r['arm']==arm] for arm in ['webjit-ui','webjit-sdk']]
    scores=[sum(index.get((r['task'],r['arm'],r['repeat']),{}).get('judge_b',{}).get('verdict',False) for r in rows) for rows in groups]
    wall=[f"{statistics.median(r['wall_s'] for r in rows):.2f}" if rows else 'pending' for rows in groups]
    goal=task['goal'].replace('|','/')
    print(f"| {goal} | {'yes' if task['id'] in subset else ''} | {scores[0]}/{len(groups[0])} | {scores[1]}/{len(groups[1])} | {wall[0]} | {wall[1]} |")
print('\nEach repeat (all 32 tasks):\n')
print('| Repeat | Arm | n | Judge A | Judge B | Median wall s | Planner calls | Planner tokens |')
print('|---:|---|---:|---:|---:|---:|---:|---:|')
for repeat in sorted({r['repeat'] for r in raw}):
    for arm in ['webjit-ui','webjit-sdk']:
        rows=[r for r in raw if r['repeat']==repeat and r['arm']==arm]
        if not rows:continue
        mark = '≥' if any('webjit' not in r for r in rows) else ''
        scores=[sum(index.get((r['task'],r['arm'],r['repeat']),{}).get(k,{}).get('verdict',False) for r in rows) for k in ['judge_a','judge_b']]
        print(f"| {repeat} | {arm} | {len(rows)} | {scores[0]}/{len(rows)} | {scores[1]}/{len(rows)} | {statistics.median(r['wall_s'] for r in rows):.2f} | {mark}{sum(r.get('model_calls',0) for r in rows)} | {mark}{sum(r.get('input_tokens',0)+r.get('output_tokens',0) for r in rows):,} |")

print('\n## Per-task SDK outcomes\n\nReturned rows are separate from judged goal success.\n')
print('| Task | Repeat 1 SDK calls | Repeat 2 SDK calls |')
print('|---|---|---|')
def calls(row):
    if not row: return 'pending'
    events=row.get('webjit',{}).get('sdk_events',[])
    if not events:
        error=row.get('error','')
        if 'ERR_TOO_MANY_REDIRECTS' in error:return 'none (navigation: redirect loop)'
        if 'Timeout' in error:return 'unknown (harness timeout)'
        if error:return 'none / unavailable ('+error.split(':')[0]+')'
        names=list(dict.fromkeys(re.findall(r'\bsite\.(\w+)\s*\(', '\n'.join(row.get('action_history',[])))))
        if names:return ', '.join(names)+': referenced but did not reach SDK host dispatch'
        return 'none (planner did not invoke SDK)'
    descriptions=[]
    for e in events:
        outcome=('returned '+str(e.get('rows','?'))+(' row' if e.get('rows')==1 else ' rows')+(' with schema warning' if e.get('schema_warning') else '')) if e.get('success') else 'failed: '+e.get('failure_class','sdk_runtime')
        descriptions.append(e.get('function','?')+': '+outcome)
    return '; '.join(d+(' ×'+str(n) if n>1 else '') for d,n in Counter(descriptions).items()).replace('|','/')
for task in load_result_json((root/'bench/jit-runtime-tasks.json').read_text()):
    rows=[next((r for r in raw if r['task']==task['id'] and r['arm']=='webjit-sdk' and r['repeat']==repeat),None) for repeat in [1,2]]
    print('| '+task['goal'].replace('|','/')+' | '+' | '.join(calls(r) for r in rows)+' |')
