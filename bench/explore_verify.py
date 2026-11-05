"""Verify retained experiment provenance and report incomplete phases explicitly."""
import hashlib
import json
import socket
import subprocess
from pathlib import Path
from atlas_report import read

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / 'bench/results/explore'
PHASES = ['repeat-1', 'repeat-2', 'repeat-3', 'heldout-1', 'heldout-2', 'novel-1', 'novel-2']


def main():
    report = {'phases': {}}
    manifests = []
    for phase in PHASES:
        task_file = ROOT / 'bench/omw-easy.json' if phase.startswith('repeat') else ROOT / 'bench/results/atlas-every-run/heldout-tasks.json' if phase.startswith('heldout') else OUT / 'novel-tasks.json'
        tasks = {t['id']: t for t in json.loads(task_file.read_text())}
        raw = read(OUT / (phase + '.jsonl'))
        judged = read(OUT / (phase + '.judged.jsonl'))
        ids = [r['task'] for r in raw]
        assert len(ids) == len(set(ids)) and set(ids) <= tasks.keys()
        assert len(judged) == len({r['task'] for r in judged})
        assert {r['task'] for r in judged} <= set(ids)
        by_id = {r['task']: r for r in raw}
        for row in raw + judged:
            assert row['task_sha256'] == hashlib.sha256(json.dumps(tasks[row['task']], sort_keys=True).encode()).hexdigest()
            assert row['model'] == 'claude-sonnet-5-5'
        for row in judged:
            for field in ('answer', 'wall_s', 'warm_accepted', 'task_sha256'):
                assert row.get(field) == by_id[row['task']].get(field)
        report['phases'][phase] = dict(assigned=len(tasks), executed=len(raw), judged=len(judged),
            complete=len(raw) == len(tasks) == len(judged),
            judgment_errors=[r['task'] for r in judged if any(not isinstance(r.get(j, {}).get('verdict'), bool) or r.get(j, {}).get('status') == 'ungraded' for j in ('judge_a', 'judge_b'))])
        path = OUT / (phase + '-manifest.json')
        if path.exists(): manifests.append((phase, json.loads(path.read_text())))
    report['same_binary_all_phases'] = len({m['binary_sha256'] for _, m in manifests}) == 1
    report['same_runtime_all_warm_phases'] = len({json.dumps(m['jit_manifest'], sort_keys=True) for p, m in manifests if p != 'repeat-1'}) == 1
    assert report['same_binary_all_phases'] and report['same_runtime_all_warm_phases']
    current={str(p.relative_to(ROOT)):hashlib.sha256(p.read_bytes()).hexdigest() for p in (ROOT/'jit').glob('*.py')}
    report['current_runtime_matches_measured_warm_runtime']=all(m['jit_manifest']==current for p,m in manifests if p!='repeat-1')
    report['harness_and_judges_unchanged']=subprocess.run(['git','diff','--quiet','main','--','bench/harness.py','bench/judge.py','bench/jit_judge_stream.py'],cwd=ROOT).returncode==0
    assert report['current_runtime_matches_measured_warm_runtime'] and report['harness_and_judges_unchanged']
    report['main_revision'] = subprocess.check_output(['git', 'rev-parse', 'main'], cwd=ROOT, text=True).strip()
    assert report['main_revision'] == '71308a100cb935460afa4a71c4987f1cb32f8c00'
    with socket.socket() as sock:
        sock.settimeout(1)
        report['scratch_port_closed'] = sock.connect_ex(('127.0.0.1', 19234)) != 0
    report['pending_workers'] = [str(p.parent) for p in Path('/tmp/webjit-explore/data/webjit/runs').glob('*/atlas.log') if not p.with_name('worker-done.json').exists()]
    bounds = []
    for path in Path('/tmp/webjit-explore/atlas').glob('*/explore.json'):
        marker = json.loads(path.read_text())
        successful = 0
        for capture in path.parent.glob('exploration/*/requests.jsonl'):
            successful += sum(r['request']['resource_type'] == 'Document' and 200 <= r['response'].get('status', 0) < 300 for r in read(capture))
        bounds.append(dict(site=path.parent.name, charged=marker['pages_loaded'], successful_document_responses=successful, crawl_and_cleanup_s=marker['seconds']))
    report['exploration_bounds'] = bounds
    report['page_bound_violations'] = [r for r in bounds if r['charged'] > 25 or r['successful_document_responses'] > 25]
    report['artifact_sha256'] = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in OUT.iterdir() if p.is_file() and p.name != 'verification.json' and p.suffix in ('.json', '.jsonl', '.gz')}
    (OUT / 'verification.json').write_text(json.dumps(report, indent=2))
    print(json.dumps({k: v for k, v in report.items() if k not in ('artifact_sha256', 'exploration_bounds')}, indent=2))


if __name__ == '__main__':
    main()
