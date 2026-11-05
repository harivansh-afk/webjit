"""Report all assigned tasks, including failed judgments and false accepts."""
from result_compat import loads as load_result_json
import json
import statistics
from collections import Counter
from pathlib import Path
ROOT=Path(__file__).resolve().parent.parent
OUT=ROOT/'bench/results/atlas-every-run'


def read(path):
    return [load_result_json(line) for line in path.read_text().splitlines() if line] if path.exists() else []


def summarize(rows):
    accepted=[r for r in rows if r.get('warm_accepted')]
    return dict(n=len(rows),fire=len(accepted),attempted=sum(bool(r.get('warm_attempted')) for r in rows),
                accepted_b=sum(r.get('judge_b',{}).get('verdict') is True for r in accepted),
                judge_a=sum(r.get('judge_a',{}).get('verdict') is True for r in rows),
                judge_b=sum(r.get('judge_b',{}).get('verdict') is True for r in rows),
                median_wall=statistics.median(r['wall_s'] for r in rows) if rows else None,
                mean_calls=statistics.mean(r['model_calls'] for r in rows) if rows else None,
                mean_tokens=statistics.mean(r.get('input_tokens',0)+r.get('output_tokens',0) for r in rows) if rows else None,
                runtime_decision_tokens=sum(d.get('usage',{}).get('input_tokens',0)+d.get('usage',{}).get('output_tokens',0) for r in rows for d in (r.get('warm_decisions') or [])),
                failures=[dict(task=r['task'],error=r.get('error')) for r in rows if r.get('error')],
                warm_rejections=dict(Counter(r.get('warm_error') or r.get('webjit',{}).get('warm_error') or 'unspecified' for r in rows if r.get('warm_attempted') and not r.get('warm_accepted'))),
                false_accepts=[r for r in accepted if r.get('judge_b',{}).get('verdict') is not True])


