"""Strict replay: exact method, normalized URL and body; never live network."""
import dataclasses
import json
import sys
import types
from urllib.parse import parse_qsl, urlsplit
from .template import response_value


def request_key(url, method, body):
    u = urlsplit(url)
    try: body = json.dumps(json.loads(body), sort_keys=True) if body else None
    except (ValueError, TypeError): pass
    return (method, u.scheme, u.netloc, u.path, tuple(sorted(parse_qsl(u.query,keep_blank_values=True))), body)


class RecordedHTML(str):
    """An exact recorded main-content lift when the raw HTML exceeded the cap."""
    def __new__(cls,lifted):
        obj=super().__new__(cls,'');obj.lifted=lifted;return obj


class FakeRuntime:
    def __init__(self, records):
        self.responses = {}
        self.calls = []
        for r in records:
            if 200 <= r['response'].get('status',0)<300 and (not r['response'].get('body_truncated') or r['response'].get('body_lifted_format') in ('webjit-main-v1', 'bdu-main-v1')):
                q = r['request']
                self.responses[request_key(q['url'],q['method'],q.get('post_data'))] = RecordedHTML(r['response']['body_lifted']) if r['response'].get('body_lifted_format') in ('webjit-main-v1', 'bdu-main-v1') else r['response']['body'] if 'html' in r['response'].get('mime','') else response_value(r)

    def fetch(self, url, method='GET', body=None):
        key = request_key(url,method,body)
        self.calls.append(key)
        if key not in self.responses:
            raise ValueError('Replay miss: no exact recorded request for '+method+' '+url)
        return self.responses[key]

    def load(self, source):
        module = types.ModuleType('jit_generated_'+str(id(self)))
        sys.modules[module.__name__] = module
        namespace = module.__dict__
        from .ssr import lift_html
        namespace.update(fetch=self.fetch, dataclass=dataclasses.dataclass,
                         _sdk_fetch=lambda endpoint_id,url,method,body:self.fetch(url,method,body),
                         _sdk_result=lambda endpoint_id,rows:rows,
                         lift_html=lambda body,url:body.lifted if isinstance(body,RecordedHTML) else lift_html(body,url))
        exec(compile(source,'sdk.py','exec'),namespace)
        return namespace


def example_args(endpoint):
    result = []
    for p in endpoint['params']:
        v, typ = p['example'], p['type']
        if typ=='int': v = int(v)
        elif typ=='float': v = float(v)
        elif typ=='bool' and isinstance(v,str): v = v=='true'
        result.append(v)
    return result


def recorded_args(endpoint, records):
    """Prefer the actual search action over homepage preload examples."""
    import re
    from urllib.parse import parse_qs, unquote
    pattern = re.escape(endpoint['template'].split('?')[0])
    pattern = re.sub(r'\\\{[^}]+\\\}', r'([^/]+)', pattern)
    expected_keys={p['name'] for p in endpoint['params'] if p['location']=='query'}
    candidates=[]
    for r in records:
        req=r['request'];u=urlsplit(req['url'])
        if f'{u.scheme}://{u.netloc}'!=endpoint['origin'] or req['method']!=endpoint['method']:continue
        match=re.fullmatch(pattern,u.path)
        query=parse_qs(u.query,keep_blank_values=True)
        if not match or set(query)!=expected_keys or (r['response'].get('body_truncated') and not r['response'].get('body_lifted')) or not 200<=r['response'].get('status',0)<300:continue
        body={}
        if endpoint.get('graphql'):
            try:body=json.loads(req.get('post_data') or '{}')
            except ValueError:continue
            if {k:v for k,v in body.items() if k!='variables'} != {k:v for k,v in endpoint['graphql'].items() if k!='variables'}:continue
        if not endpoint.get('graphql') and req.get('post_data')!=endpoint.get('body'):continue
        path_values=iter(match.groups());args=[]
        for p in endpoint['params']:
            if p['location']=='path':v=unquote(next(path_values))
            elif p['location']=='query':v=query[p['name']] if p['type']=='list' else query[p['name']][0]
            else:v=body.get('variables',{}).get(p['name'])
            if p['type']=='int':
                try: v=int(v)
                except (ValueError, TypeError): break
            elif p['type']=='float':
                try: v=float(v)
                except (ValueError, TypeError): break
            elif p['type']=='bool' and isinstance(v,str):v=v=='true'
            args.append(v)
        if len(args) != len(endpoint['params']): continue
        priority={'search':0,'click':1,'navigate':2}.get((r.get('action') or {}).get('kind'),3)
        candidates.append((priority,args))
    return min(candidates,key=lambda x:x[0])[1] if candidates else example_args(endpoint)
