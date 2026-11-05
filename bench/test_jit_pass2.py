import io
import json
import os
import subprocess
import sys
import unittest
from pathlib import Path
from unittest.mock import Mock, patch
sys.path.insert(0, str(Path(__file__).parent))
from arms.jit_arm import Runtime, Finished
from arms.jit_decisions import route_request, verifier_request, parse_answers, rejection, Decisions
from arms.jit_evidence import Evidence


class EvidenceTests(unittest.TestCase):
    def test_empty_and_fabricated_values_fail_but_zero_is_observed(self):
        ev = Evidence('https://example.org/task')
        ev.require('price is zero')
        ev.read('api', {'price': 0, 'name': 'Observed item'}, ev.root)
        for value in ('', [], {}, None, 'invented'):
            with self.assertRaisesRegex(ValueError, 'Unproven'):
                ev.check({'r1': value})
        self.assertEqual(ev.check({'r1': 0}), {'r1': 0})
        self.assertEqual(ev.check({'r1': {'price': 0}}), {'r1': {'price': 0}})

    def test_guards_and_requirements_cannot_be_weakened_on_repair(self):
        ev = Evidence('https://example.org/')
        ev.require('sort descending')
        ev.before_call()
        with self.assertRaises(ValueError):
            ev.require('late requirement')
        guard = ev.guard('observed descending selected')
        ev.check({'r1': guard})
        ev.begin()
        with self.assertRaises(ValueError):
            ev.require('weaker goal')
        ev.require('sort descending')
        with self.assertRaises(ValueError):
            ev.check({'r1': guard})  # stale guard from previous program

    def test_navigation_requires_observation_and_precedes_execution(self):
        ev = Evidence('https://example.org/task')
        self.assertEqual(ev.navigate('https://example.org', ev.root), ev.root)
        with self.assertRaises(ValueError):
            ev.navigate('/guessed?q=x', ev.root)
        ev.observe_urls('<a href="/found?q=a&amp;b=2">Next</a>', ev.root)
        self.assertEqual(ev.navigate('/found?q=a&b=2', ev.root), 'https://example.org/found?q=a&b=2')
        runtime = Runtime.__new__(Runtime)
        runtime.evidence, runtime.page, runtime.command = ev, Mock(url=ev.root), Mock()
        with self.assertRaises(ValueError):
            runtime.navigate('/not-read')
        runtime.command.assert_not_called()

    def test_text_timeout_falls_back_to_brief_with_ten_second_caps(self):
        runtime = Runtime.__new__(Runtime)
        runtime.binary, runtime.env, runtime.metrics, runtime.page = Path('/webjit'), {}, {}, Mock()
        ok = Mock(returncode=0, stdout='actual page brief', stderr='')
        with patch('arms.jit_arm.subprocess.run', side_effect=[subprocess.TimeoutExpired('read', 10), ok]) as run:
            value = runtime.command('get', 'text', 'document')
        self.assertIn('actual page brief', value)
        self.assertEqual([c.kwargs['timeout'] for c in run.call_args_list], [10, 10])
        self.assertEqual(runtime.metrics['read_fallbacks'], 1)

    def test_done_is_candidate_not_success(self):
        runtime = Runtime.__new__(Runtime)
        runtime.metrics = {'completed': False}
        runtime.evidence = Evidence('https://example.org/')
        runtime.evidence.require('a title')
        runtime.evidence.read('title', 'Actual title', runtime.evidence.root)
        with self.assertRaises(Finished):
            runtime.done('Actual title', proved={'r1': 'Actual title'})
        self.assertFalse(runtime.metrics['completed'])


class DecisionsTests(unittest.TestCase):
    def request(self):
        return verifier_request('price', ['price is observed'], [('price', '10')], [], 'Ready', '10')

    def test_verifier_shape_named_answers_and_inverted_loading(self):
        req = self.request()
        self.assertEqual(req['model'], 'gpt-6-luna')
        self.assertEqual(json.loads(req['input'])['final_answer'], '10')
        payload = {'answers': [{'name': 'loading', 'probability': .1}, {'name': 'r1', 'probability': .9}, {'name': 'answer_support', 'probability': .8}]}
        parsed = parse_answers(payload, req)
        self.assertEqual(rejection(parsed, ['price is observed']), [])
        parsed['loading']['probability'] = .9
        self.assertIn('loading', rejection(parsed, ['price is observed'])[0])
        parsed['loading']['probability'] = .1
        parsed['answer_support']['probability'] = .49
        self.assertIn('answer_support', rejection(parsed, ['price is observed'])[0])
        for answers in ([], payload['answers'][:-1], [payload['answers'][0]]*3):
            with self.assertRaises(ValueError):
                parse_answers({'answers': answers}, req)

    def test_route_choices_and_selected_probability(self):
        req = route_request('price', 'example.org', {'price': {'docstring': 'observed price'}})
        self.assertEqual(req['questions'][0]['choices'], [{'value': 'price'}, {'value': 'none'}])
        parsed = parse_answers({'answers': [{'name': 'sdk_route', 'choice': 'price', 'probabilities': [{'value': 'price', 'probability': .8}, {'value': 'none', 'probability': .2}]}]}, req)
        self.assertEqual(parsed['sdk_route']['probability'], .8)

    def test_empty_sdk_catalog_routes_to_none_without_a_model_call(self):
        metrics = dict(model_calls=0, model_ms=0, input_tokens=0, output_tokens=0)
        client = Decisions(metrics)
        with patch.object(client, 'ask') as ask:
            answer = client.route('Read the news', 'example.org', {})
        ask.assert_not_called()
        self.assertEqual(answer['choice'], 'none')
        self.assertTrue(answer['deterministic'])
        self.assertEqual(metrics['model_calls'], 0)

    def test_transport_retries_and_counts_all_model_usage(self):
        metrics = dict(model_calls=0, model_ms=0, input_tokens=0, output_tokens=0)
        req = self.request()
        payload = {'answers': [{'name': q['name'], 'probability': .9} for q in req['questions']], 'usage': {'input_tokens': 100, 'output_tokens': 0}}
        response = io.BytesIO(json.dumps(payload).encode())
        with patch.dict(os.environ, {'OPENAI_API_KEY': 'unit-test'}), patch('urllib.request.urlopen', side_effect=[TimeoutError(), response]):
            Decisions(metrics).ask(req, 'verification')
        self.assertEqual(metrics['model_calls'], 2)
        self.assertEqual(metrics['input_tokens'], 100)
        self.assertNotIn('unit-test', json.dumps(metrics))

if __name__ == '__main__':
    unittest.main()
