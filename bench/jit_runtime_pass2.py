#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["anthropic>=0.79,<1", "playwright>=1.50,<2", "selectolax>=1.0.2"]
# ///
"""Frozen pass-three atlas SDK-only rerun; historical controls stay unchanged."""
import hashlib,json,os
from pathlib import Path
root=Path(__file__).resolve().parent.parent
atlas=root/'bench/results/atlas-runtime'
manifest=json.loads((root/'bench/results/atlas-runtime-manifest.json').read_text())
def verify_atlas():
    for name,digest in manifest.items():
        assert hashlib.sha256((atlas/name).read_bytes()).hexdigest()==digest, name
verify_atlas()
os.environ.update(WEBJIT_CDP='http://127.0.0.1:19230',WEBJIT_SESSION='jit-runtime-pass2',WEBJIT_PROMPT='whole-py',WEBJIT_VERIFY='1',WEBJIT_NO_REGISTRY='1',WEBJIT_SDK='1',WEBJIT_BRIEF_SDK='1',WEBJIT_BRIEF_DATA='1',WEBJIT_ATLAS_DIR=str(atlas))
os.environ['OPENAI_API_KEY']=Path('/home/rathi/Documents/Git/computer-use/.openai-api-key').read_text().strip()
from harness import run_one,read_results
output=root/'bench/results/jit-runtime-pass2.jsonl'
tasks=json.loads((root/'bench/jit-runtime-tasks.json').read_text())
seen={(r['task'],r['repeat']) for r in read_results(output)}
binary=root/'target/release/webjit'
digest=hashlib.sha256(binary.read_bytes()).hexdigest()
for repeat in [1,2]:
    for task in tasks:
        if (task['id'],repeat) in seen:continue
        verify_atlas()
        assert hashlib.sha256(binary.read_bytes()).hexdigest()==digest
        row=run_one(task,'webjit',repeat,'claude-sonnet-5-5',binary,timeout_s=180)
        row['arm']='webjit-sdk'
        row['atlas_manifest_sha256']=hashlib.sha256((root/'bench/results/atlas-runtime-manifest.json').read_bytes()).hexdigest()
        row['flags']={k:os.environ[k] for k in ['WEBJIT_PROMPT','WEBJIT_VERIFY','WEBJIT_SDK','WEBJIT_BRIEF_SDK','WEBJIT_BRIEF_DATA','WEBJIT_ATLAS_DIR']}
        with output.open('a') as f:
            f.write(json.dumps(row,ensure_ascii=False)+'\n');f.flush();os.fsync(f.fileno())
        print(repeat,task['id'],row.get('completed'),round(row['wall_s'],2),row.get('error',''),flush=True)
verify_atlas()
