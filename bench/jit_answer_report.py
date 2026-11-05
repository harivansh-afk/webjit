"""Report automatic live SDK answers against unchanged historical UI controls."""
from result_compat import loads as load_result_json
import json
import statistics
from pathlib import Path
from collections import Counter
ROOT=Path(__file__).resolve().parent.parent
BASE=ROOT/'bench/results'
def read(path):return [load_result_json(l) for l in path.read_text().splitlines() if l] if path.exists() else []

def main():
    runs=read(BASE/'jit-answer.jsonl');judged=read(BASE/'jit-answer.judged.jsonl')
    ids={t['id'] for t in load_result_json((ROOT/'bench/jit-runtime-tasks.json').read_text())}
    controls=[r for r in read(BASE/'easy83-owned-main-native-r2.judged.jsonl') if r['task'] in ids]
    lookup={r['task']:r for r in judged}
    # Only replace initially malformed scores; preserve every original judgment.
    for retry in read(BASE/'jit-answer.rejudged.jsonl'):
        for key in retry['retry_only']:
            if lookup[retry['task']][key].get('status')=='ungraded':lookup[retry['task']][key]=retry[key]
    rows=[lookup.get(r['task'],r) for r in runs]
    groups=[('Live / 32 Easy',[r for r in rows if r['task'] in ids]),('UI / same 32, both repeats',controls),('UI / same 32, repeat 1',[r for r in controls if r['repeat']==1]),('Live / six arbitrary',[r for r in rows if r['task'] not in ids]),('Live / all 38',rows)]
    lines=['# Live SDK answerability arm','', 'One fixed repeat per task; zero planner calls and at most one Sonnet 5.5 phrasing call. Up to eight candidate sequences, a 40-second total deadline. Decisions predicates grade actual live rows and a choice selects among the top three plus abstention. Threshold: p >= 0.90. Historical UI controls are unchanged; this is not an interleaved comparison.','', '| Scope | n | Judge A | Judge B | Median wall s | Accepted | Accepted passing B |','|---|---:|---:|---:|---:|---:|---:|']
    for label,rs in groups:
        if not rs:continue
        accepted=[r for r in rs if r.get('p',0)>=.9]
        scores=[sum(r.get(k,{}).get('verdict',False) for r in rs) for k in ['judge_a','judge_b']]
        lines.append(f"| {label} | {len(rs)} | {scores[0]}/{len(rs)} | {scores[1]}/{len(rs)} | {statistics.median(r['wall_s'] for r in rs):.2f} | {len(accepted) if label.startswith('Live') else '—'} | {sum(r.get('judge_b',{}).get('verdict',False) for r in accepted) if label.startswith('Live') else '—'} |")
    lines+=['','| Task | Best candidate | p | A | B | Wall s | UI B | UI median s |','|---|---|---:|---|---|---:|---:|---:|']
    for r in rows:
        control=[c for c in controls if c['task']==r['task']]
        candidate=(r.get('best_candidate') or {}).get('function','none')
        score=lambda k:'yes' if r.get(k,{}).get('verdict') else 'no ('+r.get(k,{}).get('status','pending')+')'
        ui=f"{sum(c['judge_b']['verdict'] for c in control)}/{len(control)}" if control else '—'
        wall=f"{statistics.median(c['wall_s'] for c in control):.2f}" if control else '—'
        lines.append(f"| {r['task_definition']['goal'].replace('|','/')} | {candidate} | {r.get('p',0):.3f} | {score('judge_a')} | {score('judge_b')} | {r['wall_s']:.2f} | {ui} | {wall} |")
    lines+=['','## Audit and limitations','',f"Measured {len(runs)}/38 runs; judged {len(judged)}/38. Planner calls: {sum(r.get('planner_calls',0) for r in runs)}; phrasing attempts: {sum(r.get('model_calls',0) for r in runs)}. Maximum wall: {max((r['wall_s'] for r in runs),default=0):.3f}s.", '',
            'Candidate construction shares the offline builder: recorded argument tuples, a goal noun choice, and recorded listing/detail links. A fixed lexical rank selects at most eight sequences, preferring function coverage; no old answerability probability ranks candidates. Calls execute through the current main webjit Python runtime and site prelude. Atlas and binary hashes are checked before each task. Programs, done() rows, SDK telemetry, API exchanges and phrase requests/responses are retained in jit-answer-audit/.', '',
            'Judge prompts are unchanged. The new arm is added to the observation whitelist. Chosen host rows are serialized with main text before navigation links and capped at 60,000 characters (the same observation given to phrasing); mechanical 3,400-character fragments fit the existing per-entry judge bound. All candidate rows remain in raw artifacts. This richer selected-row observation differs from the historical UI control observation budget. Decisions/phrasing truncation is explicit; no omitted facts are inferred. Wall includes navigation, candidate execution, grading, selection, phrasing and tab cleanup; offline atlas compilation and judging are excluded.','', 'Errors:','']
    for reason,n in Counter(error for r in runs for error in r.get('errors',[])).items():lines.append(f'- {n}: {reason}')
    fail=Counter()
    for r in runs:
        audit=Path(r['audit_dir'])/'result.json'
        if audit.exists():
            for c in load_result_json(audit.read_text())['candidates']:
                if not c.get('ok'):fail[(c.get('error') or 'unknown').split(':')[0]]+=1
    events=Counter(event.get('failure_class','success') if not event.get('success') else 'success' for r in runs for event in r.get('calls',[]))
    decisions=[d for r in runs for d in r.get('decisions',[])]
    accepted=[r for r in rows if r.get('p',0)>=.9]
    lines+=['', 'Recorded SDK events: '+json.dumps(events)+'. Events are a lower bound when a candidate process times out before final JSON.',
            '',f'Decisions: {len(decisions)} requests; median latency {statistics.median(d["latency_s"] for d in decisions):.3f}s. Phrasing input/output tokens: {sum(r["input_tokens"] for r in runs):,}/{sum(r["output_tokens"] for r in runs):,}.',
            '',f'Accepted subset median wall: {statistics.median(r["wall_s"] for r in accepted):.2f}s.' if accepted else '',
            '', 'Phase limits are fixed: session open 3s, root navigation 9s, noun choice 5s (parallel with opening), each candidate 4s, grade 6s, best choice 3s; candidate execution reserves 15s for grading/phrasing. The outer deadline is 39s plus at most 1s for cleanup. ESPN and Allrecipes failed during the 3s session-open phase, before any candidate ran; neither reached the 40s task limit. No task was selectively rerun.',
            '', 'The live arm does not beat the UI control on accuracy. The lower aggregate wall includes quick abstentions and failures, so it is not a like-for-like successful-task speedup. Five high-probability decisions all pass B in this sample, but they cover only 5/38 tasks. Cookpad cookies and NPR pass B below the decision threshold; constraints and missing coverage remain the main recall limitation.']
    lines+=['', 'Candidate execution failures: '+json.dumps(fail), '', 'Commands:', '', '```sh','uv run --project jit python -m unittest discover -s jit/tests -q','uv run --project jit python bench/jit_answer.py','uv run bench/jit_judge_stream.py bench/results/jit-answer.jsonl --expected 38','uv run --project jit python bench/jit_answer_report.py','```']
    (BASE/'jit-answer-report.md').write_text('\n'.join(lines)+'\n')
    print('\n'.join(lines[:13]))

if __name__=='__main__':main()
