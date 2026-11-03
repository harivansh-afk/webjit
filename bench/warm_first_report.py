"""Summarize frozen warm-first runs; never select or rerun individual tasks."""
import collections
import json
import statistics
from pathlib import Path

ROOT=Path(__file__).resolve().parent.parent
OUT=ROOT/'bench/results/warm-first'

def read(path):return [json.loads(l) for l in path.read_text().splitlines() if l.strip()]
def median(rows):return f'{statistics.median(r["wall_s"] for r in rows):.2f}' if rows else '—'
def passed(rows,key):return sum(r.get(key,{}).get('verdict') is True for r in rows)
def table(groups):
    lines=['| Arm | n | Judge A | Judge B | Median wall s | Mean calls | Mean tokens |',
           '|---|---:|---:|---:|---:|---:|---:|']
    for name,rows in groups:
        n=len(rows)
        lines.append(f'| {name} | {n} | {passed(rows,"judge_a")}/{n} | {passed(rows,"judge_b")}/{n} | {median(rows)} | {statistics.mean(r["model_calls"] for r in rows):.2f} | {statistics.mean(r["input_tokens"]+r["output_tokens"] for r in rows):,.0f} |' if rows else f'| {name} | 0 | — | — | — | — | — |')
    return '\n'.join(lines)

