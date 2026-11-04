"""Summarize complete experiment arms, retaining failures and usage gaps."""
import argparse
from collections import Counter
import json
from pathlib import Path
from statistics import median

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT/'bench/results/step-verify-v2'
LIMIT = 83

def rows(path):
    return [json.loads(line) for line in path.read_text().splitlines()] if path.exists() else []

def category(reason):
    for fragment in ['choice budget','page not-ready','page identity mismatch','intended effect not applied','Unproven requirements','program ended without return','missing run_program','step verifier unavailable','Ungrounded answer','No requirements','click had no effect','LookupError','expect','landed on an error page','ref e','ParseError']:
        if fragment in reason: return fragment
    return reason.split('\n')[0][:120]

def deopt_family(reason):
    detail = category(reason)
    for prefix, label in (
        ('RuntimeError: action failed:', 'native action failure'),
        ('The return was a raw page dump', 'raw page dump'),
        ('navigate to ', 'navigation policy'),
        ('The site blocked access', 'blocked-site answer contract'),
        ('RegexError:', 'RegexError'),
    ):
        if detail.startswith(prefix):
            return label
    return detail

def summarize(mode, repeat):
    path=OUT/f'{mode}-r{repeat}.jsonl'
    raw=rows(path)
    judged=rows(path.with_suffix('.judged.jsonl'))
    expected={r['id'] for r in json.loads((ROOT/'bench/omw-easy.json').read_text())[:LIMIT]}
    assert len(raw)==LIMIT and {r['task'] for r in raw}==expected, (path,len(raw))
    assert len(judged)==LIMIT and {r['task'] for r in judged}==expected, (path,len(judged))
    events=[e for r in raw for e in r.get('bdu',{}).get('decision_events',[])]
    calls=[e for e in events if e['kind'] in ('step','choice','proof')]
    usage=[(e.get('response') or {}).get('usage',{}) for e in calls]
    inputs=sum(u.get('input_tokens',0) for u in usage)
    cached=sum(u.get('input_tokens_details',{}).get('cached_tokens',0) for u in usage)
    writes=sum(u.get('input_tokens_details',{}).get('cache_write_tokens',0) for u in usage)
    writes_30m=sum(u.get('input_tokens_details',{}).get('cache_write_tokens_details',{}).get('ttl_30m_tokens',0) for u in usage)
    writes_12h=sum(u.get('input_tokens_details',{}).get('cache_write_tokens_details',{}).get('ttl_12h_tokens',0) for u in usage)
    assert writes == writes_30m + writes_12h, 'cache writes need explicit TTL cost attribution'
    errors=sum(bool(r.get('error')) for r in raw)
    original_path=path.with_suffix('.judged.original')
    original_judged=rows(original_path) if original_path.exists() else judged
    initial_errors=sum(r.get(j,{}).get('status')=='ungraded' for r in original_judged for j in ('judge_a','judge_b'))
    eligible=[r for r in judged if not r.get('ineligible')]
    deopts=Counter(category(e.get('reason','')) for r in raw for e in r.get('bdu',{}).get('deopts',[]))
    fallback=Counter('low confidence twice' if 'confidence below' in e.get('reason','') else 'choice budget' if 'choice budget' in e.get('reason','') else 'candidate set empty' for r in raw for e in r.get('bdu',{}).get('deopts',[]) if 'choice confidence below' in e.get('reason','') or 'choice candidates empty' in e.get('reason','') or 'choice budget' in e.get('reason',''))
    page_counts=[r['pages_after'] for r in raw if isinstance(r.get('pages_after'),int)]
    answers=[r for r in raw if r.get('completed')]
    recovered_answers=sum(any(a.get('name')=='ready' and a.get('probability',1)<0.5 for e in r.get('bdu',{}).get('decision_events',[]) for a in (e.get('response') or {}).get('answers',[])) for r in answers)
    terminal_not_ready=0
    flagged_source_answers=0
    def page_url(text):
        return next((line[4:].strip() for line in text.splitlines() if line.startswith('url ')), None)
    for r in answers:
        events_for_row=r.get('bdu',{}).get('decision_events',[])
        flagged={page_url(e.get('input',{}).get('page','')) for e in events_for_row if e.get('kind')=='step' and any(a.get('name')=='ready' and a.get('probability',1)<0.5 for a in (e.get('response') or {}).get('answers',[]))}
        flagged.discard(None)
        proofs=[e for e in events_for_row if e.get('kind')=='proof']
        if proofs:
            cited={page_url(p.get('page','')) for p in proofs[-1].get('input',{}).get('proofs',[])}
            flagged_source_answers+=bool(cited & flagged)
        steps=[e for e in r.get('bdu',{}).get('decision_events',[]) if e['kind']=='step']
        if steps:
            aa=(steps[-1].get('response') or {}).get('answers',[])
            terminal_not_ready+=any(a.get('name')=='ready' and a.get('probability',1)<0.5 for a in aa)
    return dict(mode=mode,repeat=repeat,n=len(raw),judge_a=sum(r['judge_a']['verdict'] for r in judged),judge_b=sum(r['judge_b']['verdict'] for r in judged),
                eligible=len(eligible),eligible_a=sum(r['judge_a']['verdict'] for r in eligible),eligible_b=sum(r['judge_b']['verdict'] for r in eligible),
                median_wall=median(r['wall_s'] for r in raw),planner_calls=sum(r.get('model_calls',0) for r in raw),decision_calls=len(calls),
                planner_input=sum(r.get('input_tokens',0) for r in raw),planner_output=sum(r.get('output_tokens',0) for r in raw),
                decisions_input=inputs,decisions_cached=cached,decisions_write_30m=writes_30m,decisions_write_12h=writes_12h,
                decisions_cost=((inputs-cached-writes)*0.10+cached*0.01+writes_30m*0.125+writes_12h*0.25)/1e6,
                decision_latency_median=median(e['latency_ms'] for e in calls) if calls else None,
                decision_latency_over_1s=sum(e['latency_ms']>1000 for e in calls),
                decision_errors=sum(bool(e.get('error')) for e in calls),errors=errors,
                initial_judge_errors=initial_errors,judge_retry_attempts=sum(r.get('judge_retry_count',0) for r in judged),
                judge_errors=sum(r.get(j,{}).get('status')=='ungraded' for r in judged for j in ('judge_a','judge_b')),
                deopts=dict(deopts),deopt_families=dict(Counter(deopt_family(e.get('reason','')) for r in raw for e in r.get('bdu',{}).get('deopts',[]))),fallbacks=dict(fallback),choice_taken=sum(e['kind']=='choice_taken' for e in events),
                choice_reentries=sum(e['kind']=='choice_reentry' for e in events),choice_calls=sum(e['kind']=='choice' for e in events),
                choice_action_errors=sum(e['kind']=='choice_action_error' for e in events),
                recheck_mismatches=sum(e['kind']=='recheck_mismatch' for e in events),
                answers_from_not_ready=sum(bool(r.get('answer_from_not_ready')) for r in answers) if mode=='on' else None,
                not_ready_answer_share=(sum(bool(r.get('answer_from_not_ready')) for r in answers)/len(answers) if answers else None) if mode=='on' else None,
                sonnet_reentries=sum(max(0,r.get('model_calls',0)-1) for r in raw),
                completed=len(answers),not_ready_terminal=terminal_not_ready if mode=='on' else None,recovered_answers=recovered_answers if mode=='on' else None,flagged_source_answers=flagged_source_answers if mode=='on' else None,
                unknown_usage=sum('bdu' not in r for r in raw),
                pages_after_min=min(page_counts) if page_counts else None,pages_after_max=max(page_counts) if page_counts else None,
                cleanup_errors=sum(bool(r.get('cleanup_error')) for r in raw),
                load_median=median(float(r['loadavg_start'].split()[0]) for r in raw if r.get('loadavg_start')),
                binary_sha256=sorted({r['binary_sha256'] for r in raw if r.get('binary_sha256')}))

