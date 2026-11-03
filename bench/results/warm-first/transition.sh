#!/bin/sh
set -eu
cd /home/rathi/Documents/Git/browser-dom-use/.worktrees/warm-first
while [ "$(wc -l < bench/results/warm-first/off.jsonl)" -lt 83 ]; do sleep 5; done
uv run --no-project python - <<'PY'
import json,pathlib
r=[json.loads(l) for l in pathlib.Path('bench/results/warm-first/off.jsonl').read_text().splitlines()]
assert len(r)==83 and len({x['task'] for x in r})==83
assert all(x.get('bdu',{}).get('sdk_invoked',0)==0 for x in r)
assert all(not x.get('warm_attempted') for x in r)
print('CONTROL COMPLETE; zero SDK calls in all 83 rows',flush=True)
PY
cargo test --workspace --lib > /tmp/warm-workspace-tests.log 2>&1
cargo test -p bdu --bin bdu > /tmp/warm-cli-tests.log 2>&1
cargo build --release -p bdu > /tmp/warm-build.log 2>&1
BDU_BASELINE_BIN=/home/rathi/Documents/Git/browser-dom-use/target/release/bdu BDU_CANDIDATE_BIN="$PWD/target/release/bdu" BDU_REGRESSION_REPORT="$PWD/bench/results/warm-first/main-equivalence.json" uv run --no-project python -m unittest discover -s bench -p test_warm_off.py > /tmp/warm-main-equivalence.log 2>&1
BDU_BASELINE_BIN=/tmp/bdu-warm-first/control-bdu BDU_CANDIDATE_BIN="$PWD/target/release/bdu" BDU_REGRESSION_REPORT="$PWD/bench/results/warm-first/control-equivalence.json" uv run --no-project python -m unittest discover -s bench -p test_warm_off.py > /tmp/warm-control-equivalence.log 2>&1
uv run --no-project python - <<'PY'
import hashlib,json,pathlib,subprocess
p=pathlib.Path('bench/results/warm-first/runtime-provenance.json')
p.write_text(json.dumps({'control_runtime_commit':'8fe5adf','candidate_runtime_commit':'df3ddad','source_commit_at_build':subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip(),'control_sha256':hashlib.sha256(pathlib.Path('/tmp/bdu-warm-first/control-bdu').read_bytes()).hexdigest(),'candidate_sha256':hashlib.sha256(pathlib.Path('target/release/bdu').read_bytes()).hexdigest(),'runtime_delta':'Restore application/json for serialized SDK bodies; control made zero SDK calls.'},indent=2)+'\n')
PY
echo 'TESTS AND EQUIVALENCE PASS; releasing warm arm'
kill -CONT "$(cat /tmp/bdu-warm-first/paused-measure.pid)"
