import json,os,pathlib,subprocess,time,statistics,math
root=pathlib.Path.cwd(); out=root/'.local/settle-evidence'
env=dict(os.environ);env.pop('WEBJIT_CDP',None)
private=root/'.local'/f'paired-{os.getpid()}-{time.time_ns()}'
for k,v in [('XDG_DATA_HOME','data'),('XDG_STATE_HOME','state'),('XDG_RUNTIME_DIR','run')]:
 p=private/v;p.mkdir(parents=True,exist_ok=True);env[k]=str(p)
env['WEBJIT_CHROMIUM']=subprocess.check_output(['which','chromium'],text=True).strip();env['WEBJIT_JIT']='0'
bins={'before':str(out/'webjit-before'),'after':str(root/'target/release/webjit')}
def cli(arm,*args):
 p=subprocess.run([bins[arm],'--json','--session','paired',*args],env=env,capture_output=True,text=True,timeout=90)
 return json.loads(p.stdout)
source=out/'paired-program.py';source.write_text("navigate('https://github.com/rust-lang/rust/tags')\ndone('navigated')\n")
summary={'load_before':os.getloadavg(),'runs':[]}
cli('after','browser','start','--headless')
state=json.loads((private/'state/webjit/browser.json').read_text())
assert state['headless'] and state['port'] != 19222
try:
 for i in range(5):
  for arm in (['before','after'] if i%2==0 else ['after','before']):
   r=cli(arm,'program',str(source));(out/f'paired-{arm}-{i+1}.json').write_text(json.dumps(r,indent=2))
   item={'arm':arm,'repeat':i+1,'wall_s':r['wall_s'],'success':r['success'],'ready':all(o['ready'] and o['completeness']['complete'] for o in r['observations'])}
   summary['runs'].append(item);print(item,flush=True)
finally:
 cli('after','browser','stop');summary['load_after']=os.getloadavg()
 for arm in bins:
  a=sorted(r['wall_s'] for r in summary['runs'] if r['arm']==arm)
  summary[arm]={'median':statistics.median(a),'p90':a[math.ceil(len(a)*.9)-1]}
 (out/'paired-summary.json').write_text(json.dumps(summary,indent=2))
