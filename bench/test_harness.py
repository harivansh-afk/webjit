"""Offline invariants: no browsers, model requests, or third-party test dependencies."""

import io
import json
import sys
import tempfile
import unittest
from contextlib import nullcontext, redirect_stdout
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
    run_bdu,
    run_competitor,
    run_one,
    skip_reason,
)
from report import load_rows, stats


class CompetitorCleanupTests(unittest.TestCase):
    def test_disappearing_target_does_not_abort_remaining_cleanup(self):
        from urllib.error import URLError

        def close(url, **kwargs):
            if url.endswith("/gone"):
                raise URLError("target already disappeared")
            return nullcontext(SimpleNamespace(read=lambda: b"closed"))

        with (
            patch.object(harness, "competitor_pages", side_effect=[
                {"existing", "gone", "new"}, {"existing"}]),
            patch("urllib.request.urlopen", side_effect=close) as urlopen,
            patch.object(harness.time, "sleep"),
        ):
            harness.close_competitor_pages({"existing"})
        self.assertEqual({c.args[0].rsplit("/", 1)[-1] for c in urlopen.call_args_list},
                         {"gone", "new"})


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
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        patcher = patch.object(harness, "CHROME_LOCK", Path(tmp.name) / "chrome.lock")
        patcher.start()
        self.addCleanup(patcher.stop)

    def test_bdu_block_fields_reach_results(self):
        raw = {
            "success": True,
            "answer": "The site blocked access.",
            "blocked": True,
            "verified": False,
            "blocked_text": "access denied",
            "model_calls": 1,
            "input_tokens": 3,
            "output_tokens": 4,
            "env_ms": 1,
            "model_ms": 2,
            "wall_s": 0.1,
            "programs": ["return The site blocked access."],
        }
        proc = SimpleNamespace(stdout=json.dumps(raw), returncode=0)
        metrics = {}
        with patch("harness.subprocess.run", return_value=proc) as run:
            run_bdu({"goal": "Read"}, "model", metrics, Path("bdu"))
        self.assertIs(metrics["verified"], False)
        self.assertTrue(metrics["blocked"])
        self.assertEqual(metrics["blocked_text"], "access denied")
        self.assertEqual(run.call_args.kwargs["env"]["BDU_SESSION"], "hard-tasks")

    def test_bdu_trace_records_calls_and_bounds_unicode_feedback(self):
        program = "é" * 4003
        feedback = "Observed heading: Example\n" + "界" * 4003
        raw = dict(success=True, answer="Example", model_calls=2, input_tokens=3,
                   output_tokens=4, env_ms=1, model_ms=2, wall_s=0.1,
                   programs=[program], trace=[
                       {"kind": "bdu_program", "call": 1, "program_index": 1,
                        "program": program, "tool_result": feedback,
                        "returned_to_model": False, "reasoning": "PRIVATE"},
                       {"kind": "bdu_program", "call": 2, "program_index": None,
                        "program": None, "tool_result": "Use run_program", "returned_to_model": True},
                       {"response": "PRIVATE"}])
        metrics = {}
        with patch("harness.subprocess.run", return_value=SimpleNamespace(stdout=json.dumps(raw), returncode=0)):
            run_bdu({"goal": "Read"}, "model", metrics, Path("bdu"))
        self.assertEqual(len(metrics["trace"]), 2)
        first, missing = metrics["trace"]
        self.assertEqual(first["program"], program[:4000])
        self.assertEqual(first["tool_result"], feedback[:4000])
        self.assertTrue(first["tool_result_truncated"])
        self.assertFalse(first["returned_to_model"])
        self.assertNotIn("reasoning", first)
        self.assertIsNone(missing["program"])
        self.assertEqual(missing["call"], 2)
        self.assertEqual(missing["tool_result"], "Use run_program")
        legacy = harness.bdu_trace({"programs": ["read x = main"]})[0]
        self.assertIsNone(legacy["tool_result"])
        self.assertFalse(legacy["trace_available"])

    def test_bdu_invocation_provenance_survives_timeout(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = Path(tmp) / "bdu"
            binary.write_bytes(b"frozen control")
            metrics = {}
            with (patch.dict("os.environ", {"BDU_PROMPT": "whole"}),
                  patch("harness.subprocess.run", side_effect=TimeoutError("deadline")),
                  self.assertRaises(TimeoutError)):
                run_bdu({"goal": "Read"}, "model", metrics, binary)
            self.assertEqual(metrics["prompt_variant"], "whole")
            self.assertEqual(metrics["binary_sha256"], harness.hashlib.sha256(b"frozen control").hexdigest())

    def test_loadavg_is_recorded_at_both_task_boundaries(self):
        def complete(task, model, metrics, binary):
            metrics.update(answer="Title", completed=True, action_history=["read title"])
        with (patch("harness.read_loadavg", side_effect=["1 2 3 4/5 6", "7 8 9 1/2 3"]),
              patch("harness.page_count", return_value=None),
              patch("harness.run_bdu", side_effect=complete),
              patch("harness.subprocess.run", return_value=SimpleNamespace(returncode=0))):
            row = run_one({"id": "read", "goal": "Read title"}, "bdu", 1, "model", Path("bdu"))
        self.assertEqual(row["loadavg_start"], "1 2 3 4/5 6")
        self.assertEqual(row["loadavg_end"], "7 8 9 1/2 3")

    def test_bdu_execution_and_cleanup_respect_dedicated_cdp(self):
        raw = dict(success=True, answer="Read title", blocked=False,
                   blocked_text=None, model_calls=1, input_tokens=3,
                   output_tokens=4, env_ms=1, model_ms=2, wall_s=0.1,
                   programs=['return Read title'])
        proc = SimpleNamespace(stdout=json.dumps(raw), returncode=0)
        with (patch.dict("os.environ", {"BDU_CDP": "http://127.0.0.1:19230"}),
              patch("harness.page_count", return_value=1),
              patch("harness.subprocess.run", return_value=proc) as run):
            run_one({"id": "read", "goal": "Read a title"}, "bdu", 1,
                    "model", Path("bdu"))
        self.assertEqual(len(run.call_args_list), 2)
        for call in run.call_args_list:
            self.assertEqual(call.kwargs["env"]["BDU_CDP"], "http://127.0.0.1:19230")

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

    def test_official_easy_uses_level(self):
        from omw import official_easy

        rows = [
            {
                "task_id": "a",
                "level": "Easy",
                "reference_length": 20,
                "website": "https://example.com",
                "confirmed_task": "read",
            },
            {
                "task_id": "b",
                "level": "Hard",
                "reference_length": 1,
                "website": "https://example.com",
                "confirmed_task": "read",
            },
        ]
        self.assertEqual([r["id"] for r in official_easy(rows)], ["a"])

    def test_challenge_tags_never_pass(self):
        for row in [
            {"blocked": True},
            {"answer": "Access denied"},
            {"answer": "Cloudflare verification blocked the task"},
            {"answer": "The site uses anti-bot protection"},
            {"answer": "No data because the page showed a captcha"},
            {"judge_b": {"reached_captcha": True, "verdict": True}},
            {"judge_stages": {"evidence": "Page displayed a captcha challenge"}},
        ]:
            row["success"] = True
            tagged = harness.tag_ineligible(row)
            self.assertTrue(tagged["ineligible"])
            self.assertFalse(tagged["success"])
        self.assertFalse(harness.tag_ineligible({"error": "timeout"})["ineligible"])
        self.assertFalse(
            harness.tag_ineligible({"answer": "No captcha appeared"})["ineligible"]
        )

    def test_negative_judge_challenge_findings_stay_eligible(self):
        for text in (
            "No CAPTCHA was encountered",
            "The actions did not show a captcha",
            "There is no evidence that the agent encountered a captcha",
        ):
            row = {"judge_b": {"reached_captcha": False, "reasoning": text}}
            self.assertFalse(harness.tag_ineligible(row)["ineligible"], text)
        self.assertTrue(
            harness.tag_ineligible(
                {"answer": "No captcha, but access denied by the bot wall"}
            )["ineligible"]
        )

    def test_chrome_locks_are_scoped_to_cdp_port(self):
        with tempfile.TemporaryDirectory() as tmp:
            paths = [harness.chrome_lock_path(f"http://127.0.0.1:{port}")
                     for port in range(19222, 19226)]
            self.assertEqual([p.name for p in paths],
                             [f"bdu-chrome-{port}.lock" for port in range(19222, 19226)])
            self.assertEqual(harness.chrome_lock_path("ws://localhost:19223/devtools/browser/id"), paths[1])
            self.assertEqual(harness.chrome_lock_path("https://localhost").name,
                             "bdu-chrome-443.lock")
            # Use temporary files with the production names; never touch real browser locks.
            from contextlib import ExitStack
            with ExitStack() as stack:
                for path in paths:
                    lock = stack.enter_context((Path(tmp) / path.name).open("a"))
                    harness.fcntl.flock(lock, harness.fcntl.LOCK_EX | harness.fcntl.LOCK_NB)
                with (Path(tmp) / paths[0].name).open("a") as duplicate:
                    with self.assertRaises(BlockingIOError):
                        harness.fcntl.flock(duplicate, harness.fcntl.LOCK_EX | harness.fcntl.LOCK_NB)

    def test_result_locks_allow_distinct_files_and_protect_same_file(self):
        with tempfile.TemporaryDirectory() as tmp, patch.dict(harness.os.environ):
            harness.os.environ.pop("HARNESS_LOCK", None)
            first = Path(tmp) / "a.jsonl"
            second = Path(tmp) / "b.jsonl"
            a = harness.harness_lock_path(first)
            b = harness.harness_lock_path(second)
            self.assertNotEqual(a, b)
            self.assertEqual(a, harness.harness_lock_path(first.parent / "." / first.name))
            with a.open("a") as one, b.open("a") as two, a.open("a") as duplicate:
                for lock in (one, two):
                    harness.fcntl.flock(lock, harness.fcntl.LOCK_EX | harness.fcntl.LOCK_NB)
                with self.assertRaises(BlockingIOError):
                    harness.fcntl.flock(duplicate, harness.fcntl.LOCK_EX | harness.fcntl.LOCK_NB)
            override = Path(tmp) / "shared.lock"
            harness.os.environ["HARNESS_LOCK"] = str(override)
            self.assertEqual(harness.harness_lock_path(first), override)
            self.assertEqual(harness.harness_lock_path(second), override)

    def test_task_lock_wraps_cleanup_and_releases(self):
        with tempfile.TemporaryDirectory() as tmp:
            lock_path = Path(tmp) / "chrome.lock"

            def fake_run():
                with lock_path.open("a") as other, self.assertRaises(BlockingIOError):
                    harness.fcntl.flock(
                        other, harness.fcntl.LOCK_EX | harness.fcntl.LOCK_NB
                    )
                return {}

            with (
                patch.object(harness, "CHROME_LOCK", lock_path),
                patch.object(harness, "_run_one", fake_run),
            ):
                harness.run_one()
            with lock_path.open("a") as other:
                harness.fcntl.flock(
                    other, harness.fcntl.LOCK_EX | harness.fcntl.LOCK_NB
                )

    def test_report_excludes_challenged_tasks_but_keeps_execution_failures(self):
        from report import judged_report

        def row(task, repeat, verdict, **extra):
            return {
                "task": task,
                "repeat": repeat,
                "arm": "bdu",
                "level": "easy",
                "wall_s": 10,
                "env_ms": 1000,
                "model_calls": 2,
                "input_tokens": 100,
                "output_tokens": 10,
                "judge_a": {"verdict": verdict},
                "judge_b": {"verdict": verdict},
                **extra,
            }

        rows = [
            row("captcha", 1, True, blocked=True),
            row("captcha", 2, True),
            row("pass", 1, True, verified=True),
            row("error", 1, False, verified=False, error="timeout"),
        ]
        output = io.StringIO()
        with redirect_stdout(output):
            judged_report(rows)
        self.assertIn("| bdu | 1/2 | 1/2 | 1 |", output.getvalue())
        self.assertIn("`captcha`", output.getvalue())
        self.assertIn("| bdu | true | 1/1 (100.0%) | 1/1 (100.0%) |", output.getvalue())
        self.assertIn("| bdu | false | 0/1 (0.0%) | 0/1 (0.0%) |", output.getvalue())

    def test_missing_usage_is_not_a_zero_measurement(self):
        from report import judged_report, reported_usage

        def row(task, calls, **extra):
            return {
                "task": task,
                "repeat": 1,
                "arm": "bdu",
                "level": "easy",
                "wall_s": 10,
                "env_ms": 1000,
                "model_calls": calls,
                "input_tokens": calls * 100,
                "output_tokens": calls * 10,
                "judge_a": {"verdict": False},
                "judge_b": {"verdict": False},
                **extra,
            }

        failed = row("timeout", 0, error="timeout", wall_s=180, env_ms=0)
        self.assertFalse(reported_usage(failed))
        self.assertTrue(
            reported_usage(
                row(
                    "known-failure",
                    3,
                    error="budget",
                    bdu={"model_calls": 3, "input_tokens": 300, "output_tokens": 30},
                )
            )
        )
        output = io.StringIO()
        with redirect_stdout(output):
            judged_report([row("one", 1), row("three", 3), failed])
        self.assertIn("10.00s | 1.00s | 2 | 220 | 2/3 |", output.getvalue())

    def test_repeat_pass_agreement(self):
        from report import repeat_agreement

        rows = [
            {"task": t, "judge_b": {"verdict": v}}
            for t, v in [
                ("a", True),
                ("a", True),
                ("a", False),
                ("b", False),
                ("b", False),
                ("b", False),
            ]
        ]
        self.assertEqual(repeat_agreement(rows), (1, 2, 4, 6))

    def fake_popen(self, result=None, hang=False):
        """Stand in for the arm process: write the result file the harness expects."""
        calls = []

        class Popen:
            pid = 4242
            returncode = 0

            def poll(self):
                return self.returncode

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
            "cleanup_s": 2.0,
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
                self.assertEqual(config["cdp_url"], harness.BDU_CDP)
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
                self.assertEqual(metrics["arm_cleanup_s"], 2.0)
                self.assertEqual(metrics[key], raw)
                self.assertEqual(metrics["log_tail"], "arm log")
                self.assertNotIn("error", metrics)
                killpg.assert_not_called()

    def test_competitor_step_override_and_judge_history(self):
        raw = {"completed": True, "answer": "answer", "steps": 2,
               "action_history": [{"navigate": {"url": "https://example.com"}}]}
        with patch.dict(harness.os.environ, {"BENCH_MAX_STEPS": "12", "BDU_CDP": "http://127.0.0.1:19223"}):
            popen, calls = self.fake_popen(raw)
            metrics, _ = self.run_arm("browser-use", popen)
        config = json.loads(calls[0][0][-1])
        self.assertEqual(config["max_steps"], 12)
        self.assertEqual(config["cdp_url"], "http://127.0.0.1:19223")
        self.assertEqual(metrics["action_history"], raw["action_history"])

    def test_competitor_error_and_missing_result(self):
        popen, _ = self.fake_popen({"completed": False, "answer": "", "error": "boom"})
        metrics, _ = self.run_arm("stagehand", popen)
        self.assertEqual(metrics["error"], "boom")
        self.assertFalse(metrics["completed"])
        popen, _ = self.fake_popen(None)
        with self.assertRaises(ValueError):
            self.run_arm("browser-use", popen)
        with self.assertRaises(ValueError):
            self.run_arm("stagehand", popen, chromium=None)

    def test_hung_competitor_is_killed_as_a_group(self):
        popen, _ = self.fake_popen(None, hang=True)
        metrics, killpg = self.run_arm("browser-use", popen)
        killpg.assert_called_once()
        self.assertEqual(killpg.call_args.args[0], 4242)
        self.assertIn("killed after 240 s", metrics["error"])
        self.assertEqual(metrics["model_calls"], 0)
        self.assertIsNone(metrics["env_ms"])

    def test_redaction_hides_credentials(self):
        with patch.dict(
            harness.os.environ,
            {
                "ANTHROPIC_AUTH_TOKEN": "sk-secret",
                "ANTHROPIC_BASE_URL": "https://private.example",
            },
        ):
            self.assertEqual(redact("auth sk-secret failed"), "auth [redacted] failed")
            self.assertEqual(
                redact("gateway https://private.example"), "gateway [redacted]"
            )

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

class StepChoiceEvidenceTests(unittest.TestCase):
    def test_choice_observations_and_actions_survive_missing_planner_program(self):
        raw = {'programs':['read value = main'], 'trace':[{'kind':'bdu_program', 'program_index':1, 'call':2, 'program':'read value = main', 'tool_result':'Values read:\nvalue=observed'}],
               'decision_events':[{'kind':'choice_executed','planner_call':2,'step':3,'candidate':'e1 button Apply','program':'click e1','page':'heading 42 results','error':None}]}
        history = harness.bdu_action_history(raw)
        self.assertEqual(len(history),2)
        self.assertIn('click e1',history[1])
        trace = harness.bdu_trace(raw)
        self.assertEqual(len(trace),2)
        self.assertIn('Final page brief:\nheading 42 results',trace[1]['tool_result'])
        self.assertIn('planner call 2',trace[1]['program'])
        raw['decision_events'][0]['error']='click had no effect'
        self.assertIn('Choice action failed',harness.bdu_trace(raw)[1]['tool_result'])


class StepDecisionMetricsTests(unittest.TestCase):
    def test_choices_never_increment_planner_calls_and_only_cited_loading_counts(self):
        raw = {"success": True, "model_calls": 2, "decision_events": [
            {"kind":"step"}, {"kind":"choice_reentry"}, {"kind":"choice"},
            {"kind":"choice_taken"}, {"kind":"choice_executed"},
            {"kind":"read_source", "not_ready":True},
            {"kind":"proof", "input":{"proofs":[{"not_ready":False}]}}]}
        metrics = harness.bdu_decision_metrics(raw)
        self.assertEqual(metrics["decision_calls"], 3)
        self.assertEqual(metrics["choice_calls"], 1)
        self.assertEqual(metrics["choice_reentries"], 1)
        self.assertEqual(metrics["not_ready_reads"], 1)
        self.assertFalse(metrics["answer_from_not_ready"])
        self.assertEqual(raw["model_calls"], 2)
        raw["decision_events"][-1]["input"]["proofs"][0]["not_ready"] = True
        self.assertTrue(harness.bdu_decision_metrics(raw)["answer_from_not_ready"])
        raw["success"] = False
        self.assertFalse(harness.bdu_decision_metrics(raw)["answer_from_not_ready"])
