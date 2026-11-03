#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# ///
"""Wait for the sibling's completed handoff, then build/test fused Agent.act."""
import argparse
import datetime as dt
import hashlib
import json
import os
from pathlib import Path
import signal
import socket
import subprocess
import tempfile
import time
import urllib.request

REPO=Path(__file__).resolve().parent.parent
SIBLING=REPO.parent/'chromium-incremental'
TREE=Path('/home/rathi/chromium-build')
RESULT=REPO/'chromium/results/incremental-act.json'
LOG=Path('/tmp/chromium-agent-act-incremental.log')


def now(): return dt.datetime.now(dt.UTC).isoformat()


def save(status):
    RESULT.write_text(json.dumps(status,indent=2)+'\n')
    print(now(),status['stage'],flush=True)


def run(command,log,cwd,timeout=36000):
    with open(log,'ab',buffering=0) as output:
        subprocess.run(command,cwd=cwd,stdout=output,stderr=subprocess.STDOUT,check=True,timeout=timeout)


def handoff():
    measurement=TREE/'measurement.json'
    document=SIBLING/'chromium/incremental.md'
    stage=(TREE/'stage').read_text().strip() if (TREE/'stage').exists() else 'notStarted'
    commits=subprocess.check_output(['git','-C',str(SIBLING),'log','--oneline','-3'],text=True)
    print(now(),'sibling',stage,commits.strip(),flush=True)
    if not measurement.exists() or not document.exists(): return None
    measured=json.loads(measurement.read_text())
    report=document.read_text()
    if (stage=='finished' and measured.get('acceptance_exit')==0
            and measured.get('handler_restored') and measured.get('restore_build_seconds',0)>0
            and measured.get('incremental_seconds',0)>0 and measured.get('browser_stopped')
            and not (TREE/'handler-original.cc').exists()
            and 'Pending the existing build 3' not in report):
        return dict(measurement=measured,commits=commits,report_sha256=hashlib.sha256(report.encode()).hexdigest())
    return None


def accept(status):
    # Never attach to an existing browser, even if it happens to use our port.
    with socket.socket() as probe:
        probe.setsockopt(socket.SOL_SOCKET,socket.SO_REUSEADDR,1)
        probe.bind(('127.0.0.1',19231))
    binary=TREE/'src/out/Release/chrome'
    # The nixpkgs-patched raw ELF requires the variable normally set by its wrapper.
    # User namespaces remain enabled; do not disable Chromium's sandbox.
    environment = os.environ.copy()
    environment.setdefault('CHROME_DEVEL_SANDBOX', '/nix/store/ixq7i1nsixqbjv4j94nyn3mcpa6vrc7f-chromium-149.0.7827.114-sandbox/bin/__chromium-suid-sandbox')
    with tempfile.TemporaryDirectory(prefix='chromium-fused-agent-') as profile:
        with open('/tmp/chromium-agent-act-incremental-browser.log','ab',buffering=0) as log:
            browser=subprocess.Popen([str(binary),'--headless','--ozone-platform=headless','--password-store=basic','--enable-logging=stderr',
                '--remote-debugging-address=127.0.0.1','--remote-debugging-port=19231',
                '--user-data-dir='+profile,'--enable-agent-protocol','about:blank'],stdout=log,stderr=log,start_new_session=True,env=environment)
            try:
                for _ in range(200):
                    if browser.poll() is not None:raise RuntimeError(f'incremental binary exited before CDP startup: {browser.returncode}')
                    try:
                        with urllib.request.urlopen('http://127.0.0.1:19231/json/version',timeout=1) as response:
                            status['version']=json.load(response)
                        break
                    except OSError:time.sleep(.2)
                else:raise RuntimeError('incremental browser CDP startup timeout')
                run(['uv','run','chromium/verify.py','--samples','5','--output','chromium/results/incremental-native-acceptance.json'],
                    '/tmp/chromium-agent-act-incremental-native.log',REPO,180)
                run(['uv','run','chromium/verify-act.py'], '/tmp/chromium-agent-act-incremental-acceptance.log',REPO,240)
            finally:
                try:os.killpg(browser.pid,signal.SIGTERM)
                except ProcessLookupError:pass
                try:browser.wait(timeout=10)
                except subprocess.TimeoutExpired:os.killpg(browser.pid,signal.SIGKILL);browser.wait()
                status['owned_browser_stopped']=True


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--accept-only', action='store_true', help='Test the already-built dev binary on an owned fresh profile; do not wait, patch or rebuild')
    args = parser.parse_args()
    if args.accept_only:
        status = dict(stage='accepting', started=now(), binary=str(TREE/'src/out/Release/chrome'), models_called=0)
        try:
            accept(status)
            status['stage'] = 'complete'
        except Exception as error:
            status.update(stage='failed', error=str(error))
            raise
        finally:
            status['finished'] = now()
            (REPO/'chromium/results/incremental-act-runtime.json').write_text(json.dumps(status, indent=2)+'\n')
        return
    status=dict(stage='waitingForIncrementalHandoff',started=now(),poll_seconds=600,
                tree=str(TREE),build_log=str(LOG),models_called=0,nix_builds_started=0)
    save(status)
    try:
        while True:
            ready=handoff()
            if ready:break
            time.sleep(600)
        status.update(stage='applyingPatch',handoff=ready);save(status)
        patch=REPO/'chromium/patches/0002-agent-act.patch'
        status['patch_sha256']=hashlib.sha256(patch.read_bytes()).hexdigest()
        run(['patch','--dry-run','-p1','-i',str(patch)],LOG,TREE/'src',60)
        run(['patch','-p1','-i',str(patch)],LOG,TREE/'src',60)
        status.update(stage='buildingIncrementally',build_started=now());save(status)
        start=time.monotonic()
        run([str(SIBLING/'chromium/dev-build.sh')],LOG,SIBLING)
        status.update(build_seconds=time.monotonic()-start,build_finished=now(),binary=str(TREE/'src/out/Release/chrome'),stage='accepting')
        save(status)
        accept(status)
        status['stage']='complete'
    except Exception as error:
        status.update(failed_stage=status['stage'],stage='failed',error=str(error))
    finally:
        status['finished']=now();save(status)


if __name__=='__main__':main()
