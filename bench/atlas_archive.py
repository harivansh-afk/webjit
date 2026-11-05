"""Preserve warm decision evidence and verify the complete assigned experiment."""
import hashlib
import json
import socket
import tarfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / 'bench/results/atlas-every-run'
PHASES = ['repeat-1', 'repeat-2', 'repeat-3', 'heldout-1', 'heldout-2']


def main():
    manifests = [json.loads((OUT / (name + '-manifest.json')).read_text()) for name in PHASES]
    assert len({m['binary_sha256'] for m in manifests}) == 1
    assert all(m['jit_manifest'] == manifests[1]['jit_manifest'] for m in manifests[2:])
    mapping, counts, task_hashes = [], {}, {}
    with tarfile.open(OUT / 'warm-audits.tar.gz', 'w:gz') as archive:
        for name in PHASES:
            tasks_file = ROOT / 'bench/omw-easy.json' if name.startswith('repeat') else OUT / 'heldout-tasks.json'
            expected = {r['id'] for r in json.loads(tasks_file.read_text())}
            rows = [json.loads(line) for line in (OUT / (name + '.judged.jsonl')).read_text().splitlines()]
            raw = [json.loads(line) for line in (OUT / (name + '.jsonl')).read_text().splitlines()]
            assert len(rows) == len(raw) == len(expected)
            assert {r['task'] for r in rows} == {r['task'] for r in raw} == expected
            assert all('judge_a' in r and 'judge_b' in r for r in rows)
            hashes = {r['task']: r['task_sha256'] for r in raw}
            family = name.split('-')[0]
            assert task_hashes.setdefault(family, hashes) == hashes
            counts[name] = dict(tasks=len(rows), accepted=sum(bool(r.get('warm_accepted')) for r in rows),
                                task_file_sha256=hashlib.sha256(tasks_file.read_bytes()).hexdigest())
            for row in rows:
                if not row.get('warm_audit_dir'):
                    continue
                source = Path(row['warm_audit_dir'])
                files = []
                if source.is_dir():
                    for path in sorted(source.rglob('*')):
                        if not path.is_file():
                            continue
                        target = str(Path(name) / row['task'] / path.relative_to(source))
                        archive.add(path, arcname=target)
                        files.append(dict(path=target, sha256=hashlib.sha256(path.read_bytes()).hexdigest()))
                if row.get('warm_accepted'):
                    assert files, (name, row['task'], 'missing accepted audit')
                mapping.append(dict(repeat=name, task=row['task'], original=str(source), files=files))
    (OUT / 'warm-audit-index.json').write_text(json.dumps(mapping, indent=2))
    with socket.socket() as sock:
        sock.settimeout(1)
        assert sock.connect_ex(('127.0.0.1', 19234)) != 0, 'Owned browser still listening'
    owned = []
    for proc in Path('/proc').glob('[0-9]*/cmdline'):
        try:
            args = proc.read_bytes().split(b'\0')
        except (FileNotFoundError, PermissionError, ProcessLookupError):
            continue
        if args and b'chrome' in args[0] and any(b'/tmp/webjit-atlas-every-run/profile' in arg for arg in args):
            owned.append(proc.parent.name)
    assert not owned, ('Owned browsers remain', owned)
    (OUT / 'verification.json').write_text(json.dumps(dict(phases=counts,
        identical_binary=True, identical_warm_runtime_python=True, all_tasks_judged=True,
        identical_task_hashes=True, accepted_audits_preserved=True,
        port_19234_closed=True, owned_browser_processes=owned), indent=2))
    print(json.dumps(counts, indent=2))


if __name__ == '__main__':
    main()
