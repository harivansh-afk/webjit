import json
from pathlib import Path
import tempfile
import unittest
from trajectories import attach_judges, sanitize, LIMIT


class TrajectoryTests(unittest.TestCase):
    def test_attach_preserves_other_runs_and_checks_identity(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for run_id in ("first", "second"):
                path = root / f"{run_id}.json"
                path.write_text(json.dumps({"run_id": run_id}))
                attach_judges({"trajectory_path": str(path), "run_id": run_id,
                    "judge_a": {"verdict": True, "reasoning": "Supported"},
                    "judge_b": {"verdict": False}, "judge_model": "judge", "judge_b_evidence_version": 1})
            labels = json.loads((root / "judge.json").read_text())
            self.assertEqual(set(labels), {"first", "second"})
            self.assertEqual(labels["first"]["evidence_version"], 1)
            self.assertEqual(labels["first"]["judge_a"]["reasoning"], "Supported")
            self.assertEqual((root / "judge.json").stat().st_mode & 0o777, 0o600)
            with self.assertRaises(ValueError):
                attach_judges({"trajectory_path": str(path), "run_id": "wrong"})

    def test_redaction_and_truncation(self):
        flags = []
        value = sanitize({"Cookie": "private", "reasoning": "Authorization: private\nSupported", "long": "界" * LIMIT}, flags)
        self.assertNotIn("private", json.dumps(value))
        self.assertTrue(value["reasoning"].endswith("Supported"))
        self.assertLessEqual(len(value["long"].encode()), LIMIT)
        self.assertEqual(flags, ["/long"])
        attach_judges({})
