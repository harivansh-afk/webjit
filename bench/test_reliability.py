#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Hermetic reliability report, gate, transcript and preparation regressions."""

import contextlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import reliability as r


def plan(mode="run", repeats=5):
    return dict(mode=mode, repeats=repeats, tasks=[dict(id=str(i)) for i in range(10)],
                arms=["webjit", "agent-browser"], parallel=2, model="sonnet",
                backfill_method="emulated: webjit look <root>")


def rows(p):
    return [dict(task=t["id"], repeat=n, arm=a,
                 phase="cold-after-backfill" if p["mode"] == "backfill" and a == "webjit" else "cold",
                 **{"pass": True}, wall_seconds=n * (1 if a == "webjit" else 2),
                 input_tokens=10, output_tokens=20, cache_read_input_tokens=30,
                 cache_creation_input_tokens=40, error=None, deopts=0 if a == "webjit" else None)
            for t in p["tasks"] for n in range(1, p["repeats"] + 1) for a in p["arms"]]


class Reports(unittest.TestCase):
    def test_medians_p90_cache_and_ratios(self):
        p = plan()
        data = rows(p)
        for row in data:
            if row["arm"] == "agent-browser":
                row["input_tokens"] = 110
        result = r.analyze(data, p)
        g = result["groups"]["0", "webjit"]
        self.assertEqual((g["passes"], g["wall"], g["p90"], g["tokens"]), (5, 3, 5, 100))
        self.assertEqual(r.ratio(result["totals"]["webjit"]["wall"], result["totals"]["agent-browser"]["wall"]), .5)
        self.assertEqual(r.ratio(result["totals"]["webjit"]["tokens"], result["totals"]["agent-browser"]["tokens"]), .5)
        self.assertTrue(result["gate"])
        self.assertEqual(r.percentile90(list(range(1, 11))), 9)

    def test_missing_failure_error_and_duplicate_fail_closed(self):
        p = plan()
        data = rows(p)
        result = r.analyze(data[1:], p)
        self.assertEqual(result["missing"], 1)
        self.assertFalse(result["gate"])
        self.assertEqual(result["totals"]["webjit"]["all_pass"], 9)
        baseline_missing = r.analyze(data[:-1], p)
        self.assertEqual(baseline_missing["totals"]["webjit"]["passes"], 50)
        self.assertFalse(baseline_missing["gate"])
        data[0]["pass"] = False
        self.assertEqual(r.analyze(data, p)["totals"]["webjit"]["passes"], 49)
        self.assertEqual(r.analyze(data, p)["groups"]["0", "webjit"]["wall"], 3)
        data[0]["pass"] = True
        data[0]["error"] = "model isolation failure"
        self.assertFalse(r.analyze(data, p)["gate"])
        with self.assertRaisesRegex(ValueError, "Duplicate"):
            r.analyze(data + [data[0]], p)
        with self.assertRaisesRegex(ValueError, "outside"):
            r.analyze([dict(data[0], repeat=6)], p)
        self.assertFalse(r.analyze([], p)["gate"])
        self.assertFalse(r.analyze([], dict(p,tasks=[]))["gate"])
        # A cheap one-repeat smoke run cannot accidentally open the 50/50 gate.
        smoke = plan(repeats=1)
        self.assertFalse(r.analyze(rows(smoke), smoke)["gate"])

    def test_unavailable_metrics_are_not_zero(self):
        p = plan()
        data = rows(p)
        for row in data:
            row.pop("output_tokens")
            row.pop("wall_seconds")
        g = r.analyze(data, p)["groups"]["0", "webjit"]
        self.assertIsNone(g["tokens"])
        self.assertIsNone(g["wall"])
        self.assertIsNone(g["p90"])
        self.assertIsNone(r.ratio(None, 1))
        self.assertIsNone(r.ratio(1, 0))
        self.assertEqual(r.fmt(None), "—")

    def test_report_prints_all_tasks_even_without_rows(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "sample.jsonl"
            path.with_suffix("").mkdir()
            (path.with_suffix("") / "manifest.json").write_text(json.dumps(plan()))
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                self.assertFalse(r.report(path))
            self.assertIn("webjit all-pass tasks 0/10; overall pass 0/50", out.getvalue())
            self.assertIn("missing runs: 100", out.getvalue())
            self.assertIn("| 9 | 0/5", out.getvalue())

    def test_backfill_first_task_and_preparation_failure(self):
        p = plan("backfill", 1)
        p["tasks"] = p["tasks"][:6]
        data = rows(p)
        self.assertTrue(r.analyze(data, p)["gate"])
        self.assertEqual(r.analyze(data, p)["planned"], 6)
        data[0]["backfill_error"] = "root unavailable"
        self.assertFalse(r.analyze(data, p)["gate"])
        data[0]["phase"] = "warm"
        with self.assertRaisesRegex(ValueError, "outside"):
            r.analyze(data, p)

    def test_deopts_counts_results_only(self):
        transcript = [dict(type="assistant", message=dict(content=[dict(type="text", text='{"deopts": 20}'),
                        dict(type="tool_use", input={"deopts": 30})])),
                      dict(type="user", message=dict(content=[dict(type="tool_result", content=[
                          dict(type="text", text=json.dumps(dict(deopts=1, other="error"))),
                          dict(type="text", text=json.dumps(dict(deopts=2)))] )]))]
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "raw.json"
            path.write_text(json.dumps(transcript))
            self.assertEqual(r.deopts(path), 3)
            transcript.append(dict(type="user", message=dict(content=[
                dict(type="tool_result", content="DEOPT at step 1: readiness failed"),
                dict(type="tool_result", content=[dict(type="text", text="DEOPT at step 2: bad selector")])])))
            path.write_text(json.dumps(transcript))
            self.assertEqual(r.deopts(path), 5)
            path.write_text("truncated")
            self.assertIsNone(r.deopts(path))
            path.write_text("{}")
            self.assertIsNone(r.deopts(path))

    def test_task_cohort_and_census_evidence(self):
        tasks = json.loads((r.ROOT / "bench/reliability-tasks.json").read_text())
        census = {row["id"]: row for row in r.measure.read_rows(r.ROOT / "bench/results/census/sites.jsonl")}
        self.assertEqual(len(tasks), 10)
        self.assertEqual(len({t["id"] for t in tasks}), 10)
        self.assertEqual(sum(t["backfill"] for t in tasks), 6)
        self.assertEqual(sum(t["source"].startswith("new:") for t in tasks), 5)
        for task in tasks:
            self.assertTrue(task["expect"])
            self.assertEqual(census[task["census_id"]]["load_status"], "loaded")

    def test_resume_keeps_terminal_failures_and_rejects_plan_changes(self):
        (r.ROOT / ".local").mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=r.ROOT / ".local") as temp:
            root = Path(temp)
            (root / "bench").mkdir()
            tasks = [dict(id=str(n), goal="read", expect=["ok"], backfill=False) for n in range(10)]
            (root / "bench/reliability-tasks.json").write_text(json.dumps(tasks))
            binary = root / "release"
            binary.write_text("frozen binary")
            args = r.argparse.Namespace(command="run", arms="webjit,agent-browser", repeats=5,
                model="sonnet", parallel=2, label="resume", dry_run=False, phase="cold", keep_data=False, warm_from=None)

            def fake(task, repeat, arm, phase, state, artifacts, manifest):
                raw = artifacts / f"{task['id']}-{repeat}-{arm}.json"
                raw.write_text("[]")
                return dict(task=task["id"], repeat=repeat, arm=arm, phase=phase,
                    stdout=str(raw.relative_to(root)), wall_seconds=1, error=None,
                    **{"pass": not (task["id"] == "0" and repeat == 1 and arm == "webjit")},
                    **{field: 10 for field in r.TOKEN_FIELDS})

            with patch.object(r, "ROOT", root), patch.object(r.measure, "WEBJIT", binary), \
                    patch.object(r.measure, "command", return_value="version"), \
                    patch.object(r.measure, "arm_guidance", return_value="guidance"), \
                    patch.object(r.shutil, "which", return_value="/stock/chromium"), \
                    patch.object(r.measure, "run_one", side_effect=fake) as runner, \
                    contextlib.redirect_stdout(io.StringIO()):
                self.assertFalse(r.run(args))
                self.assertEqual(runner.call_count, 100)
                # A recorded failure is terminal, not silently replaced on resume.
                self.assertFalse(r.run(args))
                self.assertEqual(runner.call_count, 100)
                args.model = "different-model"
                with self.assertRaisesRegex(ValueError, "Plan, versions"):
                    r.run(args)

    def test_preparation_timeout_retains_output_and_stops_browser(self):
        (r.ROOT / ".local").mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=r.ROOT / ".local") as temp:
            base = Path(temp)
            artifacts = base / "artifacts"
            artifacts.mkdir()
            error = r.subprocess.TimeoutExpired(["webjit", "look"], 180,
                output=b"partial root observation", stderr=b"readiness wait")
            with patch.object(r.subprocess, "run", side_effect=error), \
                    patch.object(r.measure, "command") as stop:
                failure, artifact = r.prepare(dict(id="site", root="https://example.org/"),
                    base / "state", artifacts, dict(webjit_binary="/owned/webjit",
                    chromium="/stock/chromium", backfill_method="emulated"))
            self.assertIn("timed out", failure)
            saved = json.loads((r.ROOT / artifact).read_text())
            self.assertEqual(saved["stdout"], "partial root observation")
            self.assertEqual(saved["stderr"], "readiness wait")
            stop.assert_called_once()

    def test_preparation_is_root_only_and_private(self):
        (r.ROOT / ".local").mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=r.ROOT / ".local") as temp:
            base = Path(temp)
            artifacts = base / "artifacts"
            artifacts.mkdir()
            state = base / "state"
            task = dict(id="site", root="https://example.org/")
            manifest = dict(webjit_binary="/owned/webjit", chromium="/stock/chromium",
                            backfill_method="emulated: webjit look <root>")
            completed = r.subprocess.CompletedProcess([], 0, stdout="looked", stderr="")
            with patch.object(r.subprocess, "run", return_value=completed) as run, patch.object(r.measure, "command") as stop:
                error, artifact = r.prepare(task, state, artifacts, manifest)
            self.assertIsNone(error)
            self.assertEqual(run.call_args.args[0], ["/owned/webjit", "look", "https://example.org/"])
            env = run.call_args.kwargs["env"]
            self.assertEqual(env["XDG_DATA_HOME"], str(state / "site/1/webjit/data"))
            self.assertFalse(any(k.endswith(("API_KEY", "AUTH_TOKEN")) for k in env))
            self.assertEqual(stop.call_args.args[0], ["/owned/webjit", "browser", "stop"])
            self.assertEqual(json.loads((r.ROOT / artifact).read_text())["root"], task["root"])


if __name__ == "__main__":
    unittest.main()
