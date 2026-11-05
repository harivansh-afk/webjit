"""Summarize all frozen rows, including incomplete and failed judgments."""
from result_compat import loads as load_result_json
import collections
import json
import statistics
from pathlib import Path
ROOT=Path(__file__).resolve().parent.parent
OUT=ROOT/'bench/results/fetch-fix'
def read(path):return [load_result_json(line) for line in path.read_text().splitlines() if line.strip()]
def stats(rows):
    accepted=[r for r in rows if r.get('accepted') or r.get('warm_accepted')]
    events=[e for r in rows for e in r.get('calls',r.get('webjit',{}).get('sdk_events',[]))]
    return {'sdk_outcomes':dict(collections.Counter('success' if e.get('success') else e.get('failure_class','unknown') for e in events)), 'sdk_http_errors':dict(collections.Counter(str(e['http_status']) for e in events if e.get('http_status',0)>=400)), 'n':len(rows),'threshold':sum(r['p']>=.9 for r in rows) if all('p' in r for r in rows) else None,'accepted':len(accepted),'accepted_judge_b':sum(r.get('judge_b',{}).get('verdict') is True for r in accepted),'judge_b':sum(r.get('judge_b',{}).get('verdict') is True for r in rows),'median_wall_s':round(statistics.median(r['wall_s'] for r in rows),2),'accepted_median_wall_s':round(statistics.median(r['wall_s'] for r in accepted),2) if accepted else None,'warm_attempted':sum(bool(r.get('warm_attempted')) for r in rows),'judge_status':dict(collections.Counter(r.get('judge_b',{}).get('status') for r in rows)),'errors':dict(collections.Counter(str(e) for r in rows for e in (r.get('errors',[])+([r['error']] if r.get('error') else [])))), 'warm_errors':dict(collections.Counter(r['warm_error'] for r in rows if r.get('warm_error')))}
def main():
    groups={'Historical warm-first':read(ROOT/'bench/results/warm-first/answer.judged.jsonl')}
    for name in ['answer-1','answer-2','on']:
        groups[name]=read(OUT/(name+'.judged.jsonl'));n=83 if name=='on' else 38
        assert len(groups[name])==n and len({r['task'] for r in groups[name]})==n
    expected={t['id'] for t in load_result_json((ROOT/'bench/results/warm-first/answer-tasks.json').read_text())}
    assert all({r['task'] for r in groups[n]}==expected for n in ['answer-1','answer-2'])
    assert len({r['binary_sha256'] for n in ['answer-1','answer-2','on'] for r in groups[n]})==1
    summary={k:stats(v) for k,v in groups.items()}
    (OUT/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
    lines=['| 38-task answer set | p ≥ 0.90 | Completed accepted | Accepted Judge B | Median wall | Accepted median wall |','|---|---:|---:|---:|---:|---:|']
    for name in ['Historical warm-first','answer-1','answer-2']:
        s=summary[name];lines.append(f"| {name} | {s['threshold']}/38 | {s['accepted']}/38 | {s['accepted_judge_b']}/{s['accepted']} | {s['median_wall_s']:.2f}s | {s['accepted_median_wall_s']:.2f}s |")
    s=summary['on'];lines+=['',f"Full 83-task split: **{s['warm_attempted']}/83 attempted**, **{s['accepted']}/83 fired ({s['accepted']/83:.1%})**; accepted Judge B **{s['accepted_judge_b']}/{s['accepted']}**, overall Judge B **{s['judge_b']}/83**, median wall **{s['median_wall_s']:.2f}s**.",'','The historical warm-first full-split comparator fired 3/83 (3.6%), with accepted Judge B 3/3 and overall Judge B 46/83. This is not a contemporaneous control.','', 'Both final answer repeats and the full split use one fixed binary hash. Each phase starts with a fresh browser profile. The full-split judge, planner and candidate budgets are unchanged. p ≥ 0.90 with failed phrasing is retained in the threshold count and excluded from completed acceptance. Failed/missing judgments count as false.','', 'A preliminary answer run was stopped after the old-browser regression test exposed an error-chain handling defect in capability fallback. Its rows are excluded as a whole; both final repeats were restarted on the corrected binary. No individual task was selectively retried.','', 'Run errors and judge status counts are preserved in `bench/results/fetch-fix/summary.json`.']
    lines += ['', '| SDK outcomes on 38 tasks | Success | Fetch/origin | HTTP errors |', '|---|---:|---:|---|']
    for name in ['Historical warm-first','answer-1','answer-2']:
        s=summary[name];c=s['sdk_outcomes']
        lines.append(f"| {name} | {c.get('success',0)} | {c.get('fetch_or_origin',0)} | {s['sdk_http_errors']} |")
    path=ROOT/'docs/evidence/fetch-fix.md';text=path.read_text()
    start=text.index('<!-- MEASUREMENTS -->')+len('<!-- MEASUREMENTS -->')
    end=text.find('<!-- END_MEASUREMENTS -->',start)
    if end<0:end=text.index('\n## Commands',start)
    else:end+=len('<!-- END_MEASUREMENTS -->')
    text=text[:start]+'\n\n'+'\n'.join(lines)+'\n\n<!-- END_MEASUREMENTS -->\n'+text[end:]
    start=text.index('| Task |');end=text.index('\n## Runtime',start)
    text=text[:start]+(OUT/'cause-table.md').read_text()+text[end:]
    path.write_text(text)
    print('\n'.join(lines[:9]))
if __name__=='__main__':main()