def main():
    global OUT, LIMIT
    parser=argparse.ArgumentParser()
    parser.add_argument('--output',type=Path,default=OUT)
    parser.add_argument('--limit',type=int,default=83)
    parser.add_argument('--mode',choices=['both','on','off'],default='both')
    parser.add_argument('--repeats',type=int,default=2)
    args=parser.parse_args()
    OUT=args.output.resolve()
    LIMIT=args.limit
    modes=('off','on') if args.mode=='both' else (args.mode,)
    summaries=[summarize(mode,repeat) for repeat in range(1,args.repeats+1) for mode in modes]
    gate=LIMIT==83 and args.mode=='both' and all(s['judge_errors']==0 for s in summaries) and all(summaries[i+1]['judge_b']>summaries[i]['judge_b'] and summaries[i+1]['median_wall']<=summaries[i]['median_wall'] for i in range(0,len(summaries),2))
    hashes={h for s in summaries for h in s['binary_sha256']}
    assert len(hashes)==1, 'mixed binary measurement cannot support an acceptance decision'
    manifest_path=OUT/'manifest.json'
    if manifest_path.exists():
        manifest=json.loads(manifest_path.read_text())
        assert hashes=={manifest['binary_sha256']}, 'rows do not match the recorded build'
    audit=json.loads((ROOT/'docs/evidence/step-verify-calibration.json').read_text())
    labels=Counter(r['manual_assessment'] for r in audit)
    # Diagnostic only: do not treat missing CLI usage as zero planner work.
    # The acceptance gate and primary scores retain the all-task denominator.
    usage_complete_pairs = []
    if args.mode == 'both':
        for repeat in range(1, args.repeats + 1):
            off = {r['task']: r for r in rows(OUT/f'off-r{repeat}.jsonl')}
            on = {r['task']: r for r in rows(OUT/f'on-r{repeat}.jsonl')}
            common = sorted(t for t in off.keys() & on.keys() if 'bdu' in off[t] and 'bdu' in on[t])
            usage_complete_pairs.append(dict(
                repeat=repeat, n=len(common), excluded_tasks=sorted((off.keys() | on.keys()) - set(common)),
                off_planner_calls=sum(off[t]['model_calls'] for t in common),
                on_planner_calls=sum(on[t]['model_calls'] for t in common),
                off_median_wall=median(off[t]['wall_s'] for t in common) if common else None,
                on_median_wall=median(on[t]['wall_s'] for t in common) if common else None,
            ))
    result={'default_flip':gate,'arms':summaries,'usage_complete_pairs':usage_complete_pairs,
            'calibration_audit':dict(n=len(audit),counts=dict(labels),false_mismatch_rate=labels['false']/len(audit)),
            'pricing_usd_per_million':dict(uncached=0.10,cached=0.01,write_30m=0.125,write_12h=0.25),
            'provenance':json.loads(manifest_path.read_text()) if manifest_path.exists() else None}
    compact=[]
    for arm in summaries:
        path=OUT/f"{arm['mode']}-r{arm['repeat']}.jsonl"
        judgments={r['task']:r for r in rows(path.with_suffix('.judged.jsonl'))}
        for row in rows(path):
            judged=judgments[row['task']]
            item={k:row.get(k) for k in ('task','wall_s','model_calls','decision_calls','choice_calls','choice_reentries','input_tokens','output_tokens','completed','error','not_ready_reads','answer_from_not_ready','binary_sha256','pages_after','cleanup_error','judge_retry_count')}
            item.update(mode=arm['mode'],repeat=arm['repeat'],judge_a=judged['judge_a'],judge_b=judged['judge_b'],
                        deopts=[e.get('reason') for e in row.get('bdu',{}).get('deopts',[])])
            compact.append(item)
    (OUT/'task-summary.json').write_text(json.dumps(compact,indent=2)+'\n')
    (OUT/'summary.json').write_text(json.dumps(result,indent=2)+'\n')
    print('| Arm | Judge A | Judge B | Median wall | Planner calls | Decisions calls | Choice reentries | Planner tokens in/out | Decisions USD |')
    print('|---|---:|---:|---:|---:|---:|---:|---:|---:|')
    for s in summaries:
        print(f"| {s['mode']} r{s['repeat']} | {s['judge_a']} | {s['judge_b']} | {s['median_wall']:.2f}s | {s['planner_calls']} | {s['decision_calls']} | {s['choice_reentries']} | {s['planner_input']:,} / {s['planner_output']:,} | ${s['decisions_cost']:.6f} |")
    print(json.dumps(result,indent=2))

if __name__=='__main__': main()
