"""Strict replay: exact method, normalized URL and body; never live network."""
import dataclasses
import json
from urllib.parse import parse_qsl, urlsplit
from .template import response_value


def request_key(url, method, body):
    u = urlsplit(url)
    try: body = json.dumps(json.loads(body), sort_keys=True) if body else None
    except (ValueError, TypeError): pass
    return (method, u.scheme, u.netloc, u.path, tuple(sorted(parse_qsl(u.query,keep_blank_values=True))), body)


class FakeRuntime:
    def __init__(self, records):
        self.responses = {}
        self.calls = []
        for r in records:
            if 200 <= r['response'].get('status',0)<300 and not r['response'].get('body_truncated'):
                q = r['request']
                self.responses[request_key(q['url'],q['method'],q.get('post_data'))] = response_value(r)

    def fetch(self, url, method='GET', body=None):
        key = request_key(url,method,body)
        self.calls.append(key)
        if key not in self.responses:
            raise ValueError('Replay miss: no exact recorded request for '+method+' '+url)
        return self.responses[key]

    def load(self, source):
        namespace = {'fetch':self.fetch, 'dataclass':dataclasses.dataclass, '__name__':'jit_generated'}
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
