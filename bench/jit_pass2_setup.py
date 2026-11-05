"""Freeze pass-two atlas inputs and the two historical UI repeats; no model calls."""
import ast
import hashlib
import json
import re
from datetime import UTC, datetime
from pathlib import Path
from urllib.parse import urlsplit


def main():
    root = Path(__file__).resolve().parent.parent
    results = root / 'bench/results'
    tasks = json.loads((results / 'jit-warm-tasks.json').read_text())
    ids = {t['id'] for t in tasks}
    rows = [json.loads(l) for l in (results / 'easy83-owned-main-native-r2.judged.jsonl').read_text().splitlines()]
    baseline = [r for r in rows if r['task'] in ids and r['repeat'] in (1, 2)]
    assert len(tasks) == 32 and len(baseline) == 64
    assert len({(r['task'],r['repeat']) for r in baseline}) == 64
    answerable = []
    report = (root / 'jit/report.md').read_text()
    for goal, answer in re.findall(r'^Task: (.*?)\n\nHand check: \*\*(yes|no)\*\*', report, re.M):
        if answer == 'yes':
            found = [t for t in tasks if t['goal'] == goal]
            assert len(found) == 1
            answerable.append(found[0]['id'])
    assert len(answerable) == 8
    target = results / 'jit-pass2-atlas'
    target.mkdir(exist_ok=True)
    inventory = {'captured_at': datetime.now(UTC).isoformat(), 'hosts': {}}
    for host in sorted({urlsplit(t['website']).hostname for t in tasks}):
        original = Path.home() / '.local/share/webjit/atlas' / host
        sdk = (original / 'sdk.py').read_text()
        endpoints = json.loads((original / 'endpoints.json').read_text())
        policy = [{k: e[k] for k in ('id','template','method','safe','safe_probability','semantics') if k in e} for e in endpoints]
        dest = target / host
        dest.mkdir(exist_ok=True)
        (dest / 'sdk.py').write_text(sdk)
        (dest / 'endpoints.json').write_text(json.dumps(policy,indent=2)+'\n')
        inventory['hosts'][host] = {'sdk_sha256': hashlib.sha256(sdk.encode()).hexdigest(),
            'original_endpoints_sha256': hashlib.sha256((original/'endpoints.json').read_bytes()).hexdigest(),
            'functions': [n.name for n in ast.parse(sdk).body if isinstance(n,ast.FunctionDef) and not n.name.startswith('_')]}
    (results/'jit-pass2-atlas.json').write_text(json.dumps(inventory,indent=2)+'\n')
    (results/'jit-pass2-answerable.json').write_text(json.dumps(answerable,indent=2)+'\n')
    (results/'jit-pass2-ui.judged.jsonl').write_text(''.join(json.dumps(r)+'\n' for r in baseline))
    print('Frozen: 12 atlas hosts, 32 tasks, 64 historical UI rows, 8 answerable tasks')

if __name__ == '__main__':
    main()
