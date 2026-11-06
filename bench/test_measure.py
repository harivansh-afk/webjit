#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Hermetic checks for transcript accounting and repeated-task reporting."""

import contextlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from measure import ROOT, report, run_one, summarize
from judge import (MODEL, RESULT_LIMIT, action_history, cached_verdict, evidence,
                   judge_one, judge_runs, parse_verdict, verdict_path)


class Accounting(unittest.TestCase):
    def test_real_cli_shape(self):
        transcript = [
            dict(type="system", subtype="init", model="model", tools=["Bash"]),
            dict(type="assistant", message=dict(content=[
                dict(type="text", text="reading"), dict(type="tool_use", name="Bash"),
                dict(type="tool_use", name="Bash")])),
            dict(type="user", message=dict(content=[dict(type="tool_result")])),
            dict(type="result", subtype="success", num_turns=2, duration_ms=10,
                 result="answer", modelUsage={"model": {}}, total_cost_usd=0.01,
                 usage=dict(input_tokens=10, output_tokens=20,
                            cache_read_input_tokens=30, cache_creation_input_tokens=40)),
        ]
        row = summarize(json.dumps(transcript), 0)
        self.assertEqual(row["tool_call_count"], 2)
        self.assertEqual(row["cache_read_input_tokens"], 30)
        self.assertEqual(row["cache_creation_input_tokens"], 40)
        self.assertEqual(row["models"], ["model"])
        self.assertIsNone(row["error"])
        self.assertIn("exit 1", summarize(json.dumps(transcript), 1)["error"])
        transcript[-1].update(subtype="error_max_turns", is_error=True)
        self.assertIn("error_max_turns", summarize(json.dumps(transcript), 0)["error"])

    def test_report_includes_failures_cache_and_missing_repeats(self):
        rows = [dict(task=task, repeat=repeat, arm="webjit", phase="cold",
                     **{"pass": passed}, wall_seconds=wall, num_turns=2,
                     input_tokens=10, output_tokens=20, cache_read_input_tokens=30,
                     cache_creation_input_tokens=40, total_cost_usd=0.01)
                for task, repeat, passed, wall in [("a", 1, True, 1), ("a", 2, True, 3),
                                                   ("b", 1, False, 9), ("c", 1, True, 7)]]
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "results.jsonl"
            path.write_text("".join(json.dumps(r) + "\n" for r in rows))
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                report(path)
            self.assertIn("3/4 (75%) | 5.000 | 2.000 | 100.000 | 0.010 | 1/3 (33%)", out.getvalue())
            path.write_text(path.read_text() + json.dumps(rows[0]) + "\n")
            with self.assertRaisesRegex(ValueError, "Duplicate"):
                report(path)

    def test_phase_storage_and_permissions(self):
        # Fake only the paid process; exercise actual directory/config preparation.
        captured = []

        class Claude:
            returncode = 0

            def __init__(self, argv, **kwargs):
                captured.append((argv, kwargs["env"]))
                kwargs["stdout"].write(json.dumps([
                    dict(type="system", subtype="init", model="model",
                         tools=["mcp__webjit__look", "mcp__webjit__do", "mcp__webjit__screenshot"] if "webjit" in argv[argv.index("--allowedTools") + 1] else ["Bash"]),
                    dict(type="result", subtype="success", result="OK", modelUsage={"model": {}}),
                ]))

            def wait(self, **kwargs):
                pass

        (ROOT / ".local").mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=ROOT / ".local") as temp:
            base = Path(temp)
            artifacts = base / "artifacts"
            artifacts.mkdir()
            task = dict(id="test", goal="a goal", expect=["ok"])
            args = (task, 1, "webjit")
            tail = (base / "state", artifacts, dict(chromium="/stock/chromium"))
            with patch("measure.subprocess.Popen", Claude), patch("measure.command", return_value=""):
                cold = run_one(*args, "cold", *tail)
                data = base / "state/test/1/webjit/data/webjit"
                (data / "profile").mkdir(parents=True)
                (data / "profile/cookie").touch()
                (data / "registry").mkdir()
                (data / "registry/proof").touch()
                warm = run_one(*args, "warm", *tail)
                other = run_one(task, 1, "agent-browser", "cold", *tail)
            self.assertTrue(cold["pass"] and warm["pass"] and other["pass"])
            self.assertFalse((data / "profile").exists())
            self.assertTrue((data / "registry/proof").exists())
            self.assertEqual(cold["task_prompt"], other["task_prompt"])
            self.assertEqual(captured[0][1]["XDG_DATA_HOME"], captured[1][1]["XDG_DATA_HOME"])
            self.assertEqual(len({e["HOME"] for _, e in captured}), 3)
            self.assertEqual(len({e["AGENT_BROWSER_SESSION"] for _, e in captured}), 3)
            self.assertNotIn("CLAUDECODE", captured[0][1])
            self.assertIn("Bash(agent-browser:*)", captured[2][0])
            self.assertIn("dontAsk", captured[2][0])
            self.assertIn("mcp__webjit__run,WebFetch,WebSearch", captured[0][0])
            frozen = base / "frozen-release"
            with patch("measure.subprocess.Popen", Claude), patch("measure.command", return_value="") as cleanup:
                omw = run_one(dict(id="omw", goal="goal verbatim"), 1, "webjit", "cold",
                              base / "state", artifacts, dict(chromium="/stock/chromium", suite="omw-easy",
                                                              webjit_binary=str(frozen)))
                cleanup.assert_called_once()
                self.assertEqual(cleanup.call_args.args[0], [str(frozen), "browser", "stop"])
            argv = captured[-1][0]
            mcp = json.loads(Path(argv[argv.index("--mcp-config") + 1]).read_text())
            self.assertEqual(mcp["mcpServers"]["webjit"]["command"], str(frozen))
            self.assertEqual(omw["task_prompt"], "goal verbatim")
            self.assertFalse(omw["pass"])
            self.assertNotIn("missing_expect", omw)


