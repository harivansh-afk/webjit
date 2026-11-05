"""Produce the fixed-denominator paired tables and predeclared merge gate."""
from result_compat import loads as load_result_json
import argparse
import collections
import json
from pathlib import Path
import statistics
from executor_errors import audit, CLASSES

PRIOR_EMPTY = {
    '005be9dd91c95669d6ddde9ae667125c', '3dca7cbe7d086619d837ff9f5312cebc',
    '95cad96f2e43f3c0d8efad1331c77c8c', 'cad62d2be0c53f08a416457486b3db23',
    'd71be72aa25c3eab8eea47a0e60382e2', '20a460a8fe1971b84411c5b1e6ac4186',
}
PRIOR_AUDIT = PRIOR_EMPTY | {'246d654fab7c31d9651007e39e75f74f', '271b36efd4346721b5542488ff997042'}

def passed(row, judge):
    return row.get(judge, {}).get('verdict') is True

def summarize(path):
    a=audit(path)
    rows=[load_result_json(line) for line in path.read_text().splitlines() if line.strip()]
    assert len({r['task'] for r in rows}) == len(rows), 'duplicate task'
    return dict(n=len(rows), judge_a=sum(passed(r,'judge_a') for r in rows),
        judge_b=sum(passed(r,'judge_b') for r in rows),
        median_wall=round(statistics.median(r['wall_s'] for r in rows),2),
        mean_calls=round(statistics.mean(r.get('model_calls',0) for r in rows),2),
        tokens=sum(r.get('input_tokens',0)+r.get('output_tokens',0) for r in rows),
        cap_hits=sum(r.get('model_calls',0)>=12 and not r.get('answer','').strip() for r in rows),
        reached_call_12=sum(r.get('model_calls',0)>=12 for r in rows),
        task_errors=sum(bool(r.get('error')) for r in rows),
        ungraded_a=sum(r.get('judge_a',{}).get('status')=='ungraded' for r in rows),
        ungraded_b=sum(r.get('judge_b',{}).get('status')=='ungraded' for r in rows),
        prior_empty_b=sum(passed(r,'judge_b') for r in rows if r['task'] in PRIOR_EMPTY),
        prior_audit_b=sum(passed(r,'judge_b') for r in rows if r['task'] in PRIOR_AUDIT),
        executor_errors=a['executor_errors'], deopts=a['deopts'], source=a['source'], sha256=a['sha256'])

p=argparse.ArgumentParser()
p.add_argument('--root',type=Path,default=Path('bench/results/executor-robust'))
p.add_argument('--partial',action='store_true')
a=p.parse_args()
summary={}
for repeat in (1,2):
    for arm in ('baseline','fixed'):
        name=f'{arm}-r{repeat}'
        path=a.root/f'{name}.judged.jsonl'
        if path.exists() and path.stat().st_size: summary[name]=summarize(path)
        elif not a.partial: raise SystemExit(f'missing {path}')
complete=len(summary)==4 and all(s['n']==83 for s in summary.values())
accuracy=complete and all(summary[f'fixed-r{r}']['judge_b']>=summary[f'baseline-r{r}']['judge_b'] for r in (1,2))
before=sum(sum(v['executor_errors'].values()) for k,v in summary.items() if k.startswith('baseline'))
after=sum(sum(v['executor_errors'].values()) for k,v in summary.items() if k.startswith('fixed'))
error_gate=complete and after<=before/2
report=['| Repeat / arm | N | Judge A | Judge B | Median wall s | Mean calls | Total tokens | Empty cap hits | B on prior empty caps | B on broader audit |', '|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|']
for name,s in summary.items():
    report.append(f"| {name} | {s['n']} | {s['judge_a']} | {s['judge_b']} | {s['median_wall']} | {s['mean_calls']} | {s['tokens']:,} | {s['cap_hits']} | {s['prior_empty_b']}/6 | {s['prior_audit_b']}/8 |")
report+=['','| Executor error class | '+' | '.join(summary)+' |','|---|'+'---:|'*len(summary)]
for category in CLASSES:
    report.append('| '+category+' | '+' | '.join(str(s['executor_errors'][category]) for s in summary.values())+' |')
report.append('| **Total** | '+' | '.join(str(sum(s['executor_errors'].values())) for s in summary.values())+' |')
report+=['',f'Complete: {complete}. Judge B gate (each repeat): {accuracy}. Error gate (aggregate <=50%): {error_gate}.',f'Executor errors: {before} baseline, {after} fixed. Recommendation: '+('merge' if accuracy and error_gate else 'do not merge')+'.']
for name,s in summary.items():
    report.append(f"{name}: {s['task_errors']} task errors; {s['ungraded_a']}/{s['ungraded_b']} ungraded A/B; {s['reached_call_12']} reached call 12; {sum(s['deopts'].values())} deopts.")
text='\n'.join(report)+'\n'
(a.root/'paired-summary.json').write_text(json.dumps(dict(arms=summary, complete=complete, accuracy_gate=accuracy,error_gate=error_gate,merge=accuracy and error_gate),indent=2)+'\n')
(a.root/'paired-table.md').write_text(text)
print(text)
