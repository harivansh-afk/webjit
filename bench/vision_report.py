"""Report only this experiment's paired rows; never substitute historical controls."""
import json
from pathlib import Path
from statistics import median

FOLDER = Path(__file__).resolve().parent / 'results/vision-fallback'

def rows(path):
    return [json.loads(line) for line in path.read_text().splitlines() if line.strip()] if path.exists() else []

def med(values):
    values = [v for v in values if isinstance(v, (int, float))]
    return median(values) if values else None

def fmt(value):
    return 'unknown' if value is None else f'{value:,.2f}'

def passed(row, judge):
    return row.get(f'judge_{judge}', {}).get('verdict') is True

def load(arm, repeat):
    raw = rows(FOLDER / f'{arm}-r{repeat}.jsonl')
    judged = {r['task']: r for r in rows(FOLDER / f'{arm}-r{repeat}.judged.jsonl')}
    assert len({r['task'] for r in raw}) == len(raw), 'duplicate task'
    return [judged.get(r['task'], r) for r in raw]

def summarize(data):
    measured = [r for r in data if 'bdu' in r]
    return dict(rows=len(data), A=sum(passed(r,'a') for r in data), B=sum(passed(r,'b') for r in data),
        wall=med([r.get('wall_s') for r in data]),
        calls_median=med([r['model_calls'] for r in measured]), calls=sum(r['model_calls'] for r in measured),
        tokens=sum(r['input_tokens']+r['output_tokens'] for r in measured),
        tokens_median=med([r['input_tokens']+r['output_tokens'] for r in measured]),
        planner_tokens=sum(r.get('planner_tokens',0) for r in measured),
        vision_tokens=sum(r.get('vision_tokens',0) for r in measured),
        image_bytes=sum(r.get('vision_image_bytes',0) for r in measured),
        legacy_screenshot_bytes=sum(r['bdu'].get('screenshot_bytes',0)-r.get('vision_image_bytes',0) for r in measured),
        triggered=sum(r.get('vision_triggered') is True for r in measured),
        format_errors=sum(any(term in d.get('reason','') for term in ('unsupported vision action', 'vision action must be one line', 'vision requires exactly', 'vision cannot change')) for r in measured for d in r['bdu'].get('deopts',[])),
        steps=sum(r.get('vision_steps',0) for r in measured),
        usage_rows=len(measured), unknown_usage_calls=sum(max(0,r['model_calls']-len(r['bdu'].get('call_usage',[]))) for r in measured), errors=sum(bool(r.get('error')) for r in data),
        unjudged=sum('judge_b' not in r for r in data),
        ungraded=sum(r.get('judge_'+j,{}).get('status')=='ungraded' for r in data for j in ('a','b')),
        caps=sum(r.get('model_calls',0)>=12 for r in measured),
        step_caps=sum(r.get('vision_steps',0)>=10 and not r.get('completed') for r in measured),
        vision_errors=sum(any('vision failed:' in str(d.get('reason','')) for d in r.get('bdu',{}).get('deopts',[])) for r in measured),
        load=med([float(r['loadavg_start'].split()[0]) for r in data if r.get('loadavg_start')]))

def main():
    data = {(a,n):load(a,n) for n in (1,2) for a in ('off','on')}
    stats = {f'{a}-r{n}':summarize(v) for (a,n),v in data.items()}
    print('| Repeat / arm | Rows /83 | Judge A | Judge B | Median wall s | Calls median / total | Tokens median / total | Planner tokens | Vision tokens | Vision JPEG bytes | Triggered | Usage rows |')
    print('|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|')
    for name,s in stats.items():
        print(f"| {name} | {s['rows']} | {s['A']}/{s['rows']} | {s['B']}/{s['rows']} | {fmt(s['wall'])} | {fmt(s['calls_median'])} / {s['calls']} | {fmt(s['tokens_median'])} / {s['tokens']:,} | {s['planner_tokens']:,} | {s['vision_tokens']:,} | {s['image_bytes']:,} | {s['triggered']}/{s['rows']} | {s['usage_rows']}/{s['rows']} |")
    subsets={}
    print('\nSubsets are selected by **on-arm** trigger state, then paired to the same task IDs off. Unknown trigger state is excluded from subsets; the overall trigger fraction is a lower bound when state is unknown. All attempted tasks, including blocks/errors, stay in the main denominator. Tokens include cached input and output; usage totals are lower bounds where CLI JSON is missing.')
    print('\n| Repeat | Triggered pairs | B off | B on | Non-triggered pairs | Median wall off | Median wall on | Delta s |')
    print('|---|---:|---:|---:|---:|---:|---:|---:|')
    for n in (1,2):
        off={r['task']:r for r in data['off',n]}
        triggered=[r for r in data['on',n] if r.get('vision_triggered') is True and r['task'] in off]
        untouched=[r for r in data['on',n] if r.get('vision_triggered') is False and r['task'] in off]
        a=med([off[r['task']].get('wall_s') for r in untouched]); b=med([r.get('wall_s') for r in untouched])
        d=b-a if a is not None and b is not None else None
        subset=dict(triggered_pairs=len(triggered), B_off=sum(passed(off[r['task']],'b') for r in triggered),
            B_on=sum(passed(r,'b') for r in triggered), nontriggered_pairs=len(untouched), wall_off=a,wall_on=b,delta=d,
            triggered_ids=[r['task'] for r in triggered],nontriggered_ids=[r['task'] for r in untouched])
        subsets[str(n)]=subset
        print(f"| {n} | {len(triggered)} | {subset['B_off']} | {subset['B_on']} | {len(untouched)} | {fmt(a)} | {fmt(b)} | {fmt(d)} |")
    complete=all(s['rows']==83 and s['unjudged']==0 and s['ungraded']==0 for s in stats.values())
    flip=complete and all(stats[f'on-r{n}']['B']>stats[f'off-r{n}']['B'] and subsets[str(n)]['delta'] is not None and abs(subsets[str(n)]['delta'])<=1 for n in (1,2))
    print('\nDefault decision: **'+('ON' if flip else 'OFF: required two-repeat gate failed or is incomplete')+'**.')
    for name,s in stats.items():
        print(f"\n{name}: {s['errors']} execution errors; {s['rows']-s['usage_rows']} rows without CLI accounting; {s['vision_errors']} vision transport/capture errors; {s['unknown_usage_calls']} calls without provider usage; {s['legacy_screenshot_bytes']:,} legacy planner JPEG attachment bytes (retransmissions not counted); {s['format_errors']} rejected action formats; {s['caps']} runs reaching 12 calls; {s['step_caps']} vision-step caps; {s['unjudged']} unjudged rows; {s['ungraded']} ungraded judge cells; median host load {fmt(s['load'])}.")
    (FOLDER/'summary.json').write_text(json.dumps(dict(arms=stats,subsets=subsets,default_on=flip),indent=2)+'\n')

if __name__=='__main__': main()
