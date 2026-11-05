"""Summarize retained paired rows; missing judgments fail the rollout gate."""
import json
import statistics
from pathlib import Path
ROOT=Path(__file__).resolve().parent.parent
OUT=ROOT/'bench/results/explore-inline'
SCRATCH=Path('/tmp/bdu-edp')

def read(path):
    if not path.exists(): return []
    return [json.loads(line) for line in path.read_text().splitlines() if line]

def summary(name, task_ids=None):
    rows=read(OUT/(name+'.jsonl'))
    if task_ids is not None:rows=[r for r in rows if r['task'] in task_ids]
    row_ids={r['task'] for r in rows}
    judged={r['task']:r for r in read(OUT/(name+'.judged.jsonl')) if r['task'] in row_ids}
    accepted=[r for r in rows if r.get('inline_warm_accepted',0)]
    good=lambda r,key: judged.get(r['task'],{}).get(key,{}).get('verdict') is True
    return dict(arm=name,rows=len(rows),judge_a=sum(good(r,'judge_a') for r in rows),judge_b=sum(good(r,'judge_b') for r in rows),
        judged=len(judged),median_wall=statistics.median(r['wall_s'] for r in rows) if rows else None,
        mean_planner_calls=statistics.mean(len(r.get('bdu',{}).get('call_usage',[])) for r in rows) if rows else None,
        inline_attempted=sum(r.get('inline_warm_attempted') or 0 for r in rows),inline_attempted_tasks=sum(bool(r.get('inline_warm_attempted')) for r in rows),
        inline_accepted=len(accepted),inline_accepted_b=sum(good(r,'judge_b') for r in accepted),
        input_tokens=sum(r.get('input_tokens',0) for r in rows),output_tokens=sum(r.get('output_tokens',0) for r in rows),
        decisions_tokens=sum(d.get('usage',d.get('response',{}).get('usage',{})).get('input_tokens',0)+d.get('usage',d.get('response',{}).get('usage',{})).get('output_tokens',0) for r in rows for d in (r.get('warm_decisions') or [])),
        failures=[dict(task=r['task'],error=r['error']) for r in rows if r.get('error')])

