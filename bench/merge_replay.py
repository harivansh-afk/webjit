#!/usr/bin/env python3
"""Live wiring merge acceptance. Own Chrome/XDG, no models, retained raw results."""
import argparse
import hashlib
import json
import os
import shutil
from pathlib import Path
import subprocess
import time

REPO = Path(__file__).resolve().parent.parent

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--label', required=True)
    parser.add_argument('--case', choices=['all', 'discourse', 'wikipedia', 'books'], default='all')
    args = parser.parse_args()
    root = REPO / '.local' / 'merge-replay' / args.label
    root.mkdir(parents=True, exist_ok=False)
    binary = root / 'webjit'
    shutil.copy2(REPO / 'target/release/webjit', binary)
    env = dict(os.environ)
    for key in ['WEBJIT_CDP', 'WEBJIT_TEST_BINARY']:
        env.pop(key, None)
    for key, directory in [('XDG_DATA_HOME','data'), ('XDG_STATE_HOME','state'), ('XDG_RUNTIME_DIR','run')]:
        path = root / directory
        path.mkdir()
        env[key] = str(path)
    env['WEBJIT_CHROMIUM'] = subprocess.check_output(['which','chromium'],text=True).strip()
    env['WEBJIT_JIT'] = '1'
    summary = {'binary_sha256':hashlib.sha256(binary.read_bytes()).hexdigest(), 'rows':[], 'seeds':[]}
    counter = 0
    def cli(*command):
        nonlocal counter
        counter += 1
        start = time.monotonic()
        result = subprocess.run([str(binary),'--json',*command],env=env,cwd=REPO,text=True,capture_output=True,timeout=100)
        wall = time.monotonic()-start
        (root/f'{counter:03d}.json').write_text(json.dumps({'command':command,'elapsed_s':wall,'returncode':result.returncode,'stdout':result.stdout,'stderr':result.stderr},indent=2))
        value=json.loads(result.stdout)
        return value,wall
    def seed(case, task, program):
        path=root/f'{case}.py';path.write_text(program)
        result,wall=cli('do',str(path),'--task',task)
        summary['seeds'].append({'case':case,'success':result.get('success'),'wall_s':result.get('wall_s'),'elapsed_s':wall,'diagnostics':result.get('diagnostics')})
        assert result.get('success') and result.get('saved'), result
    def series(case, command, expected, http=False):
        rows=[]
        for repeat in range(5):
            result,wall=cli(*command)
            ok=(result.get('success') is True and result.get('replayed') is True and expected in result.get('answer','') and (not http or result.get('replay_mode')=='http'))
            row={'case':case,'repeat':repeat+1,'success':ok,'wall_s':result.get('wall_s'),'elapsed_s':wall,'replay_mode':result.get('replay_mode'),'error':result.get('error'), 'timing_passed':not http or (result.get('wall_s',float('inf'))<0.6 and wall<0.6)}
            rows.append(row);summary['rows'].append(row)
            print(json.dumps(row),flush=True)
        return rows
    try:
        cli('browser','start','--headless')
        if args.case in ('all','discourse'):
            task='what are the 5 newest topics on meta.discourse.org right now and which have zero replies'
            source=(REPO/'crates/program/tests/fixtures/fetch_topics.py').read_text().replace('done(out)',"done(out,save='discourse_topics')")
            seed('discourse',task,source)
            series('discourse_http',['look','https://meta.discourse.org/latest?order=created','--task',task],'replies',True)
        if args.case in ('all','wikipedia'):
            task='Search Wikipedia for Aardvark and report the opening paragraph'
            source="navigate('https://www.wikipedia.org/')\nfill('searchbox Search Wikipedia','Aardvark',submit=True)\nparagraphs=find('.mw-parser-output section > p',by='css')\nfor p in paragraphs[:5]:\n    text=read(p)\n    if len(text)>80: done(text,save='wiki_intro')\n"
            seed('wikipedia',task,source)
            series('wikipedia_aardvark',['look','https://www.wikipedia.org/','--task',task],'aardvark')
            series('wikipedia_platypus',['run','wiki_intro','--params','{"p1":"Platypus"}'],'platypus')
        if args.case in ('all','books'):
            task='Read A Light in the Attic book details'
            source="navigate('https://books.toscrape.com/')\nclick(find('A Light in the Attic')[0])\ndone(read(find('.product_main',by='css')[0]),save='book_details')\n"
            seed('books',task,source)
            series('books_soumission',['run','book_details','--params','{"p1":"Soumission"}'],'Soumission')
    finally:
        try: cli('browser','stop')
        finally:
            summary['groups']={case:{'passed':sum(r['success'] and r['timing_passed'] for r in summary['rows'] if r['case']==case),'wall_s':[r['wall_s'] for r in summary['rows'] if r['case']==case]} for case in sorted({r['case'] for r in summary['rows']})}
            (root/'summary.json').write_text(json.dumps(summary,indent=2))
    assert all(r['success'] for r in summary['rows']), summary['groups']
    for row in summary['rows']:
        if row['case']=='discourse_http': assert row['timing_passed'],row
    print(json.dumps(summary['groups'],indent=2))

if __name__=='__main__': main()
