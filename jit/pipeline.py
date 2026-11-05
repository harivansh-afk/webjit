"""Manual compilation uses the same locked, incremental atlas writer as runs."""
import fcntl
import hashlib
import json
import shutil
from .ingest import atomic, compile_host


def compile_all(recordings, out, atlas, only=None, target='python'):
    if target not in ('python','cpython','monty'):raise ValueError(target)
    for path in sorted(recordings.glob('*.jsonl')):
        if path.name.endswith('.generic.jsonl'):continue
        host=path.stem
        if only and host!=only:continue
        print(host,flush=True)
        dest=atlas/host;dest.mkdir(parents=True,exist_ok=True)
        with (dest/'.compile.lock').open('a') as lock:
            fcntl.flock(lock,fcntl.LOCK_EX)
            text=path.read_text()
            retained=dest/'recordings';retained.mkdir(exist_ok=True)
            saved=retained/('import-'+hashlib.sha256(text.encode()).hexdigest()[:20]+'.jsonl')
            atomic(saved,text);saved.chmod(0o600)
            records=[json.loads(line) for source in sorted(retained.glob('*.jsonl')) for line in source.read_text().splitlines() if line]
            report=compile_host(records,dest)
            print(json.dumps(report),flush=True)
            output=out/host;output.mkdir(parents=True,exist_ok=True)
            if output.resolve()!=dest.resolve():
                for name in ('sdk.py','sdk.monty.py','sdk_brief.md','endpoints.json','labels.json'):
                    shutil.copy2(dest/name,output/name)
