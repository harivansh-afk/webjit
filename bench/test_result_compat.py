"""Historical benchmark files remain readable after the project rename."""

import json
import unittest

from result_compat import loads, normalize_result


class ResultCompatibilityTests(unittest.TestCase):
    def test_legacy_metadata_and_trace_preserve_literal_payloads(self):
        payload = {"answer": "bdu", "requests_path": "/old/bdu/run.jsonl",
                   "trace": [{"kind": "bdu_program", "program": "return bdu"}]}
        old = {"arm": "bdu-sdk", "bdu": payload, "bdu_commit": "abc",
               "bdu_wall_s": 1, "trace": payload["trace"]}
        row = loads(json.dumps(old))
        self.assertEqual(row["arm"], "webjit-sdk")
        self.assertEqual(row["webjit_commit"], "abc")
        self.assertEqual(row["webjit_wall_s"], 1)
        self.assertEqual(row["trace"][0]["kind"], "webjit_program")
        self.assertEqual(row["webjit"]["answer"], payload["answer"])
        self.assertEqual(row["webjit"]["requests_path"], payload["requests_path"])
        self.assertEqual(row["webjit"]["trace"][0]["program"], "return bdu")
        self.assertEqual(old["trace"][0]["kind"], "bdu_program")
        self.assertEqual(normalize_result(row), row)

    def test_current_values_win_and_competitors_are_unchanged(self):
        row = {"arm": "webjit", "webjit": {"answer": "new"}, "bdu": {"answer": "old"}}
        self.assertEqual(normalize_result(row)["webjit"]["answer"], "new")
        competitor = {"arm": "browser-use", "answer": {"bdu": "literal page data"}}
        self.assertEqual(normalize_result(competitor), competitor)

    def test_harness_reads_both_labels(self):
        import tempfile
        from pathlib import Path
        from harness import read_results
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "results.jsonl"
            path.write_text('\n'.join(json.dumps({"arm": arm, "task": "task", "repeat": 1})
                                      for arm in ("bdu", "webjit")) + '\n')
            self.assertEqual([row["arm"] for row in read_results(path)], ["webjit", "webjit"])
