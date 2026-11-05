"""Deterministic request normalization and response schema inference."""
import hashlib
import json
import re
from collections import defaultdict
from urllib.parse import parse_qs, urlsplit

from genson import SchemaBuilder
from graphql import parse, get_operation_ast

DYNAMIC = re.compile(r'^(?:\d+|[0-9a-fA-F]{8,}|[0-9a-fA-F]{8}(?:-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12})$')


def value_type(value):
    if isinstance(value, bool): return 'bool'
    if isinstance(value, int): return 'int'
    if isinstance(value, float): return 'float'
    if isinstance(value, dict): return 'dict'
    if isinstance(value, list): return 'list'
    if value is None: return 'object'
    if re.fullmatch(r'-?(?:0|[1-9]\d*)', value): return 'int'
    if re.fullmatch(r'-?\d+\.\d+', value): return 'float'
    if value in ('true', 'false'): return 'bool'
    return 'str'


def gql(request):
    try:
        b = json.loads(request.get('post_data') or '{}')
        if isinstance(b, dict) and ('query' in b or 'operationName' in b):
            return b
    except (ValueError, TypeError):
        pass
    return None


def gql_safe(body):
    try:
        op = get_operation_ast(parse(body['query']), body.get('operationName'))
        return op is not None and op.operation.value == 'query'
    except Exception:
        return False


def is_ssr(record):
    return record['request'].get('resource_type') in ('Document','XHR','Fetch') and 'html' in record['response'].get('mime','')


def response_value(record):
    if is_ssr(record) and record['response'].get('body_lifted_format') in ('webjit-main-v1', 'bdu-main-v1'):
        return record['response']['body_lifted']
    body = record['response'].get('body')
    if body is None or record['response'].get('body_truncated'):
        return None
    if 'json' in record['response'].get('mime', ''):
        try: return json.loads(body)
        except (ValueError, TypeError): return None
    if is_ssr(record):
        from .ssr import lift_html
        return lift_html(body,record['request']['url'])
    return body


def templates(records):
    buckets = defaultdict(list)
    observed_origins=sorted({f'{u.scheme}://{u.netloc}' for r in records if (u:=urlsplit(r['request']['url'])).scheme in ('http','https')})
    for record in records:
        req = record['request']
        u = urlsplit(req['url'])
        if u.scheme not in ('http', 'https'): continue
        segments = u.path.split('/')
        graph = gql(req)
        # Keep the static parent path; infer varying sibling segments within a route.
        shape = tuple('{}' if DYNAMIC.fullmatch(s) else s for s in segments)
        key = (u.scheme, u.netloc, req['method'], len(shape), tuple(sorted(parse_qs(u.query, keep_blank_values=True))),
               graph.get('operationName') if graph else None, bool(graph), is_ssr(record))
        buckets[key].append(record)
    # Split broad shape buckets into routes differing at at most one literal
    # position; numeric/UUID/hex slots were already normalized independently.
    groups = []
    for candidates in buckets.values():
        routes = []
        for record in candidates:
            parts = urlsplit(record['request']['url']).path.split('/')
            shape = ['{}' if DYNAMIC.fullmatch(s) else s for s in parts]
            for route in routes:
                positions = [set(col) | {part} for col,part in zip(route[0],shape)]
                varying = sum(len(col - {'{}'}) > 1 for col in positions)
                anchored = any(len(col)==1 and next(iter(col)) not in ('','{}') for col in positions)
                if varying <= 1 and (anchored or all(len(col)==1 for col in positions)):
                    route[0] = positions
                    route[1].append(record)
                    break
            else:
                routes.append([[{s} for s in shape],[record]])
        groups.extend(route[1] for route in routes)
    output = []
    for bucket in groups:
        bucket.sort(key=lambda r: not (200 <= r['response'].get('status',0) < 300 and response_value(r) is not None))
        first = bucket[0]
        req = first['request']
        u = urlsplit(req['url'])
        paths = [urlsplit(r['request']['url']).path.split('/') for r in bucket]
        params, segments = [], []
        for i, part in enumerate(paths[0]):
            vals = [p[i] for p in paths]
            if part and (DYNAMIC.fullmatch(part) or len(set(vals)) > 1):
                name = f'path_{i}'
                segments.append('{'+name+'}')
                params.append(dict(name=name, location='path', type=value_type(part) if len({value_type(v) for v in vals})==1 else 'str', example=part, required=True, semantics='other'))
            else: segments.append(part)
        query = parse_qs(u.query, keep_blank_values=True)
        for k, vals in sorted(query.items()):
            observations=[parse_qs(urlsplit(r['request']['url']).query,keep_blank_values=True)[k] for r in bucket]
            kinds={value_type(v) for group in observations for v in group}
            typ='list' if any(len(group)>1 for group in observations) else next(iter(kinds)) if len(kinds)==1 else 'str'
            params.append(dict(name=k, location='query', type=typ,
                               example=vals if typ=='list' else vals[0], required=True, semantics='other'))
        graph = gql(req)
        if graph:
            for k, v in graph.get('variables', {}).items():
                params.append(dict(name=k, location='body', type='str' if isinstance(v,str) else value_type(v), example=v, required=True, semantics='other'))
        template = '/'.join(segments) + ('?'+'&'.join(k+'={'+k+'}' for k in sorted(query)) if query else '')
        origin = f'{u.scheme}://{u.netloc}'
        identity = f"{req['method']} {origin}{template} {graph.get('operationName') if graph else ''}"
        if is_ssr(first):identity += ' html-lift'
        schema = SchemaBuilder()
        samples = []
        for r in bucket:
            val = response_value(r)
            if val is not None and 200 <= r['response'].get('status', 0) < 300:
                schema.add_object(val)
                if len(samples) < 2: samples.append(val)
        output.append(dict(id='e_'+hashlib.sha256(identity.encode()).hexdigest()[:12], origin=origin,
                           page_origin=first['origin'], observed_origins=observed_origins, response_format='html-lift' if is_ssr(first) else 'json', template=template, method=req['method'], params=params,
                           response_schema=schema.to_schema(), semantics='other', data=False, safe=False,
                           triggered_by=list(dict.fromkeys(json.dumps(r.get('action'), sort_keys=True) for r in bucket)),
                           examples=[r['request'] for r in bucket[:2]], response_samples=samples,
                           graphql=graph, body=req.get('post_data'), observations=len(bucket),
                           pagination_observations=[dict(request=r['request'],response=response_value(r)) for r in bucket if response_value(r) is not None and 200<=r['response'].get('status',0)<300]))
    return sorted(output, key=lambda e:e['id'])


def fields(schema, path=()):
    """Every property/array field path, represented as lossless path components."""
    result = []
    for key, sub in schema.get('properties', {}).items():
        p = path+(key,)
        result.append((p, sub))
        result.extend(fields(sub, p))
    if 'items' in schema:
        result.extend(fields(schema['items'], path+('*',)))
    return result
