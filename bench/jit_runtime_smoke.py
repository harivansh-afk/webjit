#!/usr/bin/env -S uv run --script
"""Model-free, flags-off legacy smoke on the owned 19230 browser."""
import hashlib
import json
import os
import subprocess
from pathlib import Path
from urllib.parse import quote

root = Path(__file__).resolve().parent.parent
binary = root/'target/release/webjit'
env = {k:v for k,v in os.environ.items() if not k.startswith('WEBJIT_') and k not in
       {'OPENAI_API_KEY','ANTHROPIC_API_KEY','ANTHROPIC_AUTH_TOKEN'}}
env.update(WEBJIT_CDP='http://127.0.0.1:19230', WEBJIT_SESSION='jit-runtime-final-smoke')

def invoke(args, source=None):
    return subprocess.run([str(binary),'--json',*args], input=source, env=env,
                          capture_output=True, text=True, timeout=30, check=True).stdout

result = {'binary_sha256': hashlib.sha256(binary.read_bytes()).hexdigest()}
try:
    invoke(['open','about:blank'])
    url = 'data:text/html,' + quote('<main>ready</main>')
    result['python'] = json.loads(invoke(['program','--lang','py'],
        f'navigate({json.dumps(url)})\ndone(read("main"))\n'))
    result['dsl'] = json.loads(invoke(['program'], 'read text = main\nreturn {text}\n'))
    for language in ['python','dsl']:
        row=result[language]
        assert row['success'] and row['answer']=='ready', row.get('answer')
        assert row['model_calls']==0 and row['sdk_invoked']==0
finally:
    invoke(['close'])
    result['session_closed']=True
(root/'bench/results/jit-runtime-final-smoke.json').write_text(json.dumps(result,indent=2)+'\n')
print('Python from about:blank and default DSL: ready; zero model calls; session closed')
