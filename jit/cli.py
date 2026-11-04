import argparse
import asyncio
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description='Compile recorded site requests into typed SDKs')
    sub = parser.add_subparsers(dest='command', required=True)
    c = sub.add_parser('ingest')
    c.add_argument('recording', type=Path)
    c.add_argument('--goal')
    c.add_argument('--cdp')
    c.add_argument('--atlas', type=Path, default=Path.home()/'.local/share/bdu/atlas')
    c = sub.add_parser('explore')
    c.add_argument('origin')
    c.add_argument('--cdp', required=True)
    c.add_argument('--goal', default='')
    c.add_argument('--atlas', type=Path, default=Path.home()/'.local/share/bdu/atlas')
    c = sub.add_parser('learn-detail')
    c.add_argument('recording', type=Path)
    c.add_argument('--goal', required=True)
    c.add_argument('--cdp', required=True)
    c = sub.add_parser('collect')
    c.add_argument('--tasks', default='../bench/omw-easy.json')
    c.add_argument('--out', default='../bench/results/recordings')
    c.add_argument('--host')
    c = sub.add_parser('collect-tasks')
    c.add_argument('--tasks', default='../bench/omw-easy.json')
    c.add_argument('--out', default='../bench/results/recordings')
    c.add_argument('--binary', default='../target/release/bdu')
    c.add_argument('--host')
    c.add_argument('--timeout', type=int, default=300)
    c.add_argument('--max-calls',type=int,default=12)
    c = sub.add_parser('compile')
    c.add_argument('recordings', type=Path)
    c.add_argument('--out', type=Path, default=Path('../bench/results/atlas'))
    c.add_argument('--atlas', type=Path, default=Path.home()/'.local/share/bdu/atlas')
    c.add_argument('--host')
    c.add_argument('--target', choices=['python','monty'], default='python')
    c = sub.add_parser('evaluate')
    c.add_argument('--root', type=Path, default=Path(__file__).resolve().parent.parent)
    c = sub.add_parser('answer')
    c.add_argument('--goal', required=True)
    c.add_argument('--site', required=True)
    c.add_argument('--cdp', default='http://127.0.0.1:19226')
    c.add_argument('--phrase', action='store_true')
    c.add_argument('--atlas', type=Path, default=Path.home()/'.local/share/bdu/atlas')
    c.add_argument('--binary', type=Path, default=Path('/home/rathi/Documents/Git/browser-dom-use/target/release/bdu'))
    c.add_argument('--audit', type=Path)
    c.add_argument('--session')
    c.add_argument('--timeout', type=float, default=40)
    c.add_argument('--accepted-only', action='store_true')
    c = sub.add_parser('phrase')
    c.add_argument('--input', required=True, type=Path)
    c.add_argument('--timeout', type=float, default=30)
    c = sub.add_parser('report')
    c.add_argument('--root', type=Path, default=Path(__file__).resolve().parent.parent)
    args = parser.parse_args()
    if args.command == 'ingest':
        from .ingest import ingest
        import os, re, json
        try:
            ingest(args.recording, args.atlas)
            if args.goal and args.cdp and os.environ.get('BDU_EXPLORE') != '0' and os.environ.get('BDU_EXPLORE_INLINE') != '1':
                from .explore import explore
                match = re.search(r'https?://[^\s]+', args.goal)
                if match: explore(match[0], args.cdp, args.atlas, args.goal)
        finally:
            args.recording.with_name('worker-done.json').write_text(json.dumps({'finished': True}))
    elif args.command == 'explore':
        import json
        from .explore import explore
        import contextlib, sys
        with contextlib.redirect_stdout(sys.stderr):
            report = explore(args.origin, args.cdp, args.atlas, args.goal)
        print(json.dumps(report))
    elif args.command == 'learn-detail':
        from .detail_capture import capture
        asyncio.run(capture(args.recording, args.goal, args.cdp))
    elif args.command == 'collect':
        from .collect import collect
        asyncio.run(collect(args.tasks, args.out, args.host))
    elif args.command == 'collect-tasks':
        from .task_collect import collect_tasks
        asyncio.run(collect_tasks(args.tasks,args.out,args.binary,args.host,args.timeout,args.max_calls))
    elif args.command == 'evaluate':
        from .answerability import run
        run(args.root)
    elif args.command == 'answer':
        import json
        from .live import LiveAnswer
        print(json.dumps(asyncio.run(LiveAnswer(args.goal,args.site,args.cdp,args.atlas,args.binary,args.phrase,args.audit,session=args.session,timeout=args.timeout,accepted_only=args.accepted_only).run()),ensure_ascii=False))
    elif args.command == 'phrase':
        import json
        from .live import phrase_saved
        print(json.dumps(asyncio.run(phrase_saved(args.input,args.timeout)),ensure_ascii=False))
    elif args.command == 'report':
        if (args.root/'bench/results/answerability-summary.json').exists():
            from .answerability import render_report
            render_report(args.root)
        else:
            from .reporting_v2 import run_report
            if run_report(args.root):raise SystemExit(1)
    else:
        from .pipeline import compile_all
        compile_all(args.recordings, args.out, args.atlas, args.host, args.target)