def main():
    groups={name:read(OUT/(name+'.judged.jsonl')) for name in ('answer','off','on')}
    for name,n in [('answer',38),('off',83),('on',83)]:
        assert len(groups[name])==n and len({r['task'] for r in groups[name]})==n
    assert {r['task'] for r in groups['off']}=={r['task'] for r in groups['on']}
    manifest=json.loads((OUT/'answer-manifest.json').read_text())
    assert {r['binary_sha256'] for name in ('answer','on') for r in groups[name]}=={manifest['binary_sha256']}
    assert len({r['binary_sha256'] for r in groups['off']})==1
    assert all(r.get('bdu',{}).get('sdk_invoked',0)==0 for r in groups['off'])
    assert all(not r.get('warm_attempted') and not r.get('warm_accepted') and not r.get('warm_ms') for r in groups['off'])
    accepted=[r for r in groups['answer'] if r.get('p',0)>=.9]
    delivered=[r for r in groups['answer'] if r.get('accepted')]
    warm=[r for r in groups['on'] if r.get('warm_accepted')]
    warm_ids={r['task'] for r in warm}
    fallback=[r for r in groups['on'] if r.get('warm_attempted') and not r.get('warm_accepted')]
    before=read(ROOT/'bench/results/jit-answer.judged.jsonl')
    old=[r for r in before if r.get('p',0)>=.9]
    lines=['# Warm-first live measurement','',
           'One repeat per arm, as requested. Sonnet 5.5; unchanged bench/judge.py; build-3 browser on port 19232 with a fresh scratch profile. The full-split off/on arms retain one scratch profile. Final answerability is rerun on a fresh scratch profile after the SDK JSON-header correction. Registry replay is disabled in both full-split arms. The planner uses the default whole DSL prompt.', '',
           f'Live answerability coverage at p >= 0.90: **{len(old)}/38 ({len(old)/38:.1%}) before → {len(accepted)}/38 ({len(accepted)/38:.1%}) after**. Accepted Judge B: **{passed(old,"judge_b")}/{len(old)} before → {passed(accepted,"judge_b")}/{len(accepted)} after**. All-task median wall: {median(before)}s → {median(groups["answer"])}s; accepted-only median: {median(old)}s → {median(accepted)}s.', '',
           f'Completed accepted answers after fixes: {len(delivered)}/38, Judge B {passed(delivered,"judge_b")}/{len(delivered)}. Threshold-clearing runs without a completed answer: {len(accepted)-len(delivered)}; these remain in the threshold subset and count as incomplete in the offline judge.', '',
           table([('Warm-first off',groups['off']),('Warm-first on',groups['on'])]),'',
           table([('Warm accepted',warm),('Off, same tasks',[r for r in groups['off'] if r['task'] in warm_ids])]),'',
           'Calls and tokens in these tables are planner/phrasing usage; Decisions API requests and usage are separate below. Timeouts can prevent a child from returning usage, so these counters are lower bounds for interrupted requests. Warm attempts include the bounded candidate/decision/phrasing subprocess; accepted runs use one phrasing call and zero planner calls. The candidate subprocess is capped at 12 seconds; accepted rows receive one separate phrasing call capped at 30 seconds. warm_ms includes both phases, with warm_candidate_ms and warm_phrase_ms recorded separately.', '',
           f'Warm attempted: {sum(bool(r.get("warm_attempted")) for r in groups["on"])}/83; accepted: {len(warm)}/83. Flag-off rows all report false/false/zero for warm_attempted/warm_accepted/warm_ms.','',
           'The flag-off control uses the pre-header-correction binary. Subsequent runtime changes restore Content-Type: application/json for serialized SDK bodies and separate candidate/phrasing budgets inside the opt-in path; all 83 control traces show zero SDK invocations and zero warm attempts, so neither changed path was executed in the control. The corrected candidate is compared with both main and this control binary using the token-free local regression fixture (normalizing only DOM reference IDs). Each arm retains its binary hash.', '',
           '## Failures and limits','']
    for name,rows in groups.items():
        errors=collections.Counter(str(r.get('error')) for r in rows if r.get('error'))
        statuses=collections.Counter(r[k].get('status','unknown') for r in rows for k in ('judge_a','judge_b'))
        decisions=[d for r in rows for d in r.get('decisions',r.get('warm_decisions') or [])]
        events=collections.Counter(e.get('failure_class','success') if not e.get('success') else 'success' for r in rows for e in r.get('calls',r.get('bdu',{}).get('sdk_events',[])))
        lines += [f'- {name}: run errors {dict(errors)}; judge statuses {dict(statuses)}; SDK outcomes {dict(events)}; Decisions requests {len(decisions)}, usage '+json.dumps(dict(collections.Counter({k:sum(d.get('usage',{}).get(k,0) or 0 for d in decisions) for k in ('input_tokens','output_tokens')})))+'.']
    warm_errors=collections.Counter(r.get('warm_error') for r in groups['on'] if r.get('warm_error'))
    lines += ['', f'Warm fallback: {len(fallback)} tasks; median attempted-phase overhead {statistics.median(r["warm_ms"] for r in fallback)/1000:.2f}s.' if fallback else 'No warm fallbacks.', 'Warm outcomes: '+json.dumps(dict(warm_errors)), '', 'The before comparison is historical, not interleaved. Single repeats do not establish statistical equivalence or a default-rollout win. Page CORS, HTTP errors, missing endpoint coverage, and task constraints still apply. Early preliminary answer runs were discarded for a redirect-test defect and a build/link overlap. The first complete answer run also exposed a JSON Content-Type compatibility issue; final coverage uses the full corrected rerun. A preliminary warm trial was also discarded when it exposed a combined candidate/phrasing deadline; the final warm trial uses separate budgets. No task was selectively retried.', '',
              '## Reproduction', '', '```sh',
              'sh bench/results/warm-first/launch.sh > /tmp/bdu-warm-first/browser.log 2>&1',
              'uv run --no-project python bench/warm_first_measure.py --phase off',
              'uv run --no-project python bench/warm_first_measure.py --phase on',
              '# Restart the owned scratch browser with a fresh profile before answerability.',
              'uv run --no-project python bench/warm_first_measure.py --phase answer',
              'uv run --no-project python bench/warm_first_report.py',
              'cargo test --workspace --lib',
              'cargo test -p bdu --bin bdu',
              'uv run --project jit python -m unittest discover -s jit/tests -q',
              "uv run --no-project --with anthropic --with selectolax python -m unittest discover -s bench -p 'test_harness.py'",'git diff --check','```','',
              'The measurement driver records the exact answer and full-split harness commands, supplies the OpenAI key from the requested file without printing it, and runs the unchanged judge stream after each row. answer-manifest.json freezes atlas and answer binary hashes; full-split rows retain binary hashes and prompt provenance.']
    (OUT/'report.md').write_text('\n'.join(lines)+'\n')
    print('\n'.join(lines[:11]))

if __name__=='__main__':main()
