#!/usr/bin/env python3
"""Offline release acceptance. Both groups run; any failure makes exit nonzero."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import sys


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--threads', type=int, default=1)
    parser.add_argument('--binary', type=Path, help='already built conformance test executable')
    parser.add_argument('--artifacts', type=Path, default=Path('.local/acceptance'))
    args = parser.parse_args()
    if args.threads < 1:
        parser.error('--threads must be positive')
    root = Path(__file__).resolve().parents[1]
    os.chdir(root)
    artifacts = args.artifacts.resolve()
    artifacts.mkdir(parents=True, exist_ok=True)
    if args.binary:
        binary = str(args.binary.resolve())
    else:
        subprocess.run(['cargo', 'build', '--release', '--locked'], check=True)
        build = subprocess.run(['cargo', 'test', '--release', '--locked', '--test', 'conformance', '--no-run', '--message-format=json'], stdout=subprocess.PIPE, text=True, check=True)
        (artifacts / 'build.jsonl').write_text(build.stdout)
        binary = next(a['executable'] for line in build.stdout.splitlines() if (a := json.loads(line)).get('reason') == 'compiler-artifact' and a['target']['name'] == 'conformance' and a.get('executable'))
    env = os.environ.copy()
    env['RUST_TEST_NOCAPTURE'] = '0'
    summary = {}
    for name, filters in [('baseline', ['--skip', 'audit_cases::']), ('audit_regressions', ['audit_cases::'])]:
        listing = subprocess.check_output([binary, '--ignored', '--list', *filters], text=True, env=env)
        expected = {line.removesuffix(': test') for line in listing.splitlines() if line.endswith(': test')}
        command = [binary, '--ignored', f'--test-threads={args.threads}', '--color=never', *filters]
        print(f'\n{name}: {len(expected)} cases', flush=True)
        with (artifacts / f'{name}.log').open('w') as log:
            child = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, env=env)
            results = {}
            pending = None
            for line in child.stdout:
                print(line, end='', flush=True)
                log.write(line)
                match = re.match(r'^test (\S+) \.\.\. (.*)$', line)
                if match:
                    pending = match[1]
                    outcome = match[2].strip()
                else:
                    outcome = line.strip()
                # Non-panicking destructor diagnostics write directly to stderr
                # and can split libtest's serial "test name ... ok" line.
                if pending and outcome in ('ok', 'FAILED'):
                    results[pending] = 'PASS' if outcome == 'ok' else 'FAIL'
                    pending = None
            status = child.wait()
        # An abort/early exit must name all cases that never completed.
        for case in sorted(expected - results.keys()):
            results[case] = 'NOT_RUN'
        summary[name] = {'exit_status': status, 'cases': dict(sorted(results.items()))}
        print(f'\n{name} exact results:')
        for case, result in sorted(results.items()):
            print(f'{result} {case}')
    (artifacts / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
    print(f'\nArtifacts: {artifacts}')
    return int(any(group['exit_status'] != 0 or not group['cases'] or any(value != 'PASS' for value in group['cases'].values()) for group in summary.values()))


if __name__ == '__main__':
    sys.exit(main())
