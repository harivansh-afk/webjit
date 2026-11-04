import copy
import unittest
from retry_step_judges import recover


class RecoveryTests(unittest.TestCase):
    def test_valid_failure_is_never_replaced_by_a_retry_pass(self):
        original = {"judge_a": {"status": "graded", "verdict": False},
                    "judge_b": {"status": "ungraded", "verdict": False},
                    "judge_stages": {}}
        before = copy.deepcopy(original)
        retry = {"judge_a": {"status": "graded", "verdict": True},
                 "judge_b": {"status": "graded", "verdict": False},
                 "judge_stages": {"key_points": ["result"]}}
        recovered = recover(original, retry)
        self.assertEqual(recovered["judge_a"], original["judge_a"])
        self.assertEqual(recovered["judge_b"]["status"], "graded")
        self.assertEqual(recovered["judge_retry_count"], 1)
        self.assertEqual(original, before)

    def test_failed_retry_keeps_ungraded_cell(self):
        row = {"judge_a": {"status": "graded", "verdict": True},
               "judge_b": {"status": "ungraded", "verdict": False},
               "judge_stages": {}}
        recovered = recover(row, copy.deepcopy(row))
        self.assertEqual(recovered["judge_b"]["status"], "ungraded")
        self.assertEqual(recovered["judge_retry_count"], 1)
