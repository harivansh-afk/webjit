"""Reproducible before/after read probe. uv run cli/tests/read_perf.py BINARY LABEL.

Only public pages and a generated loopback fixture; every run owns its browser.
Raw result JSON, programs and profiles remain in .local/read-perf.
"""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from threading import Thread

root = Path.cwd()
binary = str(Path(sys.argv[1]).resolve())
label = sys.argv[2]
output = root / '.local/read-perf' / label
output.mkdir(parents=True, exist_ok=True)
private = output / f'browser-{os.getpid()}-{time.time_ns()}'
env = dict(os.environ)
for key in ('WEBJIT_CDP', 'WEBJIT_BROWSER', 'WEBJIT_AGENT_CHROME'):
    env.pop(key, None)
for key, directory in [('XDG_DATA_HOME', 'data'), ('XDG_STATE_HOME', 'state'), ('XDG_RUNTIME_DIR', 'run')]:
    path = private / directory
    path.mkdir(mode=0o700, parents=True, exist_ok=True)
    env[key] = str(path)
env['WEBJIT_CHROMIUM'] = shutil.which('chromium')
env['WEBJIT_JIT'] = '0'

fixture = ('<!doctype html><title>Large read fixture</title><main>'
           '<p id="selected">The <strong>aardvark</strong> eats ants and '
           '<a href="/termites">termites</a>.</p>'
           + ''.join(f'<p>Filler row {i}: stable visible content.</p>' for i in range(5000))
           + '</main>').encode()

class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200)
        self.send_header('Content-Type', 'text/html')
        self.send_header('Content-Length', str(len(fixture)))
        self.end_headers()
        self.wfile.write(fixture)
    def log_message(self, *args):
        pass

server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
Thread(target=server.serve_forever, daemon=True).start()
cases = {
    'fixture': (f'http://127.0.0.1:{server.server_port}/', '#selected'),
    'wikipedia': ('https://en.wikipedia.org/wiki/Aardvark', '#mw-content-text section[data-mw-section-id="0"] > p:not(.mw-empty-elt)'),
    'github': ('https://github.com/rust-lang/rust/tags', 'main h2'),
    'whatwg': ('https://html.spec.whatwg.org/', 'h1'),
}
selected = sys.argv[3:] or ['wikipedia', 'github', 'whatwg']
summary = {'binary': binary, 'sha256': hashlib.sha256(Path(binary).read_bytes()).hexdigest(),
           'load_before': os.getloadavg(), 'cases': {}}

def cli(*args, profile=None):
    call_env = dict(env)
    if profile:
        call_env['WEBJIT_PROFILE_JSON'] = str(profile)
    result = subprocess.run([binary, '--json', '--session', 'read-perf', *args],
                            env=call_env, capture_output=True, text=True, timeout=180)
    try:
        return json.loads(result.stdout)
    except ValueError:
        return {'success': False, 'error': result.stdout + result.stderr, 'exit_code': result.returncode}

try:
    assert cli('browser', 'start', '--headless')['running']
    state = json.loads((private / 'state/webjit/browser.json').read_text())
    assert state['port'] != 19222
    summary['browser'] = state
    for case in selected:
        url, selector = cases[case]
        runs = []
        for i in range(1, int(os.environ.get('READ_PERF_RUNS', '5')) + 1):
            path = output / f'{case}-{i}.py'
            path.write_text(f'navigate({url!r})\np = find({selector!r}, by="css")\nx = read(p[0])\ny = read(p[0])\nassert x == y\ndone(y)\n')
            result = cli('do', str(path), '--task', 'Read the selected passage', profile=output / f'{case}-{i}-profile.jsonl')
            (output / f'{case}-{i}.json').write_text(json.dumps(result, indent=2))
            if not result.get('success') and case == 'whatwg':
                # Retain failed navigate, then measure reading the loaded page.
                path = output / f'{case}-{i}-read.py'
                path.write_text(f'p = find({selector!r}, by="css")\nx = read(p[0])\ny = read(p[0])\nassert x == y\ndone(y)\n')
                recovered = cli('do', str(path), '--task', 'Read the selected passage', profile=output / f'{case}-{i}-read-profile.jsonl')
                (output / f'{case}-{i}-read.json').write_text(json.dumps(recovered, indent=2))
                result['read_attempt'] = recovered
            item = {k: result.get(k) for k in ('success', 'wall_s', 'error', 'host_calls', 'observations', 'answer', 'read_attempt')}
            runs.append(item)
            print(case, i, json.dumps({k: v for k, v in item.items() if k not in ('observations', 'answer')}), flush=True)
        summary['cases'][case] = runs
        if helper := os.environ.get('READ_PERF_PROFILE'):
            profile_env = dict(env, WEBJIT_CDP=f'http://127.0.0.1:{state["port"]}')
            profile = subprocess.run([helper, url, '--navigate'], env=profile_env, capture_output=True, text=True, timeout=180)
            (output / f'{case}-cdp.json').write_text(profile.stdout)
            (output / f'{case}-cdp.stderr').write_text(profile.stderr)
        (output / 'summary.json').write_text(json.dumps(summary, indent=2))
finally:
    summary['load_after'] = os.getloadavg()
    summary['stopped'] = cli('browser', 'stop')
    (output / 'summary.json').write_text(json.dumps(summary, indent=2))
    server.shutdown()