def main():
    summaries=[summary(f'{arm}-{repeat}') for repeat in (1,2) for arm in ('off','on')]
    paired=[]
    for repeat in (1,2):
        common={r['task'] for r in read(OUT/f'on-{repeat}.jsonl')} & {r['task'] for r in read(OUT/f'off-{repeat}.jsonl')}
        paired.append(dict(repeat=repeat,matched=len(common),on=summary(f'on-{repeat}',common),off=summary(f'off-{repeat}',common)))
    sites=[]
    for repeat in (1,2):
        for arm in ('off','on'):
            name=f'{arm}-{repeat}'
            for site in sorted((SCRATCH/name/'atlas').glob('*')):
                crawls=[json.loads(p.read_text()) for p in site.glob('exploration/*/crawl.json')]
                if not crawls and (site/'explore.json').exists():crawls=[json.loads((site/'explore.json').read_text())]
                compiles=read(site/'compile-runs.jsonl')
                sites.append(dict(arm=name,site=site.name,pages=sum(c.get('pages_loaded',0) for c in crawls),
                    seconds=sum(c.get('seconds',0) for c in crawls),crawls=len(crawls),
                    cancelled=sum(bool(c.get('cancelled')) for c in crawls),
                    cleanup_verified=sum(c.get('cleanup_verified') is True for c in crawls),
                    incidents=[i for c in crawls for i in c.get('interference_incidents',[])],
                    task_target_checks=sum(bool(c.get('task_target')) for c in crawls),
                    label_questions=sum(c.get('label_questions',0) for c in compiles),
                    label_usd=sum(c.get('label_estimated_usd',0) for c in compiles)+sum(c.get('query_choice',{}).get('estimated_usd',0) for c in crawls),
                    compile_failures=[c.get('error') for c in compiles if c.get('status')!='ok'],
                    errors=[e for c in crawls for e in c.get('errors',[])],
                    ))
    for arm in summaries:
        arm['label_usd']=sum(s['label_usd'] for s in sites if s['arm']==arm['arm'])
    gate=all(s['rows']==83 and s['judged']==83 for s in summaries)
    for off,on in zip(summaries[::2],summaries[1::2]):
        gate=gate and on['judge_b']>=off['judge_b'] and on['median_wall']<off['median_wall']
    accepts=sum(s['inline_accepted'] for s in summaries)
    correct=sum(s['inline_accepted_b'] for s in summaries)
    gate=bool(gate and accepts and correct/accepts>=.95)
    (OUT/'summary.json').write_text(json.dumps(dict(arms=summaries,paired=paired,sites=sites,default_gate=gate),indent=2))
    lines=['# Inline first-contact exploration','','Default: **'+('gate passed; review before enabling' if gate else 'off; rollout gate not met')+'**.','',
        '| Repeat | Inline | Rows / 83 | Judge A | Judge B | Median wall s | Mean planner calls | Attempts / tasks | Accepts / B precision | Input / output tokens | Decisions tokens | Label USD |',
        '|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|']
    for s in summaries:
        arm,repeat=s['arm'].split('-')
        wall=f"{s['median_wall']:.2f}" if s['median_wall'] is not None else '—'
        calls=f"{s['mean_planner_calls']:.2f}" if s['mean_planner_calls'] is not None else '—'
        precision=f"{100*s['inline_accepted_b']/s['inline_accepted']:.1f}%" if s['inline_accepted'] else '—'
        lines.append(f"| {repeat} | {arm} | {s['rows']}/83 | {s['judge_a']} | {s['judge_b']} | {wall} | {calls} | {s['inline_attempted']}/{s['inline_attempted_tasks']} | {s['inline_accepted']} / {precision} | {s['input_tokens']:,}/{s['output_tokens']:,} | {s['decisions_tokens']:,} | ${s['label_usd']:.6f} |")
    lines += ['', 'Matched-task comparison (unpaired rows remain in the per-arm totals above):', '',
        '| Repeat | Matched tasks | Off B | On B | Off median s | On median s |',
        '|---|---:|---:|---:|---:|---:|']
    for pair in paired:
        off,on=pair['off'],pair['on']
        fmt=lambda value: f'{value:.2f}' if value is not None else '—'
        lines.append(f"| {pair['repeat']} | {pair['matched']}/83 | {off['judge_b']} | {on['judge_b']} | {fmt(off['median_wall'])} | {fmt(on['median_wall'])} |")
    lines += ['', 'Missing or failed judgments count as failures. Partial repeats cannot satisfy the gate. Planner-call means and tokens are lower bounds when the harness times out before receiving CLI JSON. Attempts count mid-run warm calls; initial warm-first attempts remain separate.','',
        '| Arm | Site | Crawl pages | Crawl s | Labels USD | Label questions | Cleanup verified / crawls |',
        '|---|---|---:|---:|---:|---:|---:|']
    for s in sites:
        if not s['crawls'] and not s['label_usd']:continue
        lines.append(f"| {s['arm']} | {s['site']} | {s['pages']} | {s['seconds']:.2f} | ${s['label_usd']:.6f} | {s['label_questions']} | {s['cleanup_verified']}/{s['crawls']} |")
    inline_sites=[s for s in sites if s['arm'].startswith('on-')]
    incidents=sum(len(s['incidents']) for s in inline_sites)
    verified=sum(s['cleanup_verified'] for s in inline_sites)
    crawls=sum(s['crawls'] for s in inline_sites)
    n=sum(s['rows'] for s in summaries if s['arm'].startswith('on-'))
    precision=f'{correct}/{accepts} ({100*correct/accepts:.1f}%)' if accepts else 'undefined (no accepts)'
    lines += ['', f'Inline fire: {accepts}/{n} tasks. Judge-B precision of inline accepts: {precision}. Detected cross-target attachment incidents: {incidents}. Inline target cleanup verified: {verified}/{crawls} completed crawl reports.']
    audit_path=OUT/'cleanup-target-audit.json'
    if audit_path.exists():
        audit=json.loads(audit_path.read_text())
        lines += ['', f"The read-only follow-up checked {audit.get('completed_crawl_roots',0)} completed crawl roots and their recorded attached targets/direct children: {len(audit['recorded_crawl_targets_or_direct_children_remaining'])} remained. Immediate checks above are not rewritten after this follow-up."]
    validation_path=OUT/'validation.json'
    if validation_path.exists():
        validation=json.loads(validation_path.read_text())
        lines += ['', f"Validation: cargo test passed {validation['cargo']['passed']} tests ({validation['cargo']['ignored']} opt-in tests ignored); pytest passed {validation['pytest']['passed']}. The runtime source matches the tested revisions."]
        if validation.get('browser_cleanup'):
            lines += ['', f"Final browser cleanup: port 19234 closed = {validation['browser_cleanup']['port_closed']}; owned Chrome processes remaining = {len(validation['browser_cleanup']['owned_chrome_processes'])}."]
    lines += ['', 'Label cost is the compiler estimate for successful batches, not billing; failed calls can make this a lower bound. It includes task and crawl compilation into each arm’s atlas. Crawl seconds include bounded cleanup. Background compilation is outside task wall time. Zero-crawl, zero-label-cost hosts are omitted from the per-site table; the full host map remains in summary.json.', '',
        '## Protocol', '',
        'Both arms start from independent empty atlas directories in each repeat. Tasks alternate on/off order; repeat 2 reverses the order. All use the same scratch browser/profile on port 19234, incremental-tree Chromium with Agent.fetch, Sonnet 5.5, observation-aware Opus 5.5 judges A/B, and the existing 12-call harness cap. Browser cookies/cache accumulate across tasks and arms; alternating order reduces but does not eliminate that carryover. Another benchmark runs concurrently on a different browser. These are comparisons only between arms in this experiment.', '',
        '## Implementation', '',
        '`BDU_EXPLORE_INLINE=1` starts the cold-host worker after initial navigation/settling, before briefing and planning. It owns a background target, blocks unsafe requests, caps charged loads and document requests at 12, and caps crawling at 40 seconds. Per-page snapshots feed the locked host compiler. Schema-backed GET/HEAD candidates publish before labels finish; pending writes cannot generate. Warm retries use the existing decision, document, navigation and phrasing gates. Parent exit or a task-lifetime stop token cancels crawling independently of labelling.', '',
        'The task recording and crawl snapshots use the same per-host writer and stable endpoint IDs. `inline_warm_attempted`, `inline_warm_accepted`, and `inline_warm_audits` preserve mid-run attempt evidence. Inline mode suppresses the redundant post-task exploration hook while retaining task compilation.', '',
        '## Commands', '', '```sh', 'git push origin explore-during-plan', 'cargo build --release', 'cargo test', '(cd jit && uv run pytest)', 'BDU_EXPERIMENT_DEADLINE=1793839500 uv run --no-project python bench/explore_inline_measure.py', 'uv run --project jit python bench/explore_inline_cleanup_audit.py', 'uv run --no-project python bench/explore_inline_atlas_audit.py', 'uv run --no-project python bench/explore_inline_report.py', 'uv run --no-project python bench/explore_inline_archive.py', '```', '',
        'The measurement manifest retains every exact harness invocation and the measured revision/binary hash. The driver reads the OpenAI key from the authorized local file without printing it. Interrupted development pilots are excluded and retained locally under pilot directories.', '',
        '## Limits and failures', '',
        'See `bench/results/explore-inline/summary.json` for task errors, compile failures and crawl summaries. Cross-target attachment is guarded and recorded; task focus is not independently sampled, so zero detected attachment incidents is not proof that every possible shared-browser effect is absent. Standard cargo tests pass with opt-in browser tests ignored; the live experiment supplies browser coverage.']
    lines += ['', 'The retained rows, judgments, accepted warm audits, compilation/crawl reports and test logs are in [evidence.tar.gz](../../bench/results/explore-inline/evidence.tar.gz), with exact byte hashes in [evidence-index.json](../../bench/results/explore-inline/evidence-index.json). Atlas ID and pending-method checks are in [atlas-invariants.json](../../bench/results/explore-inline/atlas-invariants.json). The recorded command uses this experiment’s deadline; reruns require a future deadline and fresh atlas/result paths.', '', '## Not completed', '']
    missing=[f"{s['arm']}: {s['rows']}/83 retained tasks" for s in summaries if s['rows']<83]
    lines.append('Full two-repeat measurement is incomplete: '+ '; '.join(missing)+'. The hard wall budget takes precedence; partial repeats do not establish the rollout gate.' if missing else 'Both requested repeats are complete. The runtime remains opt-in unless all gates pass.')
    lines += ['', '## Runtime failures', '']
    for s in summaries:
        for failure in s['failures']:
            lines.append(f"- {s['arm']}, `{failure['task']}`: {failure['error'].strip().splitlines()[-1]}")
    lines += ['', '## Inline acceptance failures', '']
    for repeat in (1,2):
        name=f'on-{repeat}'
        judgments={r['task']:r for r in read(OUT/(name+'.judged.jsonl'))}
        for row in read(OUT/(name+'.jsonl')):
            if not row.get('inline_warm_accepted'):continue
            verdict=judgments.get(row['task'],{}).get('judge_b',{})
            if verdict.get('verdict') is True:continue
            status='confirmed false accept' if verdict.get('status')=='graded' and verdict.get('verdict') is False else 'unverified acceptance'
            lines.append(f"- {name}, `{row['task']}`: {status}. {verdict.get('failure_reason') or 'Judge B did not complete successfully.'}")
    (ROOT/'docs/evidence/explore-inline.md').write_text('\n'.join(lines)+'\n')
    print(json.dumps(summaries,indent=2))

if __name__=='__main__':main()
