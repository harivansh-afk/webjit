"""One live, planner-free repeat on 32 Easy atlas tasks and six arbitrary tasks.
Run: uv run --project jit python bench/jit_answer.py
"""
import asyncio
import hashlib
import json
import os
from datetime import UTC,datetime
from pathlib import Path
from jit.live import LiveAnswer,evidence

ROOT=Path(__file__).resolve().parent.parent
BASE=ROOT/'bench/results'


def harness_row(task,result,manifest):
    trace=[]
    for i,p in enumerate(result['programs'],1):
        raw=p.get('result',{})
        try:values=json.loads(raw['answer']) if raw.get('success') else None
        except (ValueError,KeyError):values=None
        observation='Values read:\n'+json.dumps(values,ensure_ascii=False) if values is not None else 'Execution outcome: '+str(p.get('error') or raw.get('answer',''))
        trace.append(dict(kind='webjit_program',program_index=i,program=p['program'],tool_result=observation,
                          returned_to_model=bool(result['model_calls']),tool_result_truncated=False,program_truncated=False))
    # The phrase call's actual observation, split into the judge's existing 4K bound.
    # This is mechanical serialization of host-returned rows, never model-generated evidence.
    if result.get('best_program_index'):
        observed=evidence(result['rows']);text=observed['rows'];idx=result['best_program_index']
        source=result['programs'][idx-1]['program']
        for start in range(0,len(text),3400):
            trace.append(dict(kind='webjit_program',program_index=idx,program=source,
                              tool_result=f'Values read (chosen SDK rows, fragment {start//3400+1}; full observation truncated={observed["truncated"]}):\n'+text[start:start+3400],
                              returned_to_model=True,tool_result_truncated=observed['truncated'],program_truncated=False))
    return dict(task=task['id'],task_definition=task,task_sha256=hashlib.sha256(json.dumps(task,sort_keys=True).encode()).hexdigest(),
                arm='jit-answer',repeat=1,model='claude-sonnet-5-5',started_at=datetime.now(UTC).isoformat(),
                answer=result['answer'],agent_final_answer=result['answer'],completed=result['completed'],success=result['completed'],
                wall_s=result['wall_s'],timeout_s=40,planner_calls=0,model_calls=result['model_calls'],input_tokens=result['input_tokens'],output_tokens=result['output_tokens'],
                trace=trace,action_history=[p['program'] for p in result['programs']],blocked=False,blocked_text=None,
                best_candidate=result['best_candidate'],p=result['p'],accepted=result['accepted'],calls=result['calls'],errors=result['errors'],
                candidates_attempted=len(result['candidates']),decisions=result['decisions'],audit_dir=result['audit_dir'],
                binary_sha256=manifest['binary_sha256'],atlas_manifest_sha256=hashlib.sha256(json.dumps(manifest['atlas_manifest'],sort_keys=True).encode()).hexdigest(),
                level=task.get('level'),reference_length=task.get('reference_length'))


async def main():
    os.environ['OPENAI_API_KEY']=Path('/home/rathi/Documents/Git/computer-use/.openai-api-key').read_text().strip()
    manifest=json.loads((BASE/'jit-answer-manifest.json').read_text())
    binary=Path('/home/rathi/Documents/Git/webjit/target/release/webjit')
    atlas=Path(manifest['atlas_dir'])
    tasks=json.loads((ROOT/'bench/jit-runtime-tasks.json').read_text())+json.loads((BASE/'recordings-arbitrary/tasks.json').read_text())
    assert len(tasks)==38 and len({t['id'] for t in tasks})==38
    output=BASE/'jit-answer.jsonl'
    seen={json.loads(l)['task'] for l in output.read_text().splitlines()} if output.exists() else set()
    for task in tasks:
        if task['id'] in seen:continue
        assert hashlib.sha256(binary.read_bytes()).hexdigest()==manifest['binary_sha256']
        for name,digest in manifest['atlas_manifest'].items():
            source=ROOT/name
            assert hashlib.sha256(source.read_bytes()).hexdigest()==digest,name
            assert hashlib.sha256((atlas/source.parent.name/source.name).read_bytes()).hexdigest()==digest,name
        result=await LiveAnswer(task['goal'],task['website'],'http://127.0.0.1:19226',atlas,binary,True,BASE/'jit-answer-audit'/task['id']).run()
        row=harness_row(task,result,manifest)
        with output.open('a') as f:
            f.write(json.dumps(row,ensure_ascii=False)+'\n');f.flush();os.fsync(f.fileno())
        print(task['id'],result['best_candidate'],result['p'],round(result['wall_s'],2),result['errors'],flush=True)

if __name__=='__main__':asyncio.run(main())
