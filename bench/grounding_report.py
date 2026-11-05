#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Report all-task paired results; no exclusions or selective reruns."""
from result_compat import loads as load_result_json
import json
import argparse
from pathlib import Path
from statistics import median

ROOT = Path(__file__).resolve().parent / 'results/grounding'


def rows(name):
    path = ROOT / name
    return [load_result_json(line) for line in path.read_text().splitlines()] if path.exists() else []


def fraction(n, d):
    return f'{n}/{d} ({n/d:.1%})' if d else '—'


def score(group, key):
    return sum(r.get(key, {}).get('verdict') is True for r in group)


def stats(group):
    usage = [r for r in group if isinstance(r.get('webjit'), dict)]
    walls = [r["wall_s"] for r in group if r.get("wall_s") is not None]
    wall = f'{median(walls):.2f}s' if walls else '—'
    calls = f"{median(r['model_calls'] for r in usage):g} / {sum(r['model_calls'] for r in usage)}" if usage else '—'
    tokens = f"{median(r['input_tokens'] + r['output_tokens'] for r in usage):g} / {sum(r['input_tokens'] + r['output_tokens'] for r in usage)}" if usage else '—'
    return f'{wall} | {calls} | {tokens} | {len(usage)}/{len(group)}'


def main():
    global ROOT
    parser = argparse.ArgumentParser()
    parser.add_argument("--results-dir", type=Path, default=ROOT)
    ROOT = parser.parse_args().results_dir
    print('| Set / arm | Smoke pass | Judge A | Judge B | Median wall | Calls median / total | Tokens median / total | Usage rows |')
    print('|---|---:|---:|---:|---:|---:|---:|---:|')
    for suite in ['smoke', 'gate']:
        for arm in ['before', 'after']:
            group = rows(f'{suite}-{arm}' + ('.jsonl' if suite == 'smoke' else '.judged.jsonl'))
            smoke = fraction(sum(r['success'] is True for r in group), len(group)) if suite == 'smoke' else '—'
            a, b = [fraction(score(group, k), len(group)) if suite == 'gate' else '—' for k in ['judge_a', 'judge_b']]
            print(f'| {suite} {arm} | {smoke} | {a} | {b} | {stats(group)} |')
    print('\n| Mode / repeat | Judge A | Judge B | True-label precision | True-label recall | Median wall | Calls median / total | Tokens median / total | Usage rows |')
    print('|---|---:|---:|---:|---:|---:|---:|---:|---:|')
    results = {}
    for repeat in [1, 2]:
        for arm in ['off', 'grade']:
            group = [r for r in rows(f'easy-{arm}.judged.jsonl') if r['repeat'] == repeat]
            true = [r for r in group if r.get('verified') is True]
            tp, b = score(true, 'judge_b'), score(group, 'judge_b')
            precision = fraction(tp, len(true)) if arm == 'grade' else '—'
            recall = fraction(tp, b) if arm == 'grade' else '—'
            print(f'| {arm} r{repeat} | {fraction(score(group, "judge_a"), len(group))} | {fraction(b, len(group))} | {precision} | {recall} | {stats(group)} |')
            results[arm, repeat] = (len(group), b, tp, len(true))
    complete = all(v[0] == 83 for v in results.values())
    enable = complete and all(results['grade', r][1] >= results['off', r][1] and results['grade', r][3] > 0 and results['grade', r][2] / results['grade', r][3] >= .75 for r in [1, 2])
    print('\nDefault decision: ' + ('ON' if enable else 'OFF') + ('.' if complete else ' (measurements incomplete).'))
    print('\nCalls and tokens above are planner usage; Decisions token usage is not exported.')
    print('\n| Mode / repeat | True / false / unassessed | Verifier checks | Capped | Median start load |')
    print('|---|---:|---:|---:|---:|')
    for repeat in [1, 2]:
        for arm in ['off', 'grade']:
            group = [r for r in rows(f'easy-{arm}.jsonl') if r['repeat'] == repeat]
            labels = [sum(r.get('verified') is value for r in group) for value in [True, False, None]]
            checks = sum(t.get('kind') == 'verifier' for r in group for t in r.get('webjit', {}).get('trace', []))
            caps = sum((r.get('model_calls') or 0) >= 12 for r in group)
            loads = [float(r['loadavg_start'].split()[0]) for r in group if r.get('loadavg_start')]
            load = f'{median(loads):.2f}' if loads else '—'
            print(f'| {arm} r{repeat} | {labels[0]} / {labels[1]} / {labels[2]} | {checks} | {caps} | {load} |')
    print('\nFailures (retained; missing usage is not counted as zero):')
    for path in sorted(ROOT.glob('*.jsonl')):
        if path.name.endswith('.judged.jsonl'):
            group = rows(path.name)
            errors = sum(bool(r.get('error')) for r in group)
            judge_errors = sum(r.get(k, {}).get('status') == 'ungraded' for r in group for k in ['judge_a', 'judge_b'])
            cleanup = sum(bool(r.get('cleanup_error') or r.get('extra_cleanup_error')) for r in group)
            print(f'- {path.name}: {errors} execution errors, {judge_errors} judge errors, {cleanup} cleanup errors.')


if __name__ == '__main__':
    main()
