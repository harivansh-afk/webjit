"""Count terminal deopts once per executed program; preserve reasons for audit."""
import argparse
import collections
import hashlib
import json
import re
from pathlib import Path

CLASSES = ('obscured', 'offscreen', 'role mismatch', 'stale/invalid node', 'not found', 'timeout', 'other')

def classify(reason, feedback=''):
    s = reason.lower()
    if 'obscur' in s: return 'obscured'
    if any(x in s for x in ('offscreen', 'no box', 'visible content quad')): return 'offscreen'
    if any(x in s for x in ('invaliddomnode', 'dom.resolvenode', 'no longer on the page', 'stale', 'is now <')): return 'stale/invalid node'
    # Only call a lookup a role mismatch when the returned observation supplies
    # the same label under a different role. Absence alone is not evidence.
    m = re.search(r'no element matches (\w+) "([^"]+)"', reason)
    if m and m[2]:
        for role, label in re.findall(r'e\d+ (\w+) "([^"]+)"', feedback):
            if label.casefold() == m[2].casefold() and role != m[1]:
                return 'role mismatch'
    if any(x in s for x in ('timed out', 'timeout')): return 'timeout'
    if any(x in s for x in ('no element matches', 'not found', ' absent', 'nosuchoption')): return 'not found'
    return 'other'

def audit(path):
    rows = [json.loads(s) for s in path.read_text().splitlines() if s.strip()]
    counts = collections.Counter({c: 0 for c in CLASSES})
    errors = collections.Counter({c: 0 for c in CLASSES})
    events = []
    task_errors = []
    for row in rows:
        if row.get('error'):
            task_errors.append(dict(task=row['task'], category=classify(row['error']), reason=row['error']))
        for t in row.get('trace', []):
            feedback = t.get('tool_result') or ''
            reason = feedback.splitlines()[0] if feedback else ''
            if not reason.startswith('DEOPT'): continue
            cls = classify(reason, feedback)
            # Contract/planner termination failures remain deopts, not executor errors.
            executor = bool(re.search(r'LookupError|RuntimeError|AssertionError|RegexError|TypeError|NameError|ValueError|TimeoutError|click had no effect|ref e\d+ is now', reason))
            counts[cls] += 1
            if executor: errors[cls] += 1
            events.append(dict(task=row['task'], call=t.get('call'), category=cls,
                               executor_error=executor, reason=reason,
                               observation_truncated=t.get('tool_result_truncated', False)))
    return dict(source=str(path), sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                tasks=len(rows), deopts=dict(counts), executor_errors=dict(errors), task_errors=task_errors, events=events)

if __name__ == '__main__':
    p = argparse.ArgumentParser()
    p.add_argument('paths', nargs='+', type=Path)
    p.add_argument('--out', type=Path, required=True)
    a = p.parse_args()
    results = [audit(path) for path in a.paths]
    a.out.write_text(json.dumps(results, indent=2)+'\n')
    for r in results:
        print(r['source'], r['tasks'], 'tasks')
        print('deopts', r['deopts'])
        print('executor', r['executor_errors'])
