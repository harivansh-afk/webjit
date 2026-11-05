"""Read back scratch-port and owned-process cleanup without terminating anything."""
import datetime,json,socket
from pathlib import Path
root=Path(__file__).resolve().parent.parent
owned=[]
for p in Path('/proc').iterdir():
 if not p.name.isdigit():continue
 try:
  argv=p.joinpath('cmdline').read_bytes().decode(errors='replace').split('\0')
  cwd=p.joinpath('cwd').resolve()
 except (OSError,PermissionError):continue
 if not argv or not argv[0]:continue
 exe=Path(argv[0]).name;role=None
 if 'chrome' in exe and any('/tmp/webjit-explore/profile' in a for a in argv):role='browser'
 elif exe in ('uv','python','python3','python3.12'):
  if '/tmp/webjit-explore-audit-watch.py' in argv:role='audit watcher'
  elif cwd==root and 'bench/explore_measure.py' in argv:role='measurement driver'
  elif 'bench/jit_judge_stream.py' in argv and any('results/explore/' in a for a in argv):role='judge'
  elif '/tmp/webjit-explore/atlas' in argv:role='compiler'
 elif exe=='webjit' and str(root) in argv[0]:role='task or SDK runner'
 if role:owned.append(dict(pid=int(p.name),role=role))
with socket.socket() as sock:
 sock.settimeout(1);closed=sock.connect_ex(('127.0.0.1',19234))!=0
report=dict(checked_at=datetime.datetime.now(datetime.timezone.utc).isoformat(),scratch_port_closed=closed,owned_processes=owned)
(root/'bench/results/explore/cleanup.json').write_text(json.dumps(report,indent=2))
print(json.dumps(report,indent=2))
assert closed and not owned
