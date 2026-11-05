"""Extract the first 20 completed, evidence-declaring returns in file order.

Historical traces cap the entire tool result at 4k, so this comparison cannot
recover omitted observations. Only a completed sequential DSL program establishes
that its expect statements passed; never infer passing guards from failed runs.
"""
from result_compat import loads as load_result_json
import json
import re
from pathlib import Path

source = Path('bench/results/easy83-owned-evidence-r1.judged.jsonl')
count = 0
for line in source.read_text().splitlines():
    row = load_result_json(line)
    traces = [t for t in row['trace'] if t.get('kind') == 'webjit_program']
    if not traces or not row.get('completed'):
        continue
    terminal = traces[-1]
    text = terminal.get('tool_result', '')
    program = terminal.get('program', '')
    if not text.startswith('Program completed.') or terminal.get('program_truncated'):
        continue
    requirements = list(dict.fromkeys(re.findall(r'^require (.+)$', '\n'.join(row['action_history']), re.M)))
    if not requirements:
        continue
    observed = text.partition('Values read:\n')[2]
    values, _, brief = observed.partition('\n\nFinal page brief:\n')
    reads = [(m[0], m[1]) for m in re.findall(r'^  (\w+) = (.*?)(?=^  \w+ = |\Z)', values, re.M | re.S)]
    guards = re.findall(r'^expect (.+)$', program, re.M)
    print(json.dumps(dict(task=row['task'], goal=row['task_definition']['goal'], requirements=requirements,
                         reads=reads, guards=guards, final_brief='Final page brief:\n'+brief+'\nFinal answer:\n'+row['answer'],
                         judge_b=row['judge_b']['verdict'], historical_trace_truncated=terminal.get('tool_result_truncated', False))))
    count += 1
    if count == 20:
        break
assert count == 20, count
