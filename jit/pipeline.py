import json
import shutil
from pathlib import Path
from .template import templates
from .label import label
from .generate import generate


def compile_all(recordings, out, atlas, only=None, target="python"):
    for path in sorted(recordings.glob('*.jsonl')):
        if path.name.endswith('.generic.jsonl'):continue
        host = path.stem
        if only and host != only: continue
        print(host, flush=True)
        records = [json.loads(line) for line in path.read_text().splitlines() if line]
        endpoints = templates(records)
        dest = out/host
        dest.mkdir(parents=True,exist_ok=True)
        labels = label(endpoints,dest/'decisions')
        sdk = generate(endpoints, target)
        for e in endpoints:e.pop('pagination_observations',None)
        (dest/('sdk_monty.py' if target=='monty' else 'sdk.py')).write_text(sdk)
        (dest/'endpoints.json').write_text(json.dumps(endpoints,indent=2))
        (dest/'labels.json').write_text(json.dumps(labels,indent=2))
        target = atlas/host
        target.mkdir(parents=True,exist_ok=True)
        for name in (('sdk_monty.py' if target=='monty' else 'sdk.py'),'endpoints.json','labels.json'): shutil.copy2(dest/name,target/name)
