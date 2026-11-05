#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Model-free end-to-end JSON correction probe. Run only on an idle scratch browser."""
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
            body = b'<html><head><title>Retry fixture</title></head><body><h1>Retry check 42</h1></body></html>'
            self.send_response(200)
            self.send_header('Content-Type', 'text/html')
            self.send_header('Content-Length', str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def do_POST(self):
            request = json.loads(self.rfile.read(int(self.headers['Content-Length'])))
            requests.append(request)
            call = len(requests)
            if call <= 2:
                name = 'run_program'
                value = {'language': 'dsl', 'program': 'require read the heading\nread old = heading' if call == 1 else 'read older = heading'}
            else:
                name = 'browser_action'
                if call == 3 or (mode == 'twice_invalid' and call == 4):
                    value = {'action': {'type': 'click', 'ref': 'not-an-integer'}}
                elif call == 4:
                    value = {'action': {'type': 'read', 'name': 'answer', 'selector': 'heading', 'all': False}}
                else:
                    value = {'action': {'type': 'done', 'answer': '{answer}', 'proofs': [{'requirement': 'r1', 'value': 'answer'}]}}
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
    for key in ('ANTHROPIC_API_KEY', 'BDU_ENGINE', 'BDU_ALLOW_URL_GUESS'):
        env.pop(key, None)
    env.update(ANTHROPIC_BASE_URL=origin, ANTHROPIC_AUTH_TOKEN='local-fixture-only',
               ANTHROPIC_MODEL='claude-sonnet-5-5', BDU_PROVIDER='anthropic',
               BDU_VISION_FALLBACK='1', BDU_CDP=cdp, BDU_SESSION='vision-retry-probe',
               BDU_NO_REGISTRY='1', BDU_ATLAS='0', BDU_BRIEF_SDK='0', BDU_WARM_FIRST='0',
               BDU_VERIFY='0', BDU_STEP_VERIFY='0', BDU_LANG='dsl', BDU_PROMPT='whole',
               BDU_TRAJECTORIES='0')
    try:
        process = subprocess.run([str(binary), '--json', 'run',
                                  f'Go to {origin}/ and report the heading.', '--max-calls', str(cap)],
                                 env=env, capture_output=True, text=True, timeout=90)
        if process.returncode:
            raise AssertionError(f'CLI failed ({process.returncode}): {process.stderr}')
        row = json.loads(process.stdout)
    finally:
        server.shutdown()
        server.server_close()
        thread.join()
    expected_calls = 3 if cap == 3 else 4 if mode == 'twice_invalid' else 5
    assert len(requests) == row['model_calls'] == expected_calls, (mode, row)
    assert row['vision_triggered'] and row['vision_steps'] == expected_calls-2
    assert row['vision_format_responses'] == expected_calls-2
    assert row['vision_format_rejections'] == (2 if mode == 'twice_invalid' else 1)
    assert row['vision_format_retries'] == (0 if cap == 3 else 1)
    assert row['planner_tokens'] == 30 and row['vision_tokens'] == 15*(expected_calls-2)
    assert row['input_tokens'] + row['output_tokens'] == 15*expected_calls
    assert row['vision_image_bytes'] > 0
    assert row['success'] is (expected_calls == 5)
    if row['success']:
        assert row['answer'] == 'Retry check 42'
    if expected_calls >= 4:
        correction = json.dumps(requests[3]['messages'])
        assert 'Validation error:' in correction and 'not-an-integer' in correction
    for req in requests[2:]:
        assert any(b.get('type') == 'image' for b in req['messages'][0]['content'])
        assert req['tools'][0]['name'] == 'browser_action'
    assert all(req['tools'][0]['name'] == 'run_program' for req in requests[:2])
    return {'mode': mode, 'cap': cap, 'passed': True,
            **{k: row[k] for k in ('model_calls', 'vision_steps', 'vision_format_retries',
                                   'vision_format_rejections', 'vision_format_responses',
                                   'planner_tokens', 'vision_tokens', 'vision_image_bytes', 'success')}}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, default=ROOT/'target/release/bdu')
    parser.add_argument('--cdp', default='http://127.0.0.1:19234')
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    results = [probe(args.binary, args.cdp, 'corrected', 12),
               probe(args.binary, args.cdp, 'twice_invalid', 12),
               probe(args.binary, args.cdp, 'cap_exhausted', 3)]
    args.output.write_text(json.dumps(results, indent=2)+'\n')
    for result in results:
        print(json.dumps(result))


if __name__ == '__main__':
    main()
