"""A cleanup interruption must never discard a completed measurement."""
import io
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import grounding_compare


class GroundingPersistenceTest(unittest.TestCase):
    def test_cleanup_failure_persists_result_before_stopping(self):
        with tempfile.TemporaryDirectory() as directory:
            folder = Path(directory)
            row = {"task": "example", "repeat": 1, "success": True, "wall_s": 1.25}
            argv = ["grounding_compare", "grounding", "--results-dir", directory]
            targets = io.BytesIO(b'[{"id":"blank","type":"page","url":"about:blank"}]')
            with (
                patch.dict(os.environ, {"WEBJIT_CDP": "http://127.0.0.1:19235"}),
                patch("sys.argv", argv),
                patch.object(grounding_compare, "urlopen", return_value=targets),
                patch.object(grounding_compare, "close_competitor_pages", side_effect=[None, RuntimeError("timeout")]),
                patch.object(grounding_compare, "page_count", return_value=1),
                patch.object(grounding_compare, "load_tasks", return_value=[{"id": "example"}]),
                patch.object(grounding_compare, "run_one", return_value=row) as run,
            ):
                with self.assertRaisesRegex(RuntimeError, "Result persisted"):
                    grounding_compare.main()
            saved = json.loads((folder / "smoke-before.jsonl").read_text())
            self.assertTrue(saved["success"])
            self.assertEqual(saved["wall_s"], 1.25)
            self.assertEqual(saved["extra_cleanup_error"], "timeout")
            self.assertEqual(run.call_count, 1)
