#!/usr/bin/env python3
"""Summarize only the freshly paired race arms; retain all failures."""
import collections
import json
import statistics
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FOLDER = ROOT / 'bench/results/race'


def read(path):
    return [json.loads(line) for line in path.read_text().splitlines() if line.strip()] if path.exists() else []


def med(values):
    return round(statistics.median(values), 2) if values else None


def passed(row, judge):
    return row.get(judge, {}).get('verdict') is True


def summarize(rows):
    measured = [r for r in rows if isinstance(r.get('bdu'), dict)]
    return {
        'rows': len(rows), 'A': sum(passed(r, 'judge_a') for r in rows),
        'B': sum(passed(r, 'judge_b') for r in rows),
        'wall_median': med([r['wall_s'] for r in rows if isinstance(r.get('wall_s'), (int, float))]),
        'calls_median': med([r['model_calls'] for r in measured]),
        'calls_total': sum(r['model_calls'] for r in measured),
        'tokens_median': med([r['input_tokens']+r['output_tokens'] for r in measured]),
        'tokens_total': sum(r['input_tokens']+r['output_tokens'] for r in measured),
        'usage_rows': len(measured),
        'errors': sum(bool(r.get('error')) for r in rows),
        'incomplete': sum(not r.get('completed', False) for r in rows),
        'capped': sum(r['model_calls'] >= 12 for r in measured),
        'judge_errors': sum(r.get(j, {}).get('status') == 'ungraded' for r in rows for j in ('judge_a','judge_b')),
        'cleanup_errors': sum(bool(r.get('extra_cleanup_error') or r.get('cleanup_error')) for r in rows),
        'load_median': med([float(r['loadavg_start'].split()[0]) for r in rows if r.get('loadavg_start')]),
        'race_outcomes': dict(collections.Counter(r['bdu'].get('race_outcome') for r in measured)),
        'winners': dict(collections.Counter(str(r['bdu'].get('race_winner')) for r in measured)),
        'candidate_status': dict(collections.Counter(p['status'] for r in measured for p in r['bdu'].get('race_programs', []))),
        'incidents': dict(collections.Counter(p['kind'] for r in measured for p in r['bdu'].get('race_incidents', []))),
        'race_B': {outcome: {'rows':sum(r['bdu'].get('race_outcome')==outcome for r in measured), 'passes':sum(r['bdu'].get('race_outcome')==outcome and passed(r,'judge_b') for r in measured)} for outcome in ('won','all-deopt')},
        'candidate_deopts': dict(collections.Counter(p.get('reason','') for r in measured for p in r['bdu'].get('race_programs',[]) if p.get('status') in ('deopt','execution-error','setup-error'))),
        'returned_alternatives': dict(collections.Counter(str(len(r['bdu'].get('race_programs', []))) for r in measured)),
        'first_call_tokens': sum(sum(u.get(k, 0) for k in ('input_tokens','output_tokens','cache_read_input_tokens','cache_creation_input_tokens')) for r in measured for u in r['bdu'].get('call_usage', [])[:1]),
    }


