#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Summarize fixed arms without rerolling tasks or judge errors."""
from result_compat import loads as load_result_json
import argparse
import hashlib
import json
import statistics
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

def rows(path):
    return [load_result_json(line) for line in path.read_text().splitlines()] if path.exists() else []

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--output',type=Path,default=ROOT/'bench/results/cap-loops')
    args=parser.parse_args(); folder=args.output
    historical=load_result_json((folder/'historical-audit.json').read_text())
    subset=sorted({r['task'] for r in historical['rows'] if r['empty_answer']})
    summary={'previously_capped_task_ids':subset,'arms':{}}
    table=['| Repeat / arm | N | Judge A | Judge B | Median wall s | Mean calls | Total tokens | Empty cap hits | Empty answers | Crashes | B on prior caps |',
           '|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|']
    details=[]
    for repeat in (1,2):
        for arm in ('off','on'):
            raw=rows(folder/f'{arm}-r{repeat}.jsonl')
            judged=rows(folder/f'{arm}-r{repeat}.judged.jsonl')
            if not raw:continue
            assert len({r['task'] for r in raw})==len(raw)
            assert len({r['task'] for r in judged})==len(judged)
            assert {r['task'] for r in judged} <= {r['task'] for r in raw}
            known=[r for r in raw if r.get('webjit') and r['webjit'].get('accounting_available',True)]
            caps=[r for r in raw if r.get('model_calls')==12 and not r.get('completed')]
            selected=[r for r in judged if r['task'] in subset]
            errors=[{'task':r['task'],'error':r['error']} for r in raw if r.get('error')]
            stats=dict(attempted=len(raw),judged=len(judged),
                judge_a=sum(r['judge_a']['verdict'] for r in judged),judge_b=sum(r['judge_b']['verdict'] for r in judged),
                median_wall_s=statistics.median(r['wall_s'] for r in raw),
                mean_calls=statistics.mean(r['model_calls'] for r in known) if known else None,
                total_tokens=sum(r['input_tokens']+r['output_tokens'] for r in known),
                total_calls=sum(r['model_calls'] for r in known),accounting_rows=len(known),
                cap_hits=len(caps),at_call_12=sum(r.get('model_calls')==12 for r in raw),
                empty_answers=sum(not r.get('agent_final_answer',r.get('answer','')).strip() for r in raw),
                crashes=sum('non-JSON' in r.get('error','') for r in raw),errors=errors,
                previously_capped_judge_b=sum(r['judge_b']['verdict'] for r in selected),
                previously_capped_attempted=sum(r['task'] in subset for r in raw),
                previously_capped_judged=len(selected),
                ungraded_a=sum(r['judge_a']['status']=='ungraded' for r in judged),
                ungraded_b=sum(r['judge_b']['status']=='ungraded' for r in judged),
                loop_guard_triggers=sum(r.get('loop_guard_triggers') or 0 for r in raw),
                triggered_tasks=sum(bool(r.get('loop_guard_triggers')) for r in raw),
                best_effort_returns=sum(r.get('best_effort_returns') or 0 for r in raw),
                blocked_tasks=sum(bool(r.get('blocked')) for r in raw),
                trajectory_missing=[],trajectory_errors=[],trajectory_answer_redactions=[],runtime_commits=[])
            commits=set()
            for r in raw:
                path=r.get('trajectory_path')
                if not path or not Path(path).is_file():
                    stats['trajectory_missing'].append(r['task']);continue
                t=load_result_json(Path(path).read_text());commits.add(t.get('webjit_commit'))
                if t.get('answer') != r.get('answer'):
                    if '<redacted' in t.get('answer',''):
                        stats['trajectory_answer_redactions'].append(r['task'])
                    else:
                        stats['trajectory_errors'].append([r['task'],'answer mismatch'])
                if t.get('best_effort') and t.get('evidence_contract_verdict')!='best_effort_unverified':
                    stats['trajectory_errors'].append([r['task'],'best effort proof label'])
                if arm=='on' and r.get('model_calls',0)>10:stats['trajectory_errors'].append([r['task'],'call ceiling'])
                if r.get('best_effort_returns'):
                    inputs=[e for e in t['events'] if e['kind']=='planner_input']
                    if not inputs or 'This is your final call' not in json.dumps(inputs[-1]['messages']):
                        stats['trajectory_errors'].append([r['task'],'missing final instruction'])
                if r.get('run_id') and any(j['task']==r['task'] for j in judged):
                    joined=load_result_json((Path(path).parent/'judge.json').read_text())
                    if r['run_id'] not in joined:stats['trajectory_errors'].append([r['task'],'judge not attached'])
            stats['runtime_commits']=sorted(c for c in commits if c)
            summary['arms'][f'{arm}-r{repeat}']=stats
            table.append(f"| {repeat} / {arm} | {len(raw)} | {stats['judge_a']} | {stats['judge_b']} | {stats['median_wall_s']:.2f} | {stats['mean_calls']:.2f} | {stats['total_tokens']:,} | {stats['cap_hits']} | {stats['empty_answers']} | {stats['crashes']} | {stats['previously_capped_judge_b']}/{stats['previously_capped_attempted']} |")
            details.append(f"{arm}-r{repeat}: {stats['judged']}/{len(raw)} judged; {stats['accounting_rows']}/{len(raw)} accounting rows; {stats['at_call_12']} reached call 12; {len(errors)} execution/transport errors; {stats['ungraded_a']}/{stats['ungraded_b']} ungraded A/B; {stats['triggered_tasks']} triggered tasks ({stats['loop_guard_triggers']} triggers), {stats['best_effort_returns']} best-effort returns, {stats['blocked_tasks']} blocked. Redacted trajectory answers: {len(stats['trajectory_answer_redactions'])}; missing trajectories: {len(stats['trajectory_missing'])}; trajectory consistency errors: {len(stats['trajectory_errors'])}.")
    summary['paired'] = {}
    for repeat in (1,2):
        off={r['task']:r for r in rows(folder/f'off-r{repeat}.judged.jsonl')}
        on={r['task']:r for r in rows(folder/f'on-r{repeat}.judged.jsonl')}
        common=sorted(off.keys() & on.keys())
        summary['paired'][str(repeat)] = dict(matched=len(common),
            b_gains=[k for k in common if on[k]['judge_b']['verdict'] and not off[k]['judge_b']['verdict']],
            b_losses=[k for k in common if off[k]['judge_b']['verdict'] and not on[k]['judge_b']['verdict']],
            both_pass=[k for k in common if off[k]['judge_b']['verdict'] and on[k]['judge_b']['verdict']])
    complete=all(summary['arms'].get(f'{a}-r{n}',{}).get('attempted')==83 and summary['arms'][f'{a}-r{n}']['judged']==83 for n in (1,2) for a in ('off','on'))
    eligible=complete and all(summary['arms'][f'on-r{n}']['judge_b']>=summary['arms'][f'off-r{n}']['judge_b'] and summary['arms'][f'on-r{n}']['cap_hits']<=summary['arms'][f'off-r{n}']['cap_hits']/2 for n in (1,2))
    summary['complete']=complete;summary['default_gate_passed']=eligible
    (folder/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
    text='\n'.join(table)+f'\n\nPreviously capped subset: **{len(subset)} unique task IDs**, the union of historical empty-cap tasks; fixed before new measurement. Counts use all attempted tasks; ungraded cells fail closed. Calls and tokens exclude unavailable accounting, so token totals are lower bounds if accounting is missing. Empty cap hits exclude call-12 terminal returns. Crashes means non-JSON process failures; structured errors are retained separately below.\n\n'+'\n\n'.join(details)+f'\n\nComplete two-repeat gate: {complete}. Default gate passed: {eligible}.\n'
    (folder/'report.md').write_text(text)
    print(text)

if __name__=='__main__':main()
