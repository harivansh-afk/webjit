"""Offline invariants: no browsers, model requests, or third-party test dependencies."""

import json
import sys
import tempfile
import unittest
from contextlib import nullcontext
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import Mock, patch

from harness import (
    AgentBrowser,
    command_args,
    load_tasks,
    read_results,
    run_ab,
    run_bdu,
    run_one,
    skip_reason,
)
from report import stats


class Block:
    type = "tool_use"
    id = "tool-1"

    def __init__(self, name, payload):
        self.name, self.input = name, payload

    def model_dump(self, **kwargs):
        return {
            "type": self.type,
            "id": self.id,
            "name": self.name,
            "input": self.input,
        }


def reply(name, payload):
    return SimpleNamespace(
        content=[Block(name, payload)],
        usage=SimpleNamespace(
            input_tokens=10,
            output_tokens=2,
            cache_read_input_tokens=3,
            cache_creation_input_tokens=4,
        ),
    )


class HarnessTests(unittest.TestCase):
    def test_bdu_block_fields_reach_results(self):
        raw = dict(success=True, answer="The site blocked access.", blocked=True,
                   blocked_text="access denied", model_calls=1, input_tokens=3,
                   output_tokens=4, env_ms=1, model_ms=2, wall_s=0.1,
                   programs=['return The site blocked access.'])
        proc = SimpleNamespace(stdout=json.dumps(raw), returncode=0)
        metrics = {}
        with patch("harness.subprocess.run", return_value=proc) as run:
            run_bdu({"goal": "Read"}, "model", metrics, Path("bdu"))
        self.assertTrue(metrics["blocked"])
        self.assertEqual(metrics["blocked_text"], "access denied")
        self.assertEqual(run.call_args.kwargs["env"]["BDU_SESSION"], "hard-tasks")

    def test_task_suite_and_commands(self):
        self.assertEqual(len(load_tasks()), 30)
        self.assertEqual(
            command_args('agent-browser fill "input[name=q]" "hello world"'),
            ["fill", "input[name=q]", "hello world"],
        )
        for command in [
            "connect 19222",
            "eval '1+1'",
            "open file:///etc/passwd",
            "open https://localhost/",
            "open https://github.com:19222/",
            "agent-browser --cdp 19222 snapshot -i",
            "get text --cdp",
            "snapshot -i && agent-browser close",
        ]:
            with self.subTest(command=command), self.assertRaises(ValueError):
                command_args(command)

    def test_external_task_file(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "tasks.json"
            task = {"id": "abc_051526", "goal": "Read a page", "task_id": "abc_051526"}
            path.write_text(json.dumps([task]))
            self.assertEqual(load_tasks(path), [task])
            path.write_text(json.dumps([task, task]))
            with self.assertRaises(ValueError):
                load_tasks(path)
            path.write_text(json.dumps([{**task, "goal": ""}]))
            with self.assertRaises(ValueError):
                load_tasks(path)

    def test_skip_write(self):
        for verb in (
            "buy",
            "purchase",
            "book",
            "order",
            "sign up",
            "log in",
            "post",
            "submit",
            "checkout",
            "add to cart",
            "SIGN-UP",
            "save",
            "add the cheapest one to my cart",
        ):
            with self.subTest(verb=verb):
                self.assertIsNotNone(skip_reason({"goal": f"Please {verb} this"}))
        for goal in (
            "Read the price",
            "Find booking policies",
            "Show the bookstore homepage",
        ):
            self.assertIsNone(skip_reason({"goal": goal}))

    def test_skip_never_starts_browser_or_model(self):
        with patch("harness.subprocess.run") as run:
            row = run_one(
                {"id": "cart", "goal": "Add the cheapest item to my cart"},
                "bdu",
                1,
                "model",
                Path("missing"),
                skip_write=True,
            )
        run.assert_not_called()
        self.assertTrue(row["skipped"])
        self.assertEqual(row["model_calls"], 0)

    def test_external_tasks_defer_success_to_judge(self):
        def complete(task, model, metrics, binary):
            metrics.update(
                answer="Observed title", completed=True, action_history=["read title"]
            )

        with (
            patch("harness.page_count", return_value=None),
            patch("harness.run_bdu", side_effect=complete),
            patch("harness.subprocess.run", return_value=SimpleNamespace(returncode=0)),
        ):
            row = run_one(
                {"id": "read", "goal": "Read a title"},
                "bdu",
                1,
                "model",
                Path("binary"),
            )
        self.assertIsNone(row["success"])
        self.assertEqual(row["agent_final_answer"], "Observed title")
        self.assertEqual(row["action_history"], ["read title"])

    def test_failed_tab_creation_never_closes_an_existing_tab(self):
        with (
            patch("harness.page_count", return_value=None),
            patch(
                "harness.subprocess.run",
                return_value=SimpleNamespace(returncode=1, stdout="", stderr=""),
            ) as run,
        ):
            row = run_one(
                {"id": "read", "goal": "Read a title"},
                "ab-batch",
                1,
                "model",
                Path("binary"),
            )
        self.assertIn("could not create isolated", row["error"])
        self.assertEqual(run.call_count, 2)
        self.assertEqual(
            [c.args[0][-2:] for c in run.call_args_list],
            [["open", "about:blank"], ["new", "about:blank"]],
        )

    def test_resume_recovers_only_incomplete_tail(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "results.jsonl"
            path.write_text('{"task":"a"}\n{"task":')
            self.assertEqual(read_results(path, repair=True), [{"task": "a"}])
            self.assertEqual(path.read_text(), '{"task":"a"}\n')
            path.write_text('{"task":"a"}')
            read_results(path, repair=True)
            with path.open("a") as stream:
                stream.write(json.dumps({"task": "b"}) + "\n")
            self.assertEqual(len(read_results(path)), 2)
            path.write_text('broken\n{"task":"b"}\n')
            with self.assertRaises(ValueError):
                read_results(path, repair=True)

    def test_scripts_stop_on_error_and_share_command_budget(self):
        metrics = {"commands": 0, "env_ms": 0}
        browser = AgentBrowser("test", Path("/tmp"), metrics)
        browser.invoke = Mock(side_effect=[(0, "opened"), (1, "failed")])
        output, error = browser.script(
            ["open https://books.toscrape.com/", "snapshot -i", "get text body"]
        )
        self.assertTrue(error)
        self.assertIn("failed", output)
        self.assertEqual(browser.invoke.call_count, 2)
        metrics["commands"] = 25
        self.assertTrue(browser.script(["get url"])[1])
        self.assertEqual(browser.invoke.call_count, 2)

    def drive(self, arm, replies, script_results):
        metrics = {
            "model_calls": 0,
            "model_ms": 0,
            "input_tokens": 0,
            "output_tokens": 0,
            "commands": 0,
            "trace": [],
        }
        client = SimpleNamespace(
            messages=SimpleNamespace(create=Mock(side_effect=replies))
        )
        sdk = SimpleNamespace(Anthropic=Mock(return_value=nullcontext(client)))
        browser = SimpleNamespace(script=Mock(side_effect=script_results))
        with patch.dict(sys.modules, anthropic=sdk):
            run_ab({"goal": "test"}, arm, "same-model", metrics, browser)
        return metrics, client.messages.create, browser.script

    def test_batch_success_forces_done_in_second_call(self):
        metrics, create, script = self.drive(
            "ab-batch",
            [
                reply("script", {"lines": ["get url"]}),
                reply("done", {"answer": "observed"}),
            ],
            [("url", False)],
        )
        self.assertTrue(metrics["completed"])
        self.assertEqual(metrics["model_calls"], 2)
        self.assertEqual(metrics["input_tokens"], 34)
        self.assertEqual(metrics["output_tokens"], 4)
        self.assertEqual(
            [t["name"] for t in create.call_args_list[1].kwargs["tools"]], ["done"]
        )
        self.assertEqual(script.call_count, 1)

    def test_batch_error_allows_exactly_one_retry(self):
        metrics, create, script = self.drive(
            "ab-batch",
            [
                reply("script", {"lines": ["get url"]}),
                reply("script", {"lines": ["get url"]}),
                reply("done", {"answer": "recovered"}),
            ],
            [("failure", True), ("url", False)],
        )
        self.assertEqual(metrics["model_calls"], 3)
        self.assertEqual(script.call_count, 2)
        self.assertEqual(
            [t["name"] for t in create.call_args_list[2].kwargs["tools"]], ["done"]
        )

    def test_batch_cannot_retry_successful_script(self):
        with self.assertRaises(ValueError):
            self.drive(
                "ab-batch",
                [
                    reply("script", {"lines": ["get url"]}),
                    reply("script", {"lines": ["get url"]}),
                ],
                [("url", False)],
            )

    def test_step_runs_multiple_commands_in_one_response_in_order(self):
        response = reply("shell", {"command": "get url"})
        response.content.append(Block("shell", {"command": "snapshot -i"}))
        metrics, _, script = self.drive(
            "ab-step",
            [response, reply("done", {"answer": "both ran"})],
            [("url", False), ("tree", False)],
        )
        self.assertEqual(
            [c.args for c in script.call_args_list],
            [(["get url"],), (["snapshot -i"],)],
        )
        self.assertTrue(metrics["completed"])

    def test_step_and_failure_inclusive_medians(self):
        metrics, _, script = self.drive(
            "ab-step",
            [
                reply("shell", {"command": "get url"}),
                reply("done", {"answer": "observed"}),
            ],
            [("url", False)],
        )
        self.assertEqual(script.call_args.args, (["get url"],))
        self.assertEqual(metrics["model_calls"], 2)
        rows = [
            {
                "wall_s": v,
                "model_calls": v,
                "input_tokens": v,
                "output_tokens": v,
                "success": v == 1,
            }
            for v in (1, 9, 5)
        ]
        self.assertEqual(stats(rows), [5, 5, 5, 5])


if __name__ == "__main__":
    unittest.main()
