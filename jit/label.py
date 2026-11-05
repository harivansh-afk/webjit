"""Batched Decisions API labels, exact evidence, latency and usage audit."""
import hashlib
import json
import os
import time
import httpx
from .template import fields
from .label_support import apply_labels, bounded_evidence, decision_chunks

ENDPOINT = 'search detail list suggest config telemetry auth other'.split()
FIELD = 'title price rating date url id description count other'.split()
PARAM = 'query filter sort page size id token other'.split()


def question(name, instructions, choices=None):
    q = dict(name=name, type='choice' if choices else 'predicate', instructions=instructions)
    if choices: q['choices'] = [dict(value=v) for v in choices]
    return q


def sample(value):
    if isinstance(value,dict):
        def priority(key):
            key=key.lower()
            if any(x in key for x in ('tracking','filter','flag','config','session','logger','omniture','adtarget','definition')):return 2
            if any(x in key for x in ('result','provider','product','rating','content','title','name','heading','table','text_block','description','search','data')):return 0
            return 1
        return {k:sample(value[k]) for k in sorted(value,key=priority)}
    if isinstance(value,list):return [sample(v) for v in value[:5]]
    if isinstance(value,str):return value[:1200]
    return value


def plan(endpoint):
    eid = endpoint['id']
    qs = [question(eid+'_kind', f'Classify endpoint {eid} by its actual purpose.', ENDPOINT),
          question(eid+'_data', f'Does endpoint {eid} carry ANY page content a user would read, such as provider/product/search rows, article text, reviews, or weather values? Answer true even when the response ALSO contains filters, configuration, tracking or other metadata. Answer false only when readable page content is absent (for example telemetry-only, config-only, errors or bot challenges).'),
          question(eid+'_safe', f'Endpoint {eid} is safe to replay with no side effects. Reject authentication, writes, purchases, telemetry, and ambiguous operations.')]
    mapping = [('semantics', None), ('data', None), ('safe', None)]
    for i, (path, _) in enumerate(fields(endpoint['response_schema'])):
        qs.append(question(f'{eid}_f{i}', f'Classify response field path {json.dumps(path)} in endpoint {eid}.', FIELD))
        mapping.append(('field', list(path)))
    for i, p in enumerate(endpoint['params']):
        qs.append(question(f'{eid}_p{i}', f'Classify {p["location"]} parameter {p["name"]!r} in endpoint {eid}.', PARAM))
        mapping.append(('param', i))
    from .generate import row_shape
    from .pagination import at
    row_path,_=row_shape(endpoint['response_schema']) if endpoint.get('response_format')!='html-lift' else ([],{})
    content=at(endpoint['response_samples'][0],row_path) if endpoint['response_samples'] else None
    evidence = dict(id=eid, template=endpoint['template'], method=endpoint['method'], origin=endpoint['origin'],
                    examples=[dict(url=r['url'],method=r['method'],post_data=(r.get('post_data') or '')[:6000]) for r in endpoint['examples']], schema=endpoint['response_schema'],
                    response_sample=json.dumps(dict(row_path=row_path,rows=sample(content)),ensure_ascii=False)[:6000])
    return qs, mapping, evidence


