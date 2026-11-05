"""Paired executor-robust tables: judges, wall, calls, tokens, caps, error classes."""
from result_compat import loads as load_result_json
import json, statistics, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from executor_errors import audit, CLASSES
W = Path(__file__).resolve().parents[2]
R = W/'executor-robust/bench/results/executor-robust'
V = W/'vision-fallback/bench/results/vision-fallback'
ARMS = [('main off r1 (historical)', V/'off-r1.judged.jsonl'), ('main off r2 (historical)', V/'off-r2.judged.jsonl'),
        ('baseline r1', R/'baseline-r1.judged.jsonl'), ('baseline r2 partial', R/'baseline-r2-partial.judged.jsonl'),
        ('fixed r1', R/'fixed-r1.judged.jsonl')]
STRICT = ('005','3dc','95c','cad','d71','20a')
load = lambda p: [load_result_json(l) for l in open(p) if l.strip()]
data = {n: load(p) for n, p in ARMS if p.exists()}
print('| Arm | Tasks | Judge A | Judge B | Median wall | Mean calls | Mean input tok | Mean output tok | Cap hits (12 calls) | Strict-6 judge B |')
print('|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|')
for n, rows in data.items():
    a = sum(bool(r['judge_a']['verdict']) for r in rows); b = sum(bool(r['judge_b']['verdict']) for r in rows)
    s = [r for r in rows if r['task'][:3] in STRICT]
    print(f"| {n} | {len(rows)} | {a} | {b} | {statistics.median(r['wall_s'] for r in rows):.2f}s | "
          f"{statistics.mean(r['model_calls'] for r in rows):.2f} | {statistics.mean(r.get('input_tokens') or 0 for r in rows):,.0f} | "
          f"{statistics.mean(r.get('output_tokens') or 0 for r in rows):,.0f} | {sum(r['model_calls']>=12 for r in rows)} | {sum(bool(r['judge_b']['verdict']) for r in s)}/{len(s)} |")
# partial-r2 paired subset
p = data.get('baseline r2 partial')
if p and 'fixed r1' in data:
    ids = {r['task'] for r in p}
    print('\nSame 34-task subset (judge B):', {n: f"{sum(bool(r['judge_b']['verdict']) for r in rows if r['task'] in ids)}/{sum(r['task'] in ids for r in rows)}" for n, rows in data.items()})
print('\n| Class | ' + ' | '.join(n for n, p in ARMS if p.exists()) + ' |')
print('|---|' + '---:|'*len(data))
aud = {n: audit(p) for n, p in ARMS if p.exists()}
for c in CLASSES + ('total',):
    cells = []
    for n in data:
        e, d = aud[n]['executor_errors'], aud[n]['deopts']
        cells.append(f"{sum(e.values()) if c=='total' else e[c]} ({sum(d.values()) if c=='total' else d[c]})")
    print(f'| {c} | ' + ' | '.join(cells) + ' |')
print('\nStrict-6 per task judge B:')
for n, rows in data.items():
    print(n, {r['task'][:3]: (bool(r['judge_b']['verdict']), r['model_calls']) for r in rows if r['task'][:3] in STRICT})
