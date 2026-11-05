"""Archive the final writer atlas after workers stop, including label audit evidence."""
import json
import tarfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / 'bench/results/explore'
ATLAS = Path('/tmp/webjit-explore/atlas')


def main():
    pending = [p for p in Path('/tmp/webjit-explore/data/webjit/runs').glob('*/atlas.log') if not p.with_name('worker-done.json').exists()]
    assert not pending, 'Wait for or explicitly account for unfinished workers before archiving'
    temporary = OUT / 'atlas.tar.gz.tmp'
    files = 0
    with tarfile.open(temporary, 'w:gz', compresslevel=6) as archive:
        for path in sorted(ATLAS.rglob('*')):
            relative = path.relative_to(ATLAS)
            if path.is_file() and 'recordings' not in relative.parts and path.suffix != '.lock':
                archive.add(path, arcname=str(relative))
                files += 1
    temporary.replace(OUT / 'atlas.tar.gz')
    print(json.dumps(dict(files=files, bytes=(OUT / 'atlas.tar.gz').stat().st_size)))


if __name__ == '__main__':
    main()
