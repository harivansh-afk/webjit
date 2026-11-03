import json
import shutil
from pathlib import Path
from .template import templates
from .label import label
from .generate import generate


def compile_all(recordings, out, atlas, only=None, target="python"):
    if target not in ('python', 'cpython', 'monty'): raise ValueError(target)
    # Publish both runtimes together so metadata and names cannot drift.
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
        sdk = generate(endpoints)
        monty_sdk = generate(endpoints, target="monty")
        for e in endpoints:e.pop('pagination_observations',None)
        (dest/'sdk.py').write_text(sdk)
        (dest/'sdk.monty.py').write_text(monty_sdk)

        (dest/'endpoints.json').write_text(json.dumps(endpoints,indent=2))
        (dest/'labels.json').write_text(json.dumps(labels,indent=2))
        atlas_dest = atlas/host
        atlas_dest.mkdir(parents=True,exist_ok=True)
        for name in ('sdk.py','sdk.monty.py','endpoints.json','labels.json'): shutil.copy2(dest/name,atlas_dest/name)

