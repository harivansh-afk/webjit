#!/usr/bin/env -S uv run --script
"""Compare a locked easy run with its same-day judged baseline, including call latency."""
from result_compat import loads as load_result_json
import argparse
import csv
import json
from pathlib import Path
from statistics import median


def rows(path):
    return [load_result_json(line) for line in path.read_text().splitlines() if line.strip()]


def summary(data):
    return {
        'tasks': len(data),
        'judge_a_pass': sum(row['judge_a']['verdict'] for row in data),
        'median_wall_s': median(row['wall_s'] for row in data),
        'median_env_s': median(row['env_ms'] / 1000 for row in data),
        'calls': sum(row['model_calls'] for row in data),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('baseline', type=Path)
    parser.add_argument('candidate', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    baseline, candidate = rows(args.baseline), rows(args.candidate)
    def identity(row):
        return row['task'], row['arm'], row['repeat'], row['model'], row['task_sha256']
    assert len({identity(r) for r in candidate}) == len(candidate), 'duplicate trials'
    assert sorted(map(identity, baseline)) == sorted(map(identity, candidate)), 'unpaired task/model slice'
    a, b = summary(baseline), summary(candidate)
    passed = b['judge_a_pass'] >= a['judge_a_pass'] and b['median_env_s'] < a['median_env_s']
    calls, tasks = [], []
    previous = {r['task']: r for r in baseline}
    for row in candidate:
        raw = row.get('webjit', {})
        tasks.append({
            'task': row['task'], 'baseline_pass': previous[row['task']]['judge_a']['verdict'],
            'pass': row['judge_a']['verdict'], 'wall_s': row['wall_s'],
            'env_ms': row['env_ms'], 'calls': row['model_calls'],
            'phases': raw.get('phases'), 'deopts': raw.get('deopts'),
            'judge_failure': row['judge_a'].get('failure_reason'),
        })
        for i, usage in enumerate(raw.get('call_usage', []), 1):
            calls.append({'task': row['task'], 'call': i, **usage})
    args.output.parent.mkdir(parents=True, exist_ok=True)
    report = {'baseline_file': str(args.baseline), 'candidate_file': str(args.candidate),
              'baseline': a, 'candidate': b, 'gate_passed': passed, 'tasks': tasks,
              'latency': {key: median(c[key] for c in calls if c.get(key) is not None)
                          for key in ('ttft_ms', 'total_ms')
                          if any(c.get(key) is not None for c in calls)},
              'second_calls': [c for c in calls if c['call'] == 2]}
    args.output.write_text(json.dumps(report, indent=2) + '\n')
    if calls:
        with args.output.with_suffix('.calls.csv').open('w') as stream:
            writer = csv.DictWriter(stream, fieldnames=list(calls[0]))
            writer.writeheader()
            writer.writerows(calls)
    print(json.dumps({key: report[key] for key in ('baseline', 'candidate', 'gate_passed', 'latency')}, indent=2))


if __name__ == '__main__':
    main()
