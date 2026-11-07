#!/usr/bin/env python3
"""Live wiring acceptance: own headless Chromium and XDG dirs, no model, raw results retained.

Cases: Discourse HTTP replay (<0.6 s) and brief hint, Wikipedia search replay plus
slot reuse, Books link-slot reuse, and the MCP stdio surface.
"""
import argparse
import hashlib
import json
import os
import shutil
import statistics
import subprocess
import time
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DISCOURSE_TASK = ("what are the 5 newest topics on meta.discourse.org right now "
                  "(newest created, not most active) and which of them have zero replies so far")
DISCOURSE = """navigate('https://meta.discourse.org/latest?order=created')
r = fetch('https://meta.discourse.org/latest.json?order=created&ascending=false')
topics = [t for t in r['json']['topic_list']['topics'] if not t.get('pinned')]
topics.sort(key=lambda t: t['created_at'], reverse=True)
done([{'title': t['title'], 'url': f"https://meta.discourse.org/t/{t['slug']}/{t['id']}", 'replies': t['posts_count']-1} for t in topics[:5]])
"""
WIKI_TASK = "Wikipedia: first paragraph of the article for search term Aardvark"
WIKI = """navigate('https://www.wikipedia.org/')
fill('searchbox Search Wikipedia', 'Aardvark', submit=True)
paragraphs = find('.mw-parser-output section > p', by='css')
for p in paragraphs[:5]:
    text = read(p)
    if len(text) > 80: done(text)
"""
BOOKS_TASK = "Books to Scrape: price of A Light in the Attic"
BOOKS = """navigate('https://books.toscrape.com/')
click(find('A Light in the Attic')[0])
done(read(find('p.price_color', by='css')[0]))
"""


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--label', required=True)
    parser.add_argument('--case', choices=['all', 'discourse', 'wikipedia', 'books', 'mcp'], default='all')
    args = parser.parse_args()
    root = REPO / '.local' / 'merge-replay' / args.label
    root.mkdir(parents=True, exist_ok=False)
    binary = root / 'webjit'
    shutil.copy2(REPO / 'target/release/webjit', binary)
    env = dict(os.environ)
    for key in ['WEBJIT_CDP', 'WEBJIT_TEST_BINARY']:
        env.pop(key, None)
    for key, directory in [('XDG_DATA_HOME', 'data'), ('XDG_STATE_HOME', 'state'), ('XDG_RUNTIME_DIR', 'run')]:
        path = root / directory
        path.mkdir()
        env[key] = str(path)
    env['WEBJIT_CHROMIUM'] = subprocess.check_output(['which', 'chromium'], text=True).strip()
    env['WEBJIT_JIT'] = '1'
    summary = {'binary_sha256': hashlib.sha256(binary.read_bytes()).hexdigest(), 'rows': [], 'seeds': [], 'checks': {}}
    counter = 0

    def cli(*command, session=None):
        nonlocal counter
        counter += 1
        start = time.monotonic()
        argv = [str(binary), '--json'] + (['--session', session] if session else []) + list(command)
        result = subprocess.run(argv, env=env, cwd=REPO, text=True, capture_output=True, timeout=120)
        wall = time.monotonic() - start
        (root / f'{counter:03d}.json').write_text(json.dumps({'command': argv[1:], 'elapsed_s': wall, 'returncode': result.returncode, 'stdout': result.stdout, 'stderr': result.stderr}, indent=2))
        return json.loads(result.stdout), wall

    def seed(case, task, program):
        path = root / f'{case}.py'
        path.write_text(program)
        result, wall = cli('do', str(path), '--task', task)
        summary['seeds'].append({'case': case, 'success': result.get('success'), 'wall_s': result.get('wall_s'), 'elapsed_s': wall, 'answer': result.get('answer', '')[:200], 'diagnostics': result.get('diagnostics'), 'text': result.get('text', '')[:600]})
        assert result.get('success'), result

    def series(case, command, expected, http=False, limit=None, session=None):
        for repeat in range(5):
            result, wall = cli(*command, session=session)
            ok = (result.get('success') is True and result.get('replayed') is True
                  and expected.lower() in result.get('answer', '').lower()
                  and (not http or result.get('replay_mode') == 'http')
                  and (limit is None or result.get('wall_s', 1e9) < limit)
                  and result.get('text', '').startswith('replayed live now (')
                  and 'unavailable' not in result.get('text', '') and 'unverified' not in result.get('text', ''))
            row = {'case': case, 'repeat': repeat + 1, 'success': ok, 'wall_s': result.get('wall_s'), 'elapsed_s': wall,
                   'replay_mode': result.get('replay_mode'), 'task_source': result.get('task_source'), 'error': result.get('error'),
                   'first_line': result.get('text', '').splitlines()[:1]}
            summary['rows'].append(row)
            print(json.dumps(row), flush=True)

    def mcp_surface():
        proc = subprocess.Popen([str(binary), 'mcp'], env=env, cwd=REPO, text=True, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        messages = [
            {'jsonrpc': '2.0', 'id': 1, 'method': 'initialize', 'params': {'protocolVersion': '2025-11-25', 'capabilities': {}, 'clientInfo': {'name': 'acceptance', 'version': '1'}}},
            {'jsonrpc': '2.0', 'method': 'notifications/initialized'},
            {'jsonrpc': '2.0', 'id': 2, 'method': 'tools/list', 'params': {}},
        ]
        out, _ = proc.communicate('\n'.join(json.dumps(m) for m in messages) + '\n', timeout=30)
        replies = {r.get('id'): r for r in (json.loads(line) for line in out.splitlines() if line.strip())}
        tools = replies[2]['result']['tools']
        descriptions = {t['name']: t['description'] for t in tools}
        check = {
            'tools': sorted(descriptions),
            'five': len(tools) == 5,
            'look_verbatim': 'verbatim' in descriptions.get('look', ''),
            'do_verbatim': 'verbatim' in descriptions.get('do', ''),
            'look_replayed': 'replayed live now' in descriptions.get('look', ''),
            'instructions_verbatim': 'verbatim' in replies[1]['result'].get('instructions', ''),
            'descriptions': descriptions,
        }
        summary['checks']['mcp'] = check
        print(json.dumps({k: v for k, v in check.items() if k != 'descriptions'}), flush=True)
        assert check['five'] and check['look_verbatim'] and check['do_verbatim'] and check['look_replayed'], check

    try:
        if args.case == 'mcp':
            mcp_surface()
            return
        cli('browser', 'start', '--headless')
        if args.case in ('all', 'discourse'):
            seed('discourse', DISCOURSE_TASK, DISCOURSE)
            series('discourse_http', ['look', 'https://meta.discourse.org/latest?order=created', '--task', DISCOURSE_TASK], 'replies', http=True, limit=0.6)
            # A new session has no remembered task, so a plain look renders the brief.
            brief, wall = cli('look', 'https://meta.discourse.org/latest?order=created', session='brief')
            text = brief.get('text', '')
            summary['checks']['discourse_brief'] = {'kind': brief.get('kind'), 'elapsed_s': wall, 'head': text.splitlines()[:4],
                                                    'top_is_functions': text.startswith('functions: ') and not text.startswith('functions: none')}
            print(json.dumps(summary['checks']['discourse_brief']), flush=True)
            # The default session remembers the task: a taskless look replays it.
            remembered, wall = cli('look', 'https://meta.discourse.org/latest?order=created')
            summary['checks']['discourse_session_task'] = {'replayed': remembered.get('replayed'), 'task_source': remembered.get('task_source'), 'wall_s': remembered.get('wall_s'), 'head': remembered.get('text', '').splitlines()[:2]}
            print(json.dumps(summary['checks']['discourse_session_task']), flush=True)
        if args.case in ('all', 'wikipedia'):
            seed('wikipedia', WIKI_TASK, WIKI)
            series('wikipedia_aardvark', ['look', 'https://www.wikipedia.org/', '--task', WIKI_TASK], 'aardvark')
            series('wikipedia_platypus', ['look', 'https://www.wikipedia.org/', '--task', WIKI_TASK.replace('Aardvark', 'Platypus')], 'platypus')
        if args.case in ('all', 'books'):
            seed('books', BOOKS_TASK, BOOKS)
            series('books_soumission', ['look', 'https://books.toscrape.com/', '--task', BOOKS_TASK.replace('A Light in the Attic', 'Soumission')], '£')
        if args.case == 'all':
            mcp_surface()
    finally:
        try:
            cli('browser', 'stop')
        finally:
            groups = {}
            for case in sorted({r['case'] for r in summary['rows']}):
                rows = [r for r in summary['rows'] if r['case'] == case]
                walls = [r['wall_s'] for r in rows if isinstance(r['wall_s'], (int, float))]
                groups[case] = {'passed': sum(r['success'] for r in rows), 'runs': len(rows), 'median_wall_s': statistics.median(walls) if walls else None, 'wall_s': walls}
            summary['groups'] = groups
            (root / 'summary.json').write_text(json.dumps(summary, indent=2))
            print(json.dumps(groups, indent=2), flush=True)
    assert all(r['success'] for r in summary['rows']), summary['groups']


if __name__ == '__main__':
    main()
