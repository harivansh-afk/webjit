#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Concurrent prompt/prewarm/first-do regression; isolated browsers, no model.
uv run --script bench/hook_stress.py [--external] [--count N] [--label NAME]
"""
import argparse, concurrent.futures, http.server, json, math, os, select, shutil, subprocess, threading, time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BINARY = ROOT / 'target/release/webjit'
HTML = b'<html><title>Dropdown</title><main><h1>Dropdown List</h1><select id="dropdown"><option>Option 1</option><option>Option 2</option></select></main></html>'

class Page(http.server.BaseHTTPRequestHandler):
    stall_first = False
    hits = set()
    def do_GET(self):
        first = self.path not in self.hits
        self.hits.add(self.path)
        if first and self.stall_first and self.path.startswith('/dropdown'): time.sleep(12)
        self.send_response(200); self.send_header('Content-Type', 'text/html'); self.end_headers()
        try: self.wfile.write(HTML)
        except (BrokenPipeError, ConnectionResetError): pass
    def log_message(self, *args): pass

def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--stall-first', action='store_true'); ap.add_argument('--external', action='store_true'); ap.add_argument('--count', type=int)
    ap.add_argument('--label', default='hook-v3-stress')
    args = ap.parse_args(); count = args.count or (10 if args.external else 30)
    base = ROOT / '.local' / args.label / ('external' if args.external else 'local')
    base.mkdir(parents=True, exist_ok=True)
    Page.stall_first = args.stall_first
    server = http.server.ThreadingHTTPServer(('127.0.0.1', 0), Page)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    url = 'https://the-internet.herokuapp.com/dropdown' if args.external else f'http://127.0.0.1:{server.server_port}/dropdown'
    rows = []
    for trial in range(count):
        state = base / str(trial)
        assert not state.exists(), f'{state} exists; use a new label to preserve evidence'
        env = {k:v for k,v in os.environ.items() if not k.startswith(('XDG_', 'WEBJIT_')) and k not in ('DISPLAY', 'WAYLAND_DISPLAY')}
        for key, sub in [('XDG_DATA_HOME','data'), ('XDG_STATE_HOME','state'), ('XDG_RUNTIME_DIR','run')]:
            p = state / sub; p.mkdir(parents=True); p.chmod(0o700); env[key] = str(p)
        env['WEBJIT_CHROMIUM'] = shutil.which('chromium')
        def run(*argv, input=None, timeout=20):
            return subprocess.run([str(BINARY), *argv], env=env, input=input, text=True, capture_output=True, timeout=timeout)
        trial_url = f'{url}?trial={trial}' if not args.external else url
        task = f'Go to {trial_url}, select Option 2 and report the selected option. Trial {trial}.'
        mcp = None
        row = {'trial':trial, 'url':url}
        try:
            # Start the hook before MCP initialize completes, as Claude does.
            with concurrent.futures.ThreadPoolExecutor() as pool:
                t = time.perf_counter()
                hook = pool.submit(run, 'hook', 'prompt', input=json.dumps({'prompt':task}))
                mcp = subprocess.Popen([str(BINARY), 'mcp'], env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=(state/'mcp.stderr').open('w'), text=True)
                def send(obj): mcp.stdin.write(json.dumps(obj)+'\n'); mcp.stdin.flush()
                def receive(ident):
                    deadline = time.monotonic()+15
                    while time.monotonic()<deadline:
                        assert select.select([mcp.stdout], [], [], max(.01, deadline-time.monotonic()))[0], 'MCP timeout'
                        message = json.loads(mcp.stdout.readline())
                        if message.get('id') == ident: return message
                    raise AssertionError('MCP timeout')
                send({'jsonrpc':'2.0','id':1,'method':'initialize','params':{'protocolVersion':'2024-11-05','capabilities':{},'clientInfo':{'name':'prefetch-stress','version':'3'}}})
                assert 'result' in receive(1)
                send({'jsonrpc':'2.0','method':'notifications/initialized'})
                h = hook.result(timeout=5)
                row['hook_and_initialize_ms'] = round((time.perf_counter()-t)*1000, 3)
                row['note'] = h.stdout
                assert h.returncode == 0 and h.stdout.startswith('webjit is opening'), (h.stdout,h.stderr)
                t = time.perf_counter()
                send({'jsonrpc':'2.0','id':2,'method':'tools/call','params':{'name':'do','arguments':{'session':'default','task':task,'program':"select('combobox', 'Option 2')\ndone(state('combobox')['value'])"}}})
                result = receive(2)['result']; row['do_seconds'] = round(time.perf_counter()-t, 4)
                row['result'] = result
                text = '\n'.join(c.get('text','') for c in result['content'])
                assert not result.get('isError') and 'Option 2' in text and 'about:blank' not in text, text
                time.sleep(.1)
                doctor = run('--json','doctor')
                row['prefetch'] = json.loads(doctor.stdout)['prefetch']
                row['pass'] = True
        except Exception as e:
            row['pass'] = False; row['error'] = repr(e)
        finally:
            if mcp:
                mcp.stdin.close()
                try: mcp.wait(timeout=5)
                except subprocess.TimeoutExpired: mcp.kill(); mcp.wait()
            stopped = run('browser','stop')
            row['cleanup'] = {'code':stopped.returncode, 'stderr':stopped.stderr}
            rows.append(row)
            (base/'results.json').write_text(json.dumps(rows, indent=2))
            print(json.dumps(row), flush=True)
    server.shutdown()
    times = sorted(r['do_seconds'] for r in rows if 'do_seconds' in r)
    p99 = times[math.ceil(.99*len(times))-1] if times else None
    summary = {'runs':count,'passed':sum(r['pass'] for r in rows),'p99_do_seconds':p99,'max_do_seconds':max(times) if times else None}
    print(json.dumps(summary), flush=True)
    (base/'summary.json').write_text(json.dumps(summary, indent=2))
    assert all(r['pass'] and r['cleanup']['code']==0 for r in rows), summary
    assert p99 is not None and p99 < 3, summary

if __name__ == '__main__': main()
