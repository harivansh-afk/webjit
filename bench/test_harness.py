"""Offline invariants: no browsers, model requests, or third-party test dependencies."""

import json
import sys
import tempfile
import unittest
from contextlib import nullcontext
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import Mock, patch

import harness
from harness import (
    AgentBrowser,
    command_args,
    load_tasks,
    read_results,
    redact,
    run_ab,
    run_competitor,
)
from report import load_rows, stats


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
            [c.args for c in script.call_args_list], [(["get url"],), (["snapshot -i"],)]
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

    def fake_popen(self, result=None, hang=False):
        """Stand in for the arm process: write the result file the harness expects."""
        calls = []

        class Popen:
            pid = 4242
            returncode = 0

            def __init__(self, args, **kwargs):
                calls.append((args, kwargs))
                self.config = json.loads(args[-1])

            def communicate(self, timeout=None):
                if hang and not calls[-1][1].get("killed"):
                    calls[-1][1]["killed"] = True
                    raise harness.subprocess.TimeoutExpired(cmd="arm", timeout=timeout)
                if result is not None:
                    Path(self.config["out"]).write_text(json.dumps(result) + "\n")
                return ("arm log", None)

        return Popen, calls

    def run_arm(self, arm, popen, chromium="/usr/bin/chromium"):
        metrics = {
            "answer": "",
            "completed": False,
            "model_calls": 0,
            "input_tokens": 0,
            "output_tokens": 0,
            "model_ms": 0,
            "commands": 0,
        }
        with (
            tempfile.TemporaryDirectory() as tmp,
            patch.object(harness.subprocess, "Popen", popen),
            patch.object(harness.shutil, "which", Mock(return_value=chromium)),
            patch.object(harness.os, "killpg") as killpg,
        ):
            run_competitor({"goal": "test goal"}, arm, "same-model", metrics, Path(tmp))
        return metrics, killpg

    def test_competitor_arms_get_the_same_budget_and_schema(self):
        raw = {
            "completed": True,
            "answer": "Option 2 is selected",
            "model_calls": 3,
            "input_tokens": 1200,
            "output_tokens": 80,
            "model_ms": 2500.5,
            "steps": 4,
            "wall_s": 9.5,
        }
        for arm, script, key in [
            ("browser-use", "browseruse_arm.py", "browser_use"),
            ("stagehand", "stagehand_arm.ts", "stagehand"),
        ]:
            with self.subTest(arm=arm):
                popen, calls = self.fake_popen(raw)
                metrics, killpg = self.run_arm(arm, popen)
                args, kwargs = calls[0]
                self.assertTrue(any(script in a for a in args))
                config = json.loads(args[-1])
                self.assertEqual(config["max_steps"], 25)
                self.assertEqual(config["timeout_s"], 180)
                self.assertEqual(config["timeout_ms"], 180_000)
                self.assertEqual(config["goal"], "test goal")
                self.assertEqual(config["model"], "same-model")
                self.assertEqual(config["chromium"], "/usr/bin/chromium")
                self.assertTrue(kwargs["start_new_session"])
                self.assertEqual(kwargs["env"]["ANTHROPIC_MODEL"], "same-model")
                self.assertEqual(kwargs["env"]["ANONYMIZED_TELEMETRY"], "false")
                self.assertEqual(metrics["answer"], "Option 2 is selected")
                self.assertTrue(metrics["completed"])
                self.assertEqual(metrics["model_calls"], 3)
                self.assertEqual(metrics["input_tokens"], 1200)
                self.assertEqual(metrics["output_tokens"], 80)
                self.assertEqual(metrics["model_ms"], 2500.5)
                self.assertEqual(metrics["commands"], 4)
                self.assertEqual(metrics["arm_wall_s"], 9.5)
                self.assertEqual(metrics[key], raw)
                self.assertEqual(metrics["log_tail"], "arm log")
                self.assertNotIn("error", metrics)
                killpg.assert_not_called()

    def test_competitor_error_and_missing_result(self):
        popen, _ = self.fake_popen({"completed": False, "answer": "", "error": "boom"})
        metrics, _ = self.run_arm("stagehand", popen)
        self.assertEqual(metrics["error"], "boom")
        self.assertFalse(metrics["completed"])
        popen, _ = self.fake_popen(None)
        with self.assertRaises(ValueError):
            self.run_arm("browser-use", popen)
        with self.assertRaises(ValueError):
            self.run_arm("browser-use", popen, chromium=None)

    def test_hung_competitor_is_killed_as_a_group(self):
        popen, _ = self.fake_popen(None, hang=True)
        metrics, killpg = self.run_arm("browser-use", popen)
        killpg.assert_called_once()
        self.assertEqual(killpg.call_args.args[0], 4242)
        self.assertIn("killed after 240 s", metrics["error"])
        self.assertEqual(metrics["model_calls"], 0)

    def test_redaction_hides_credentials(self):
        with patch.dict(harness.os.environ, {"ANTHROPIC_AUTH_TOKEN": "sk-secret"}):
            self.assertEqual(redact("auth sk-secret failed"), "auth [redacted] failed")

    def test_report_merges_several_results_files(self):
        def row(task, arm, sha="abc"):
            return {
                "task": task,
                "arm": arm,
                "repeat": 1,
                "model": "m",
                "task_sha256": sha,
                "wall_s": 1,
                "model_calls": 1,
                "input_tokens": 1,
                "output_tokens": 1,
                "success": True,
            }

        fail = Mock(side_effect=SystemExit)
        with tempfile.TemporaryDirectory() as tmp:
            first = Path(tmp) / "a.jsonl"
            second = Path(tmp) / "b.jsonl"
            first.write_text(json.dumps(row("t", "bdu")) + "\n")
            second.write_text(json.dumps(row("t", "stagehand")) + "\n")
            rows = load_rows([first, second], fail)
            self.assertEqual([r["arm"] for r in rows], ["bdu", "stagehand"])
            second.write_text(json.dumps(row("t", "bdu")) + "\n")
            with self.assertRaises(SystemExit):
                load_rows([first, second], fail)
            second.write_text(json.dumps(row("t", "stagehand", sha="other")) + "\n")
            with self.assertRaises(SystemExit):
                load_rows([first, second], fail)


if __name__ == "__main__":
    unittest.main()
