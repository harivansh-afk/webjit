"""Replay a failed label batch at two sizes, retaining responses and usage."""
import json
import os
import time
from pathlib import Path
import httpx
ROOT=Path(__file__).resolve().parent.parent
OUT=ROOT/'bench/results/explore'
import argparse
parser=argparse.ArgumentParser();parser.add_argument('--host',default='www.parkers.co.uk');args=parser.parse_args()
paths=sorted((Path('/tmp/webjit-explore/atlas')/args.host/'decisions').glob('batch-*.json'),key=lambda p:p.stat().st_mtime)
source=next(p for p in reversed(paths) if json.loads(p.read_text()).get('status')==503)
request=json.loads(source.read_text())['request'];questions=request['questions'];reports=[]
key=Path('/home/rathi/Documents/Git/computer-use/.openai-api-key').read_text().strip()
with httpx.Client(timeout=60) as client:
 for name,part in [('full',questions),('half-1',questions[:len(questions)//2]),('half-2',questions[len(questions)//2:])]:
  payload=dict(request,questions=part);start=time.monotonic()
  response=client.post('https://api.openai.com/v1/decisions',headers={'Authorization':'Bearer '+key},json=payload)
  report=dict(arm=name,source=str(source),status=response.status_code,questions=len(part),characters=len(json.dumps(payload)),seconds=time.monotonic()-start,response=response.json())
  reports.append(report);print({k:v for k,v in report.items() if k!='response'},flush=True)
(OUT/('label-batch-probe-'+args.host+'.json')).write_text(json.dumps(reports,indent=2))
