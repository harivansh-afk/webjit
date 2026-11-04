"""Task-owned crawler; cancellation closes targets before background labelling finishes."""
import asyncio
import fcntl
import json
import os
import sys
import time
from pathlib import Path
from urllib.parse import urlsplit
from .explore import crawl
from .ingest import atomic, ingest


async def run(origin, cdp, atlas, goal, parent, stop):
    host = urlsplit(origin).hostname
    dest = Path(atlas) / host
    dest.mkdir(parents=True, exist_ok=True)
    with (dest / '.explore.lock').open('a') as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            return
        if (dest / 'endpoints.json').exists():
            return
        origin = '{0.scheme}://{0.netloc}'.format(urlsplit(origin))
        output = dest / 'exploration' / str(time.time_ns())
        output.mkdir(parents=True)
        recording = output / 'requests.jsonl'
        recording.touch()
        changed = asyncio.Event()
        finished = False
        def publish(records):
            atomic(recording, ''.join(json.dumps(r) + '\n' for r in records))
            changed.set()
        async def compiler():
            while True:
                await changed.wait()
                changed.clear()
                await asyncio.to_thread(ingest, recording, atlas, defer_labels=not finished)
                if finished and not changed.is_set():
                    break
        compilation = asyncio.create_task(compiler())
        task = asyncio.create_task(crawl(origin, cdp, recording, [], goal, seconds=40, loads=12, on_page=publish, protected_target=os.environ.get('BDU_INLINE_TASK_TARGET')))
        async def watch():
            while not task.done():
                try:
                    os.kill(parent, 0)
                except ProcessLookupError:
                    task.cancel()
                    return
                if Path(stop).exists():
                    task.cancel()
                    return
                await asyncio.sleep(.1)
        watcher = asyncio.create_task(watch())
        try:
            report = await task
            atomic(output / 'crawl.json', json.dumps(report, indent=2))
        finally:
            watcher.cancel()
            await asyncio.gather(watcher, return_exceptions=True)
            finished = True
            changed.set()
            await compilation
            Path(stop).unlink(missing_ok=True)


if __name__ == '__main__':
    os.umask(0o077)
    origin, cdp, atlas, goal, parent, stop = sys.argv[1:]
    asyncio.run(run(origin, cdp, atlas, goal, int(parent), stop))
