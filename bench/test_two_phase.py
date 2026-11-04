"""Offline regression for preserving a completed harness row on cleanup failure."""
import io
import json
import os
from pathlib import Path
import tempfile
import time
import unittest
from unittest.mock import patch

# The runner sets its benchmark environment at import; isolate that in tests.
with patch.dict(os.environ):
    import two_phase


class CleanupPersistenceTests(unittest.TestCase):
    def test_cleanup_failure_persists_row_before_stopping(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for name in ('target/release/bdu', 'bench/harness.py', 'bench/judge.py', 'bench/omw-easy.json'):
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text('fixture')
            tasks = [{'id': f't{i}', 'goal': 'fixture'} for i in range(83)]
            row = {'task': 't0', 'arm': 'bdu', 'repeat': 1, 'wall_s': 1.25, 'model_calls': 1}
            responses = [
                io.BytesIO(json.dumps({'data': [{'id': 'claude-haiku-4-5-20251001'}]}).encode()),
                io.BytesIO(json.dumps([{'id': 'blank', 'type': 'page', 'url': 'about:blank'}]).encode()),
            ]
            with (
                patch.object(two_phase, 'ROOT', root),
                patch.object(two_phase, 'load_tasks', return_value=tasks),
                patch.object(two_phase, 'urlopen', side_effect=responses),
                patch.object(two_phase, 'run_one', return_value=row) as run,
                patch.object(two_phase, 'close_competitor_pages', side_effect=RuntimeError('cleanup timeout')),
                patch.object(two_phase.subprocess, 'Popen') as spawn,
                patch.dict(os.environ, {'BDU_CDP': 'http://127.0.0.1:19235', 'ANTHROPIC_BASE_URL': 'http://invalid', 'ANTHROPIC_AUTH_TOKEN': 'fixture', 'BDU_COMPLETION_MODEL': 'claude-haiku-4-5-20251001'}),
                patch('sys.argv', ['two_phase.py', '--repeat', '1', '--deadline', str(time.time() + 1000)]),
            ):
                with self.assertRaisesRegex(RuntimeError, 'Result persisted'):
                    two_phase.main()
            saved = [json.loads(line) for line in (root / 'bench/results/two-phase/off-r1.jsonl').read_text().splitlines()]
            self.assertEqual(len(saved), 1)
            self.assertEqual(saved[0]['wall_s'], 1.25)
            self.assertEqual(saved[0]['extra_cleanup_error'], 'cleanup timeout')
            self.assertIsNone(saved[0]['pages_after_extra_cleanup'])
            run.assert_called_once()
            spawn.assert_not_called()
