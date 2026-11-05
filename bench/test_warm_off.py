"""Token-free main/branch regression fixture; requires explicit baseline and candidate binaries."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import threading
import time
import unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


@unittest.skipUnless(os.environ.get('WEBJIT_BASELINE_BIN') and os.environ.get('WEBJIT_CANDIDATE_BIN'), 'set both binaries for the isolated regression fixture')
class WarmOffRegression(unittest.TestCase):
    def test_same_planner_request_and_result_with_flag_unset_and_zero(self):
        requests=[]
        class Handler(BaseHTTPRequestHandler):
            def log_message(self,*args):pass
            def do_GET(self):
                body=b'<title>Warm-off fixture</title><main><h1>Verified local fact</h1></main>'
                self.send_response(200);self.send_header('Content-Length',str(len(body)));self.send_header('Content-Type','text/html');self.end_headers();self.wfile.write(body)
            def do_POST(self):
                requests.append(json.loads(self.rfile.read(int(self.headers['Content-Length']))))
                args=json.dumps({'language':'dsl','program':'require heading text\nread fact = heading "Verified local fact"\nreturn {fact} proved r1=fact'})
                events=[{'type':'message_start','message':{'usage':{'input_tokens':0}}},
                        {'type':'content_block_start','index':0,'content_block':{'type':'tool_use','id':'call_1','name':'run_program','input':{}}},
                        {'type':'content_block_delta','index':0,'delta':{'type':'input_json_delta','partial_json':args}},
                        {'type':'content_block_stop','index':0},{'type':'message_stop'}]
                body=''.join('data: '+json.dumps(e)+'\n\n' for e in events).encode()
                self.send_response(200);self.send_header('Content-Type','text/event-stream');self.send_header('Content-Length',str(len(body)));self.end_headers();self.wfile.write(body)
        server=ThreadingHTTPServer(('127.0.0.1',0),Handler)
        threading.Thread(target=server.serve_forever,daemon=True).start()
        base=f'http://127.0.0.1:{server.server_port}'
        results=[]
        chrome_path='/nix/store/xbxz077kh6zk5hkxi0qalnba3b2bv8zv-chromium-149.0.7827.114/bin/chromium'
        try:
            with tempfile.TemporaryDirectory(prefix='webjit-warm-off-unit-') as tmp:
                chrome=subprocess.Popen([chrome_path,'--headless=new','--ozone-platform=headless','--no-sandbox','--disable-gpu','--no-first-run','--no-proxy-server','--enable-agent-protocol','--remote-debugging-port=0','--user-data-dir='+tmp,'about:blank'],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
                try:
                    port=Path(tmp)/'DevToolsActivePort'
                    for _ in range(200):
                        if port.exists():break
                        if chrome.poll() is not None:self.fail('test Chrome exited')
                        time.sleep(.05)
                    cdp='http://127.0.0.1:'+port.read_text().splitlines()[0]
                    for i,(binary,flag) in enumerate([(os.environ['WEBJIT_BASELINE_BIN'],None),(os.environ['WEBJIT_CANDIDATE_BIN'],None),(os.environ['WEBJIT_CANDIDATE_BIN'],'0')]):
                        env={k:v for k,v in os.environ.items() if not k.startswith(('WEBJIT_','ANTHROPIC_','OPENAI_'))}
                        env.update(WEBJIT_CDP=cdp,WEBJIT_SESSION=f'warm-off-unit-{os.getpid()}-{i}',WEBJIT_PROVIDER='anthropic',WEBJIT_ENGINE='agent',WEBJIT_NO_REGISTRY='1',WEBJIT_VERIFY='0',WEBJIT_LANG='dsl',WEBJIT_PROMPT='whole',ANTHROPIC_MODEL='claude-sonnet-5-5',ANTHROPIC_API_KEY='mock',ANTHROPIC_BASE_URL=base)
                        if flag is not None:env['WEBJIT_WARM_FIRST']=flag
                        try:
                            proc=subprocess.run([binary,'--json','run',f'Go to {base}/ and report the heading.','--max-calls','1'],env=env,capture_output=True,text=True,timeout=30,check=True)
                            result=json.loads(proc.stdout)
                        finally:subprocess.run([binary,'close'],env=env,capture_output=True,timeout=5)
                        self.assertTrue(result['success'],result)
                        self.assertEqual(result['answer'],'Verified local fact')
                        self.assertEqual(result['model_calls'],1)
                        self.assertFalse(result.get('warm_attempted',False))
                        self.assertFalse(result.get('warm_accepted',False))
                        self.assertEqual(result.get('warm_ms',0),0)
                        results.append({'sha256':hashlib.sha256(Path(binary).read_bytes()).hexdigest(),'flag':flag,'answer':result['answer'],'model_calls':result['model_calls']})
                    self.assertEqual(len(requests),3)
                    canonical=lambda v:re.sub(r'\be\d+\b','eN',json.dumps(v,sort_keys=True))
                    self.assertEqual(canonical(requests[0]),canonical(requests[1]))
                    self.assertEqual(canonical(requests[0]),canonical(requests[2]))
                    if os.environ.get('WEBJIT_REGRESSION_REPORT'):
                        Path(os.environ['WEBJIT_REGRESSION_REPORT']).write_text(json.dumps({'identical_planner_requests':True,'reference_normalization':'DOM reference IDs only','runs':results},indent=2)+'\n')
                finally:
                    chrome.terminate()
                    try:chrome.wait(timeout=10)
                    except subprocess.TimeoutExpired:chrome.kill();chrome.wait()
        finally:server.shutdown();server.server_close()


if __name__=='__main__':unittest.main()
