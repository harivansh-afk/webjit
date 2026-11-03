"""Offline contract checks for judge isolation and fail-closed responses."""

import json
import unittest
from types import SimpleNamespace
from unittest.mock import Mock

from judge import judge_row


def response(value):
    return SimpleNamespace(
        stop_reason="end_turn",
        content=[SimpleNamespace(type="text", text=json.dumps(value))],
        usage=SimpleNamespace(input_tokens=10, output_tokens=2),
    )


def verdict(value=True):
    return {
        "reasoning": "Supported",
        "verdict": value,
        "failure_reason": "",
        "impossible_task": False,
        "reached_captcha": False,
    }


class JudgeTests(unittest.TestCase):
    def row(self):
        return {
            "task_definition": {"goal": "Read a title"},
            "completed": True,
            "action_history": ["get text h1"],
            "agent_final_answer": "Title",
            "trace": [{"response": "PRIVATE EXECUTOR REASONING"}],
            "bdu": {"diagnostic": "PRIVATE"},
        }

    def test_stages_whitelist_and_usage(self):
        create = Mock(
            side_effect=[
                response(verdict()),
                response({"key_points": ["Read title"]}),
                response(
                    {
                        "steps": [{"step": 1, "evidence": "Read attempted"}],
                        "limitations": "No images",
                    }
                ),
                response(verdict(False)),
            ]
        )
        result = judge_row(
            self.row(), SimpleNamespace(messages=SimpleNamespace(create=create))
        )
        self.assertTrue(result["judge_a"]["verdict"])
        self.assertFalse(result["judge_b"]["verdict"])
        self.assertEqual(
            result["judge_usage"],
            {"input_tokens": 40, "output_tokens": 8, "model_calls": 4},
        )
        for call in create.call_args_list:
            self.assertNotIn("PRIVATE", json.dumps(call.kwargs))

    def test_malformed_boolean_fails_closed(self):
        create = Mock(
            side_effect=[response(verdict("true")), response({"key_points": []})]
        )
        result = judge_row(
            self.row(), SimpleNamespace(messages=SimpleNamespace(create=create))
        )
        for key in ("judge_a", "judge_b"):
            self.assertFalse(result[key]["verdict"])
            self.assertEqual(result[key]["status"], "ungraded")

    def test_empty_answer_no_actions_and_skips_never_pass(self):
        client = SimpleNamespace(messages=SimpleNamespace(create=Mock()))
        for changes in (
            {"agent_final_answer": ""},
            {"action_history": []},
            {"error": "timeout"},
            {"skipped": True},
        ):
            result = judge_row({**self.row(), **changes}, client)
            self.assertFalse(result["judge_a"]["verdict"])
            self.assertFalse(result["judge_b"]["verdict"])
        client.messages.create.assert_not_called()


if __name__ == "__main__":
    unittest.main()
