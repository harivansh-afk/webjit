"""Hermetic checks of release reporting, including abnormal test-process exits."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


class Reporting(unittest.TestCase):
    def run_fixture(self, abort, interleaved=False):
        (ROOT / '.local').mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=ROOT / '.local') as directory:
            root = Path(directory)
            binary = root / 'fake-conformance'
            binary.write_text(f'''#!{sys.executable}
import os, signal, sys
is_audit = '--skip' not in sys.argv
case = 'audit_cases::regression' if is_audit else 'baseline'
if '--list' in sys.argv:
    print(case + ': test')
elif not is_audit and {abort!r}:
    os.kill(os.getpid(), signal.SIGKILL)
else:
    if {interleaved!r}:
        print('test ' + case + ' ... cleanup diagnostic')
        print('FAILED' if is_audit else 'ok')
    else:
        print('test ' + case + ' ... ' + ('FAILED' if is_audit else 'ok'))
    sys.exit(101 if is_audit else 0)
''')
            binary.chmod(0o700)
            out = subprocess.run([sys.executable, str(ROOT / 'tests/conformance.py'), '--binary', str(binary), '--artifacts', str(root / 'reports')], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, timeout=20)
            self.assertEqual(out.returncode, 1, out.stderr)
            summary = json.loads((root / 'reports/summary.json').read_text())
            self.assertEqual(summary['baseline']['cases']['baseline'], 'NOT_RUN' if abort else 'PASS')
            self.assertEqual(summary['baseline']['exit_status'], -9 if abort else 0)
            self.assertEqual(summary['audit_regressions']['cases']['audit_cases::regression'], 'FAIL')
            self.assertEqual(summary['audit_regressions']['exit_status'], 101)

    def test_red_audit_is_separate_and_fails_run(self):
        self.run_fixture(False)

    def test_cleanup_diagnostic_can_split_serial_status_line(self):
        self.run_fixture(False, interleaved=True)

    def test_aborted_group_names_unfinished_cases_and_runs_sibling_group(self):
        self.run_fixture(True)


if __name__ == '__main__':
    unittest.main()
