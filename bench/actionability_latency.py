import json,subprocess,time,sys
from urllib.parse import quote
from pathlib import Path
html='<!doctype html><title>Action latency</title><button onclick="this.dataset.count=String(Number(this.dataset.count||0)+1)">Increment</button>'
rows=[]
for binary,label in [(sys.argv[1],'before'),(sys.argv[2],'after')]:
 def run(args,src=None):
  p=subprocess.run([binary,'--session','actionability','--json',*args],input=src,text=True,capture_output=True,check=True)
  return json.loads(p.stdout)
 try:
  run(['open','data:text/html,'+quote(html,safe='')])
  source='\n'.join(['click button "Increment"']*20+['return done'])
  start=time.monotonic();r=run(['program'],source)
  assert r['success'],r['answer']
  row={'version':label,'actions':20,'wall_s':round(time.monotonic()-start,4),'env_ms':r['env_ms']}
  rows.append(row);print(row,flush=True)
 finally:run(['close'])
Path('bench/results/actionability-latency.json').write_text(json.dumps(rows,indent=2)+'\n')
print('overhead_ms_per_action',(rows[1]['env_ms']-rows[0]['env_ms'])/20,flush=True)
