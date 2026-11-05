"""Retry only retained recordings whose exploration compile failed transiently."""
import json
import os
import subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parent.parent
ATLAS=Path('/tmp/webjit-explore/atlas')
OUT=ROOT/'bench/results/explore'

def main():
    env=dict(os.environ)
    env['OPENAI_API_KEY']=Path('/home/rathi/Documents/Git/computer-use/.openai-api-key').read_text().strip()
    output=OUT/'exploration-repairs.json'
    repairs=json.loads(output.read_text()) if output.exists() else []
    seen={r['site'] for r in repairs if r['successful']}
    for marker in ATLAS.glob('*/explore.json'):
        site=marker.parent.name;original=json.loads(marker.read_text())
        if site in seen:continue
        failed=[c for c in original['compilation'] if c['status']!='ok' and ('503' in c.get('error','') or '429' in c.get('error',''))]
        if not failed:continue
        for compilation in failed:
            source=marker.parent/'exploration'/compilation['run']/'requests.jsonl'
            assert source.is_file()
            command=['uv','run','--project',str(ROOT/'jit'),'jit','ingest',str(source),'--atlas',str(ATLAS)]
            log=OUT/(site+'-repair.log')
            with log.open('w') as stream:subprocess.run(command,env=env,cwd=ROOT,stdout=stream,stderr=subprocess.STDOUT,check=True,timeout=300)
            report=json.loads(source.with_name('atlas.json').read_text())
            repair=dict(site=site,command=command,original=compilation,reports=report,successful=all(r['status']=='ok' for r in report))
            repairs.append(repair);print(site,repair['successful'],flush=True)
            output.write_text(json.dumps(repairs,indent=2))
if __name__=='__main__':main()
