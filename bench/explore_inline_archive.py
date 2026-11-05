"""Archive retained rows and accepted warm evidence, excluding interrupted pilots."""
import io
import hashlib
import json
import os
import tarfile
from pathlib import Path
ROOT=Path(__file__).resolve().parent.parent
OUT=ROOT/'bench/results/explore-inline'

def main():
    files={}
    for name in ('cargo-test','pytest'):
        path=Path('/tmp')/f'bdu-edp-{name}.log'
        if path.exists():files['validation/'+name+'.log']=path
    for pattern in ('on-*.jsonl','off-*.jsonl','*-manifest.json'):
        for path in OUT.glob(pattern):files['runs/'+path.name]=path
    for name in ('manifest.json','cleanup-target-audit.json','cleanup-followup.json','atlas-invariants.json','validation.json'):
        path=OUT/name
        if path.exists():files['runs/'+name]=path
    for path in OUT.glob('on-*.jsonl'):
        if '.judged.' in path.name:continue
        for line in path.read_text().splitlines():
            row=json.loads(line)
            for attempt in row.get('inline_warm_audits') or []:
                if not attempt.get('accepted') or not attempt.get('audit_dir'):continue
                folder=Path(attempt['audit_dir'])
                for source in folder.rglob('*'):
                    if source.is_file():
                        files[f'warm/{path.stem}/{row["task"]}/{source.relative_to(folder)}']=source
    for arm in ('on-1','off-1','on-2','off-2'):
        atlas=Path('/tmp/bdu-edp')/arm/'atlas'
        for pattern in ('*/compile-runs.jsonl','*/explore.json','*/exploration/*/crawl.json'):
            for source in atlas.glob(pattern):files[f'atlas/{arm}/{source.relative_to(atlas)}']=source
    secrets=[os.environ.get(k,'').encode() for k in ('ANTHROPIC_API_KEY','ANTHROPIC_AUTH_TOKEN','OPENAI_API_KEY')]
    key=Path('/home/rathi/Documents/Git/computer-use/.openai-api-key')
    if key.exists():secrets.append(key.read_bytes().strip())
    secrets=[s for s in secrets if len(s)>12]
    index={}
    pending=OUT/'evidence.tar.gz.tmp'
    with tarfile.open(pending,'w:gz') as archive:
        for name,source in sorted(files.items()):
            data=source.read_bytes()
            if any(secret in data for secret in secrets):raise RuntimeError('secret detected in '+name)
            index[name]=dict(sha256=hashlib.sha256(data).hexdigest(),bytes=len(data))
            info=tarfile.TarInfo(name);info.size=len(data);info.mode=0o600
            archive.addfile(info,io.BytesIO(data))
    pending.replace(OUT/'evidence.tar.gz')
    (OUT/'evidence-index.json').write_text(json.dumps(index,indent=2))
    print('Archived',len(files),'files;', (OUT/'evidence.tar.gz').stat().st_size,'bytes')

if __name__=='__main__':main()
