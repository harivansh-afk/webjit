#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Model-free end-to-end loop guard and navigation error probe. Run only on an idle scratch browser."""
import argparse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import subprocess
import threading

ROOT = Path(__file__).resolve().parent.parent


def probe(binary, cdp, mode, cap):
    requests = []

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *_):
            pass

        def do_GET(self):
            if mode == 'redirect':
                self.send_response(302)
                self.send_header('Location', '/loop')
                self.end_headers()
                return
            title = 'Just a moment...' if mode == 'blocked' else 'Loop fixture'
            heading = 'Performing security verification' if mode == 'blocked' else 'Observed heading 42'
            body = f'<html><head><title>{title}</title></head><body><h1>{heading}</h1></body></html>'.encode()
            self.send_response(200)
            self.send_header('Content-Type', 'text/html')
            self.send_header('Content-Length', str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def do_POST(self):
            request = json.loads(self.rfile.read(int(self.headers['Content-Length'])))
            requests.append(request)
            call = len(requests)
            name = 'run_program'
            program = 'require report the heading\nrequire report unavailable shipping date\nread value = heading'
            if call == 4 and mode == 'partial':
                program += '\nreturn Observed {value}. Shipping date is unknown. proved r1=value'
            value = {'language': 'dsl', 'program': program}
            events = [
                {'type': 'message_start', 'message': {'usage': {'input_tokens': 10}}},
                {'type': 'content_block_start', 'index': 0, 'content_block': {'type': 'tool_use', 'id': f'call-{call}', 'name': name, 'input': {}}},
                {'type': 'content_block_delta', 'index': 0, 'delta': {'type': 'input_json_delta', 'partial_json': json.dumps(value)}},
                {'type': 'content_block_stop', 'index': 0},
                {'type': 'message_delta', 'delta': {'stop_reason': 'tool_use'}, 'usage': {'output_tokens': 5}},
                {'type': 'message_stop'},
            ]
            body = ''.join(f'event: {e["type"]}\ndata: {json.dumps(e)}\n\n' for e in events).encode()
            self.send_response(200)
            self.send_header('Content-Type', 'text/event-stream')
            self.send_header('Content-Length', str(len(body)))
            self.end_headers()
            self.wfile.write(body)

    server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    origin = f'http://127.0.0.1:{server.server_port}'
    env = dict(os.environ)
    for key in ('ANTHROPIC_API_KEY', 'WEBJIT_ENGINE', 'WEBJIT_ALLOW_URL_GUESS'):
        env.pop(key, None)
    env.update(ANTHROPIC_BASE_URL=origin, ANTHROPIC_AUTH_TOKEN='local-fixture-only',
               ANTHROPIC_MODEL='claude-sonnet-5-5', WEBJIT_PROVIDER='anthropic',
               WEBJIT_LOOP_GUARD='0' if mode == 'off' else '1', WEBJIT_CDP=cdp, WEBJIT_SESSION='cap-probe',
               WEBJIT_NO_REGISTRY='1', WEBJIT_ATLAS='0', WEBJIT_BRIEF_SDK='0', WEBJIT_WARM_FIRST='0',
               WEBJIT_VERIFY='0', WEBJIT_STEP_VERIFY='0', WEBJIT_LANG='dsl', WEBJIT_PROMPT='whole',
               WEBJIT_SCREENSHOT='0')
    try:
        process = subprocess.run([str(binary), '--json', 'run',
                                  f'Go to {origin}/ and report the heading and shipping date.', '--max-calls', str(cap)],
                                 env=env, capture_output=True, text=True, timeout=90)
        if process.returncode:
            raise AssertionError(f'CLI failed ({process.returncode}): {process.stderr}')
        row = json.loads(process.stdout)
    finally:
        subprocess.run([str(binary), 'close'], env=env, capture_output=True, timeout=30)
        server.shutdown()
        server.server_close()
        thread.join()
    if mode in ('blocked', 'redirect'):
        assert not requests, (mode, row)
        assert not row['success'] and row['answer']
        if mode == 'blocked':
            assert row['blocked']
        else:
            assert 'ERR_TOO_MANY_REDIRECTS' in row['error']
    else:
        assert len(requests) == row['model_calls'] == 4, (mode, row)
        assert row['success'] is (mode != 'off'), (mode, row)
        assert row['best_effort_returns'] == (0 if mode == 'off' else 1)
        if mode == 'off':
            assert row['loop_guard_triggers'] == 0
            assert not row['answer']
        else:
            assert row['verified'] is False and row['unproven_requirements']
            assert 'Unproven requirements:' in row['answer']
            assert 'final call' in json.dumps(requests[3]['messages'])
            assert 'Already tried' in json.dumps(requests[2]['messages'])
            if mode == 'partial':
                assert 'Observed heading 42' in row['answer']
                assert len(row['unproven_requirements']) == 1
    return {'mode': mode, 'passed': True,
            **{k: row.get(k) for k in ('model_calls', 'loop_guard_triggers', 'best_effort_returns',
                'success', 'blocked', 'error', 'trajectory_path')}}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, default=ROOT/'target/release/webjit')
    parser.add_argument('--cdp', default='http://127.0.0.1:19234')
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    results = [probe(args.binary, args.cdp, mode, 4 if mode == 'off' else 12)
               for mode in ('partial', 'fallback', 'off', 'blocked', 'redirect')]
    args.output.write_text(json.dumps(results, indent=2)+'\n')
    for result in results:
        print(json.dumps(result))


if __name__ == '__main__':
    main()
