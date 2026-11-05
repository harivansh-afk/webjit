import signal
import dataclasses
import sys
import unittest
from pathlib import Path
from unittest.mock import Mock, patch
sys.path.insert(0, str(Path(__file__).parent))
from arms.jit_arm import Runtime, Finished, allow_fetch, compile_program, sdk_signatures, execute_program, ProgramTimeout, load_sdk, program_builtins
from arms.jit_evidence import Evidence
from judge import read_evidence
from harness import _run_one


class HostTests(unittest.TestCase):
    def test_wrong_endpoint_is_rejected_before_any_browser_contact(self):
        with patch.dict('os.environ', {'WEBJIT_CDP': 'http://127.0.0.1:19222'}), patch('harness.page_count') as count:
            with self.assertRaises(ValueError):
                _run_one({}, 'jit-cold', 1, 'model', Path('/unused'))
            count.assert_not_called()

    def test_replay_origin_and_method(self):
        self.assertEqual(allow_fetch('/api', 'GET', None, 'https://example.org/a', []), 'https://example.org/api')
        for url, method in [('https://evil.org/api', 'GET'), ('//evil.org', 'GET'), ('/api', 'POST'), ('/api', 'DELETE')]:
            with self.assertRaises(ValueError):
                allow_fetch(url, method, None, 'https://example.org', [])

    def test_graphql_queries_only(self):
        origin = 'https://example.org'
        self.assertEqual(allow_fetch('/graphql', 'POST', {'query': 'query { rows { id } }'}, origin, []), origin + '/graphql')
        for endpoints in ([], [{'template': '/graphql', 'method': 'POST', 'safe': True, 'safe_probability': 1.0, 'semantics': 'search'}]):
            with self.assertRaises(ValueError):
                allow_fetch('/graphql', 'POST', {'query': 'mutation { delete(id: 1) }'}, origin, endpoints)

    def test_safe_iteration_builtins_are_available(self):
        ns = {'__builtins__': program_builtins()}
        execute_program('answer = next(iter([42]))', ns)
        self.assertEqual(ns['answer'], 42)

    def test_wall_cap_cannot_be_swallowed_by_exception(self):
        with self.assertRaises(ProgramTimeout):
            execute_program('try:\n while True: pass\nexcept Exception:\n while True: pass', {}, seconds=.02)
        self.assertEqual(signal.getitimer(signal.ITIMER_REAL)[0], 0)

    def test_source_guard(self):
        for source in ['import os', 'x.__class__', '__import__("os")']:
            with self.assertRaises(ValueError):
                compile_program(source)
        compile_program('import json\ndone(json.dumps([1, 2]))')

    def runtime(self):
        r = Runtime.__new__(Runtime)
        r.metrics = {'env_ms': 0, 'commands': 0, 'navigations_after_first': 0}
        r.observations = []
        r.page = Mock(url='https://example.org/')
        r.evidence = Evidence(r.page.url)
        r.evidence.require('observed evidence')
        r.command = Mock(return_value='text')
        r.frame_id = 'top'
        r.initial = True
        return r

    def test_ui_dispatch(self):
        r = self.runtime()
        hosts = r.hosts()
        hosts['fill']('textbox "Search"', 'abc', submit=True)
        r.command.assert_called_with('fill', '--submit', 'textbox "Search"', 'abc')
        hosts['click']('e12')
        r.command.assert_called_with('click', 'e12')
        self.assertEqual(hosts['read'](), 'text')
        self.assertEqual(len(r.observations), 3)

    def test_done_and_navigation(self):
        r = self.runtime()
        with self.assertRaises(Finished):
            r.evidence.read('read', 'answer', r.page.url)
            r.done('answer', proved={'r1': 'answer'})
        self.assertEqual(r.candidate['answer'], 'answer')
        r.frame_navigated({'frame': {'id': 'top'}})
        r.initial = False
        r.frame_navigated({'frame': {'id': 'child'}})
        r.frame_navigated({'frame': {'id': 'top'}})
        r.frame_navigated({'frameId': 'top'})
        self.assertEqual(r.metrics['navigations_after_first'], 2)

    def test_fetch_decodes_in_browser_and_forbids_redirect(self):
        r = self.runtime()
        r.page = Mock(url='https://example.org/')
        r.endpoints = []
        r.js = Mock(return_value={'rows': [1]})
        self.assertEqual(r.fetch('/api'), {'rows': [1]})
        self.assertIn('"redirect": "error"', r.js.call_args.args[0])
        self.assertIn('"credentials": "include"', r.js.call_args.args[0])

    def test_html_lift_compiler_contract(self):
        from arms.jit_html import lift_html
        page = lift_html('<title>Fixture</title><main><h1>Data</h1><p>Observed</p><a href="/next">Next</a><table><tr><td colspan="2">23kg</td></tr></table></main>', 'https://example.org/')
        self.assertEqual(page['title'], 'Fixture')
        self.assertEqual(page['headings'], ['Data'])
        self.assertEqual(page['links'], [{'text': 'Next', 'href': 'https://example.org/next'}])
        self.assertEqual(page['tables'], [[['23kg', '23kg']]])
        self.assertIn('Observed', page['text_blocks'])

    def test_sdk_quoted_dataclass_fields(self):
        ns = load_sdk("@dataclass\nclass Row:\n value: 'str' = None\ndef rows():\n return [Row(fetch('/api'))]", {'dataclass': dataclasses.dataclass, 'fetch': lambda _: 'observed'})
        try:
            self.assertEqual(ns['rows']()[0].value, 'observed')
        finally:
            sys.modules.pop('__jit_sdk__', None)

    def test_sdk_signatures_hide_implementation(self):
        signature = sdk_signatures('def search(q: str):\n "Search rows"\n return fetch("/api?q=" + q)')
        self.assertIn('search(q: str)', signature)
        self.assertNotIn('fetch(', signature)

    def test_judge_accepts_jit_host_observations(self):
        entry = {'kind': 'webjit_program', 'program_index': 1, 'program': 'done("x")', 'tool_result': 'Values read\nx'}
        self.assertEqual(len(read_evidence({'arm': 'jit-cold', 'trace': [entry]})), 1)
        self.assertEqual(read_evidence({'arm': 'unknown', 'trace': [entry]}), [])

if __name__ == '__main__':
    unittest.main()
