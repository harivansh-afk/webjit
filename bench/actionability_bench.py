import json, os, subprocess, sys, time
from pathlib import Path
root=Path(__file__).resolve().parent.parent
env=os.environ.copy()
env.update(WEBJIT_CDP='http://127.0.0.1:19222',WEBJIT_NO_REGISTRY='1',ANTHROPIC_MODEL='claude-sonnet-5-5')
ids=['dropdown','checkboxes','form-multi','add-remove','httpbin-form','dynamic-loading']
out=root/'bench/results'/('actionability-'+sys.argv[1]+'.jsonl')
for task in json.loads((root/'bench/tasks.json').read_text()):
 if task['id'] not in ids: continue
 start=time.monotonic()
 try:
  p=subprocess.run([sys.argv[2],'--session','actionability','--json','run',task['goal']],env=env,text=True,capture_output=True,timeout=240)
  try: result=json.loads(p.stdout)
  except ValueError: result={'error':p.stderr[-1000:]}
  row={'id':task['id'],'wall_s':round(time.monotonic()-start,3),'pass':result.get('success',False) and all(s.lower() in result.get('answer','').lower() for s in task['expect']),'result':result}
 except subprocess.TimeoutExpired: row={'id':task['id'],'wall_s':240,'pass':False,'error':'timeout'}
 with out.open('a') as f: f.write(json.dumps(row)+'\n')
 print(json.dumps({k:v for k,v in row.items() if k!='result'}),flush=True)
 subprocess.run([sys.argv[2],'--session','actionability','close'],env=env,capture_output=True)
