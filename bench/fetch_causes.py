"""Extract request-correlated evidence; ignore unrelated page/ad network failures."""
import collections
import gzip
import json
from pathlib import Path
from urllib.parse import urlsplit, urlunsplit, parse_qsl, urlencode
ROOT=Path(__file__).resolve().parent.parent
OUT=ROOT/'bench/results/fetch-fix'
def origin(url):
    u=urlsplit(url);return f'{u.scheme}://{u.netloc}'
def clean_url(url):
    u=urlsplit(url)
    return urlunsplit((u.scheme,u.netloc,u.path,urlencode([(k,'<redacted>' if any(t in k.lower() for t in ('token','key','secret','auth','signature')) else v) for k,v in parse_qsl(u.query,keep_blank_values=True)]),''))
def extract(row):
    examples=row['examples'];hosts={urlsplit(q['url']).netloc for q in examples};paths={urlsplit(q['url']).path for q in examples}
    requests=[e['params'] for e in row['events'] if e['method']=='Network.requestWillBeSent' and urlsplit(e['params']['request']['url']).netloc in hosts and urlsplit(e['params']['request']['url']).path in paths]
    ids={q['requestId'] for q in requests}
    failures=[e['params'] for e in row['events'] if e['method']=='Network.loadingFailed' and e['params']['requestId'] in ids]
    logs=[e['params']['entry'] for e in row['events'] if e['method']=='Log.entryAdded' and (e['params']['entry'].get('networkRequestId') in ids or any(q['url'] in e['params']['entry'].get('text','') for q in examples))]
    statuses=[c.get('http_status') for c in row['result'].get('sdk_events',[]) if c.get('http_status')]
    if row['result'].get('success'):cause='success'
    elif origin(row['page_url'])!=row['page_origin_recorded']:cause='page not on origin'
    elif any('Preflight' in f.get('corsErrorStatus',{}).get('corsError','') for f in failures):cause='CORS preflight'
    elif any(f.get('corsErrorStatus',{}).get('corsError')=='MissingAllowOriginHeader' for f in failures):cause='CORS no-header'
    elif any(f.get('corsErrorStatus') for f in failures):cause='other: CORS wildcard with credentials'
    elif statuses:cause='HTTP '+str(statuses[-1])
    elif failures:cause='network'
    else:cause='other: no correlated loadingFailed'
    return {'cause':cause,'page_url':clean_url(row['page_url']),'page_origin':origin(row['page_url']), 'request_origin':origin(examples[0]['url']),
            'request_urls':[clean_url(q['request']['url']) for q in requests], 'request_methods':[q['request']['method'] for q in requests],
            'sent_header_names':sorted({h.lower() for q in requests for h in q['request']['headers']}),
            'loadingFailed':[{k:f[k] for k in ('errorText','corsErrorStatus','blockedReason') if k in f} for f in failures],
            'console':[{'level':e.get('level'),'text':e.get('text')} for e in logs], 'http_status':statuses}
def main():
    def load(phase):
        path=OUT/(phase+'.jsonl')
        text=path.read_text() if path.exists() else gzip.open(str(path)+'.gz','rt').read()
        return [json.loads(line) for line in text.splitlines()]
    native='native-final' if (OUT/'native-final.jsonl').exists() or (OUT/'native-final.jsonl.gz').exists() else 'native-initial'
    phases={phase:load(phase) for phase in dict.fromkeys(['before','before-recorded-page','step2','native-initial',native])}
    evidence=[]
    for i,row in enumerate(phases['before']):
        example=row['examples'][0];recordings=[]
        for directory in ['recordings','recordings-arbitrary']:
            for path in (ROOT/'bench/results'/directory).glob('*.jsonl'):
                # Match only the task site's recording, including generic captures.
                task=next(t for t in json.loads((ROOT/'bench/results/warm-first/answer-tasks.json').read_text()) if t['id']==row['task'])
                if not path.name.startswith(urlsplit(task['website']).hostname+'.'):continue
                for line_no,line in enumerate(path.read_text().splitlines(),1):
                    r=json.loads(line)
                    if clean_url(r.get('request',{}).get('url',''))==clean_url(example['url']) and r['request']['method']==example['method']:
                        recordings.append({'file':str(path.relative_to(ROOT)),'line':line_no,'page_url':clean_url(r.get('page_url','')),'method':r['request']['method'],'url':clean_url(example['url']),'header_names':sorted(r['request'].get('headers',{}))})
        recorded_headers={k.lower():v for k,v in example.get('headers',{}).items()}
        row_evidence={phase:extract(rows[i]) for phase,rows in phases.items()}
        dropped=[k for k in recorded_headers if k not in row_evidence['before-recorded-page']['sent_header_names'] and k not in ['authorization','cookie','referer','user-agent','upgrade-insecure-requests'] and not k.startswith('sec-')]
        evidence.append({'task':row['task'],'function':row['function'],'recordings':recordings[:2],'recorded_url':clean_url(example['url']),'recorded_method':example['method'],'recorded_header_names':sorted(recorded_headers),'dropped_app_headers':dropped,'redacted_credentials':[k for k,v in recorded_headers.items() if '<redacted>' in v],'credentials':'include (runtime source); recording does not capture Fetch credentials mode','phases':row_evidence})
    (OUT/'causes.json').write_text(json.dumps(evidence,indent=2)+'\n')
    lines=['| Task | Function | Page origin (before → valid) / request origin | Before cause | Step 2 cause | Dropped app headers | Native, initialized profile | Native, cold final profile |','|---|---|---|---|---|---|---|---|']
    for e in evidence:
        p=e['phases']['step2'];n=e['phases'][native];b=e['phases']['before'];page=p['page_origin'] if b['page_origin']==p['page_origin'] else b['page_origin']+' → '+p['page_origin'];lines.append(f"| {e['task']} | {e['function']} | {page} / {p['request_origin']} | {b['cause']} | {p['cause']} | {', '.join(e['dropped_app_headers']) or 'none'} | {e['phases']['native-initial']['cause']} | {n['cause']} |")
    (OUT/'cause-table.md').write_text('\n'.join(lines)+'\n')
    print(json.dumps({phase:dict(collections.Counter(e['phases'][phase]['cause'] for e in evidence)) for phase in phases},indent=2))
if __name__=='__main__':main()
