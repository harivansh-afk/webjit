#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Verify takeover cancels a helper waiting on browser startup, before any tab exists."""
import argparse, fcntl, json, os, subprocess, time
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--baseline',action='store_true');ap.add_argument('--label',default='hook-v3-startup-cancel')
    args=ap.parse_args();base=ROOT/'.local'/args.label;assert not base.exists(),base;base.mkdir()
    env={k:v for k,v in os.environ.items() if not k.startswith(('XDG_','WEBJIT_'))}
    for key,name in [('XDG_DATA_HOME','data'),('XDG_STATE_HOME','state'),('XDG_RUNTIME_DIR','run')]:
        p=base/name;p.mkdir();env[key]=str(p)
    state=base/'state/webjit';state.mkdir()
    with (state/'browser.lock').open('w') as browser_lock:
        fcntl.flock(browser_lock,fcntl.LOCK_EX)
        start=time.perf_counter()
        p=subprocess.Popen([str(ROOT/'target/release/webjit'),'prefetch','http://127.0.0.1:54321/page','--notify-ready'],env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
        try:
            assert p.stdout.readline()=='ready\n'
            time.sleep(2)
            token,=list((base/'run').glob('webjit-*/*.prefetch.json'))
            # Same transaction as handoff: claim the URL under the session lock.
            lock_path=token.with_name(token.name.replace('.prefetch.json','.lock'))
            with lock_path.open('w') as session_lock:
                fcntl.flock(session_lock,fcntl.LOCK_EX);token.unlink()
            p.wait(timeout=7)
            wall=time.perf_counter()-start
            assert p.returncode==0
            assert (7.7<wall<8.5) if args.baseline else wall<2.3,wall
        finally:
            if p.poll() is None:p.kill();p.wait()
    time.sleep(.1)
    assert not (state/'browser.json').exists(),'canceled helper started a browser later'
    record=json.loads((state/'prefetch/latest.json').read_text())
    result={'process_wall':wall,'outcome':record,'baseline':args.baseline}
    (base/'result.json').write_text(json.dumps(result,indent=2));print(json.dumps(result,indent=2))

if __name__=='__main__':main()