def _label_remote(endpoints, audit_dir):
    audit_dir.mkdir(parents=True, exist_ok=True)
    labels, batches, pending, evidence = [], [], [], {}
    lookup = {e['id']:e for e in endpoints}
    counts, cache_paths, evidence_hashes, by_endpoint = {}, {}, {}, {}
    for e in endpoints:
        qs, mapping, ev = plan(e)
        evidence[e['id']] = ev
        counts[e['id']]=len(qs)
        digest=hashlib.sha256(json.dumps([qs,ev],sort_keys=True).encode()).hexdigest()
        cache_paths[e['id']]=audit_dir/('labels-'+digest+'.json')
        evidence_hashes[e['id']]=hashlib.sha256(json.dumps(ev,sort_keys=True).encode()).hexdigest()
        by_endpoint[e['id']]=[]
        for q, m in zip(qs, mapping): pending.append((e['id'], q, m))
    if len(lookup)!=len(endpoints):raise ValueError('Duplicate template IDs')
    views={eid:bounded_evidence(ev) for eid,ev in evidence.items()}
    with httpx.Client(timeout=120) as client:
        for batch, chunk in enumerate(decision_chunks(pending,views)):
            ev = {eid:views[eid] for eid, _, _ in chunk}
            request = dict(model='gpt-6-luna', input=json.dumps(ev), questions=[q for _,q,_ in chunk])
            digest = hashlib.sha256(json.dumps(request,sort_keys=True).encode()).hexdigest()[:16]
            begin = time.monotonic()
            for attempt in range(3):
                response = client.post('https://api.openai.com/v1/decisions', headers={'Authorization':'Bearer '+os.environ['OPENAI_API_KEY']}, json=request)
                latency = time.monotonic()-begin
                payload = response.json()
                audit = dict(request=request, response=payload, status=response.status_code, latency_s=latency, attempt=attempt)
                (audit_dir/f'batch-{batch:04d}-{time.time_ns()}-{digest}.json').write_text(json.dumps(audit, indent=2))
                if response.status_code in (429,502,503,504) and attempt < 2:
                    time.sleep(.25*(attempt+1))
                    continue
                response.raise_for_status()
                break
            answers = {a['name']:a for a in payload['answers']}
            if set(answers) != {q['name'] for _,q,_ in chunk}:
                raise ValueError('Decisions returned missing or unexpected answer names')
            for eid,q,(kind,key) in chunk:
                a = answers[q['name']]
                if a['type'] == 'predicate':
                    prob = a['probability']
                    value = prob > 0.5
                elif a['type'] == 'choice':
                    value = a['choice']
                    prob = next(x['probability'] for x in a['probabilities'] if x['value']==value)
                else:
                    value, prob = None, 0
                labels.append(dict(question=q, endpoint=eid, target=dict(kind=kind,key=key),
                                   evidence_hash=evidence_hashes[eid],
                                   answer=value, probability=prob, raw_answer=a))
                by_endpoint[eid].append(labels[-1])
                e = lookup[eid]
                if kind == 'field': e.setdefault('field_labels', []).append(dict(path=key, semantics=value, probability=prob))
                elif kind == 'param': e['params'][key].update(semantics=value, probability=prob)
                else:
                    e[kind] = value
                    e[kind+'_probability'] = prob
            # Checkpoint completed templates before a later endpoint or API call can fail.
            for eid in {eid for eid,_,_ in chunk}:
                if len(by_endpoint[eid])==counts[eid]:
                    _save_cache(cache_paths[eid],by_endpoint[eid])
            usage = payload.get('usage', {})
            details = usage.get('input_tokens_details', {})
            cached, written = details.get('cached_tokens',0), details.get('cache_write_tokens',0)
            cost = ((usage.get('input_tokens',0)-cached-written)*.1+cached*.01+written*.125)/1e6
            batches.append(dict(batch=batch, latency_s=latency, questions=len(chunk), usage=usage, estimated_usd=cost))
            print(f'  batch {batch}: {len(chunk)} questions, {latency:.3f}s, ${cost:.6f}', flush=True)
    return dict(answers=labels, batches=batches)


def label(endpoints, audit_dir):
    """Reuse exact evidence labels after retries; only unseen templates reach here."""
    audit_dir.mkdir(parents=True, exist_ok=True)
    labels, batches, pending = [], [], []
    for endpoint in endpoints:
        qs, mapping, evidence = plan(endpoint)
        digest = hashlib.sha256(json.dumps([qs, evidence], sort_keys=True).encode()).hexdigest()
        cache = audit_dir / ('labels-' + digest + '.json')
        if cache.exists():
            stored = json.loads(cache.read_text())
            apply_labels(endpoint,stored['answers'])
            labels.extend(stored['answers'])
        else:
            pending.append((endpoint, cache))
    if pending:
        result = _label_remote([e for e, _ in pending], audit_dir)
        batches.extend(result['batches'])
        labels.extend(result['answers'])
        for endpoint, cache in pending:
            answers = [a for a in result['answers'] if a['endpoint'] == endpoint['id']]
            if not cache.exists():_save_cache(cache,answers)
    return dict(answers=labels, batches=batches)


def _save_cache(path, answers):
    tmp=path.with_suffix('.tmp')
    tmp.write_text(json.dumps(dict(answers=answers)))
    tmp.replace(path)
