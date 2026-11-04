"""Detached post-run atlas updates, serialized per first-party host."""
import copy
import fcntl
import json
import os
import re
import time
from pathlib import Path
from urllib.parse import urlsplit, parse_qs
from .template import templates, response_value, is_ssr
from genson import SchemaBuilder
from .label import label
from .generate import generate


def atomic(path, text):
    tmp = path.with_name(path.name + '.tmp')
    tmp.write_text(text)
    tmp.replace(path)


def compile_host(records, dest, defer_labels=False):
    start = time.monotonic()
    old_path = dest / 'endpoints.json'
    old = json.loads(old_path.read_text()) if old_path.exists() else []
    by_id = {e['id']: e for e in old}
    eligible = [r for r in records if 200 <= r['response'].get('status', 0) < 300 and response_value(r) is not None]
    # Existing route identities win over broader shapes inferred from new siblings.
    buckets, unknown = {}, []
    for r in eligible:
        request = r['request']; url = urlsplit(request['url'])
        for old_endpoint in old:
            pattern = re.sub(r'\\\{[^}]+\\\}', '([^/]+)', re.escape(old_endpoint['template'].split('?')[0]))
            if (request['method'] == old_endpoint['method'] and f'{url.scheme}://{url.netloc}' == old_endpoint['origin']
                and ('html-lift' if is_ssr(r) else 'json') == old_endpoint.get('response_format', 'json')
                and re.fullmatch(pattern, url.path)
                and set(parse_qs(url.query, keep_blank_values=True)) == {p['name'] for p in old_endpoint['params'] if p['location']=='query'}
                and request.get('post_data') == old_endpoint.get('body')):
                buckets.setdefault(old_endpoint['id'], []).append(r)
                break
        else: unknown.append(r)
    incoming = templates(unknown)
    for eid, rows in buckets.items():
        for endpoint in templates(rows):
            endpoint['id'] = eid
            incoming.append(endpoint)
    new = [e for e in incoming if e['id'] not in by_id]
    pending = [e for e in old if e.get('labels_pending')]
    to_label = {e['id']: e for e in pending + new}
    if os.environ.get('BDU_EXPLORE_INLINE') == '1' and new:
        provisional = copy.deepcopy(list(by_id.values()) + new)
        for e in provisional:
            if e['id'] in {n['id'] for n in new}:
                e['labels_pending'] = True
                e['data'] = e['method'] in ('GET', 'HEAD') and bool(e.get('response_schema'))
        publish(provisional, dest)
        # A warm reader may already have bound these names while labels run.
        published = {e['id']: e for e in provisional}
        for e in new:
            ready = published[e['id']]
            if ready.get('function'):
                e['function'] = ready['function']
                for param, named in zip(e['params'], ready['params']):
                    if named.get('python_name'):
                        param['python_name'] = named['python_name']
    if defer_labels:
        for e in new:
            e['labels_pending'] = True
            e['data'] = e['method'] in ('GET', 'HEAD') and bool(e.get('response_schema'))
        labels = {'answers': [], 'batches': []}
    else:
        labels = label(list(to_label.values()), dest / 'decisions')
        for e in to_label.values():
            e.pop('labels_pending', None)
    for e in incoming:
        if e['id'] in by_id:
            previous = by_id[e['id']]
            # Names and labels survive broader observed parameter types.
            params={(p['name'],p['location']):p for p in previous['params']}
            for p in e['params']:
                old_param=params.get((p['name'],p['location']))
                if old_param is None:continue
                kinds={old_param['type'],p['type']}
                typ=p['type'] if len(kinds)==1 else 'list' if 'list' in kinds else 'str'
                example=p['example']
                old_param.update(type=typ,example=[example] if typ=='list' and not isinstance(example,list) else example)
            # New observations extend evidence.
            for key in ('examples', 'triggered_by', 'observed_origins'):
                values = previous.get(key, []) + e.get(key, [])
                previous[key] = list({json.dumps(v, sort_keys=True): v for v in values}.values())
            schema = SchemaBuilder()
            schema.add_schema(previous['response_schema'])
            schema.add_schema(e['response_schema'])
            previous['response_schema'] = schema.to_schema()
            previous['response_samples'] = e['response_samples'] or previous['response_samples']
            previous['observations'] = max(previous.get('observations', 0), e['observations'])
        else:
            by_id[e['id']] = e
    endpoints = list(by_id.values())
    sdk = generate(endpoints)
    monty = generate(endpoints, 'monty')
    for e in endpoints:
        e.pop('pagination_observations', None)
    prior_labels = dest / 'labels.json'
    history = json.loads(prior_labels.read_text()) if prior_labels.exists() else {'answers': [], 'batches': []}
    for key in ('answers', 'batches'):
        history[key].extend(labels[key])
    # sdk.py is the runtime's readiness marker: publish it only after all dependencies.
    atomic(dest / 'sdk.monty.py', monty)
    atomic(dest / 'labels.json', json.dumps(history, indent=2))
    atomic(dest / 'sdk_brief.md', '\n\n'.join(e['signature']+'\n'+e['docstring'] for e in endpoints if e.get('generated')))
    atomic(old_path, json.dumps(endpoints, indent=2))
    atomic(dest / 'sdk.py', sdk)
    return dict(compile_s=time.monotonic()-start, new_endpoints=len(new), endpoints=len(endpoints),
                label_questions=sum(b['questions'] for b in labels['batches']),
                label_estimated_usd=sum(b['estimated_usd'] for b in labels['batches']),
                label_batches=labels['batches'])


def publish(endpoints, dest):
    """Publish complete schemas before slow labels; pending writes cannot generate."""
    sdk = generate(endpoints)
    monty = generate(endpoints, 'monty')
    atomic(dest / 'sdk.monty.py', monty)
    atomic(dest / 'endpoints.json', json.dumps(endpoints, indent=2))
    atomic(dest / 'sdk.py', sdk)


def ingest(recording, atlas, defer_labels=False):
    os.umask(0o077)
    recording, atlas = Path(recording), Path(atlas)
    groups = {}
    for line in recording.read_text().splitlines():
        if not line: continue
        row = json.loads(line)
        page = urlsplit(row.get('origin') or row.get('page_url') or '')
        host = page.hostname if page.scheme in ('http', 'https') else None
        if host and host not in ('.', '..') and '/' not in host:
            groups.setdefault(host, []).append(row)
    reports = []
    for host, records in groups.items():
        dest = atlas / host
        dest.mkdir(parents=True, exist_ok=True)
        run_id = recording.parent.name
        with (dest / '.compile.lock').open('a') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            recordings = dest / 'recordings'
            recordings.mkdir(exist_ok=True)
            source = recordings / (run_id + '.jsonl')
            atomic(source, ''.join(json.dumps(r)+'\n' for r in records))
            report = dict(host=host, run=run_id, recording=str(source), status='failed')
            try:
                history = [json.loads(line) for path in sorted(recordings.glob('*.jsonl'))
                           for line in path.read_text().splitlines() if line]
                report.update(compile_host(history, dest, defer_labels=defer_labels), status='ok')
            except Exception as exc:
                report['error'] = type(exc).__name__ + ': ' + str(exc)
            reports.append(report)
            with (dest / 'compile-runs.jsonl').open('a') as stream:
                stream.write(json.dumps(report)+'\n')
    atomic(recording.with_name('atlas.json'), json.dumps(reports, indent=2))