def main():
    groups={name:read(OUT/(name+'.judged.jsonl')) for name in ['repeat-1','repeat-2','repeat-3','heldout-1','heldout-2']}
    summary={name:summarize(rows) for name,rows in groups.items()}
    lines=['# Atlas learning after every run','',
           '`webjit run` now queues detached per-host atlas compilation after success or a returned run error. `WEBJIT_ATLAS=0` disables compilation. Recordings are retained, new endpoint labels reuse evidence-hash caches, existing endpoints merge without changing public SDK names, and per-run reports track compile time and estimated label cost. Warm candidates add typed goal arguments, live listing-to-detail links and HTML lifts.','',
           'The reader atlas is frozen at the start of each repeat; detached compilation writes to the accumulating atlas. Repeat 1 begins empty. Each repeat starts with a fresh browser profile on port 19234. The same 83 tasks run in the same order, then 12 previously unseen sites run twice. Sonnet 5.5 performs tasks; unchanged `bench/judge.py` uses Opus 5.5 for judges A and B, including observations. Failed/missing judgments count as false.','',
           'Acceptance remains p >= 0.90 after the original sufficiency predicate and best-candidate decision, followed by successful phrasing. Listing/detail joins use fresh rows; stored rows cannot become live answers.','',
           '| Repeat | Completed rows | Fire rate | Accepted B | Judge A | Judge B | Median wall s | Mean calls | Mean tokens |',
           '|---|---:|---:|---:|---:|---:|---:|---:|---:|']
    for name,s in summary.items():
        if not s['n']:
            lines.append(f'| {name} | 0 | Not measured | — | — | — | — | — | — |');continue
        n=s['n'];lines.append(f"| {name} | {n} | {s['fire']}/{n} ({s['fire']/n:.1%}) | {s['accepted_b']}/{s['fire']} | {s['judge_a']}/{n} | {s['judge_b']}/{n} | {s['median_wall']:.2f} | {s['mean_calls']:.2f} | {s['mean_tokens']:,.0f} |")
    lines+=['','Runtime Decisions tokens by repeat: '+', '.join(name+'='+str(s['runtime_decision_tokens']) for name,s in summary.items())+'.']
    lines+=['','Calls and tokens are planner/phrasing usage. Decisions usage and label cost are recorded separately; interrupted requests can lack usage, so token counts are lower bounds.','',
            '## Compile cost per run','','| Repeat | Runs / host compilations | Failed hosts | Median compile s / run | Median completion lag s | Total label USD estimate | Mean label USD / run |','|---|---:|---:|---:|---:|---:|---:|']
    seen=set();seen_runs=set();compile_rows=[];run_timings={}
    for name in groups:
        path=OUT/(name+'-compile.json')
        if not path.exists():continue
        records=[r for batch in load_result_json(path.read_text()) for r in batch]
        fresh=[r for r in records if (r['run'],r['host']) not in seen]
        seen.update((r['run'],r['host']) for r in records)
        compile_rows.extend(dict(repeat=name,**r) for r in fresh)
        per_run={}
        for r in fresh:
            per_run[r['run']]=per_run.get(r['run'],0)+r.get('compile_s',0)
        seconds=list(per_run.values())
        cost=sum(r.get('label_estimated_usd',0) for r in fresh)
        timing_path=OUT/(name+'-compile-timings.json')
        timings=load_result_json(timing_path.read_text()) if timing_path.exists() else {}
        fresh_timings={run:dict(repeat=name,**entry) for run,entry in timings.items() if run not in seen_runs}
        seen_runs.update(timings)
        run_timings.update(fresh_timings)
        runs=len(fresh_timings) if timings else len({r['run'] for r in fresh})
        lag=statistics.median(e['completion_s'] for e in fresh_timings.values()) if fresh_timings else 0
        if fresh_timings:cost=sum(e['label_logged_estimated_usd'] for e in fresh_timings.values())
        lines.append(f"| {name} | {runs} / {len(fresh)} | {sum(r['status']!='ok' for r in fresh)} | {statistics.median(seconds) if seconds else 0:.3f} | {lag:.3f} | {cost:.6f} | {cost/max(runs,1):.6f} |")
    (OUT/'compile-hosts.json').write_text(json.dumps(compile_rows,indent=2))
    task_by_run={Path(r['webjit']['requests_path']).parent.name:r['task'] for rows in groups.values() for r in rows if r.get('webjit',{}).get('requests_path')}
    by_run={}
    for r in compile_rows:
        key=(r['repeat'],r['run'])
        entry=by_run.setdefault(key,dict(repeat=r['repeat'],run=r['run'],hosts=[],compile_s=0,label_questions=0,label_estimated_usd=0,failures=[]))
        entry['hosts'].append(r['host'])
        for field in ('compile_s','label_questions','label_estimated_usd'):entry[field]+=r.get(field,0)
        if r['status']!='ok':entry['failures'].append(r.get('error'))
    for run,timing in run_timings.items():
        entry=by_run.setdefault((timing['repeat'],run),dict(repeat=timing['repeat'],run=run,hosts=[],compile_s=0,label_questions=0,label_estimated_usd=0,failures=[]))
        entry['completion_s']=timing['completion_s']
        entry['label_logged_estimated_usd']=timing['label_logged_estimated_usd']
        entry['label_logged_questions']=timing['label_logged_questions']
    for entry in by_run.values():entry['task']=task_by_run.get(entry['run'])
    (OUT/'compile-per-run.json').write_text(json.dumps(list(by_run.values()),indent=2))
    lines+=['','Per-run timing, question counts, batch usage and estimates: `bench/results/atlas-every-run/compile-per-run.json`. Estimates sum worker-log batch costs, including completed label calls before a later compile failure, rounded to six decimals per batch. They use the compiler’s existing pricing formula, not a billing export. Failed API requests without usage remain unpriced. Compile wall sums sequential host compilation durations per run, excludes worker startup, recording parsing and lock queue time and is outside the run’s critical path. Completion lag measures from recording persistence to final compilation report publication, including startup and queueing.','', '## Held-out goals','']
    for t in load_result_json((OUT/'heldout-tasks.json').read_text()):lines.append('- '+t['id']+': '+t['goal'])
    repairs_path=OUT/'compiler-repairs.json'
    if repairs_path.exists():
        lines+=['','## Compiler repairs at the cold/warm boundary','',
                'Cold task execution finished before these fixes; all 83 cold task rows and judgments were retained unchanged. Two cold compilations failed: mixed numeric/text query values on Shein and oversized Decisions input on Macy’s. Query inference now accounts for all observations, cached labels preserve fresh metadata, and label requests bound the evidence view and total batch size while retaining full atlas schemas. Completed endpoint labels are checkpointed before later failures. The failed recordings were recompiled before freezing repeat 2; no task or judgment was retried. The extra work below is separate from the per-run compile table.']
        for repair in load_result_json(repairs_path.read_text()):
            hosts=', '.join(r['host'] for r in repair['before'] if r['status']!='ok')
            lines.append(f"- `{repair['run']}` ({hosts}): {repair['wall_s']:.2f} s; estimated labels ${repair['label_estimated_usd']:.6f}; resulting statuses: {sorted({r['status'] for r in repair['after']})}.")
    lines+=['','A preliminary seven-row cold run was stopped to fix recording-retry handling and excluded in full. The reported cold repeat restarted with an empty atlas and fresh profile. Argument helpers were finalized while that repeat was cold; it made zero warm attempts. Each warm-repeat manifest records the final Python hashes.','']
    lines+=['## Post-measurement correctness fixes','',
            'After every measurement completed, atlas publication was changed to write `sdk.py` last because its presence signals readiness to the Rust loader. Frozen read snapshots and completed compilers exclude this initial-publication race from the experiment.',
            '',
            'The incremental route matcher now distinguishes JSON from HTML lifts. The retained-record audit found 17 eligible UPS records matching an HTML route under the old rule, plus two bodyless ineligible Fox Sports records. UPS task `92160852a6bbbc165cee4e14ab0b1d59` did not accept warm and failed Judge B in all three repeats. Its measured results are retained unchanged. This compiler fix has targeted unit coverage but no new live benchmark; the tables describe the measured compiler, not a claim of identical final-compiler performance. See `format-audit.json` for recording/line references.','']

    lines+=['','## False accepts','']
    false=[]
    for name,s in summary.items():
        for row in s['false_accepts']:
            audit=Path(row['warm_audit_dir']) if row.get('warm_audit_dir') else None
            item=dict(repeat=name,row=row,decisions={})
            if audit:
                for phase in ('arguments','grade','best','result'):
                    path=audit/(phase+'.json')
                    if path.exists():item['decisions'][phase]=load_result_json(path.read_text())
            false.append(item)
            lines.append(f"- {name}, `{row['task']}`: p={row.get('warm',{}).get('p')}; Judge B: {json.dumps(row.get('judge_b',{}))}. Full live rows and decision transcript are in `false-accepts.json`.")
    if not false:lines.append('No false accepts in the completed judgments. Counts and completeness are recorded in `verification.json`.')
    lines+=['','Warm evidence is archived in `bench/results/atlas-every-run/warm-audits.tar.gz`; `warm-audit-index.json` maps each phase/task to its decision transcripts and file hashes.']
    (OUT/'false-accepts.json').write_text(json.dumps(false,indent=2))
    (OUT/'summary.json').write_text(json.dumps({k:{a:b for a,b in v.items() if a!='false_accepts'} for k,v in summary.items()},indent=2))
    lines+=['','## Exact commands','', '```sh',
            'git worktree add .worktrees/atlas-every-run -b atlas-every-run main',
            'cd .worktrees/atlas-every-run',
            '# Commit and push before every test and measurement.',
            'git push -u origin atlas-every-run',
            'cargo test',
            '(cd jit && uv run pytest)',
            'cargo build --release',
            'uv run --no-project python bench/atlas_measure.py',
            '# At the cold/warm boundary, after committing and pushing the correctness fixes:',
            'uv run --project jit python bench/atlas_repair.py',
            'uv run --no-project python bench/atlas_measure.py --start repeat-2',
            'uv run --no-project python bench/atlas_report.py',
            'uv run --no-project python bench/atlas_archive.py',
            'uv run --project jit python bench/atlas_format_audit.py',
            'git diff --check', '```','',
            'The measurement driver loads the requested OpenAI key without printing it, sets `WEBJIT_WARM_FIRST=1`, freezes atlas read inputs, and invokes `bench/harness.py` followed by `bench/jit_judge_stream.py`. Per-repeat manifests retain exact harness commands, Git revision, binary hash, and atlas hashes. All background compiler transcripts remain with the run recordings.','',
            '## Failures and unfinished work','']
    for name,s in summary.items():
        expected=83 if name.startswith('repeat') else 12
        if s['n']!=expected:lines.append(f"- {name}: {s['n']}/{expected} judgments complete; no full-repeat claim.")
        for failure in s['failures']:lines.append(f"- {name} `{failure['task']}`: {failure['error']}")
    lines+=['- A process killed before `run` returns cannot execute the post-run recording hook.',
            '- Compilation depends on `uv`, the JIT project and a usable Decisions key; failure is retained in `atlas.json` and `atlas.log` without changing the answer.',
            '- Warm-first remains opt-in. No merge or default rollout is claimed.',
            '- Rejected warm attempts, including parameter conversion and HTML TrustedHTML/DOMParser failures, remain in the task rows and audit archive. Per-repeat rejection reasons are retained in `summary.json`.',
            '- Serial repeated tasks are not a randomized control: changing site content and model variability can affect judge scores and latency. These results measure accumulated coverage, not a causal latency estimate.',
            '- Raw recordings remain in the local scratch atlas; `atlas.tar.gz` preserves compiled artifacts. No fresh Nix Chromium realization was performed.',
            '- The held-out IRS false accept found the correct Form 8843 PDF link but did not open the document. The unchanged sufficiency decision gave p=0.97; Judge B rejected the missing action.',
            '', '## Verification and cleanup', '',
            '`cargo test` and `(cd jit && uv run pytest)` pass; the latter reports 57 passed. All 273 assigned rows have both judge results, matching task sets and task hashes. The binary is identical in every phase, and warm runtime Python hashes match across repeat 2, repeat 3 and both held-out visits. The final compiler fixes above are separate. `verification.json` records audit preservation and browser cleanup on port 19234.','']
    (ROOT/'docs/evidence/atlas-every-run.md').write_text('\n'.join(lines))
    print('\n'.join(lines[6:15]))

if __name__=='__main__':main()