class Judging(unittest.TestCase):
    def setUp(self):
        self.verdict = dict(verdict=True, reasoning="Step 1 observed the value.",
                            failure_reason="", reached_captcha=False, impossible_task=False)
        self.messages = [
            dict(type="assistant", message=dict(content=[
                dict(type="tool_use", id="a", name="Bash", input={"command": "open " + "x" * 20000}),
                dict(type="tool_use", id="b", name="mcp__webjit__program", input={"code": "read()"})])),
            dict(type="user", message=dict(content=[
                dict(type="tool_result", tool_use_id="b", content="observation", is_error=True),
                dict(type="tool_result", tool_use_id="a", content="v" * (RESULT_LIMIT + 1))])),
            dict(type="assistant", message=dict(content=[
                dict(type="tool_use", id="missing", name="Bash", input={"command": "click"})])),
        ]

    def test_valid_plain_and_fenced_json(self):
        text = json.dumps(self.verdict)
        self.assertEqual(parse_verdict(text), self.verdict)
        self.assertEqual(parse_verdict("```json\n" + text + "\n```"), self.verdict)
        self.verdict.update(verdict=False, failure_reason="Not observed", reached_captcha=True)
        self.assertEqual(parse_verdict(json.dumps(self.verdict)), self.verdict)

    def test_invalid_judge_schema_fails_closed(self):
        cases = [None, [], {}, {**self.verdict, "verdict": "false"},
                 {**self.verdict, "verdict": 1}, {**self.verdict, "impossible_task": 0},
                 {**self.verdict, "reasoning": None}, {**self.verdict, "reasoning": " "},
                 {**self.verdict, "extra": True}, {**self.verdict, "failure_reason": "Failed"},
                 {**self.verdict, "reached_captcha": True}, {**self.verdict, "impossible_task": True},
                 {**self.verdict, "verdict": False}]
        for case in cases:
            with self.subTest(case=case), self.assertRaises(ValueError):
                parse_verdict(json.dumps(case))
        for text in ["prose " + json.dumps(self.verdict), "{", json.dumps(self.verdict) + " trailing",
                     json.dumps(self.verdict)[:-1] + ', "verdict": false}']:
            with self.subTest(text=text), self.assertRaises(ValueError):
                parse_verdict(text)

    def test_every_call_and_full_input_matched_to_bounded_results(self):
        history = action_history(self.messages)
        self.assertEqual(len(history), 3)
        self.assertGreater(len(history[0]["input"]["command"]), RESULT_LIMIT)
        self.assertEqual(len(history[0]["results"][0]["content"]), RESULT_LIMIT)
        self.assertTrue(history[0]["results"][0]["truncated"])
        self.assertEqual(history[1]["results"][0]["content"], "observation")
        self.assertTrue(history[1]["results"][0]["is_error"])
        self.assertEqual(history[2]["results"], [])

    def test_images_are_explicitly_omitted(self):
        messages = [dict(type="user", message=dict(content=[dict(type="tool_result", tool_use_id="a",
                    content=[dict(type="text", text="page"), dict(type="image", source={"data": "secret base64"})])]))]
        history = action_history(self.messages[:1] + messages)
        self.assertIn("non-text observation", history[0]["results"][0]["content"])
        self.assertNotIn("base64", history[0]["results"][0]["content"])

    def test_judge_isolation_resume_and_all_failure_denominators(self):
        (ROOT / ".local").mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=ROOT / ".local") as temp:
            raw = Path(temp) / "agent.json"
            raw.write_text(json.dumps(self.messages))
            row = dict(task="t", repeat=1, arm="webjit", phase="cold", suite="omw-easy",
                       stdout=str(raw.relative_to(ROOT)), task_prompt="task", final_answer="answer",
                       completed=True, error=None, **{"pass": False})
            data, digest = evidence(row)
            verdict_path(row).write_text("previous verdict being replaced")
            response = [dict(type="system", subtype="init", model=MODEL, tools=[], mcp_servers=[]),
                        dict(type="result", subtype="success", result=json.dumps(self.verdict),
                             modelUsage={MODEL: {}}, usage={})]

            def fake(argv, **kwargs):
                self.assertFalse(verdict_path(row).exists())
                self.assertEqual(argv[argv.index("--model") + 1], MODEL)
                self.assertEqual(argv[argv.index("--tools") + 1], "")
                self.assertEqual(argv[argv.index("--setting-sources") + 1], "")
                self.assertIn("--strict-mcp-config", argv)
                self.assertIn("--bare", argv)
                self.assertNotIn("CLAUDECODE", kwargs["env"])
                self.assertNotEqual(kwargs["env"]["HOME"], str(Path.home()))
                config = Path(argv[argv.index("--mcp-config") + 1])
                self.assertEqual(json.loads(config.read_text()), {"mcpServers": {}})
                self.assertEqual(json.loads(kwargs["input"]), data)
                kwargs["stdout"].write(json.dumps(response))
                return type("Proc", (), {"returncode": 0})()

            with patch("judge.subprocess.run", side_effect=fake):
                saved = judge_one(row, data, digest)
            self.assertEqual(saved["status"], "graded")
            self.assertTrue(cached_verdict(row, digest)["verdict"]["verdict"])
            self.assertIsNone(cached_verdict(row, "changed source"))
            path = Path(temp) / "runs.jsonl"
            path.write_text(json.dumps(row) + "\n")
            with patch("judge.judge_one") as paid, contextlib.redirect_stdout(io.StringIO()):
                judge_runs(path)
                paid.assert_not_called()
            with patch("judge.judge_one", return_value=saved) as paid, contextlib.redirect_stdout(io.StringIO()):
                judge_runs(path, force=True)
                paid.assert_called_once()
            # A saved failing judgment still counts in pass and blocked denominators.
            saved["verdict"].update(verdict=False, failure_reason="Bot wall", reached_captcha=True)
            verdict_path(row).write_text(json.dumps(saved))
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                report(path)
            self.assertIn("0/1 (0%)", out.getvalue())
            self.assertIn("| webjit | cold | 1/1 | 0/1 | 0/1 |", out.getvalue())
            # Unparseable agent output is explicitly errored, never empty evidence success.
            raw.write_text("truncated")
            self.assertIn("Invalid agent transcript", evidence(row)[0]["execution_error"])
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                report(path)
            self.assertIn("| webjit | cold | 0/1 | 0/1 | 1/1 |", out.getvalue())

    def test_judge_errors_are_retryable_and_tools_fail_isolation(self):
        (ROOT / ".local").mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=ROOT / ".local") as temp:
            raw = Path(temp) / "agent.json"
            raw.write_text(json.dumps(self.messages))
            row = dict(stdout=str(raw.relative_to(ROOT)), task_prompt="task", final_answer="answer",
                       completed=True, error=None)
            data, digest = evidence(row)
            response = [dict(type="system", subtype="init", model=MODEL, tools=["Bash"]),
                        dict(type="result", subtype="success", result=json.dumps(self.verdict),
                             modelUsage={MODEL: {}})]

            def fake(argv, **kwargs):
                kwargs["stdout"].write(json.dumps(response))
                return type("Proc", (), {"returncode": 0})()

            with patch("judge.subprocess.run", side_effect=fake):
                saved = judge_one(row, data, digest)
            self.assertEqual(saved["status"], "error")
            self.assertIn("isolation", saved["error"])
            self.assertIsNone(cached_verdict(row, digest))
            verdict_path(row).write_text("truncated")
            self.assertIsNone(cached_verdict(row, digest))


if __name__ == "__main__":
    unittest.main()
