"""Rebuild the verifier measurement and paired gate tables (no API calls)."""
from result_compat import loads as load_result_json
import json
import statistics
from pathlib import Path

ROOT = Path(__file__).parent / 'results/jit-verifier'

def rows(name):
    return [load_result_json(line) for line in (ROOT / name).read_text().splitlines()]

def decision(answers, key='name'):
    return all(v['probability'] >= .5 for v in answers if v[key] != 'loading')

measure = rows('measurement.jsonl')
agree = sum(decision(r['response']['answers']) == r['judge_b'] for r in measure)
tokens = sum(r['response']['usage']['input_tokens'] for r in measure)
cache = sum(r['response']['usage']['input_tokens_details']['cached_tokens'] for r in measure)
write = sum(r['response']['usage']['input_tokens_details']['cache_write_tokens'] for r in measure)
cost = ((tokens-cache-write)*.1 + cache*.01 + write*.125)/1e6
print(f'Recorded returns: n={len(measure)}, median {statistics.median(r["latency_ms"] for r in measure):.1f} ms, '
      f'agreement {agree}/{len(measure)} ({agree/len(measure):.0%}), input tokens {tokens}, '
      f'median input tokens {statistics.median(r["response"]["usage"]["input_tokens"] for r in measure):.0f}, '
      f'cached {cache}, cache writes {write}, estimated cost ${cost:.6f}.')
print('\n| Recorded task | Judge B | Verifier | Agree | Latency ms |')
print('|---|---:|---:|---:|---:|')
for r in measure:
    v = decision(r['response']['answers'])
    print(f'| {r["task"]} | {int(r["judge_b"])} | {int(v)} | {int(v == r["judge_b"])} | {r["latency_ms"]:.1f} |')

if not all((ROOT / f'{arm}.judged.jsonl').exists() for arm in ['off','on']):
    raise SystemExit(0)
arms = {arm: rows(f'{arm}.judged.jsonl') for arm in ['off','on']}
print('\n| WEBJIT_VERIFY | Judge A | Judge B | Median wall s | Recorded model calls (total) |')
print('|---|---:|---:|---:|---:|')
for arm, rs in arms.items():
    print(f'| {arm} | {sum(r["judge_a"]["verdict"] for r in rs)}/{len(rs)} | '
          f'{sum(r["judge_b"]["verdict"] for r in rs)}/{len(rs)} | '
          f'{statistics.median(r["wall_s"] for r in rs):.2f} | {sum(r["model_calls"] for r in rs)} |')
print('\n| Task | Off B | On B | Last verifier | Agreement with on B |')
print('|---|---:|---:|---|---|')
off = {r['task']:r for r in arms['off']}
agreement = []
for r in arms['on']:
    v = r.get('verifier')
    if isinstance(v, dict):
        predicted = decision(v['verdicts'], 'requirement_id')
        agree = predicted == r['judge_b']['verdict']
        agreement.append(agree)
        label = str(int(predicted)); match = str(int(agree))
    else:
        label = str(v) if v else 'not reached'
        match = 'n/a'
    print(f'| {r["task"]} | {int(off[r["task"]]["judge_b"]["verdict"])} | {int(r["judge_b"]["verdict"])} | {label} | {match} |')
print(f'\nLast attempted return agreement: {sum(agreement)}/{len(agreement)}; unavailable/not reached excluded only from agreement, never from gate denominator.')
complete = all(len(rs)==20 for rs in arms.values()) and set(off)=={r['task'] for r in arms['on']}
ratio = statistics.median(r['wall_s'] for r in arms['on']) / statistics.median(r['wall_s'] for r in arms['off'])
held = complete and sum(r['judge_b']['verdict'] for r in arms['on']) >= sum(r['judge_b']['verdict'] for r in arms['off']) and ratio <= 1.15
print(f'Gate held: {held}; wall ratio {ratio:.4f} ({(ratio-1)*100:+.2f}%).')

for arm, rs in arms.items():
    events = [t for r in rs for t in r.get('webjit', {}).get('trace', []) if t.get('kind') == 'verifier']
    scored = [t['verifier'] for t in events if isinstance(t.get('verifier'), dict)]
    errors = sum(bool(r.get('error')) for r in rs)
    exhausted = sum(r.get('model_calls', 0) == 12 and not r.get('completed') for r in rs)
    unavailable = sum(t.get('verifier') == 'unavailable' for t in events)
    judge_errors = {k: sum(r[k].get('status') == 'ungraded' for r in rs) for k in ['judge_a', 'judge_b']}
    print(f'{arm}: judge errors {judge_errors}.')
    print(f'{arm}: row errors {errors}, exhausted call cap {exhausted}, verifier attempts {len(events)}, unavailable {unavailable}.')
    if scored:
        print(f'Live verifier median latency {statistics.median(v["latency_ms"] for v in scored):.1f} ms; '
              f'rejected attempted returns {sum(not decision(v["verdicts"], "requirement_id") for v in scored)}.')