def main():
    datasets = {}
    summary = {}
    for repeat in (1, 2):
        for arm in ('off', 'n2'):
            name = f'{arm}-r{repeat}'
            raw = read(FOLDER / f'{name}.jsonl')
            judged = {r['task']: r for r in read(FOLDER / f'{name}.judged.jsonl')}
            rows = [{**r, **judged.get(r['task'], {})} for r in raw]
            datasets[name] = rows
            summary[name] = summarize(rows)
            summary[name]['unjudged'] = sum(r['task'] not in judged for r in rows)
    print('| Repeat / arm | Rows | Judge A | Judge B | Median wall s | Calls median / total | Tokens median / total | Usage rows |')
    print('|---|---:|---:|---:|---:|---:|---:|---:|')
    for name, s in summary.items():
        print(f"| {name} | {s['rows']}/83 | {s['A']}/{s['rows']} | {s['B']}/{s['rows']} | {s['wall_median']} | {s['calls_median']} / {s['calls_total']} | {s['tokens_median']} / {s['tokens_total']} | {s['usage_rows']}/{s['rows']} |")
    print('\nConsistency uses the same tasks present in all four arm/repeat datasets; missing judgments fail closed.\n')
    print('| Arm | Paired tasks | A both / at least once | B both / at least once |')
    print('|---|---:|---:|---:|')
    consistency = {}
    four_way = set.intersection(*(set(r['task'] for r in rows) for rows in datasets.values()))
    for arm in ('off','n2'):
        a = {r['task']: r for r in datasets[f'{arm}-r1']}
        b = {r['task']: r for r in datasets[f'{arm}-r2']}
        ids = four_way
        pairs = {}
        for j in ('judge_a','judge_b'):
            pairs[j] = {'both':sum(passed(a[t],j) and passed(b[t],j) for t in ids), 'once':sum(passed(a[t],j) or passed(b[t],j) for t in ids)}
        consistency[arm] = {'paired_tasks':len(ids), **pairs}
        print(f"| {arm} | {len(ids)}/83 | {pairs['judge_a']['both']} / {pairs['judge_a']['once']} | {pairs['judge_b']['both']} / {pairs['judge_b']['once']} |")
    ratios = {}
    for repeat in (1,2):
        a,b = summary[f'off-r{repeat}'],summary[f'n2-r{repeat}']
        ratios[str(repeat)] = b['tokens_total']/a['tokens_total'] if a['tokens_total'] else None
        off_usage = {r['task']:r for r in datasets[f'off-r{repeat}'] if isinstance(r.get('bdu'), dict)}
        on_usage = {r['task']:r for r in datasets[f'n2-r{repeat}'] if isinstance(r.get('bdu'), dict)}
        common = off_usage.keys() & on_usage.keys()
        off_tokens = sum(off_usage[t]['input_tokens']+off_usage[t]['output_tokens'] for t in common)
        on_tokens = sum(on_usage[t]['input_tokens']+on_usage[t]['output_tokens'] for t in common)
        paired_ratio = on_tokens/off_tokens if off_tokens else None
        def first_tokens(row):
            return sum(sum(u.get(k,0) for k in ('input_tokens','output_tokens','cache_read_input_tokens','cache_creation_input_tokens')) for u in row['bdu'].get('call_usage',[])[:1])
        first_off = sum(first_tokens(off_usage[t]) for t in common)
        first_on = sum(first_tokens(on_usage[t]) for t in common)
        first = first_on/first_off if first_off else None
        ratios[f'{repeat}_first_call_paired'] = first
        ratios[f'{repeat}_paired'] = {'tasks':len(common), 'ratio':paired_ratio}
        print(f"\nRepeat {repeat}: recorded total token ratio {ratios[str(repeat)]}; matched first-call token ratio {first}; matched-usage ratio {paired_ratio} over {len(common)} tasks.")
    complete = all(s['rows']==83 and s['usage_rows']==83 and not s['unjudged'] for s in summary.values())
    flip = complete and all(summary[f'n2-r{r}']['B']>summary[f'off-r{r}']['B'] and summary[f'n2-r{r}']['wall_median']<=summary[f'off-r{r}']['wall_median'] and ratios[str(r)]<=1.6 for r in (1,2))
    print('\nDefault decision:', 'ON' if flip else 'OFF (gate failed or incomplete)')
    for name,s in summary.items():
        print(f"\n{name}: outcomes={s['race_outcomes']}; winners={s['winners']}; candidate statuses={s['candidate_status']}; alternatives={s['returned_alternatives']}; incidents={s['incidents']}.")
        print(f"Race outcome B={s['race_B']}.")
        print(f"Errors={s['errors']}; incomplete={s['incomplete']}; capped={s['capped']}; usage missing={s['rows']-s['usage_rows']}; judge errors={s['judge_errors']}; unjudged={s['unjudged']}; cleanup errors={s['cleanup_errors']}; median load={s['load_median']}.")
    (FOLDER/'summary.json').write_text(json.dumps({'arms':summary,'consistency':consistency,'token_ratios':ratios,'default_on':flip},indent=2)+'\n')

if __name__ == '__main__':
    main()
