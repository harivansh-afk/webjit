"""Replay every emitted function and render review evidence without claiming live success."""
import dataclasses
import json
from html.parser import HTMLParser
from pathlib import Path
from .fake_runtime import FakeRuntime, recorded_args


class Text(HTMLParser):
    def __init__(self):
        super().__init__(); self.parts=[]; self.skip=0
    def handle_starttag(self, tag, attrs):
        if tag in ('script','style'): self.skip+=1
    def handle_endtag(self, tag):
        if tag in ('script','style'): self.skip=max(0,self.skip-1)
    def handle_data(self,data):
        if not self.skip and data.strip(): self.parts.append(data.strip())


def excerpt(value, term):
    if isinstance(value,str):
        if '<html' in value.lower() or '<!doctype' in value.lower():
            parser=Text();parser.feed(value);value=' '.join(parser.parts)
        if len(value)>1600:
            pos=value.lower().find(term.lower())
            start=max(0,pos-200)
            return value[start:start+1600]+' [truncated]'
        return value
    if isinstance(value,dict): return {k:excerpt(v,term) for k,v in value.items()}
    if isinstance(value,list): return [excerpt(v,term) for v in value[:3]]
    return value


def report(root, assessments_path):
    results=root/'bench/results'
    assessments=json.loads(assessments_path.read_text()) if assessments_path.exists() else {}
    summaries=[];details=[];batch_rows=[];total=0;input_tokens=0;failures=[]
    # Count ALL audited calls, including superseded runs and failed requests.
    for p in sorted((results/'atlas').glob('*/decisions/*.json')):
        a=json.loads(p.read_text());u=a['response'].get('usage',{});d=u.get('input_tokens_details',{})
        n=u.get('input_tokens',0);c=d.get('cached_tokens',0);w=d.get('cache_write_tokens',0)
        cost=((n-c-w)*.1+c*.01+w*.125)/1e6
        if n>272000: cost*=2
        total+=cost;input_tokens+=n
        batch_rows.append(f"| {p.parent.parent.name} | {p.name} | {a['status']} | {a['latency_s']:.3f} | {n} | ${cost:.6f} |")
    tasks=json.loads((root/'bench/omw-easy.json').read_text());hosts=[]
    from urllib.parse import urlsplit
    for t in tasks:
        h=urlsplit(t['website']).hostname
        if h not in hosts: hosts.append(h)
        if len(hosts)==12: break
    for host in hosts:
        rp=results/'recordings'/f'{host}.jsonl'
        records=[json.loads(l) for l in rp.read_text().splitlines()]
        actions=json.loads(rp.with_suffix('.actions.json').read_text())
        dest=results/'atlas'/host
        endpoints=json.loads((dest/'endpoints.json').read_text())
        runtime=FakeRuntime(records);ns=runtime.load((dest/'sdk.py').read_text())
        assessment=assessments.get(host,dict(answerable=False,reason='Hand review pending'))
        calls=[]
        for e in endpoints:
            if not e['generated']: continue
            try:
                arguments=recorded_args(e,records)
                rows=ns[e['function']](*arguments)
                calls.append(dict(id=e['id'],function=e['function'],semantics=e['semantics'],template=e['template'],
                                  arguments=arguments,row_count=len(rows),rows=excerpt([dataclasses.asdict(r) for r in rows[:3]],assessment.get('excerpt_term',actions['term'])),ok=True))
            except Exception as ex:
                calls.append(dict(id=e['id'],function=e['function'],semantics=e['semantics'],template=e['template'],ok=False,error=str(ex)))
                failures.append(host+': '+e['function']+': '+str(ex))
        (dest/'replay.json').write_text(json.dumps(calls,indent=2,ensure_ascii=False))
        assessment=assessments.get(host,dict(answerable=False,reason='Hand review pending'))
        summary=dict(host=host,requests=len(records),endpoints=len(endpoints),data_endpoints=sum(bool(e['data']) for e in endpoints),
                     sdk_functions=len(calls),answerable=assessment['answerable'],replay_pass=sum(c['ok'] for c in calls))
        summaries.append(summary)
        details += ['\n## '+host, '\nTask: '+actions['task']['goal'], '\nHand check: **'+('yes' if assessment['answerable'] else 'no')+'** — '+assessment['reason'],
                    '\nCollection: '+ '; '.join(a['action']['kind']+': '+str(a.get('error') or a.get('page_url') or a['success']) for a in actions['actions']),
                    '\nSDK signatures:\n```python\n'+'\n'.join(e['signature'] for e in endpoints if e['generated'])+'\n```',
                    '\nSearch/suggestion/detail replay rows (first three; long strings shortened, HTML shown as text):']
        search=[c for c in calls if c['semantics'] in ('search','suggest','detail')]
        if not search: details.append('\nNo generated search or suggestion endpoint; any available recorded detail call is assessed separately above.')
        for c in search: details.append('\n```json\n'+json.dumps(c,indent=2,ensure_ascii=False)+'\n```')
    text=['# Compiler collection and replay report',
          '\nThis is compiler validation on one recording per site, not the repeated UI/jit-warm experiment in docs/JIT.md. Answerable means a hand review found the complete Easy-task answer in replayed search or recorded result-detail rows. Successful Input dispatch or replay alone does not establish task completion.',
          '\n| Site | Requests | Endpoints | Labelled data | SDK functions | Task answerable |\n|---|---:|---:|---:|---:|---|']
    text += [f"| {s['host']} | {s['requests']} | {s['endpoints']} | {s['data_endpoints']} | {s['sdk_functions']} | {'yes' if s['answerable'] else 'no'} |" for s in summaries]
    text += [f'\nAll-call Decisions input tokens: {input_tokens:,}. Estimated total: **${total:.6f}** (including superseded audited batches; failed requests without usage cannot be priced). Standard rates: $0.10/M uncached, $0.01/M read, $0.125/M cache write; output free; 2x above 272k input tokens. No regional premium assumed. This is an estimate, not an invoice.',
             '\n## Decisions latency per batch\n\n| Site | Audit file | HTTP | Seconds | Input tokens | Estimated USD |\n|---|---|---:|---:|---:|---:|',*batch_rows,
             '\n## Validation\n\nCommands (from this worktree):\n```sh\nuv run --project jit python -m unittest discover -s jit/tests -v\nuv run --project jit jit collect --tasks bench/omw-easy.json --out bench/results/recordings\nuv run --project jit jit compile bench/results/recordings --out bench/results/atlas\nuv run --project jit jit report\ngit diff --check\n```',
             '\nReplay: '+str(sum(s['replay_pass'] for s in summaries))+'/'+str(sum(s['sdk_functions'] for s in summaries))+' generated functions returned schema-valid rows for their recorded search-action arguments (falling back to complete examples).',
             '\nFailures: '+ ('; '.join(failures) if failures else 'No generated-function replay failures.'),*details]
    (root/'jit/report.md').write_text('\n'.join(text)+'\n')
    (results/'atlas/summary.json').write_text(json.dumps(summaries,indent=2))
    print(json.dumps(summaries,indent=2));print('Estimated USD',total)
    if failures: raise RuntimeError('Generated SDK replay failures; see report')
