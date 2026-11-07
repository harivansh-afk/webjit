import hashlib
import json
import os
from pathlib import Path
import socket
import subprocess

root = Path.cwd()
binary = root / 'target/release/webjit'
state = root / '.local/mcp-followup/final-live'
for part in ['home', 'config', 'cache', 'data', 'state', 'run']:
    (state / part).mkdir(parents=True, exist_ok=True)
env = {'PATH': os.environ['PATH'], 'HOME': str(state / 'home'),
       'XDG_CONFIG_HOME': str(state / 'config'), 'XDG_CACHE_HOME': str(state / 'cache'),
       'XDG_DATA_HOME': str(state / 'data'), 'XDG_STATE_HOME': str(state / 'state'),
       'XDG_RUNTIME_DIR': str(state / 'run'), 'WEBJIT_JIT': '1'}
transcript = json.loads((root / 'bench/results/2026-11-07-http-replay-mcp/discourse-newest-1-webjit-cold.json').read_text())
args = next(c['input'] for m in transcript for c in m.get('message', {}).get('content', [])
            if isinstance(c, dict) and c.get('type') == 'tool_use' and c.get('name') == 'mcp__webjit__do')
guard = socket.socket()
try:
    guard.bind(('127.0.0.1', 19223))
    guard.listen()
except OSError:
    guard.close()
proc = None
try:
    subprocess.run([binary, 'browser', 'start', '--headless'], env=env, check=True,
                   capture_output=True, timeout=30)
    with (state / 'mcp.log').open('w') as log:
        proc = subprocess.Popen([binary, 'mcp'], env=env, stdin=subprocess.PIPE,
                                stdout=subprocess.PIPE, stderr=log, text=True)
        def request(i, method, params):
            proc.stdin.write(json.dumps({'jsonrpc': '2.0', 'id': i, 'method': method, 'params': params}) + '\n')
            proc.stdin.flush()
            for line in proc.stdout:
                message = json.loads(line)
                if message.get('id') == i:
                    assert 'error' not in message, message
                    return message['result']
            raise RuntimeError('MCP exited')
        request(1, 'initialize', {'protocolVersion': '2025-11-25', 'capabilities': {},
                                 'clientInfo': {'name': 'final-transcript-verification', 'version': '1'}})
        proc.stdin.write(json.dumps({'jsonrpc': '2.0', 'method': 'notifications/initialized'}) + '\n')
        proc.stdin.flush()
        result = request(2, 'tools/call', {'name': 'do', 'arguments': args})
        (state / 'do.json').write_text(json.dumps(result, indent=2))
        result = request(3, 'tools/call', {'name': 'look', 'arguments': {
            'url': 'https://meta.discourse.org/latest?order=created', 'task': args['task']}})
        (state / 'look.json').write_text(json.dumps(result, indent=2))
        text = result['content'][0]['text']
        first = next(line for line in text.split('sdk:')[1].splitlines() if 'site.' in line)
        assert 'site.latest_topics(' in first, text
        brief = state / 'data/webjit/atlas/meta.discourse.org/sdk_brief.md'
        assert brief.read_text().splitlines()[0].startswith('latest_topics('), brief.read_text()[:200]
        print(first)
        print('sdk_brief first:', brief.read_text().splitlines()[0])
        print('binary SHA256:', hashlib.sha256(binary.read_bytes()).hexdigest())
        proc.stdin.close()
        proc.wait(timeout=10)
finally:
    if proc is not None and proc.poll() is None:
        proc.kill()
        proc.wait()
    subprocess.run([binary, 'browser', 'stop'], env=env, capture_output=True, timeout=20)
    guard.close()
