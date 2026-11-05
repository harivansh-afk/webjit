"""Preserve an excluded warm pilot and restore the exact cold-boundary atlas."""
import hashlib
import json
import shutil
import socket
import time
from pathlib import Path
ROOT=Path(__file__).resolve().parent.parent
OUT=ROOT/'bench/results/explore'
SCRATCH=Path('/tmp/webjit-explore')

def main():
    with socket.socket() as sock:
        sock.settimeout(1)
        assert sock.connect_ex(('127.0.0.1',19234))!=0, 'owned browser must be stopped'
    assert not any(not p.with_name('worker-done.json').exists() for p in (SCRATCH/'data/webjit/runs').glob('*/atlas.log')), 'workers must finish'
    manifest_path=OUT/'repeat-2-manifest.json'
    cutoff=manifest_path.stat().st_mtime_ns
    manifest=json.loads(manifest_path.read_text())
    backup=SCRATCH/'preliminary-warm';backup.mkdir()
    saved=OUT/'preliminary-warm';saved.mkdir()
    atlas=SCRATCH/'atlas';frozen=SCRATCH/'repeat-2-atlas'
    atlas.rename(backup/'atlas')
    shutil.copytree(frozen,atlas)
    # Read snapshots exclude raw recordings and label caches. Restore only files
    # predating the frozen boundary, so pilot learning cannot leak into repeat 3.
    restored=0
    for host in (backup/'atlas').iterdir():
        if not host.is_dir():continue
        for name in ('recordings','decisions'):
            source=host/name
            if not source.is_dir():continue
            for path in source.rglob('*'):
                if path.is_file() and path.stat().st_mtime_ns<=cutoff:
                    dest=atlas/host.name/name/path.relative_to(source)
                    dest.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(path,dest);restored+=1
    for relative,digest in manifest['atlas_manifest'].items():
        assert hashlib.sha256((atlas/relative).read_bytes()).hexdigest()==digest,relative
    frozen.rename(backup/'read-atlas')
    moved=[];(backup/'runs').mkdir()
    for path in (SCRATCH/'data/webjit/runs').iterdir():
        if int(path.name.split('-')[0])>=cutoff:
            moved.append(path.name);path.rename(backup/'runs'/path.name)
    for path in list(OUT.glob('repeat-2*')):path.rename(saved/path.name)
    report=dict(cutoff_ns=cutoff,baseline_manifest=manifest,restored_history_files=restored,excluded_runs=moved,restored_baseline_matches=True,backup=str(backup))
    (saved/'reset.json').write_text(json.dumps(report,indent=2))
    print(json.dumps({'restored_history_files':restored,'excluded_runs':len(moved),'restored_baseline_matches':True}))
if __name__=='__main__':main()
