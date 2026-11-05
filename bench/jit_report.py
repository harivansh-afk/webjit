#!/usr/bin/env python3
"""Render the single-repeat exploratory comparison without dropping failures."""
from result_compat import loads as load_result_json
import argparse
import json
import statistics
from pathlib import Path


def rows(path):
    return [load_result_json(line) for line in path.read_text().splitlines() if line.strip()]


def table(groups):
    lines = ['| Arm | N | Judge A | Judge B | Median wall s | Median browser s | Mean calls | Mean tokens | Answered, zero navigation |',
             '|---|---:|---:|---:|---:|---:|---:|---:|---:|']
    for name, data in groups:
        n = len(data)
        if not n:
            continue
        a, b = [sum(r.get(j, {}).get('verdict') is True for r in data) for j in ('judge_a', 'judge_b')]
        zero = sum(bool(r.get('completed') and r.get('answer') and r.get('navigations_after_first') == 0) for r in data)
        z = f'{zero}/{n} ({100*zero/n:.1f}%)' if all('navigations_after_first' in r for r in data) else 'not recorded'
        lines.append(f'| {name} | {n} | {a}/{n} ({100*a/n:.1f}%) | {b}/{n} ({100*b/n:.1f}%) | '
                     f'{statistics.median(r["wall_s"] for r in data):.2f} | '
                     f'{statistics.median((r.get("env_ms") or 0)/1000 for r in data):.2f} | '
                     f'{statistics.mean(r["model_calls"] for r in data):.2f} | '
                     f'{statistics.mean(r["input_tokens"]+r["output_tokens"] for r in data):.0f} | {z} |')
    return '\n'.join(lines)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('cold', type=Path)
    p.add_argument('--baseline', type=Path, default=Path('bench/results/easy83-owned-main-native-r2.judged.jsonl'))
    p.add_argument('--warm', type=Path)
    args = p.parse_args()
    cold = rows(args.cold)
    ids = {r['task'] for r in cold}
    base = [r for r in rows(args.baseline) if r['repeat'] == 1 and r['task'] in ids]
    print(table([('ui historical repeat 1', base), ('jit-cold', cold)]))
    if args.warm:
        warm = rows(args.warm)
        ids = {r['task'] for r in warm}
        print('\nWarm host subset:\n' + table([('jit-cold matched', [r for r in cold if r['task'] in ids]), ('jit-warm', warm)]))
    for name, data in [('cold', cold)]:
        print('\n' + name + ' host use:')
        for fn in ('fetch', 'requests', 'js'):
            used = sum(any(o.get('function') == fn for t in r['trace'] for o in t.get('host_results', [])) for r in data)
            print(f'{fn}: {used}/{len(data)} tasks')
        print('One model call:', sum(r['model_calls'] == 1 for r in data))
        print('Zero navigation and judge B pass:', sum(r.get('navigations_after_first') == 0 and r.get('judge_b', {}).get('verdict') is True for r in data))
        print('Errors:', [(r['task'], r['error']) for r in data if r.get('error')])

if __name__ == '__main__':
    main()
