"""Repeat the fixed 38 tasks with one live session per site and frozen inputs.
uv run --project jit python bench/warm_first_answer.py
"""
import asyncio
import hashlib
import json
import os
import time
from pathlib import Path
from urllib.parse import urlsplit
from jit.live import LiveAnswer
from jit_answer import harness_row

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / 'bench/results/warm-first'

async def main():
    OUT.mkdir(parents=True, exist_ok=True)
    binary = ROOT / 'target/release/webjit'
    atlas = Path.home() / '.local/share/webjit/atlas'
    tasks = json.loads((ROOT/'bench/jit-runtime-tasks.json').read_text()) + json.loads(Path('/tmp/jit-arb/tasks.json').read_text())
    assert len(tasks) == 38 and len({t['id'] for t in tasks}) == 38
    (OUT/'answer-tasks.json').write_text(json.dumps(tasks, indent=2))
    manifest = {'binary_sha256':hashlib.sha256(binary.read_bytes()).hexdigest(),
                'atlas_manifest':{str(p.relative_to(atlas)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(atlas.glob('*/*')) if p.is_file()}}
    (OUT/'answer-manifest.json').write_text(json.dumps(manifest, indent=2))
    output = OUT/'answer.jsonl'
    seen = {json.loads(l)['task'] for l in output.read_text().splitlines()} if output.exists() else set()
    sessions = {}
    try:
        for task in tasks:
            if task['id'] in seen: continue
            assert hashlib.sha256(binary.read_bytes()).hexdigest() == manifest['binary_sha256']
            for name, digest in manifest['atlas_manifest'].items():
                assert hashlib.sha256((atlas/name).read_bytes()).hexdigest() == digest
            host = urlsplit(task['website']).hostname
            runner = LiveAnswer(task['goal'],task['website'],'http://127.0.0.1:19232',atlas,binary,True,OUT/'answer-audit'/task['id'],session=sessions.get(host),keep_session=True)
            result = await runner.run()
            # Keep the opened tab even when a candidate or grade failed.
            if not any(e.startswith('navigation:') for e in result['errors']):sessions[host] = runner.session
            else:
                runner.deadline = time.monotonic()+2
                try:await runner.command(['close'],2)
                except Exception:pass
            row = harness_row(task,result,manifest)
            with output.open('a') as stream:
                stream.write(json.dumps(row,ensure_ascii=False)+'\n');stream.flush();os.fsync(stream.fileno())
            print(task['id'],result['best_candidate'],result['p'],round(result['wall_s'],2),result['errors'],flush=True)
    finally:
        for session in sessions.values():
            runner.session=session;runner.env['WEBJIT_SESSION']=session;runner.deadline=time.monotonic()+2
            try:await runner.command(['close'],2)
            except Exception:pass

if __name__ == '__main__':asyncio.run(main())
