#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# ///
"""Finish native build acceptance and deadline-gated fused build without model runs."""
import datetime as dt
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile
import time

ROOT=Path(__file__).resolve().parent.parent
RESULTS=ROOT/'chromium/results'
DEADLINE=dt.datetime(2026,11,3,5,30,tzinfo=dt.UTC)


def now(): return dt.datetime.now(dt.UTC).isoformat()


def save(path,value): path.write_text(json.dumps(value,indent=2)+'\n')


def run(command,log,env=None,timeout=180):
    with open(log,'ab',buffering=0) as output:
        result=subprocess.run(command,env=env,stdout=output,stderr=subprocess.STDOUT,timeout=timeout)
    if result.returncode: raise RuntimeError(f"exit {result.returncode}: {' '.join(command)}; log {log}")


def wait_build(prefix):
    path=Path(prefix+'.exit')
    while not path.exists(): time.sleep(10)
    return dict(exit_code=int(path.read_text()),seconds=int(Path(prefix+'.seconds').read_text()),
                started=Path(prefix+'.started').read_text().strip(),finished=Path(prefix+'.finished').read_text().strip(),log=prefix+'.log')


def native(build,binary):
    # This is an owned test profile. Never attach if somebody else owns 19231.
    with socket.socket() as probe:
        try: probe.bind(('127.0.0.1',19231))
        except OSError: raise RuntimeError('port 19231 already in use; refusing to touch its browser') from None
    profile=tempfile.mkdtemp(prefix=f'chromium-build-{build}-native-')
    browser=None
    try:
        with open(f'/tmp/chromium-agent-build-{build}-browser.log','ab',buffering=0) as log:
            browser=subprocess.Popen([binary,'--headless','--ozone-platform=headless','--password-store=basic',
                '--remote-debugging-port=19231',f'--user-data-dir={profile}','--enable-agent-protocol','about:blank'],
                stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT)
        import urllib.request,urllib.error
        for _ in range(150):
            if browser.poll() is not None: raise RuntimeError('native browser exited before CDP startup')
            try:
                with urllib.request.urlopen('http://127.0.0.1:19231/json/version',timeout=1): break
            except (urllib.error.URLError,TimeoutError):time.sleep(.2)
        else:raise RuntimeError('native browser CDP startup timeout')
        run(['uv','run','chromium/verify.py','--samples','5','--output',str(RESULTS/f'build-{build}-native-acceptance.json')],f'/tmp/chromium-agent-build-{build}-acceptance.log')
        accepted=dt.datetime.now(dt.UTC)
        if build==4:
            run(['uv','run','chromium/verify-act.py'], '/tmp/chromium-agent-build-4-act-acceptance.log')
        env=dict(os.environ,WEBJIT_ENGINE='agent',WEBJIT_CDP='http://127.0.0.1:19231',WEBJIT_AGENT_NAVIGATION_BARRIER='1')
        for site,url,selector in [('hn','https://news.ycombinator.com','a[href^="item?id="]'),('justice','https://www.justice.gov','button[aria-controls="gov-banner"]')]:
            path=RESULTS/f'combined-build{build}-{site}-latency.json'
            with path.open('w') as output,open(f'/tmp/chromium-agent-build-{build}-{site}-latency.log','ab') as log:
                result=subprocess.run([str(ROOT/'target/release/examples/latency'),url,selector,'5'],env=env,stdout=output,stderr=log,timeout=240)
            if result.returncode:raise RuntimeError(f'{site} latency exit {result.returncode}; log /tmp/chromium-agent-build-{build}-{site}-latency.log')
            measured=json.loads(path.read_text())
            after=[r for r in measured['observations'] if r['after_click']]
            if len(after)!=5 or any(r['observed']['ready']!='complete' or r['reason']!='monitorCompleted' for r in after):
                raise RuntimeError(f'{site}: combined settle did not return complete in every sample')
            if any(r['sessionWorkaround'] for r in measured['observations']):
                raise RuntimeError(f'{site}: fixed build unexpectedly required legacy session workaround')
        save(RESULTS/'verified-binary.json',dict(build=build,binary=binary,accepted_at=accepted.isoformat(),native_acceptance=f'chromium/results/build-{build}-native-acceptance.json'))
        return accepted
    finally:
        if browser is not None:
            browser.terminate()
            try:browser.wait(timeout=10)
            except subprocess.TimeoutExpired:browser.kill();browser.wait(timeout=10)
        shutil.rmtree(profile)


def main():
    os.chdir(ROOT)
    status=dict(stage='waitingForBuild3',started=now(),build4_acceptance_cutoff=DEADLINE.isoformat(),models_called=0)
    status_file=RESULTS/'overnight.json'
    save(status_file,status)
    try:
        build3=wait_build('/tmp/chromium-agent-build-3');status['build3']=build3
        if build3['exit_code']: raise RuntimeError('build 3 failed; see '+build3['log'])
        binary=str(Path('/tmp/chromium-agent-build-3.output').read_text().strip()+'/bin/chromium')
        status['stage']='acceptingBuild3';save(status_file,status)
        accepted=native(3,binary);status['build3_native_accepted']=accepted.isoformat()
        if accepted>=DEADLINE:
            status.update(stage='complete',build4='notStarted: build 3 native acceptance was after 05:30 UTC')
        else:
            status['stage']='waitingForActCompile';save(status_file,status)
            check=RESULTS/'act-compile.json'
            while not check.exists() or json.loads(check.read_text()).get('stage')=='running':time.sleep(10)
            compiled=json.loads(check.read_text())
            if compiled.get('exit_code')!=0:raise RuntimeError('patch 0002 compile check failed; build 4 not started')
            with open('/tmp/chromium-agent-build-4.nohup.log','ab',buffering=0) as log:
                proc=subprocess.Popen(['nohup','bash','chromium/build-act.sh'],stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,start_new_session=True)
            Path('/tmp/chromium-agent-build-4.pid').write_text(str(proc.pid)+'\n')
            status.update(stage='building4',build4_pid=proc.pid);save(status_file,status)
            build4=wait_build('/tmp/chromium-agent-build-4');status['build4']=build4
            if build4['exit_code']:raise RuntimeError('build 4 failed; see '+build4['log'])
            binary=Path('/tmp/chromium-agent-build-4.output').read_text().strip()+'/bin/chromium'
            status['stage']='acceptingBuild4';save(status_file,status)
            native(4,binary);status['stage']='complete'
    except Exception as error:
        status.update(failed_stage=status['stage'],stage='failed',error=str(error))
    finally:
        status['finished']=now();save(status_file,status)
        run(['uv','run','chromium/report-overnight.py'],'/tmp/chromium-agent-overnight-report.log')
        # Only generated evidence and this job's report. Do not consume another
        # user's staged changes or commit if somebody moved this worktree.
        if subprocess.check_output(['git','branch','--show-current'],text=True).strip()=='chromium-agent' and subprocess.run(['git','diff','--cached','--quiet']).returncode==0:
            run(['git','add','chromium/results','chromium/README.md'],'/tmp/chromium-agent-overnight-push.log')
            if subprocess.run(['git','diff','--cached','--quiet']).returncode:
                run(['git','commit','-m','Record overnight native acceptance and navigation settle evidence'],'/tmp/chromium-agent-overnight-push.log')
                run(['git','push','origin','chromium-agent'],'/tmp/chromium-agent-overnight-push.log')
        print(json.dumps(status),flush=True)


if __name__=='__main__':main()
