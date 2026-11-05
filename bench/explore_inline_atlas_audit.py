"""Compact live-atlas invariants without copying retained response bodies."""
import hashlib
import json
from pathlib import Path
ROOT=Path(__file__).resolve().parent.parent

def main():
    sites=[]
    for path in sorted(Path('/tmp/bdu-edp').glob('*/atlas/*/endpoints.json')):
        raw=path.read_bytes();endpoints=json.loads(raw)
        compact=[dict(id=e['id'],method=e['method'],generated=e.get('generated',False),
                      labels_pending=e.get('labels_pending',False),has_schema=bool(e.get('response_schema')),
                      function=e.get('function')) for e in endpoints]
        ids=[e['id'] for e in compact]
        duplicates=sorted({eid for eid in ids if ids.count(eid)>1})
        unsafe=[e['id'] for e in compact if e['labels_pending'] and e['generated']
                and (e['method'] not in ('GET','HEAD') or not e['has_schema'])]
        sites.append(dict(arm=path.parents[2].name,host=path.parent.name,
                          sha256=hashlib.sha256(raw).hexdigest(),endpoints=compact,
                          duplicate_ids=duplicates,unsafe_pending=unsafe))
    result={'sites':sites,'duplicate_id_hosts':sum(bool(s['duplicate_ids']) for s in sites),
            'unsafe_pending_hosts':sum(bool(s['unsafe_pending']) for s in sites)}
    (ROOT/'bench/results/explore-inline/atlas-invariants.json').write_text(json.dumps(result,indent=2))
    print({k:v for k,v in result.items() if k!='sites'},'hosts:',len(sites))
    assert not result['duplicate_id_hosts'] and not result['unsafe_pending_hosts']

if __name__=='__main__':main()
