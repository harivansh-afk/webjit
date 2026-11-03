import json
import unittest
from pathlib import Path
from jit.generate import generate


class MontyTarget(unittest.TestCase):
    def test_plain_namespace_and_schema_deopt_preserve_cpython(self):
        root = Path(__file__).resolve().parents[2]
        endpoints = json.loads((root/'crates/program/tests/fixtures/endpoints.json').read_text())
        cpython = generate(endpoints)
        source = generate(endpoints, target='monty')
        self.assertIn('@dataclass', cpython)
        self.assertNotIn('json.loads', cpython)
        self.assertNotIn('class Deopt(', source)
        self.assertIn('json.loads', source)
        data = {'items': [{'name': 'Observed', 'url': 'https://example.com/detail'}]}
        ns = {'_sdk_fetch': lambda *args: data, '_sdk_result': lambda eid, rows: rows}
        exec(source, ns)
        self.assertEqual(getattr(ns['site'], endpoints[0]['function'])(), data['items'])
        from jit.fake_runtime import FakeRuntime, request_key
        replay = FakeRuntime([])
        e = endpoints[0]
        replay.responses[request_key(e['origin']+e['template'], e['method'], e['body'])] = data
        replay_ns = replay.load(source)
        self.assertEqual(getattr(replay_ns['site'], e['function'])(), data['items'])
        data['items'][0]['name'] = 42
        with self.assertRaisesRegex(ValueError, 'SDK schema mismatch'):
            getattr(ns['site'], endpoints[0]['function'])()
