"""Second-pass task replay report, exact proof programs and first-pass comparison."""
import dataclasses
import json
import statistics
from pathlib import Path
from urllib.parse import urlsplit
from .fake_runtime import FakeRuntime,recorded_args,request_key
from .reporting import excerpt


def run_report(root):
    base=root/'bench/results';atlas=base/'atlas';recordings=base/'recordings'
    assessments=json.loads((root/'jit/assessments-second-pass.json').read_text()) if (root/'jit/assessments-second-pass.json').exists() else {}
    hosts=[]
    for t in json.loads((root/'bench/omw-easy.json').read_text()):
        h=urlsplit(t['website']).hostname
        if h not in hosts:hosts.append(h)
        if len(hosts)==12:break
    summaries=[];sections=[];errors=[];all_origins={};latencies=[];cost=0;batch_lines=[]
    for host in hosts:
        mp=recordings/f'{host}.task.json'
        if not mp.exists():continue
        meta=json.loads(mp.read_text());records=[json.loads(l) for l in (recordings/f'{host}.jsonl').read_text().splitlines()]
        directory=atlas/host;eps=json.loads((directory/'endpoints.json').read_text())
        runtime=FakeRuntime(records);ns=runtime.load((directory/'sdk.py').read_text())
        assessment=assessments.get(host,{'answerable':False,'reason':'Hand review pending','sequence':[]})
        calls=[]
        for e in eps:
            if not e['generated']:continue
            try:
                args=recorded_args(e,records);rows=ns[e['function']](*args)
                calls.append(dict(id=e['id'],function=e['function'],origin=e['origin'],template=e['template'],semantics=e['semantics'],
                                  response_format=e.get('response_format'),arguments=args,row_count=len(rows),
                                  rows=excerpt([dataclasses.asdict(r) for r in rows[:3]],assessment.get('excerpt_term','')),ok=True))
            except Exception as ex:
                calls.append(dict(id=e['id'],function=e['function'],ok=False,error=str(ex)))
                errors.append(host+': '+e['id']+': '+str(ex))
        (directory/'replay.json').write_text(json.dumps(calls,indent=2,ensure_ascii=False))
        proof=[];code=[]
        for i,step in enumerate(assessment.get('sequence',[]),1):
            e=next(e for e in eps if e['id']==step['endpoint'] and e['generated'])
            record=next(r for r in records if r['seq']==step['request_seq'])
            args=recorded_args(e,[record])
            # Pin duplicate URLs to the exact response cited in this proof.
            pinned=FakeRuntime([record]);runtime.responses.update(pinned.responses)
            rows=ns[e['function']](*args)
            request=record['request']
            if runtime.calls[-1]!=request_key(request['url'],request['method'],request.get('post_data')):
                raise ValueError(f'{host}: proof call does not match selected recorded request')
            values=[dataclasses.asdict(r) for r in rows]
            raw=json.dumps(values,ensure_ascii=False)
            for check in step.get('equals',[]):
                value=values
                for part in check['path']:value=value[part]
                if value!=check['value']:raise ValueError(f'{host}: proof field differs: {check}')
            for needle in step.get('contains',[]):
                if needle.lower() not in raw.lower():raise ValueError(f'{host}: proof lacks {needle}')
            code.append(f"step_{i} = {e['function']}("+', '.join(f"{p['python_name']}={v!r}" for p,v in zip(e['params'],args))+')')
            proof.append(dict(endpoint=e['id'],request_seq=record['seq'],url=request['url'],rows=values))
        if assessment['answerable'] and not proof:raise ValueError(host+': yes requires an executable proof sequence')
        (directory/'proof.json').write_text(json.dumps(proof,indent=2,ensure_ascii=False))
        (directory/'proof.py').write_text('# Execute with this host SDK loaded and fetch/lift_html/dataclass supplied.\n'+'\n'.join(code)+'\n')
        external=[e for e in eps if e['generated'] and e['origin']!=e['page_origin']]
        origins=sorted({e['origin'] for e in external});all_origins[host]=origins
        s=dict(host=host,requests=len(records),endpoints=len(eps),data_endpoints=sum(bool(e['data']) for e in eps),
               sdk_functions=len(calls),ssr=sum(e['generated'] and e.get('response_format')=='html-lift' for e in eps),
               admitted_external=len(external),answerable=assessment['answerable'],replay_pass=sum(c['ok'] for c in calls))
        summaries.append(s)
        sections += ['\n## '+host,'\nTask: '+meta['task']['goal'],
                     '\nHand check: **'+('yes' if assessment['answerable'] else 'no')+'** — '+assessment['reason'],
                     f"\nCollection: planner success={meta['result'].get('success')}, timeout={meta['timed_out']}, {meta['target_count']} attached targets, {len(meta['actions'])} action markers. Recorder diagnostic count: {len(meta['recorder_errors'])}.",
                     '\nNewly eligible origins: '+(', '.join(origins) or 'none')+'.',
                     '\nSDK signatures:\n```python\n'+'\n'.join(e['signature'] for e in eps if e['generated'])+'\n```']
        if code:
            sections += ['\nExact SDK-only proof sequence (all calls replayed):\n```python\n'+'\n'.join(code)+'\n```',
                         '\nProof rows (excerpt; complete rows in `bench/results/atlas/'+host+'/proof.json`):\n```json\n'+json.dumps(excerpt(proof,assessment.get('excerpt_term','')),indent=2,ensure_ascii=False)+'\n```']
        else:
            sections += ['\nCandidate replay rows:\n```json\n'+json.dumps([c for c in calls if c.get('semantics') in ('search','detail','list','suggest')][:5],indent=2,ensure_ascii=False)+'\n```']
    # Both passes and all retries remain auditable. Cost is cumulative, not this-pass-only.
    for p in sorted(atlas.glob('*/decisions/*.json')):
        a=json.loads(p.read_text());u=a['response'].get('usage',{});d=u.get('input_tokens_details',{})
        n=u.get('input_tokens',0);c=d.get('cached_tokens',0);w=d.get('cache_write_tokens',0)
        usd=((n-c-w)*.1+c*.01+w*.125)/1e6*(2 if n>272000 else 1);cost+=usd;latencies.append(a['latency_s'])
        batch_lines.append(f"| {p.parent.parent.name} | {p.name} | {a['status']} | {a['latency_s']:.3f} | {n} | ${usd:.6f} |")
    title=['# Compiler second-pass quality report',
           '\nOne task-driven capture per site, not a repeated UI/jit-warm benchmark. A yes requires a hand check plus an executed SDK-only call sequence whose recorded responses contain the requested information. Planner success is reported separately and is not proof.',
           f"\n**Answerable: {sum(s['answerable'] for s in summaries)}/{len(summaries)}. SSR endpoints: {sum(s['ssr'] for s in summaries)}. Newly eligible external-origin SDK functions: {sum(s['admitted_external'] for s in summaries)}.**",
           '\n| Site | Requests | Endpoints | Data | SDK functions | SSR | External | Answerable |\n|---|---:|---:|---:|---:|---:|---:|---|']
    title += [f"| {s['host']} | {s['requests']} | {s['endpoints']} | {s['data_endpoints']} | {s['sdk_functions']} | {s['ssr']} | {s['admitted_external']} | {'yes' if s['answerable'] else 'no'} |" for s in summaries]
    first=json.loads((atlas/'first-pass-summary.json').read_text())
    title += ['\n## First pass (generic collection; unchanged comparison)',
              '\n| Site | Requests | Endpoints | Data | SDK functions | Answerable |\n|---|---:|---:|---:|---:|---|']
    title += [f"| {s['host']} | {s['requests']} | {s['endpoints']} | {s['data_endpoints']} | {s['sdk_functions']} | {'yes' if s['answerable'] else 'no'} |" for s in first]
    title += ['\n## Validation and remaining limits',
              f"\nReplay: {sum(s['replay_pass'] for s in summaries)}/{sum(s['sdk_functions'] for s in summaries)} emitted functions returned schema-valid rows. Exact yes-case proof calls are checked against their request sequence IDs and required text.",
              '\nReplay failures: '+('; '.join(errors) or 'none')+'.',
              '\nThe policy admits only origins recorded in the task traffic. Live cross-origin CORS/header replay has not been proven by offline replay. HTML lifting requires the host `lift_html` function; Rust interpreter integration remains separate. Cursor/growing-size helpers are emitted only for observed transitions; a single size value does not prove a pagination protocol.',
              '\nCommands:\n```sh\ncargo build --release -p webjit\nuv run --project jit jit collect-tasks --tasks bench/omw-easy.json --out bench/results/recordings --binary target/release/webjit\nuv run --project jit jit compile bench/results/recordings --out bench/results/atlas\nuv run --project jit python -m unittest discover -s jit/tests -v\nuv run --project jit jit report\ngit diff --check\n```',
              f'\nDecisions cumulative across both passes: {len(latencies)} calls, median {statistics.median(latencies):.3f}s, estimated ${cost:.6f}. Standard input/cache pricing, output free; no regional premium assumed. All exact exchanges and failed calls retained.',*sections,
              '\n## Every Decisions batch\n\n| Host | Audit file | HTTP | Seconds | Input tokens | Estimated USD |\n|---|---|---:|---:|---:|---:|',*batch_lines]
    (root/'jit/report.md').write_text('\n'.join(title)+'\n')
    (atlas/'summary.json').write_text(json.dumps(summaries,indent=2));(atlas/'admitted-origins.json').write_text(json.dumps(all_origins,indent=2))
    print(json.dumps(summaries,indent=2));print('Replay failures:',len(errors))
    return errors
