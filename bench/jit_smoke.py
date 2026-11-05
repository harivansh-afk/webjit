#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright>=1.50,<2"]
# ///
"""Model-free live host integration test on the experiment browser only."""
import dataclasses
import os
import subprocess
from pathlib import Path
from playwright.sync_api import sync_playwright
from arms.jit_arm import CDP, Runtime, Finished

binary = Path(os.environ['JIT_WEBJIT'])
env = dict(os.environ, WEBJIT_CDP=CDP, WEBJIT_SESSION='jit-experiment')
subprocess.run([str(binary), 'open', 'about:blank'], env=env, check=True, capture_output=True)
try:
    with sync_playwright() as pw:
        browser = pw.chromium.connect_over_cdp(CDP)
        page = next(p for c in browser.contexts for p in c.pages if p.url == 'about:blank')
        metrics = {'env_ms': 0, 'commands': 0, 'navigations_after_first': 0}
        runtime = Runtime(binary, metrics, page, page.context.new_cdp_session(page), 'https://jit-fixture.test/')
        def route(req):
            if req.request.url.endswith('/api'):
                req.fulfill(content_type='application/json', body='{"rows":[{"name":"fixture"}]}')
            else:
                req.fulfill(content_type='text/html', body='''<main><h1>Fixture</h1>
                    <label>Name<input aria-label="Name"></label><button onclick="document.querySelector('h1').innerText='Clicked'">Go</button>
                    <select aria-label="Choice"><option value="a">A</option><option value="b">B</option></select>
                    <p>Evidence</p><h2>Second</h2></main>''')
        page.route('https://jit-fixture.test/**', route)
        page.goto('https://jit-fixture.test/')
        runtime.initial = False
        h = runtime.hosts()
        h['require']('The heading is Clicked')
        h['require']('The API returns fixture')
        h['fill']('textbox "Name"', 'Ada')
        assert h['js']('document.querySelector("input").value') == 'Ada'
        h['select']('combobox "Choice"', 'b')
        h['key']('Tab')
        h['scroll'](100)
        h['click']('button "Go"')
        h['expect_text']('Clicked')
        h['expect_url']('*jit-fixture.test/*')
        assert h['exists']('heading "Clicked"')
        assert not h['exists']('heading "Missing"')
        assert 'Evidence' in h['read']('main')
        assert 'Clicked' in str(h['read_all']('heading'))
        assert h['fetch']('/api') == {'rows': [{'name': 'fixture'}]}
        assert any(r['request']['url'].endswith('/api') for r in h['requests']())
        # A compiler-shaped typed SDK can call the exact same fetch host.
        namespace = dict(h, dataclass=dataclasses.dataclass)
        exec('@dataclass\nclass Row:\n name: str\ndef list_rows() -> list[Row]:\n return [Row(**r) for r in fetch("/api")["rows"]]', namespace)
        assert namespace['list_rows']()[0].name == 'fixture'
        try:
            h['done']('Clicked; fixture', proved={'r1': 'Clicked', 'r2': 'fixture'})
        except Finished:
            pass
        assert runtime.candidate['answer'] == 'Clicked; fixture'
        assert not metrics.get('completed')  # no acceptance until independent verification
        print('Live CDP host smoke passed')
finally:
    subprocess.run([str(binary), 'close'], env=env, check=True, capture_output=True)
