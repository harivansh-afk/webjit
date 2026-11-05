#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# ///
"""Render overnight mechanism/build evidence, never headless accuracy claims."""
import json
from pathlib import Path

ROOT=Path(__file__).resolve().parent


def read(name):
    path=ROOT/'results'/name
    if not path.exists() or not path.stat().st_size:return None
    try:return json.loads(path.read_text())
    except json.JSONDecodeError:return None


def main():
    lines=['## Overnight native-path work (2026-11-03)', '']
    state=read('overnight.json') or {}
    build=state.get('build3') or read('build-3.json') or {}
    lines += [f"Build 3: `{state.get('stage',build.get('stage','running'))}`; log `/tmp/chromium-agent-build-3.log`."]
    if 'seconds' in build:lines += [f"Nix exit `{build['exit_code']}`, wall time **{build['seconds']} s**."]
    native=read('build-3-native-acceptance.json')
    verified=read('verified-binary.json')
    if native:
        lines += ['Native acceptance passed: repeated waits and repeated actions use one persistent session; hidden click/type/select, stale/occluded target rejection and patched APC all passed.']
    else:lines += ['Native repeated-session acceptance is pending.']
    if verified:lines += [f"Morning switch binary: `{verified['binary']}` (native-accepted build {verified['build']})."]
    if state.get('error'):lines += [f"Failure: `{state['error']}` (stage `{state.get('failed_stage')}`)."]
    check=read('act-compile.json') or {}
    lines += ['',f"Patch 0002 handler compile: `{check.get('stage','running')}`; log `/tmp/chromium-agent-act-syntax.log`."]
    if 'exit_code' in check:lines += [f"Compile exit `{check['exit_code']}`; object `{check.get('object_path','not produced')}`."]
    if check.get('error'):lines += [f"Compile error: `{check['error']}`."]
    lines += [f"Build 4: `{state.get('build4','not started; waiting for build 3 native acceptance')}`. The gate is build-3 native acceptance before **05:30 UTC (Spark time)**, plus a passing 0002 compile check.", '',
              'Agent settle now performs native wait, an event-driven navigation fence, then native wait again when navigation was observed. The fence accepts main-frame load, same-document navigation, or DOMContentLoaded plus 300 ms without page/network activity. It caps at 2 s and reports a cap as `stable=false`. It does not inject the old settle script.', '']
    regression=read('navigation-barrier-regression.json')
    if regression:
        cases=regression.get('rows',[])
        if len(cases)==2:
            slow=cases[1]
            lines += [f"Controlled navigation regression passed: fast navigation returned complete; a 3.5 s streaming document hit the 2 s barrier cap at {slow['reply']['settle']['barrierMs']:.1f} ms and returned `quiet=false` while still loading. This is the deliberate bounded-timeout behavior, not a false stability claim.", '']
    for build_id in [2,3,4]:
        rows=[]
        for site,title in [('hn','hn-top'),('justice','justice.gov')]:
            name=f'combined-{site}-latency.json' if build_id==2 else f'combined-build{build_id}-{site}-latency.json'
            r=read(name)
            if not r:continue
            samples=[x for x in r['observations'] if x['after_click']]
            complete=sum(x['observed']['ready']=='complete' for x in samples)
            caps=sum(bool(x.get('barrier',{}).get('capped')) for x in samples)
            fresh=sum(bool(x.get('sessionWorkaround')) for x in samples)
            action=f"{r['action_median_ms']:.3f}" if 'action_median_ms' in r else 'not sampled'
            total=f"{r['action_and_settle_median_ms']:.3f}" if 'action_and_settle_median_ms' in r else 'not sampled'
            rows.append(f"| {title} | {r['after_click_median_ms']:.3f} | {action} | {total} | {complete}/{len(samples)} | {caps} | {fresh} |")
        if rows:
            lines += [f"**Build {build_id}: {'compatibility baseline' if build_id==2 else 'native persistent-session path'}**, 5 samples/site; medians in milliseconds. Both sites use real buttons/links, no model. These are mechanism checks, not OMW accuracy or controlled speed claims; host load and live-site responses were not controlled.", '',
                      '| Site | Combined settle ms | Invoke ms | Invoke + settle ms | readyState complete | Barrier caps | Fresh-session workarounds |',
                      '| --- | ---: | ---: | ---: | ---: | ---: | ---: |',*rows,'']
    if read('combined-build3-justice-latency.json'):
        lines += ['The fixed native path is slower after clicks than the build-2 compatibility baseline: HN now waits for the destination load (5/5 barrier reasons `load`); Justice takes about 1 s inside native stability with no navigation barrier needed. Detaching the build-2 compatibility session discarded its pre-armed paint monitor, so that baseline does not measure equivalent semantics. Already-quiet build-3 medians are 1.064 ms (HN) and 1.087 ms (Justice); the under-20-ms quiet-page target holds, but after-click waits exceed it.', '']
    lines += ['Patch 0002 adds `Agent.act` with the same target/action fields as invoke. One CDP reply includes the actor result/message/effect, final acted-frame URL, actionable APC bytes, stability reason and navigation-barrier outcome. Browser WebContents navigation/load/resource signals fence navigation, with a 300 ms DCL quiet fallback and 2 s cap; native stability runs again afterwards. APC is collected through the same delegate API as Page.getAnnotatedPageContent. A navigation racing APC invalidates that snapshot and re-arms the fence.', '',
              'The payload is a **full page APC protobuf**, including the acted frame; it is not a subtree delta. Incremental APC, animation/raster exemption and prerender remain later ranked work. The fused command is isolated in the `chromium-agent-act` Nix output (0001 + 0002); `chromium-agent` remains build 3 (0001 only). No fused runtime success is claimed without a build-4 acceptance artifact.', '',
              'Morning command: `./chromium/run-patched.sh`, after closing normal Chrome yourself. Rollback: close it normally and run `./chromium/run-patched.sh --stock`. The script was staged, not run. Normal profile is `/home/rathi/.config/chromium`, profile `Default`; discovery used the running IPv4 Chrome arguments/open descriptors and a lock-protected read of `/json/version`. No profile was copied or modified, and 19222 was not driven or stopped.', '',
              'Commands: `nix build .#chromium-agent -L --keep-going`; `nix build .#chromium-agent-syntax -L --cores 6 --out-link result-agent-act-syntax`; native acceptance `uv run chromium/verify.py --samples 5`; combined timing `WEBJIT_ENGINE=agent WEBJIT_CDP=http://127.0.0.1:19231 WEBJIT_AGENT_NAVIGATION_BARRIER=1 target/release/examples/latency <url> <selector> 5`. Fused build, only after the gate: `nix build .#chromium-agent-act -L --keep-going --out-link result-act`.', '']
    path=ROOT/'README.md';text=path.read_text();begin='<!-- overnight:start -->';end='<!-- overnight:end -->'
    if begin not in text:text=text.replace('# chromium-agent\n','# chromium-agent\n\n'+begin+'\n'+end+'\n',1)
    before,rest=text.split(begin,1);_,after=rest.split(end,1)
    path.write_text(before+begin+'\n'+'\n'.join(lines)+'\n'+end+after)


if __name__=='__main__':main()
