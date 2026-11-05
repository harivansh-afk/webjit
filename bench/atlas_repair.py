"""Recompile failed cold recordings after a disclosed compiler correctness fix."""
import json
import os
import subprocess
import time
from pathlib import Path
from jit.ingest import ingest
ROOT=Path(__file__).resolve().parent.parent
OUT=ROOT/'bench/results/atlas-every-run'
SCRATCH=Path('/tmp/webjit-atlas-every-run')


def main():
    os.environ['OPENAI_API_KEY']=Path('/home/rathi/Documents/Git/computer-use/.openai-api-key').read_text().strip()
    original=json.loads((OUT/'repeat-1-compile.json').read_text())
    failed=sorted({r['run'] for batch in original for r in batch if r['status']!='ok'})
    ledger=[]
    for run in failed:
        recording=SCRATCH/'data/webjit/runs'/run/'requests.jsonl'
        before=json.loads(recording.with_name('atlas.json').read_text())
        start=time.monotonic()
        ingest(recording,SCRATCH/'atlas')
        after=json.loads(recording.with_name('atlas.json').read_text())
        ledger.append(dict(run=run,revision=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(),
                           wall_s=time.monotonic()-start,before=before,after=after,
                           label_estimated_usd=sum(r.get('label_estimated_usd',0) for r in after)))
        (OUT/'compiler-repairs.json').write_text(json.dumps(ledger,indent=2))
        assert all(r['status']=='ok' for r in after), after
        print('REPAIRED',run,flush=True)

if __name__=='__main__':main()
