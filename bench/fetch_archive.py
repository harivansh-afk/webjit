"""Retain compact request-correlated diagnostics without page bodies or unrelated traffic."""
import gzip
import json
import shutil
from pathlib import Path
from urllib.parse import urlsplit
from fetch_causes import OUT, clean_url

def main():
    private=Path('/tmp/webjit-fetch-fix/raw-diagnostics');private.mkdir(parents=True,exist_ok=True)
    for path in sorted(OUT.glob('*.jsonl')):
        if path.stem not in ['before','before-recorded-page','step2','native-initial','native-final']:continue
        rows=[]
        for line in path.read_text().splitlines():
            row=json.loads(line);examples=row['examples'];hosts={urlsplit(q['url']).netloc for q in examples};paths={urlsplit(q['url']).path for q in examples}
            def relevant(e):return e['method']=='Network.requestWillBeSent' and urlsplit(e['params']['request']['url']).netloc in hosts and urlsplit(e['params']['request']['url']).path in paths
            ids={e['params']['requestId'] for e in row['events'] if relevant(e)}
            row['events']=[e for e in row['events'] if e['params'].get('requestId') in ids or (e['method']=='Log.entryAdded' and (e['params']['entry'].get('networkRequestId') in ids or any(q['url'] in e['params']['entry'].get('text','') for q in examples)))]
            row['result']={k:row['result'][k] for k in ['success','sdk_events','error'] if k in row['result']}
            row['page_url']=clean_url(row['page_url'])
            for e in row['events']:
                if 'request' in e['params']:
                    e['params']['request']['url']=clean_url(e['params']['request']['url']);e['params']['request'].pop('postData',None)
            for q in row['examples']:q['url']=clean_url(q['url']);q.pop('post_data',None)
            rows.append(row)
        with gzip.open(str(path)+'.gz','wt') as stream:
            for row in rows:stream.write(json.dumps(row)+'\n')
        shutil.move(path,private/path.name)
        print(path.name,len(rows))
if __name__=='__main__':main()
