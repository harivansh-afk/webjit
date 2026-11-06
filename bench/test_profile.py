#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Hermetic timing accounting checks; no browser or model calls."""
import contextlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import profile
from profile import call_spans, span_summary, timeline


def rec(name, start, duration, depth, pid=1):
    return dict(name=name, start_ms=start, duration_ms=duration, depth=depth, pid=pid)


class Accounting(unittest.TestCase):
    def test_exclusive_spans_exclude_server_lifetime_and_helpers(self):
        records = [rec('total', 0, 10000, 0), rec('tool.do', 100, 1000, 1),
                   rec('program', 110, 900, 2), rec('settle', 120, 500, 3),
                   rec('readiness', 120, 499, 4), rec('lift', 630, 100, 3),
                   rec('grounding', 800, 10, 3), rec('trailer', 1020, 5, 2),
                   rec('total', 0, 99999, 0, pid=2)]
        spans = span_summary(records)
        self.assertAlmostEqual(sum(spans.values()), 1)
        self.assertAlmostEqual(spans['settle+readiness'], .5)
        self.assertAlmostEqual(spans['lift'], .1)
        self.assertAlmostEqual(spans['program execution'], .29)
        self.assertAlmostEqual(spans['evidence+grounding'], .01)
        self.assertEqual(call_spans(records)[0]['spans'], spans)
        self.assertEqual(span_summary([rec('tool.screenshot', 100, 250, 1)]), {'screenshot': .25})

    def test_real_arm_uses_real_tasks_headed_setup_and_report_manifest(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            (root / 'bench').mkdir()
            (root / 'bench/omw-easy.json').write_text(json.dumps([dict(id='hard', goal='Read page')]))
            binary = root / 'webjit'
            binary.write_bytes(b'fixture')
            calls = []
            def run_one(task, repeat, arm, phase, state, artifacts, manifest):
                calls.append((task, arm, manifest))
                self.assertIn('headed stock Chrome', (artifacts / 'webjit-real-guidance.md').read_text())
                return dict(task=task['id'], repeat=repeat, arm=arm, phase=phase,
                            wall_seconds=1, invocation=[], num_turns=1)
            with patch.object(profile.measure, 'ROOT', root), patch.object(profile.measure, 'WEBJIT', binary), \
                 patch.object(profile.measure.shutil, 'which', side_effect=lambda name: '/bin/' + name), \
                 patch.object(profile.measure, 'command', return_value='guidance'), \
                 patch.object(profile.measure, 'run_one', side_effect=run_one), \
                 patch.object(profile.measure.subprocess, 'Popen'), \
                 patch.dict(profile.os.environ, {}, clear=True), \
                 patch('sys.argv', ['profile.py', 'hard', '--suite', 'omw-easy', '--arm', 'webjit-real', '--label', 'real']), \
                 contextlib.redirect_stdout(io.StringIO()):
                profile.main()
            manifest = calls[0][2]
            self.assertEqual(calls[0][0]['id'], 'hard')
            self.assertEqual(calls[0][1], 'webjit-real')
            self.assertEqual(manifest['suite'], 'omw-easy')
            self.assertEqual(manifest['repeats'], 1)
            self.assertEqual(manifest['display_method'], 'xvfb')
            self.assertEqual(manifest['xvfb'], '/bin/Xvfb')
            self.assertEqual(manifest['arms'], ['webjit-real'])

    def test_tools_and_model_intervals(self):
        events = [(2, dict(type='assistant', message=dict(content=[
            dict(type='tool_use', id='a', name='mcp__webjit__look', input={})]))),
                  (5, dict(type='user', message=dict(content=[
            dict(type='tool_result', tool_use_id='a', content=[dict(type='text', text='brief')])]))),
                  (7, dict(type='assistant', message=dict(content=[dict(type='text', text='answer')])))]
        rows = timeline(events)
        self.assertEqual([(a,b,k) for a,b,k,_ in rows], [(0,2,'model'),(2,5,'tool'),(5,7,'model')])
        self.assertIn('5 chars', rows[1][3])


if __name__ == '__main__':
    unittest.main()
