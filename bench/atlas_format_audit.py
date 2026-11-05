"""Audit whether measured records exercised the post-measurement format fix."""
import json
import re
from pathlib import Path
from urllib.parse import urlsplit, parse_qs
from jit.template import response_value

ROOT = Path(__file__).resolve().parent.parent
ATLAS = Path('/tmp/webjit-atlas-every-run/atlas')


def main():
    checked = 0
    mismatches = []
    ineligible = 0
    for metadata in sorted(ATLAS.glob('*/endpoints.json')):
        endpoints = json.loads(metadata.read_text())
        routes = [(e, re.compile(re.sub(r'\\\{[^}]+\\\}', '([^/]+)', re.escape(e['template'].split('?')[0]))),
                   {p['name'] for p in e['params'] if p['location'] == 'query'}) for e in endpoints]
        for recording in sorted(metadata.parent.glob('recordings/*.jsonl')):
            for number, line in enumerate(recording.open(), 1):
                row = json.loads(line)
                if not 200 <= row['response'].get('status', 0) < 300:
                    continue
                request = row['request']
                url = urlsplit(request['url'])
                for e, pattern, query in routes:
                    if (request['method'] == e['method'] and f'{url.scheme}://{url.netloc}' == e['origin']
                        and pattern.fullmatch(url.path) and set(parse_qs(url.query, keep_blank_values=True)) == query
                        and request.get('post_data') == e.get('body')):
                        checked += 1
                        fmt = 'html-lift' if request.get('resource_type') in ('Document','XHR','Fetch') and 'html' in row['response'].get('mime','') else 'json'
                        if fmt != e.get('response_format', 'json'):
                            if response_value(row) is None:
                                ineligible += 1
                                break
                            mismatches.append(dict(recording=str(recording.relative_to(ATLAS)), line=number,
                                                   endpoint=e['id'], recorded_format=fmt, endpoint_format=e.get('response_format')))
                        break
    result = dict(checked_routes=checked, mismatches=mismatches, ineligible_bodyless_format_matches=ineligible,
                  method='Replay the old first-match route predicate against retained successful-response records and final atlas metadata; check response_value eligibility for format mismatches. No relabelling or task reruns.')
    (ROOT/'bench/results/atlas-every-run/format-audit.json').write_text(json.dumps(result, indent=2))
    print(dict(checked_routes=checked, mismatches=len(mismatches)))


if __name__ == '__main__':
    main()
