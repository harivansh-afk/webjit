"""Offline checks for the real-Chrome serialization guard and result retention."""
import json
import signal
import tempfile
import unittest
from datetime import UTC, datetime, timedelta
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import Mock, patch

import serialized_speed as guard


class SerializedSpeedTests(unittest.TestCase):
    def test_foreign_client_pauses_only_our_process_group(self):
        child = Mock(pid=123, returncode=0)
        child.poll.side_effect = [None, None, 0]
        now = datetime.now(UTC)
        with (patch.object(guard, "quiet") as quiet,
              patch.object(guard, "clients", side_effect=[[{"pid": 77, "kind": "harness"}], []]),
              patch.object(guard, "event", return_value=now),
              patch.object(guard.subprocess, "Popen", return_value=child) as launch,
              patch.object(guard.os, "killpg") as kill,
              patch.object(guard.time, "sleep")):
            pauses = guard.run_monitored(["uv", "run", "phase"], {})
        self.assertEqual(pauses, [(now, now)])
        self.assertTrue(launch.call_args.kwargs["start_new_session"])
        self.assertEqual([c.args for c in kill.call_args_list],
                         [(123, signal.SIGSTOP), (123, signal.SIGCONT)])
        self.assertEqual(quiet.call_count, 2)

    def test_only_contention_overlap_is_removed_never_a_clean_failure(self):
        now = datetime.now(UTC)
        clean = {"task": "clean-failed", "started_at": now.isoformat(),
                 "wall_s": 1, "judge_a": {"verdict": False}}
        dirty = {"task": "paused-pass", "started_at": (now + timedelta(seconds=10)).isoformat(),
                 "wall_s": 5, "judge_a": {"verdict": True}}
        with tempfile.TemporaryDirectory() as tmp, patch.object(guard, "event"):
            path = Path(tmp) / "measure.jsonl"
            path.write_text(json.dumps(clean) + "\n" + json.dumps(dirty) + "\n")
            self.assertTrue(guard.discard_contaminated(
                path, [(now + timedelta(seconds=11), now + timedelta(seconds=13))]))
            self.assertEqual([json.loads(l) for l in path.read_text().splitlines()], [clean])
            archived = json.loads((path.parent / "measure-contaminated.jsonl").read_text())
            self.assertEqual(archived["task"], "paused-pass")
            self.assertIn("contention_pauses", archived)

    def test_mcp_is_exempt_but_run_and_program_are_not(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            proc = root / "42"
            proc.mkdir()
            (proc / "cmdline").write_bytes(b"/bin/webjit\0mcp\0")
            (proc / "comm").write_text("webjit\n")
            real_path = Path
            with (patch.object(guard, "Path", side_effect=lambda p: root if str(p) == "/proc" else real_path(p)),
                  patch.object(guard.os, "getpgid", return_value=42)):
                guard.ancestors_cache = set()
                self.assertEqual(guard.clients(), [])
                for command in (b"/bin/webjit\0--profile\0run\0Goal\0", b"/bin/webjit\0--session\0speed\0program\0file\0"):
                    (proc / "cmdline").write_bytes(command)
                    self.assertEqual(guard.clients()[0]["pid"], 42)
        self.assertEqual(guard.webjit_subcommand(["webjit", "--session", "run", "mcp"]), "mcp")


if __name__ == "__main__":
    unittest.main()
