"""Summarize immutable harness rows; preserve every warm decision exchange."""
from result_compat import loads as load_result_json
import collections
import hashlib
import json
import statistics
import tarfile
from pathlib import Path
ROOT=Path(__file__).resolve().parent.parent
OUT=ROOT/'bench/results/fire-rate'


def summarize(name):
    raw=[load_result_json(s) for s in (OUT/(name+'.jsonl')).read_text().splitlines()]
    judged={r['task']:r for r in [load_result_json(s) for s in (OUT/(name+'.judged.jsonl')).read_text().splitlines()]}
    assert len(raw)==len(judged)==len({r['task'] for r in raw})
    fires=[r for r in raw if r.get('warm_accepted')]
    return dict(n=len(raw),attempted=sum(bool(r.get('warm_attempted')) for r in raw),fire=len(fires),
        accepted_b=sum(judged[r['task']].get('judge_b',{}).get('verdict') is True for r in fires),
        judge_a=sum(r.get('judge_a',{}).get('verdict') is True for r in judged.values()),
        judge_b=sum(r.get('judge_b',{}).get('verdict') is True for r in judged.values()),
        median_wall=statistics.median(r['wall_s'] for r in raw),
        mean_calls=statistics.mean(r.get('model_calls',0) for r in raw),
        mean_tokens=statistics.mean(r.get('input_tokens',0)+r.get('output_tokens',0) for r in raw),
        runtime_decision_tokens=sum(d.get('usage',{}).get('total_tokens',0) for r in raw for d in r.get('warm_decisions',[])),
        mean_browser_ms=statistics.mean(r.get('env_ms',0) for r in raw),
        failures=[dict(task=r['task'],error=r['error']) for r in raw if r.get('error')],
        warm_rejections=dict(collections.Counter(r.get('warm_error','unknown') for r in raw if r.get('warm_attempted') and not r.get('warm_accepted'))),
        non_graded_judgments=[dict(task=r['task'],judge=k,status=r.get(k,{}).get('status'),reason=r.get(k,{}).get('failure_reason')) for r in judged.values() for k in ('judge_a','judge_b') if r.get(k,{}).get('status')!='graded'],
        accepted_ungraded=[r['task'] for r in fires if judged[r['task']]['judge_b'].get('status')!='graded'],
        false_accepts=[dict(task=r['task'],judge_b=judged[r['task']]['judge_b']) for r in fires if judged[r['task']]['judge_b'].get('verdict') is not True])


def main():
    phases=['repeat-1','repeat-2','heldout-1','heldout-2']
    summaries={name:summarize(name) for name in phases}
    for name, summary in summaries.items():
        assert summary['n'] == (83 if name.startswith('repeat-') else 12), name
    (OUT/'summary.json').write_text(json.dumps(summaries,indent=2))
    index=[]; captures=[]
    with tarfile.open(OUT/'warm-audits.tar.gz','w:gz') as archive:
        for phase in phases:
            for line in (OUT/(phase+'.jsonl')).read_text().splitlines():
                row=load_result_json(line)
                recording=row.get('webjit',{}).get('requests_path')
                if recording:
                    directory=Path(recording).parent
                    detail={p.stem:load_result_json(p.read_text()) for p in directory.glob('*.json') if p.stem in ('detail-capture','detail-choice','atlas')}
                    captures.append(dict(phase=phase,task=row['task'],recording=recording,detail=detail))
                if not row.get('warm_audit_dir'): continue
                directory=Path(row['warm_audit_dir']);files=[]
                for p in sorted(directory.glob('*')):
                    if not p.is_file():continue
                    name=f'{phase}/{row["task"]}/{p.name}'
                    archive.add(p,arcname=name)
                    files.append(dict(path=name,sha256=hashlib.sha256(p.read_bytes()).hexdigest()))
                index.append(dict(phase=phase,task=row['task'],files=files))
    (OUT/'detail-captures.json').write_text(json.dumps(captures,indent=2))
    (OUT/'warm-audit-index.json').write_text(json.dumps(index,indent=2))
    print(json.dumps(summaries,indent=2))

if __name__=='__main__':main()
