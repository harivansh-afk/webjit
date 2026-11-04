#!/usr/bin/env -S uv run --no-project python
"""Summarize recorded usage without imputing missing CLI JSON as zero usage."""
import argparse
import json
from collections import Counter
from pathlib import Path
from statistics import median

ROOT = Path(__file__).resolve().parent / 'results/two-phase'

def read(path):
    return [json.loads(line) for line in path.read_text().splitlines()] if path.exists() else []

def category(reason):
    if reason == 'program ended without return': return 'EOF without return'
    if reason.startswith('Unproven requirements'): return 'Unproven requirements'
    if reason.startswith('No requirements'): return 'Missing requirements'
    if reason.startswith('ParseError'): return 'Parse error'
    if 'not found' in reason.lower() or 'no match' in reason.lower(): return 'Target missing'
    if reason.startswith('expect') or 'guard' in reason.lower(): return 'Guard failure'
    if 'navigation policy' in reason.lower() or 'invent' in reason.lower() or 'not observed' in reason.lower(): return 'Navigation policy'
    if 'raw page dump' in reason: return 'Raw page dump'
    if 'blocked access' in reason: return 'Blocked return'
    return reason.split('\n')[0].split(':')[0][:100]

def main():
    global ROOT
    parser = argparse.ArgumentParser()
    parser.add_argument("--results-dir", type=Path, default=ROOT)
    ROOT = parser.parse_args().results_dir
    table = ['| Repeat / arm | Rows /83 | Judge A | Judge B | Median wall | Planner calls | Completion calls | Planner tokens | Completion tokens | Accepted / fallback | Usage rows |', '|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|']
    summaries = {}
    histograms = {}
    failures = []
    for repeat in (1, 2):
        for arm in ('off', 'on'):
            key = f'{arm}-r{repeat}'
            rows = read(ROOT / f'{key}.jsonl')
            judged = read(ROOT / f'{key}.judged.jsonl')
            assert len({r['task'] for r in rows}) == len(rows)
            assert len({r['task'] for r in judged}) == len(judged)
            usage = [r for r in rows if isinstance(r.get('bdu'), dict)]
            total = lambda name: sum(r.get(name, 0) for r in usage)
            a = sum(r['judge_a']['verdict'] is True for r in judged)
            b = sum(r['judge_b']['verdict'] is True for r in judged)
            walls = [r['wall_s'] for r in rows if r.get('wall_s') is not None]
            wall = median(walls) if walls else None
            loads = [float(r['loadavg_start'].split()[0]) for r in rows if r.get('loadavg_start')]
            accepted, fallback = total('completion_accepted'), total('completion_fallbacks')
            hist = Counter(category(d['reason']) for r in usage for d in r['bdu'].get('deopts', []))
            histograms[key] = dict(hist)
            judge_errors = sum(r[k].get('status') == 'ungraded' for r in judged for k in ('judge_a','judge_b'))
            summaries[key] = dict(rows=len(rows), judged=len(judged), a=a, b=b, median_wall=wall,
                wall_rows=len(walls), usage_rows=len(usage), planner_calls=total('model_calls'), completion_calls=total('completion_calls'),
                planner_input=total('input_tokens'), planner_output=total('output_tokens'),
                completion_input=total('completion_input_tokens'), completion_output=total('completion_output_tokens'),
                completion_ms=total('completion_ms'), accepted=accepted, fallback=fallback,
                errors=sum(bool(r.get('error')) for r in rows), judge_errors=judge_errors,
                planner_calls_median=median(r['model_calls'] for r in usage) if usage else None,
                completion_calls_median=median(r.get('completion_calls', 0) for r in usage) if usage else None,
                completion_usage_missing=sum(r.get('completion_calls', 0) - len(r['bdu'].get('completion_usage', [])) for r in usage),
                completion_abstentions=sum(t.get('source', '').strip().splitlines()[:1] == ['INSUFFICIENT'] for r in usage for t in r['bdu'].get('trace', []) if t.get('kind') == 'completion'),
                median_load=median(loads) if loads else None)
            s = summaries[key]
            w = f'{wall:.2f}s' if wall is not None else '—'
            table.append(f"| {repeat} / {arm} | {len(rows)} | {a}/{len(judged)} | {b}/{len(judged)} | {w} | {s['planner_calls']} | {s['completion_calls']} | {s['planner_input']+s['planner_output']:,} | {s['completion_input']+s['completion_output']:,} | {accepted} / {fallback} | {len(usage)}/{len(rows)} |")
            failures.append(f"- {key}: {s['errors']} execution errors; {len(rows)-len(usage)} rows missing usage; {len(rows)-len(walls)} rows missing wall; {len(rows)-len(judged)} rows not judged; {judge_errors} judge cells not graded; median load {s['median_load']}.")
    complete = all(s['rows'] == s['judged'] == s['wall_rows'] == 83 and s['judge_errors'] == 0 for s in summaries.values())
    gate = complete and all(summaries[f'on-r{r}']['b'] >= summaries[f'off-r{r}']['b'] and summaries[f'on-r{r}']['median_wall'] < summaries[f'off-r{r}']['median_wall'] for r in (1,2))
    print('\n'.join(table))
    for key, s in summaries.items():
        if s['completion_calls']:
            print(f"\n{key}: completion acceptance {s['accepted']}/{s['completion_calls']} ({s['accepted']/s['completion_calls']:.1%}); {s['fallback']} fallbacks, including {s['completion_abstentions']} explicit abstentions; {s['completion_ms']} ms recorded completion wall; {s['completion_usage_missing']} calls without provider usage.")
    print('\nDefault gate: ' + ('PASS' if gate else 'OFF (gate not met or incomplete)'))
    print('\n' + '\n'.join(failures))
    print('\n| Deopt | Off r1 | On r1 | Off r2 | On r2 |\n|---|---:|---:|---:|---:|')
    for cat in sorted({c for h in histograms.values() for c in h}):
        print('| ' + cat.replace('|', '/') + ' | ' + ' | '.join(str(histograms[k].get(cat,0)) for k in ('off-r1','on-r1','off-r2','on-r2')) + ' |')
    (ROOT / 'summary.json').write_text(json.dumps({'arms':summaries, 'deopts':histograms, 'default_gate':gate},indent=2)+'\n')

if __name__ == '__main__':
    main()
